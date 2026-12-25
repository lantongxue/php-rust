extern "C" {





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
    fn zend_spprintf(
        message: *mut *mut ::core::ffi::c_char,
        max_len: size_t,
        format: *const ::core::ffi::c_char,
        ...
    ) -> size_t;
    fn zend_try_assign_typed_ref_zval_ex(
        ref_0: *mut zend_reference,
        zv: *mut zval,
        strict: bool,
    ) -> zend_result;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn zend_llist_clean(l: *mut zend_llist);
    fn rc_dtor_func(p: *mut zend_refcounted);
    fn zval_ptr_dtor(zval_ptr: *mut zval);
    fn zval_ptr_safe_dtor(zval_ptr: *mut zval);
    fn mysqlnd_plugin_count() -> ::core::ffi::c_uint;
    static mut mysqlnd_global_stats: *mut MYSQLND_STATS;
    static mut mysqlnd_globals: zend_mysqlnd_globals;
    static mysqlnd_out_of_sync: *const ::core::ffi::c_char;
    static mysqlnd_out_of_memory: *const ::core::ffi::c_char;
    fn _mysqlnd_init_ps_fetch_subsystem();
    fn mysqlnd_stmt_execute_generate_request(
        s: *mut MYSQLND_STMT,
        request: *mut *mut zend_uchar,
        request_len: *mut size_t,
        free_buffer: *mut bool,
    ) -> enum_func_status;
    fn mysqlnd_result_unbuffered_init(
        result: *mut MYSQLND_RES,
        field_count: ::core::ffi::c_uint,
        stmt: *mut MYSQLND_STMT_DATA,
    ) -> *mut MYSQLND_RES_UNBUFFERED;
    fn mysqlnd_result_buffered_init(
        result: *mut MYSQLND_RES,
        field_count: ::core::ffi::c_uint,
        stmt: *mut MYSQLND_STMT_DATA,
    ) -> *mut MYSQLND_RES_BUFFERED;
    static mut mysqlnd_allocator: st_mysqlnd_allocator_methods;
    static mut mysqlnd_plugin_methods_xetters: st_mysqlnd_plugin_methods_xetters;
    fn mysqlnd_mempool_create(arena_size: size_t) -> *mut MYSQLND_MEMORY_POOL;
    fn mysqlnd_mempool_destroy(pool: *mut MYSQLND_MEMORY_POOL);
    fn mysqlnd_mempool_save_state(pool: *mut MYSQLND_MEMORY_POOL);
    fn mysqlnd_mempool_restore_state(pool: *mut MYSQLND_MEMORY_POOL);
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
pub type zend_uchar = ::core::ffi::c_uchar;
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
pub type zend_stack = _zend_stack;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_stack {
    pub size: ::core::ffi::c_int,
    pub top: ::core::ffi::c_int,
    pub max: ::core::ffi::c_int,
    pub elements: *mut ::core::ffi::c_void,
}
pub type zend_arena = _zend_arena;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_arena {
    pub ptr: *mut ::core::ffi::c_char,
    pub end: *mut ::core::ffi::c_char,
    pub prev: *mut zend_arena,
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
                                    pub is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error:
        [u8; 2],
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
        unsafe extern "C" fn(*mut php_stream_wrapper, *mut php_stream) -> ::core::ffi::c_int,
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
        unsafe extern "C" fn(*mut php_stream, *const ::core::ffi::c_char, size_t) -> ssize_t,
    >,
    pub read:
        Option<unsafe extern "C" fn(*mut php_stream, *mut ::core::ffi::c_char, size_t) -> ssize_t>,
    pub close:
        Option<unsafe extern "C" fn(*mut php_stream, ::core::ffi::c_int) -> ::core::ffi::c_int>,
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
        unsafe extern "C" fn(*mut php_stream, *mut php_stream_statbuf) -> ::core::ffi::c_int,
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
pub type func_status = ::core::ffi::c_uint;
pub const FAIL: func_status = 1;
pub const PASS: func_status = 0;
pub type enum_func_status = func_status;
pub type mysqlnd_query_type = ::core::ffi::c_uint;
pub const QUERY_LOAD_LOCAL: mysqlnd_query_type = 2;
pub const QUERY_SELECT: mysqlnd_query_type = 1;
pub const QUERY_UPSERT: mysqlnd_query_type = 0;
pub type enum_mysqlnd_query_type = mysqlnd_query_type;
pub type mysqlnd_res_type = ::core::ffi::c_uint;
pub const MYSQLND_RES_PS_UNBUF: mysqlnd_res_type = 3;
pub const MYSQLND_RES_PS_BUF: mysqlnd_res_type = 2;
pub const MYSQLND_RES_NORMAL: mysqlnd_res_type = 1;
pub type enum_mysqlnd_res_type = mysqlnd_res_type;
pub type mysqlnd_send_execute_type = ::core::ffi::c_uint;
pub const MYSQLND_SEND_EXECUTE_EXPLICIT: mysqlnd_send_execute_type = 1;
pub const MYSQLND_SEND_EXECUTE_IMPLICIT: mysqlnd_send_execute_type = 0;
pub type enum_mysqlnd_send_execute_type = mysqlnd_send_execute_type;
pub type mysqlnd_parse_exec_response_type = ::core::ffi::c_uint;
pub const MYSQLND_PARSE_EXEC_RESPONSE_EXPLICIT: mysqlnd_parse_exec_response_type = 3;
pub const MYSQLND_PARSE_EXEC_RESPONSE_IMPLICIT_OUT_VARIABLES: mysqlnd_parse_exec_response_type = 2;
pub const MYSQLND_PARSE_EXEC_RESPONSE_IMPLICIT_NEXT_RESULT: mysqlnd_parse_exec_response_type = 1;
pub const MYSQLND_PARSE_EXEC_RESPONSE_IMPLICIT: mysqlnd_parse_exec_response_type = 0;
pub type enum_mysqlnd_parse_exec_response_type = mysqlnd_parse_exec_response_type;
pub type mysqlnd_client_option = ::core::ffi::c_uint;
pub const MYSQLND_OPT_AUTH_PROTOCOL: mysqlnd_client_option = 211;
pub const MYSQLND_OPT_MAX_ALLOWED_PACKET: mysqlnd_client_option = 210;
pub const MYSQLND_OPT_SSL_PASSPHRASE: mysqlnd_client_option = 209;
pub const MYSQLND_OPT_SSL_CIPHER: mysqlnd_client_option = 208;
pub const MYSQLND_OPT_SSL_CAPATH: mysqlnd_client_option = 207;
pub const MYSQLND_OPT_SSL_CA: mysqlnd_client_option = 206;
pub const MYSQLND_OPT_SSL_CERT: mysqlnd_client_option = 205;
pub const MYSQLND_OPT_SSL_KEY: mysqlnd_client_option = 204;
pub const MYSQLND_OPT_NET_READ_BUFFER_SIZE: mysqlnd_client_option = 203;
pub const MYSQLND_OPT_NET_CMD_BUFFER_SIZE: mysqlnd_client_option = 202;
pub const MYSQLND_OPT_INT_AND_FLOAT_NATIVE: mysqlnd_client_option = 201;
pub const MYSQLND_DEPRECATED_ENUM1: mysqlnd_client_option = 200;
pub const MYSQL_OPT_LOAD_DATA_LOCAL_DIR: mysqlnd_client_option = 43;
pub const MYSQL_OPT_SSL_MODE: mysqlnd_client_option = 42;
pub const MYSQL_OPT_TLS_VERSION: mysqlnd_client_option = 41;
pub const MYSQL_OPT_NET_BUFFER_LENGTH: mysqlnd_client_option = 40;
pub const MYSQL_OPT_MAX_ALLOWED_PACKET: mysqlnd_client_option = 39;
pub const MYSQL_OPT_SSL_ENFORCE: mysqlnd_client_option = 38;
pub const MYSQL_OPT_CAN_HANDLE_EXPIRED_PASSWORDS: mysqlnd_client_option = 37;
pub const MYSQL_ENABLE_CLEARTEXT_PLUGIN: mysqlnd_client_option = 36;
pub const MYSQL_SERVER_PUBLIC_KEY: mysqlnd_client_option = 35;
pub const MYSQL_OPT_CONNECT_ATTR_DELETE: mysqlnd_client_option = 34;
pub const MYSQL_OPT_CONNECT_ATTR_ADD: mysqlnd_client_option = 33;
pub const MYSQL_OPT_CONNECT_ATTR_RESET: mysqlnd_client_option = 32;
pub const MYSQL_OPT_SSL_CRLPATH: mysqlnd_client_option = 31;
pub const MYSQL_OPT_SSL_CRL: mysqlnd_client_option = 30;
pub const MYSQL_OPT_SSL_CIPHER: mysqlnd_client_option = 29;
pub const MYSQL_OPT_SSL_CAPATH: mysqlnd_client_option = 28;
pub const MYSQL_OPT_SSL_CA: mysqlnd_client_option = 27;
pub const MYSQL_OPT_SSL_CERT: mysqlnd_client_option = 26;
pub const MYSQL_OPT_SSL_KEY: mysqlnd_client_option = 25;
pub const MYSQL_OPT_BIND: mysqlnd_client_option = 24;
pub const MYSQL_DEFAULT_AUTH: mysqlnd_client_option = 23;
pub const MYSQL_PLUGIN_DIR: mysqlnd_client_option = 22;
pub const MYSQL_OPT_SSL_VERIFY_SERVER_CERT: mysqlnd_client_option = 21;
pub const MYSQL_OPT_RECONNECT: mysqlnd_client_option = 20;
pub const MYSQL_REPORT_DATA_TRUNCATION: mysqlnd_client_option = 19;
pub const MYSQL_SECURE_AUTH: mysqlnd_client_option = 18;
pub const MYSQL_SET_CLIENT_IP: mysqlnd_client_option = 17;
pub const MYSQL_OPT_GUESS_CONNECTION: mysqlnd_client_option = 16;
pub const MYSQL_OPT_USE_EMBEDDED_CONNECTION: mysqlnd_client_option = 15;
pub const MYSQL_OPT_USE_REMOTE_CONNECTION: mysqlnd_client_option = 14;
pub const MYSQL_OPT_USE_RESULT: mysqlnd_client_option = 13;
pub const MYSQL_OPT_WRITE_TIMEOUT: mysqlnd_client_option = 12;
pub const MYSQL_OPT_READ_TIMEOUT: mysqlnd_client_option = 11;
pub const MYSQL_SHARED_MEMORY_BASE_NAME: mysqlnd_client_option = 10;
pub const MYSQL_OPT_PROTOCOL: mysqlnd_client_option = 9;
pub const MYSQL_OPT_LOCAL_INFILE: mysqlnd_client_option = 8;
pub const MYSQL_SET_CHARSET_NAME: mysqlnd_client_option = 7;
pub const MYSQL_SET_CHARSET_DIR: mysqlnd_client_option = 6;
pub const MYSQL_READ_DEFAULT_GROUP: mysqlnd_client_option = 5;
pub const MYSQL_READ_DEFAULT_FILE: mysqlnd_client_option = 4;
pub const MYSQL_INIT_COMMAND: mysqlnd_client_option = 3;
pub const MYSQL_OPT_NAMED_PIPE: mysqlnd_client_option = 2;
pub const MYSQL_OPT_COMPRESS: mysqlnd_client_option = 1;
pub const MYSQL_OPT_CONNECT_TIMEOUT: mysqlnd_client_option = 0;
pub type enum_mysqlnd_client_option = mysqlnd_client_option;
pub type mysqlnd_session_protocol_type = ::core::ffi::c_uint;
pub const MYSQL_PROTOCOL_LAST: mysqlnd_session_protocol_type = 5;
pub const MYSQL_PROTOCOL_MEMORY: mysqlnd_session_protocol_type = 4;
pub const MYSQL_PROTOCOL_PIPE: mysqlnd_session_protocol_type = 3;
pub const MYSQL_PROTOCOL_SOCKET: mysqlnd_session_protocol_type = 2;
pub const MYSQL_PROTOCOL_TCP: mysqlnd_session_protocol_type = 1;
pub const MYSQL_PROTOCOL_DEFAULT: mysqlnd_session_protocol_type = 0;
pub type enum_mysqlnd_session_protocol_type = mysqlnd_session_protocol_type;
pub type mysqlnd_field_types = ::core::ffi::c_uint;
pub const MYSQL_TYPE_GEOMETRY: mysqlnd_field_types = 255;
pub const MYSQL_TYPE_STRING: mysqlnd_field_types = 254;
pub const MYSQL_TYPE_VAR_STRING: mysqlnd_field_types = 253;
pub const MYSQL_TYPE_BLOB: mysqlnd_field_types = 252;
pub const MYSQL_TYPE_LONG_BLOB: mysqlnd_field_types = 251;
pub const MYSQL_TYPE_MEDIUM_BLOB: mysqlnd_field_types = 250;
pub const MYSQL_TYPE_TINY_BLOB: mysqlnd_field_types = 249;
pub const MYSQL_TYPE_SET: mysqlnd_field_types = 248;
pub const MYSQL_TYPE_ENUM: mysqlnd_field_types = 247;
pub const MYSQL_TYPE_NEWDECIMAL: mysqlnd_field_types = 246;
pub const MYSQL_TYPE_JSON: mysqlnd_field_types = 245;
pub const MYSQL_TYPE_VECTOR: mysqlnd_field_types = 242;
pub const MYSQL_TYPE_BIT: mysqlnd_field_types = 16;
pub const MYSQL_TYPE_VARCHAR: mysqlnd_field_types = 15;
pub const MYSQL_TYPE_NEWDATE: mysqlnd_field_types = 14;
pub const MYSQL_TYPE_YEAR: mysqlnd_field_types = 13;
pub const MYSQL_TYPE_DATETIME: mysqlnd_field_types = 12;
pub const MYSQL_TYPE_TIME: mysqlnd_field_types = 11;
pub const MYSQL_TYPE_DATE: mysqlnd_field_types = 10;
pub const MYSQL_TYPE_INT24: mysqlnd_field_types = 9;
pub const MYSQL_TYPE_LONGLONG: mysqlnd_field_types = 8;
pub const MYSQL_TYPE_TIMESTAMP: mysqlnd_field_types = 7;
pub const MYSQL_TYPE_NULL: mysqlnd_field_types = 6;
pub const MYSQL_TYPE_DOUBLE: mysqlnd_field_types = 5;
pub const MYSQL_TYPE_FLOAT: mysqlnd_field_types = 4;
pub const MYSQL_TYPE_LONG: mysqlnd_field_types = 3;
pub const MYSQL_TYPE_SHORT: mysqlnd_field_types = 2;
pub const MYSQL_TYPE_TINY: mysqlnd_field_types = 1;
pub const MYSQL_TYPE_DECIMAL: mysqlnd_field_types = 0;
pub type mysqlnd_server_option = ::core::ffi::c_uint;
pub const MYSQL_OPTION_MULTI_STATEMENTS_OFF: mysqlnd_server_option = 1;
pub const MYSQL_OPTION_MULTI_STATEMENTS_ON: mysqlnd_server_option = 0;
pub type enum_mysqlnd_server_option = mysqlnd_server_option;
pub type mysqlnd_connection_state = ::core::ffi::c_uint;
pub const CONN_QUIT_SENT: mysqlnd_connection_state = 6;
pub const CONN_NEXT_RESULT_PENDING: mysqlnd_connection_state = 5;
pub const CONN_FETCHING_DATA: mysqlnd_connection_state = 4;
pub const CONN_SENDING_LOAD_DATA: mysqlnd_connection_state = 3;
pub const CONN_QUERY_SENT: mysqlnd_connection_state = 2;
pub const CONN_READY: mysqlnd_connection_state = 1;
pub const CONN_ALLOCED: mysqlnd_connection_state = 0;
pub type mysqlnd_stmt_state = ::core::ffi::c_uint;
pub const MYSQLND_STMT_USER_FETCHING: mysqlnd_stmt_state = 5;
pub const MYSQLND_STMT_USE_OR_STORE_CALLED: mysqlnd_stmt_state = 4;
pub const MYSQLND_STMT_WAITING_USE_OR_STORE: mysqlnd_stmt_state = 3;
pub const MYSQLND_STMT_EXECUTED: mysqlnd_stmt_state = 2;
pub const MYSQLND_STMT_PREPARED: mysqlnd_stmt_state = 1;
pub const MYSQLND_STMT_INITTED: mysqlnd_stmt_state = 0;
pub type enum_mysqlnd_stmt_state = mysqlnd_stmt_state;
pub type param_bind_flags = ::core::ffi::c_uint;
pub const MYSQLND_PARAM_BIND_BLOB_USED: param_bind_flags = 1;
pub type enum_param_bind_flags = param_bind_flags;
pub type mysqlnd_stmt_attr = ::core::ffi::c_uint;
pub const STMT_ATTR_CURSOR_TYPE: mysqlnd_stmt_attr = 1;
pub const STMT_ATTR_UPDATE_MAX_LENGTH: mysqlnd_stmt_attr = 0;
pub type myslqnd_cursor_type = ::core::ffi::c_uint;
pub const CURSOR_TYPE_READ_ONLY: myslqnd_cursor_type = 1;
pub const CURSOR_TYPE_NO_CURSOR: myslqnd_cursor_type = 0;
pub type mysqlnd_connection_close_type = ::core::ffi::c_uint;
pub const MYSQLND_CLOSE_LAST: mysqlnd_connection_close_type = 3;
pub const MYSQLND_CLOSE_DISCONNECTED: mysqlnd_connection_close_type = 2;
pub const MYSQLND_CLOSE_IMPLICIT: mysqlnd_connection_close_type = 1;
pub const MYSQLND_CLOSE_EXPLICIT: mysqlnd_connection_close_type = 0;
pub type enum_connection_close_type = mysqlnd_connection_close_type;
pub type mysqlnd_collected_stats = ::core::ffi::c_uint;
pub const STAT_LAST: mysqlnd_collected_stats = 163;
pub const STAT_BYTES_RECEIVED_PURE_DATA_PS: mysqlnd_collected_stats = 162;
pub const STAT_BYTES_RECEIVED_PURE_DATA_TEXT: mysqlnd_collected_stats = 161;
pub const STAT_COM_DAEMON: mysqlnd_collected_stats = 160;
pub const STAT_COM_STMT_FETCH: mysqlnd_collected_stats = 159;
pub const STAT_COM_SET_OPTION: mysqlnd_collected_stats = 158;
pub const STAT_COM_STMT_RESET: mysqlnd_collected_stats = 157;
pub const STAT_COM_STMT_CLOSE: mysqlnd_collected_stats = 156;
pub const STAT_COM_STMT_SEND_LONG_DATA: mysqlnd_collected_stats = 155;
pub const STAT_COM_STMT_EXECUTE: mysqlnd_collected_stats = 154;
pub const STAT_COM_STMT_PREPARE: mysqlnd_collected_stats = 153;
pub const STAT_COM_REGISTER_SLAVE: mysqlnd_collected_stats = 152;
pub const STAT_COM_CONNECT_OUT: mysqlnd_collected_stats = 151;
pub const STAT_COM_TABLE_DUMP: mysqlnd_collected_stats = 150;
pub const STAT_COM_BINLOG_DUMP: mysqlnd_collected_stats = 149;
pub const STAT_COM_CHANGE_USER: mysqlnd_collected_stats = 148;
pub const STAT_COM_DELAYED_INSERT: mysqlnd_collected_stats = 147;
pub const STAT_COM_TIME: mysqlnd_collected_stats = 146;
pub const STAT_COM_PING: mysqlnd_collected_stats = 145;
pub const STAT_COM_DEBUG: mysqlnd_collected_stats = 144;
pub const STAT_COM_PROCESS_KILL: mysqlnd_collected_stats = 143;
pub const STAT_COM_CONNECT: mysqlnd_collected_stats = 142;
pub const STAT_COM_PROCESS_INFO: mysqlnd_collected_stats = 141;
pub const STAT_COM_STATISTICS: mysqlnd_collected_stats = 140;
pub const STAT_COM_SHUTDOWN: mysqlnd_collected_stats = 139;
pub const STAT_COM_REFRESH: mysqlnd_collected_stats = 138;
pub const STAT_COM_DROP_DB: mysqlnd_collected_stats = 137;
pub const STAT_COM_CREATE_DB: mysqlnd_collected_stats = 136;
pub const STAT_COM_FIELD_LIST: mysqlnd_collected_stats = 135;
pub const STAT_COM_QUERY: mysqlnd_collected_stats = 134;
pub const STAT_COM_INIT_DB: mysqlnd_collected_stats = 133;
pub const STAT_COM_QUIT: mysqlnd_collected_stats = 132;
pub const STAT_INIT_COMMAND_FAILED_COUNT: mysqlnd_collected_stats = 131;
pub const STAT_INIT_COMMAND_EXECUTED_COUNT: mysqlnd_collected_stats = 130;
pub const STAT_BINARY_TYPE_FETCHED_OTHER: mysqlnd_collected_stats = 129;
pub const STAT_BINARY_TYPE_FETCHED_GEOMETRY: mysqlnd_collected_stats = 128;
pub const STAT_BINARY_TYPE_FETCHED_SET: mysqlnd_collected_stats = 127;
pub const STAT_BINARY_TYPE_FETCHED_ENUM: mysqlnd_collected_stats = 126;
pub const STAT_BINARY_TYPE_FETCHED_BLOB: mysqlnd_collected_stats = 125;
pub const STAT_BINARY_TYPE_FETCHED_STRING: mysqlnd_collected_stats = 124;
pub const STAT_BINARY_TYPE_FETCHED_TIMESTAMP: mysqlnd_collected_stats = 123;
pub const STAT_BINARY_TYPE_FETCHED_DATETIME: mysqlnd_collected_stats = 122;
pub const STAT_BINARY_TYPE_FETCHED_TIME: mysqlnd_collected_stats = 121;
pub const STAT_BINARY_TYPE_FETCHED_YEAR: mysqlnd_collected_stats = 120;
pub const STAT_BINARY_TYPE_FETCHED_DATE: mysqlnd_collected_stats = 119;
pub const STAT_BINARY_TYPE_FETCHED_DOUBLE: mysqlnd_collected_stats = 118;
pub const STAT_BINARY_TYPE_FETCHED_FLOAT: mysqlnd_collected_stats = 117;
pub const STAT_BINARY_TYPE_FETCHED_DECIMAL: mysqlnd_collected_stats = 116;
pub const STAT_BINARY_TYPE_FETCHED_INT64: mysqlnd_collected_stats = 115;
pub const STAT_BINARY_TYPE_FETCHED_INT32: mysqlnd_collected_stats = 114;
pub const STAT_BINARY_TYPE_FETCHED_INT24: mysqlnd_collected_stats = 113;
pub const STAT_BINARY_TYPE_FETCHED_INT16: mysqlnd_collected_stats = 112;
pub const STAT_BINARY_TYPE_FETCHED_INT8: mysqlnd_collected_stats = 111;
pub const STAT_BINARY_TYPE_FETCHED_BIT: mysqlnd_collected_stats = 110;
pub const STAT_BINARY_TYPE_FETCHED_NULL: mysqlnd_collected_stats = 109;
pub const STAT_TEXT_TYPE_FETCHED_OTHER: mysqlnd_collected_stats = 108;
pub const STAT_TEXT_TYPE_FETCHED_GEOMETRY: mysqlnd_collected_stats = 107;
pub const STAT_TEXT_TYPE_FETCHED_SET: mysqlnd_collected_stats = 106;
pub const STAT_TEXT_TYPE_FETCHED_ENUM: mysqlnd_collected_stats = 105;
pub const STAT_TEXT_TYPE_FETCHED_BLOB: mysqlnd_collected_stats = 104;
pub const STAT_TEXT_TYPE_FETCHED_JSON: mysqlnd_collected_stats = 103;
pub const STAT_TEXT_TYPE_FETCHED_STRING: mysqlnd_collected_stats = 102;
pub const STAT_TEXT_TYPE_FETCHED_TIMESTAMP: mysqlnd_collected_stats = 101;
pub const STAT_TEXT_TYPE_FETCHED_DATETIME: mysqlnd_collected_stats = 100;
pub const STAT_TEXT_TYPE_FETCHED_TIME: mysqlnd_collected_stats = 99;
pub const STAT_TEXT_TYPE_FETCHED_YEAR: mysqlnd_collected_stats = 98;
pub const STAT_TEXT_TYPE_FETCHED_DATE: mysqlnd_collected_stats = 97;
pub const STAT_TEXT_TYPE_FETCHED_DOUBLE: mysqlnd_collected_stats = 96;
pub const STAT_TEXT_TYPE_FETCHED_FLOAT: mysqlnd_collected_stats = 95;
pub const STAT_TEXT_TYPE_FETCHED_DECIMAL: mysqlnd_collected_stats = 94;
pub const STAT_TEXT_TYPE_FETCHED_INT64: mysqlnd_collected_stats = 93;
pub const STAT_TEXT_TYPE_FETCHED_INT32: mysqlnd_collected_stats = 92;
pub const STAT_TEXT_TYPE_FETCHED_INT24: mysqlnd_collected_stats = 91;
pub const STAT_TEXT_TYPE_FETCHED_INT16: mysqlnd_collected_stats = 90;
pub const STAT_TEXT_TYPE_FETCHED_INT8: mysqlnd_collected_stats = 89;
pub const STAT_TEXT_TYPE_FETCHED_BIT: mysqlnd_collected_stats = 88;
pub const STAT_TEXT_TYPE_FETCHED_NULL: mysqlnd_collected_stats = 87;
pub const STAT_MEM_DUP_COUNT: mysqlnd_collected_stats = 86;
pub const STAT_MEM_EDUP_COUNT: mysqlnd_collected_stats = 85;
pub const STAT_MEM_STRDUP_COUNT: mysqlnd_collected_stats = 84;
pub const STAT_MEM_ESTRDUP_COUNT: mysqlnd_collected_stats = 83;
pub const STAT_MEM_STRNDUP_COUNT: mysqlnd_collected_stats = 82;
pub const STAT_MEM_ESTRNDUP_COUNT: mysqlnd_collected_stats = 81;
pub const STAT_MEM_FREE_AMOUNT: mysqlnd_collected_stats = 80;
pub const STAT_MEM_FREE_COUNT: mysqlnd_collected_stats = 79;
pub const STAT_MEM_REALLOC_AMOUNT: mysqlnd_collected_stats = 78;
pub const STAT_MEM_REALLOC_COUNT: mysqlnd_collected_stats = 77;
pub const STAT_MEM_CALLOC_AMOUNT: mysqlnd_collected_stats = 76;
pub const STAT_MEM_CALLOC_COUNT: mysqlnd_collected_stats = 75;
pub const STAT_MEM_MALLOC_AMOUNT: mysqlnd_collected_stats = 74;
pub const STAT_MEM_MALLOC_COUNT: mysqlnd_collected_stats = 73;
pub const STAT_MEM_EFREE_AMOUNT: mysqlnd_collected_stats = 72;
pub const STAT_MEM_EFREE_COUNT: mysqlnd_collected_stats = 71;
pub const STAT_MEM_EREALLOC_AMOUNT: mysqlnd_collected_stats = 70;
pub const STAT_MEM_EREALLOC_COUNT: mysqlnd_collected_stats = 69;
pub const STAT_MEM_ECALLOC_AMOUNT: mysqlnd_collected_stats = 68;
pub const STAT_MEM_ECALLOC_COUNT: mysqlnd_collected_stats = 67;
pub const STAT_MEM_EMALLOC_AMOUNT: mysqlnd_collected_stats = 66;
pub const STAT_MEM_EMALLOC_COUNT: mysqlnd_collected_stats = 65;
pub const STAT_STMT_CLOSE_IMPLICIT: mysqlnd_collected_stats = 64;
pub const STAT_STMT_CLOSE_EXPLICIT: mysqlnd_collected_stats = 63;
pub const STAT_FREE_RESULT_IMPLICIT: mysqlnd_collected_stats = 62;
pub const STAT_FREE_RESULT_EXPLICIT: mysqlnd_collected_stats = 61;
pub const STAT_CLOSE_IN_MIDDLE: mysqlnd_collected_stats = 60;
pub const STAT_CLOSE_DISCONNECT: mysqlnd_collected_stats = 59;
pub const STAT_CLOSE_IMPLICIT: mysqlnd_collected_stats = 58;
pub const STAT_CLOSE_EXPLICIT: mysqlnd_collected_stats = 57;
pub const STAT_OPENED_PERSISTENT_CONNECTIONS: mysqlnd_collected_stats = 56;
pub const STAT_OPENED_CONNECTIONS: mysqlnd_collected_stats = 55;
pub const STAT_PCONNECT_SUCCESS: mysqlnd_collected_stats = 54;
pub const STAT_RECONNECT: mysqlnd_collected_stats = 53;
pub const STAT_CONNECT_REUSED: mysqlnd_collected_stats = 52;
pub const STAT_CONNECT_FAILURE: mysqlnd_collected_stats = 51;
pub const STAT_CONNECT_SUCCESS: mysqlnd_collected_stats = 50;
pub const STAT_CMD_BUFFER_TOO_SMALL: mysqlnd_collected_stats = 49;
pub const STAT_COPY_ON_WRITE_PERFORMED: mysqlnd_collected_stats = 48;
pub const STAT_COPY_ON_WRITE_SAVED: mysqlnd_collected_stats = 47;
pub const STAT_ROWS_SKIPPED_PS: mysqlnd_collected_stats = 46;
pub const STAT_ROWS_SKIPPED_NORMAL: mysqlnd_collected_stats = 45;
pub const STAT_ROWS_AFFECTED_PS: mysqlnd_collected_stats = 44;
pub const STAT_ROWS_AFFECTED_NORMAL: mysqlnd_collected_stats = 43;
pub const STAT_ROWS_FETCHED_FROM_CLIENT_PS_CURSOR: mysqlnd_collected_stats = 42;
pub const STAT_ROWS_FETCHED_FROM_CLIENT_PS_UNBUF: mysqlnd_collected_stats = 41;
pub const STAT_ROWS_FETCHED_FROM_CLIENT_PS_BUF: mysqlnd_collected_stats = 40;
pub const STAT_ROWS_FETCHED_FROM_CLIENT_NORMAL_UNBUF: mysqlnd_collected_stats = 39;
pub const STAT_ROWS_FETCHED_FROM_CLIENT_NORMAL_BUF: mysqlnd_collected_stats = 38;
pub const STAT_ROWS_BUFFERED_FROM_CLIENT_PS: mysqlnd_collected_stats = 37;
pub const STAT_ROWS_BUFFERED_FROM_CLIENT_NORMAL: mysqlnd_collected_stats = 36;
pub const STAT_ROWS_FETCHED_FROM_SERVER_PS: mysqlnd_collected_stats = 35;
pub const STAT_ROWS_FETCHED_FROM_SERVER_NORMAL: mysqlnd_collected_stats = 34;
pub const STAT_PS_PREPARED_ONCE_USED: mysqlnd_collected_stats = 33;
pub const STAT_PS_PREPARED_NEVER_EXECUTED: mysqlnd_collected_stats = 32;
pub const STAT_FLUSHED_PS_SETS: mysqlnd_collected_stats = 31;
pub const STAT_FLUSHED_NORMAL_SETS: mysqlnd_collected_stats = 30;
pub const STAT_PS_UNBUFFERED_SETS: mysqlnd_collected_stats = 29;
pub const STAT_PS_BUFFERED_SETS: mysqlnd_collected_stats = 28;
pub const STAT_UNBUFFERED_SETS: mysqlnd_collected_stats = 27;
pub const STAT_BUFFERED_SETS: mysqlnd_collected_stats = 26;
pub const STAT_QUERY_WAS_SLOW: mysqlnd_collected_stats = 25;
pub const STAT_BAD_INDEX_USED: mysqlnd_collected_stats = 24;
pub const STAT_NO_INDEX_USED: mysqlnd_collected_stats = 23;
pub const STAT_NON_RSET_QUERY: mysqlnd_collected_stats = 22;
pub const STAT_RSET_QUERY: mysqlnd_collected_stats = 21;
pub const STAT_PACKETS_RECEIVED_CHANGE_USER: mysqlnd_collected_stats = 20;
pub const STAT_PACKETS_RECEIVED_PREPARE_RESPONSE: mysqlnd_collected_stats = 19;
pub const STAT_PACKETS_RECEIVED_RSET_ROW: mysqlnd_collected_stats = 18;
pub const STAT_PACKETS_RECEIVED_RSET_FIELD_META: mysqlnd_collected_stats = 17;
pub const STAT_PACKETS_RECEIVED_RSET_HEADER: mysqlnd_collected_stats = 16;
pub const STAT_PACKETS_RECEIVED_EOF: mysqlnd_collected_stats = 15;
pub const STAT_PACKETS_RECEIVED_OK: mysqlnd_collected_stats = 14;
pub const STAT_PACKETS_SENT_CMD: mysqlnd_collected_stats = 13;
pub const STAT_BYTES_RECEIVED_CHANGE_USER: mysqlnd_collected_stats = 12;
pub const STAT_BYTES_RECEIVED_PREPARE_RESPONSE: mysqlnd_collected_stats = 11;
pub const STAT_BYTES_RECEIVED_RSET_ROW: mysqlnd_collected_stats = 10;
pub const STAT_BYTES_RECEIVED_RSET_FIELD_META: mysqlnd_collected_stats = 9;
pub const STAT_BYTES_RECEIVED_RSET_HEADER: mysqlnd_collected_stats = 8;
pub const STAT_BYTES_RECEIVED_EOF: mysqlnd_collected_stats = 7;
pub const STAT_BYTES_RECEIVED_OK: mysqlnd_collected_stats = 6;
pub const STAT_PROTOCOL_OVERHEAD_OUT: mysqlnd_collected_stats = 5;
pub const STAT_PROTOCOL_OVERHEAD_IN: mysqlnd_collected_stats = 4;
pub const STAT_PACKETS_RECEIVED: mysqlnd_collected_stats = 3;
pub const STAT_PACKETS_SENT: mysqlnd_collected_stats = 2;
pub const STAT_BYTES_RECEIVED: mysqlnd_collected_stats = 1;
pub const STAT_BYTES_SENT: mysqlnd_collected_stats = 0;
pub type enum_mysqlnd_collected_stats = mysqlnd_collected_stats;
pub type mysqlnd_packet_type = ::core::ffi::c_uint;
pub const PROT_LAST: mysqlnd_packet_type = 16;
pub const PROT_CACHED_SHA2_RESULT_PACKET: mysqlnd_packet_type = 15;
pub const PROT_SHA256_PK_REQUEST_RESPONSE_PACKET: mysqlnd_packet_type = 14;
pub const PROT_SHA256_PK_REQUEST_PACKET: mysqlnd_packet_type = 13;
pub const PROT_CHG_USER_RESP_PACKET: mysqlnd_packet_type = 12;
pub const PROT_PREPARE_RESP_PACKET: mysqlnd_packet_type = 11;
pub const PROT_STATS_PACKET: mysqlnd_packet_type = 10;
pub const PROT_ROW_PACKET: mysqlnd_packet_type = 9;
pub const PROT_RSET_FLD_PACKET: mysqlnd_packet_type = 8;
pub const PROT_RSET_HEADER_PACKET: mysqlnd_packet_type = 7;
pub const PROT_CMD_PACKET: mysqlnd_packet_type = 6;
pub const PROT_EOF_PACKET: mysqlnd_packet_type = 5;
pub const PROT_OK_PACKET: mysqlnd_packet_type = 4;
pub const PROT_CHANGE_AUTH_RESP_PACKET: mysqlnd_packet_type = 3;
pub const PROT_AUTH_RESP_PACKET: mysqlnd_packet_type = 2;
pub const PROT_AUTH_PACKET: mysqlnd_packet_type = 1;
pub const PROT_GREET_PACKET: mysqlnd_packet_type = 0;
pub type php_mysqlnd_server_command = ::core::ffi::c_uint;
pub const COM_HANDSHAKE: php_mysqlnd_server_command = 242;
pub const COM_ENABLE_SSL: php_mysqlnd_server_command = 241;
pub const COM_REAP_RESULT: php_mysqlnd_server_command = 240;
pub const COM_END: php_mysqlnd_server_command = 33;
pub const COM_STMT_EXECUTE_BATCH: php_mysqlnd_server_command = 32;
pub const COM_RESET_CONNECTION: php_mysqlnd_server_command = 31;
pub const COM_BINLOG_DUMP_GTID: php_mysqlnd_server_command = 30;
pub const COM_DAEMON: php_mysqlnd_server_command = 29;
pub const COM_STMT_FETCH: php_mysqlnd_server_command = 28;
pub const COM_SET_OPTION: php_mysqlnd_server_command = 27;
pub const COM_STMT_RESET: php_mysqlnd_server_command = 26;
pub const COM_STMT_CLOSE: php_mysqlnd_server_command = 25;
pub const COM_STMT_SEND_LONG_DATA: php_mysqlnd_server_command = 24;
pub const COM_STMT_EXECUTE: php_mysqlnd_server_command = 23;
pub const COM_STMT_PREPARE: php_mysqlnd_server_command = 22;
pub const COM_REGISTER_SLAVE: php_mysqlnd_server_command = 21;
pub const COM_CONNECT_OUT: php_mysqlnd_server_command = 20;
pub const COM_TABLE_DUMP: php_mysqlnd_server_command = 19;
pub const COM_BINLOG_DUMP: php_mysqlnd_server_command = 18;
pub const COM_CHANGE_USER: php_mysqlnd_server_command = 17;
pub const COM_DELAYED_INSERT: php_mysqlnd_server_command = 16;
pub const COM_TIME: php_mysqlnd_server_command = 15;
pub const COM_PING: php_mysqlnd_server_command = 14;
pub const COM_DEBUG: php_mysqlnd_server_command = 13;
pub const COM_PROCESS_KILL: php_mysqlnd_server_command = 12;
pub const COM_CONNECT: php_mysqlnd_server_command = 11;
pub const COM_PROCESS_INFO: php_mysqlnd_server_command = 10;
pub const COM_STATISTICS: php_mysqlnd_server_command = 9;
pub const COM_SHUTDOWN: php_mysqlnd_server_command = 8;
pub const COM_REFRESH: php_mysqlnd_server_command = 7;
pub const COM_DROP_DB: php_mysqlnd_server_command = 6;
pub const COM_CREATE_DB: php_mysqlnd_server_command = 5;
pub const COM_FIELD_LIST: php_mysqlnd_server_command = 4;
pub const COM_QUERY: php_mysqlnd_server_command = 3;
pub const COM_INIT_DB: php_mysqlnd_server_command = 2;
pub const COM_QUIT: php_mysqlnd_server_command = 1;
pub const COM_SLEEP: php_mysqlnd_server_command = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_string {
    pub s: *mut ::core::ffi::c_char,
    pub l: size_t,
}
pub type MYSQLND_STRING = st_mysqlnd_string;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_const_string {
    pub s: *const ::core::ffi::c_char,
    pub l: size_t,
}
pub type MYSQLND_CSTRING = st_mysqlnd_const_string;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_memory_pool {
    pub arena: *mut zend_arena,
    pub checkpoint: *mut ::core::ffi::c_void,
    pub get_chunk:
        Option<unsafe extern "C" fn(*mut MYSQLND_MEMORY_POOL, size_t) -> *mut ::core::ffi::c_void>,
}
pub type MYSQLND_MEMORY_POOL = st_mysqlnd_memory_pool;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_row_buffer {
    pub ptr: *mut ::core::ffi::c_void,
    pub size: size_t,
}
pub type MYSQLND_ROW_BUFFER = st_mysqlnd_row_buffer;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_cmd_buffer {
    pub buffer: *mut zend_uchar,
    pub length: size_t,
}
pub type MYSQLND_CMD_BUFFER = st_mysqlnd_cmd_buffer;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_field {
    pub sname: *mut zend_string,
    pub is_numeric: bool,
    pub num_key: zend_ulong,
    pub name: *const ::core::ffi::c_char,
    pub org_name: *const ::core::ffi::c_char,
    pub table: *const ::core::ffi::c_char,
    pub org_table: *const ::core::ffi::c_char,
    pub db: *const ::core::ffi::c_char,
    pub catalog: *const ::core::ffi::c_char,
    pub def: *mut ::core::ffi::c_char,
    pub length: zend_ulong,
    pub name_length: ::core::ffi::c_uint,
    pub org_name_length: ::core::ffi::c_uint,
    pub table_length: ::core::ffi::c_uint,
    pub org_table_length: ::core::ffi::c_uint,
    pub db_length: ::core::ffi::c_uint,
    pub catalog_length: ::core::ffi::c_uint,
    pub def_length: ::core::ffi::c_uint,
    pub flags: ::core::ffi::c_uint,
    pub decimals: ::core::ffi::c_uint,
    pub charsetnr: ::core::ffi::c_uint,
    pub type_0: mysqlnd_field_types,
    pub root: *mut ::core::ffi::c_char,
    pub root_len: size_t,
}
pub type MYSQLND_FIELD = st_mysqlnd_field;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_upsert_status {
    pub warning_count: ::core::ffi::c_uint,
    pub server_status: ::core::ffi::c_uint,
    pub affected_rows: uint64_t,
    pub last_insert_id: uint64_t,
    pub m: *mut st_mysqlnd_upsert_status_methods,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_upsert_status_methods {
    pub reset: func_mysqlnd_upsert_status__reset,
    pub set_affected_rows_to_error: func_mysqlnd_upsert_status__set_affected_rows_to_error,
}
pub type func_mysqlnd_upsert_status__set_affected_rows_to_error =
    Option<unsafe extern "C" fn(*mut MYSQLND_UPSERT_STATUS) -> ()>;
pub type MYSQLND_UPSERT_STATUS = st_mysqlnd_upsert_status;
pub type func_mysqlnd_upsert_status__reset =
    Option<unsafe extern "C" fn(*mut MYSQLND_UPSERT_STATUS) -> ()>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_error_info {
    pub error: [::core::ffi::c_char; 513],
    pub sqlstate: [::core::ffi::c_char; 6],
    pub error_no: ::core::ffi::c_uint,
    pub error_list: zend_llist,
    pub persistent: bool,
    pub m: *mut st_mysqlnd_error_info_methods,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_error_info_methods {
    pub reset: func_mysqlnd_error_info__reset,
    pub set_client_error: func_mysqlnd_error_info__set_client_error,
}
pub type func_mysqlnd_error_info__set_client_error = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_ERROR_INFO,
        ::core::ffi::c_uint,
        *const ::core::ffi::c_char,
        *const ::core::ffi::c_char,
    ) -> (),
>;
pub type MYSQLND_ERROR_INFO = st_mysqlnd_error_info;
pub type func_mysqlnd_error_info__reset =
    Option<unsafe extern "C" fn(*mut MYSQLND_ERROR_INFO) -> ()>;
pub type func_mysqlnd_local_infile__init = Option<
    unsafe extern "C" fn(
        *mut *mut ::core::ffi::c_void,
        *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int,
>;
pub type func_mysqlnd_local_infile__read = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        *mut zend_uchar,
        ::core::ffi::c_uint,
    ) -> ::core::ffi::c_int,
>;
pub type func_mysqlnd_local_infile__error = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        *mut ::core::ffi::c_char,
        ::core::ffi::c_uint,
    ) -> ::core::ffi::c_int,
>;
pub type func_mysqlnd_local_infile__end =
    Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_charset {
    pub nr: ::core::ffi::c_uint,
    pub name: *const ::core::ffi::c_char,
    pub collation: *const ::core::ffi::c_char,
    pub char_minlen: ::core::ffi::c_uint,
    pub char_maxlen: ::core::ffi::c_uint,
    pub comment: *const ::core::ffi::c_char,
    pub mb_charlen: ::core::ffi::c_short,
    pub mb_valid: ::core::ffi::c_short,
    pub lowest_mb_byte: ::core::ffi::c_uint,
}
pub type MYSQLND_CHARSET = st_mysqlnd_charset;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_infile {
    pub local_infile_init: func_mysqlnd_local_infile__init,
    pub local_infile_read: func_mysqlnd_local_infile__read,
    pub local_infile_error: func_mysqlnd_local_infile__error,
    pub local_infile_end: func_mysqlnd_local_infile__end,
}
pub type MYSQLND_INFILE = st_mysqlnd_infile;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_session_options {
    pub flags: ::core::ffi::c_uint,
    pub num_commands: ::core::ffi::c_uint,
    pub init_commands: *mut *mut ::core::ffi::c_char,
    pub cfg_file: *mut ::core::ffi::c_char,
    pub cfg_section: *mut ::core::ffi::c_char,
    pub auth_protocol: *mut ::core::ffi::c_char,
    pub connect_attr: *mut HashTable,
    pub unused1: *mut ::core::ffi::c_char,
    pub unused2: *mut ::core::ffi::c_char,
    pub unused3: *mut ::core::ffi::c_char,
    pub protocol: enum_mysqlnd_session_protocol_type,
    pub charset_name: *mut ::core::ffi::c_char,
    pub max_allowed_packet: ::core::ffi::c_uint,
    pub int_and_float_native: bool,
    pub local_infile_directory: *mut ::core::ffi::c_char,
}
pub type MYSQLND_SESSION_OPTIONS = st_mysqlnd_session_options;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_vio_options {
    pub timeout_connect: ::core::ffi::c_uint,
    pub timeout_read: ::core::ffi::c_uint,
    pub timeout_write: ::core::ffi::c_uint,
    pub net_read_buffer_size: size_t,
    pub ssl_key: *mut ::core::ffi::c_char,
    pub ssl_cert: *mut ::core::ffi::c_char,
    pub ssl_ca: *mut ::core::ffi::c_char,
    pub ssl_capath: *mut ::core::ffi::c_char,
    pub ssl_cipher: *mut ::core::ffi::c_char,
    pub ssl_passphrase: *mut ::core::ffi::c_char,
    pub ssl_verify_peer: mysqlnd_ssl_peer,
}
pub type mysqlnd_ssl_peer = ::core::ffi::c_uint;
pub const MYSQLND_SSL_PEER_DONT_VERIFY: mysqlnd_ssl_peer = 2;
pub const MYSQLND_SSL_PEER_VERIFY: mysqlnd_ssl_peer = 1;
pub const MYSQLND_SSL_PEER_DEFAULT: mysqlnd_ssl_peer = 0;
pub type MYSQLND_VIO_OPTIONS = st_mysqlnd_vio_options;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_connection {
    pub data: *mut MYSQLND_CONN_DATA,
    pub persistent: bool,
    pub m: *mut st_mysqlnd_conn_methods,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_conn_methods {
    pub connect: func_mysqlnd_data__connect,
    pub clone_object: func_mysqlnd_conn__clone_object,
    pub dtor: func_mysqlnd_conn__dtor,
    pub close: func_mysqlnd_conn__close,
}
pub type func_mysqlnd_conn__close =
    Option<unsafe extern "C" fn(*mut MYSQLND, enum_connection_close_type) -> enum_func_status>;
pub type MYSQLND = st_mysqlnd_connection;
pub type func_mysqlnd_conn__dtor = Option<unsafe extern "C" fn(*mut MYSQLND) -> ()>;
pub type func_mysqlnd_conn__clone_object =
    Option<unsafe extern "C" fn(*mut MYSQLND) -> *mut MYSQLND>;
pub type func_mysqlnd_data__connect = Option<
    unsafe extern "C" fn(
        *mut MYSQLND,
        MYSQLND_CSTRING,
        MYSQLND_CSTRING,
        MYSQLND_CSTRING,
        MYSQLND_CSTRING,
        ::core::ffi::c_uint,
        MYSQLND_CSTRING,
        ::core::ffi::c_uint,
    ) -> enum_func_status,
>;
pub type MYSQLND_CONN_DATA = st_mysqlnd_connection_data;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_connection_data {
    pub protocol_frame_codec: *mut MYSQLND_PFC,
    pub vio: *mut MYSQLND_VIO,
    pub payload_decoder_factory: *mut MYSQLND_PROTOCOL_PAYLOAD_DECODER_FACTORY,
    pub scheme: MYSQLND_STRING,
    pub thread_id: uint64_t,
    pub server_version: *mut ::core::ffi::c_char,
    pub host_info: *mut ::core::ffi::c_char,
    pub authentication_plugin_data: MYSQLND_STRING,
    pub charset: *const MYSQLND_CHARSET,
    pub greet_charset: *const MYSQLND_CHARSET,
    pub infile: MYSQLND_INFILE,
    pub protocol_version: ::core::ffi::c_uint,
    pub port: ::core::ffi::c_uint,
    pub server_capabilities: zend_ulong,
    pub upsert_status: *mut MYSQLND_UPSERT_STATUS,
    pub upsert_status_impl: MYSQLND_UPSERT_STATUS,
    pub last_message: MYSQLND_STRING,
    pub error_info: *mut MYSQLND_ERROR_INFO,
    pub error_info_impl: MYSQLND_ERROR_INFO,
    pub state: MYSQLND_CONNECTION_STATE,
    pub last_query_type: enum_mysqlnd_query_type,
    pub current_result: *mut MYSQLND_RES,
    pub refcount: ::core::ffi::c_uint,
    pub field_count: ::core::ffi::c_uint,
    pub options: *mut MYSQLND_SESSION_OPTIONS,
    pub options_impl: MYSQLND_SESSION_OPTIONS,
    pub stats: *mut MYSQLND_STATS,
    pub client_api_capabilities: size_t,
    pub async_read_cb: zval,
    pub async_err_cb: zval,
    pub in_async_read_cb: bool,
    pub in_async_err_cb: bool,
    pub object_factory: st_mysqlnd_object_factory_methods,
    pub command: *mut st_mysqlnd_command_methods,
    pub m: *mut st_mysqlnd_conn_data_methods,
    pub persistent: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_conn_data_methods {
    pub connect: func_mysqlnd_conn_data__connect,
    pub escape_string: func_mysqlnd_conn_data__escape_string,
    pub set_charset: func_mysqlnd_conn_data__set_charset,
    pub query: func_mysqlnd_conn_data__query,
    pub send_query: func_mysqlnd_conn_data__send_query,
    pub reap_query: func_mysqlnd_conn_data__reap_query,
    pub use_result: func_mysqlnd_conn_data__use_result,
    pub store_result: func_mysqlnd_conn_data__store_result,
    pub next_result: func_mysqlnd_conn_data__next_result,
    pub more_results: func_mysqlnd_conn_data__more_results,
    pub stmt_init: func_mysqlnd_conn_data__stmt_init,
    pub refresh_server: func_mysqlnd_conn_data__refresh_server,
    pub ping: func_mysqlnd_conn_data__ping,
    pub kill_connection: func_mysqlnd_conn_data__kill_connection,
    pub select_db: func_mysqlnd_conn_data__select_db,
    pub server_dump_debug_information: func_mysqlnd_conn_data__server_dump_debug_information,
    pub change_user: func_mysqlnd_conn_data__change_user,
    pub get_error_no: func_mysqlnd_conn_data__get_error_no,
    pub get_error_str: func_mysqlnd_conn_data__get_error_str,
    pub get_sqlstate: func_mysqlnd_conn_data__get_sqlstate,
    pub get_thread_id: func_mysqlnd_conn_data__get_thread_id,
    pub get_statistics: func_mysqlnd_conn_data__get_statistics,
    pub get_server_version: func_mysqlnd_conn_data__get_server_version,
    pub get_server_information: func_mysqlnd_conn_data__get_server_information,
    pub get_server_statistics: func_mysqlnd_conn_data__get_server_statistics,
    pub get_host_information: func_mysqlnd_conn_data__get_host_information,
    pub get_protocol_information: func_mysqlnd_conn_data__get_protocol_information,
    pub get_last_message: func_mysqlnd_conn_data__get_last_message,
    pub charset_name: func_mysqlnd_conn_data__charset_name,
    pub list_method: func_mysqlnd_conn_data__list_method,
    pub get_last_insert_id: func_mysqlnd_conn_data__get_last_insert_id,
    pub get_affected_rows: func_mysqlnd_conn_data__get_affected_rows,
    pub get_warning_count: func_mysqlnd_conn_data__get_warning_count,
    pub get_field_count: func_mysqlnd_conn_data__get_field_count,
    pub get_server_status: func_mysqlnd_conn_data__get_server_status,
    pub set_server_option: func_mysqlnd_conn_data__set_server_option,
    pub set_client_option: func_mysqlnd_conn_data__set_client_option,
    pub free_contents: func_mysqlnd_conn_data__free_contents,
    pub free_options: func_mysqlnd_conn_data__free_options,
    pub dtor: func_mysqlnd_conn_data__dtor,
    pub query_read_result_set_header: func_mysqlnd_conn_data__query_read_result_set_header,
    pub get_reference: func_mysqlnd_conn_data__get_reference,
    pub free_reference: func_mysqlnd_conn_data__free_reference,
    pub restart_psession: func_mysqlnd_conn_data__restart_psession,
    pub end_psession: func_mysqlnd_conn_data__end_psession,
    pub send_close: func_mysqlnd_conn_data__send_close,
    pub ssl_set: func_mysqlnd_conn_data__ssl_set,
    pub result_init: func_mysqlnd_conn_data__result_init,
    pub set_autocommit: func_mysqlnd_conn_data__set_autocommit,
    pub tx_commit: func_mysqlnd_conn_data__tx_commit,
    pub tx_rollback: func_mysqlnd_conn_data__tx_rollback,
    pub tx_begin: func_mysqlnd_conn_data__tx_begin,
    pub tx_commit_or_rollback: func_mysqlnd_conn_data__tx_commit_or_rollback,
    pub tx_cor_options_to_string: func_mysqlnd_conn_data__tx_cor_options_to_string,
    pub tx_savepoint: func_mysqlnd_conn_data__tx_savepoint,
    pub tx_savepoint_release: func_mysqlnd_conn_data__tx_savepoint_release,
    pub execute_init_commands: func_mysqlnd_conn_data__execute_init_commands,
    pub get_updated_connect_flags: func_mysqlnd_conn_data__get_updated_connect_flags,
    pub connect_handshake: func_mysqlnd_conn_data__connect_handshake,
    pub fetch_auth_plugin_by_name: func_mysqlnd_conn_data__fetch_auth_plugin_by_name,
    pub set_client_option_2d: func_mysqlnd_conn_data__set_client_option_2d,
    pub negotiate_client_api_capabilities:
        func_mysqlnd_conn_data__negotiate_client_api_capabilities,
    pub get_client_api_capabilities: func_mysqlnd_conn_data__get_client_api_capabilities,
    pub get_scheme: func_mysqlnd_conn_data__get_scheme,
}
pub type func_mysqlnd_conn_data__get_scheme = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_CONN_DATA,
        MYSQLND_CSTRING,
        *mut MYSQLND_CSTRING,
        ::core::ffi::c_uint,
        *mut bool,
        *mut bool,
    ) -> MYSQLND_STRING,
>;
pub type func_mysqlnd_conn_data__get_client_api_capabilities =
    Option<unsafe extern "C" fn(*const MYSQLND_CONN_DATA) -> size_t>;
pub type func_mysqlnd_conn_data__negotiate_client_api_capabilities =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA, size_t) -> size_t>;
pub type func_mysqlnd_conn_data__set_client_option_2d = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_CONN_DATA,
        enum_mysqlnd_client_option,
        *const ::core::ffi::c_char,
        *const ::core::ffi::c_char,
    ) -> enum_func_status,
>;
pub type func_mysqlnd_conn_data__fetch_auth_plugin_by_name = Option<
    unsafe extern "C" fn(*const ::core::ffi::c_char) -> *mut st_mysqlnd_authentication_plugin,
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_authentication_plugin {
    pub plugin_header: st_mysqlnd_plugin_header,
    pub methods: C2RustUnnamed_15,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_15 {
    pub get_auth_data: func_auth_plugin__get_auth_data,
    pub handle_server_response: func_auth_plugin__handle_server_response,
}
pub type func_auth_plugin__handle_server_response = Option<
    unsafe extern "C" fn(
        *mut st_mysqlnd_authentication_plugin,
        *mut MYSQLND_CONN_DATA,
        *const zend_uchar,
        size_t,
        *const ::core::ffi::c_char,
        size_t,
        *mut *mut ::core::ffi::c_char,
        *mut size_t,
        *mut *mut zend_uchar,
        *mut size_t,
    ) -> enum_func_status,
>;
pub type func_auth_plugin__get_auth_data = Option<
    unsafe extern "C" fn(
        *mut st_mysqlnd_authentication_plugin,
        *mut size_t,
        *mut MYSQLND_CONN_DATA,
        *const ::core::ffi::c_char,
        *const ::core::ffi::c_char,
        size_t,
        *mut zend_uchar,
        size_t,
        *const MYSQLND_SESSION_OPTIONS,
        *const MYSQLND_PFC_DATA,
        zend_ulong,
    ) -> *mut zend_uchar,
>;
pub type MYSQLND_PFC_DATA = st_mysqlnd_protocol_frame_codec_data;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_protocol_frame_codec_data {
    pub stream: *mut php_stream,
    pub compressed: bool,
    pub ssl: bool,
    pub flags: uint64_t,
    pub sha256_server_public_key: *mut ::core::ffi::c_char,
    pub uncompressed_data: *mut MYSQLND_READ_BUFFER,
    pub packet_no: zend_uchar,
    pub compressed_envelope_packet_no: zend_uchar,
    pub persistent: bool,
    pub m: st_mysqlnd_protocol_packet_frame_codec_methods,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_protocol_packet_frame_codec_methods {
    pub init: func_mysqlnd_pfc__init,
    pub dtor: func_mysqlnd_pfc__dtor,
    pub reset: func_mysqlnd_pfc__reset,
    pub set_client_option: func_mysqlnd_pfc__set_client_option,
    pub decode: func_mysqlnd_pfc__decode,
    pub encode: func_mysqlnd_pfc__encode,
    pub send: func_mysqlnd_pfc__send,
    pub receive: func_mysqlnd_pfc__receive,
    pub read_compressed_packet_from_stream_and_fill_read_buffer:
        func_mysqlnd_pfc__read_compressed_packet_from_stream_and_fill_read_buffer,
    pub free_contents: func_mysqlnd_pfc__free_contents,
}
pub type func_mysqlnd_pfc__free_contents = Option<unsafe extern "C" fn(*mut MYSQLND_PFC) -> ()>;
pub type MYSQLND_PFC = st_mysqlnd_protocol_frame_codec;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_protocol_frame_codec {
    pub cmd_buffer: MYSQLND_CMD_BUFFER,
    pub data: *mut st_mysqlnd_protocol_frame_codec_data,
    pub persistent: bool,
}
pub type func_mysqlnd_pfc__read_compressed_packet_from_stream_and_fill_read_buffer = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_PFC,
        *mut MYSQLND_VIO,
        size_t,
        *mut MYSQLND_STATS,
        *mut MYSQLND_ERROR_INFO,
    ) -> enum_func_status,
>;
pub type MYSQLND_STATS = st_mysqlnd_stats;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_stats {
    pub count: size_t,
    pub values: [uint64_t; 0],
}
pub type MYSQLND_VIO = st_mysqlnd_vio;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_vio {
    pub data: *mut st_mysqlnd_vio_data,
    pub persistent: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_vio_data {
    pub stream: *mut php_stream,
    pub ssl: bool,
    pub options: MYSQLND_VIO_OPTIONS,
    pub unused_pad1: zend_uchar,
    pub persistent: bool,
    pub m: st_mysqlnd_vio_methods,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_vio_methods {
    pub init: func_mysqlnd_vio__init,
    pub dtor: func_mysqlnd_vio__dtor,
    pub connect: func_mysqlnd_vio__connect,
    pub close_stream: func_mysqlnd_vio__close_stream,
    pub open_pipe: func_mysqlnd_vio__open_stream,
    pub open_tcp_or_unix: func_mysqlnd_vio__open_stream,
    pub get_stream: func_mysqlnd_vio__get_stream,
    pub set_stream: func_mysqlnd_vio__set_stream,
    pub has_valid_stream: func_mysqlnd_vio__has_valid_stream,
    pub get_open_stream: func_mysqlnd_vio__get_open_stream,
    pub set_client_option: func_mysqlnd_vio__set_client_option,
    pub post_connect_set_opt: func_mysqlnd_vio__post_connect_set_opt,
    pub enable_ssl: func_mysqlnd_vio__enable_ssl,
    pub disable_ssl: func_mysqlnd_vio__disable_ssl,
    pub network_read: func_mysqlnd_vio__network_read,
    pub network_write: func_mysqlnd_vio__network_write,
    pub consume_uneaten_data: func_mysqlnd_vio__consume_uneaten_data,
    pub free_contents: func_mysqlnd_vio__free_contents,
}
pub type func_mysqlnd_vio__free_contents = Option<unsafe extern "C" fn(*mut MYSQLND_VIO) -> ()>;
pub type func_mysqlnd_vio__consume_uneaten_data =
    Option<unsafe extern "C" fn(*mut MYSQLND_VIO, php_mysqlnd_server_command) -> size_t>;
pub type func_mysqlnd_vio__network_write = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_VIO,
        *const zend_uchar,
        size_t,
        *mut MYSQLND_STATS,
        *mut MYSQLND_ERROR_INFO,
    ) -> ssize_t,
>;
pub type func_mysqlnd_vio__network_read = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_VIO,
        *mut zend_uchar,
        size_t,
        *mut MYSQLND_STATS,
        *mut MYSQLND_ERROR_INFO,
    ) -> enum_func_status,
>;
pub type func_mysqlnd_vio__disable_ssl =
    Option<unsafe extern "C" fn(*mut MYSQLND_VIO) -> enum_func_status>;
pub type func_mysqlnd_vio__enable_ssl =
    Option<unsafe extern "C" fn(*mut MYSQLND_VIO) -> enum_func_status>;
pub type func_mysqlnd_vio__post_connect_set_opt = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_VIO,
        MYSQLND_CSTRING,
        *mut MYSQLND_STATS,
        *mut MYSQLND_ERROR_INFO,
    ) -> (),
>;
pub type func_mysqlnd_vio__set_client_option = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_VIO,
        enum_mysqlnd_client_option,
        *const ::core::ffi::c_char,
    ) -> enum_func_status,
>;
pub type func_mysqlnd_vio__get_open_stream = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_VIO,
        MYSQLND_CSTRING,
        *mut MYSQLND_ERROR_INFO,
    ) -> func_mysqlnd_vio__open_stream,
>;
pub type func_mysqlnd_vio__open_stream = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_VIO,
        MYSQLND_CSTRING,
        bool,
        *mut MYSQLND_STATS,
        *mut MYSQLND_ERROR_INFO,
    ) -> *mut php_stream,
>;
pub type func_mysqlnd_vio__has_valid_stream =
    Option<unsafe extern "C" fn(*const MYSQLND_VIO) -> bool>;
pub type func_mysqlnd_vio__set_stream =
    Option<unsafe extern "C" fn(*mut MYSQLND_VIO, *mut php_stream) -> enum_func_status>;
pub type func_mysqlnd_vio__get_stream =
    Option<unsafe extern "C" fn(*const MYSQLND_VIO) -> *mut php_stream>;
pub type func_mysqlnd_vio__close_stream = Option<
    unsafe extern "C" fn(*mut MYSQLND_VIO, *mut MYSQLND_STATS, *mut MYSQLND_ERROR_INFO) -> (),
>;
pub type func_mysqlnd_vio__connect = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_VIO,
        MYSQLND_CSTRING,
        bool,
        *mut MYSQLND_STATS,
        *mut MYSQLND_ERROR_INFO,
    ) -> enum_func_status,
>;
pub type func_mysqlnd_vio__dtor = Option<
    unsafe extern "C" fn(*mut MYSQLND_VIO, *mut MYSQLND_STATS, *mut MYSQLND_ERROR_INFO) -> (),
>;
pub type func_mysqlnd_vio__init = Option<
    unsafe extern "C" fn(*mut MYSQLND_VIO, *mut MYSQLND_STATS, *mut MYSQLND_ERROR_INFO) -> (),
>;
pub type func_mysqlnd_pfc__receive = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_PFC,
        *mut MYSQLND_VIO,
        *mut zend_uchar,
        size_t,
        *mut MYSQLND_STATS,
        *mut MYSQLND_ERROR_INFO,
    ) -> enum_func_status,
>;
pub type func_mysqlnd_pfc__send = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_PFC,
        *mut MYSQLND_VIO,
        *mut zend_uchar,
        size_t,
        *mut MYSQLND_STATS,
        *mut MYSQLND_ERROR_INFO,
    ) -> size_t,
>;
pub type func_mysqlnd_pfc__encode = Option<
    unsafe extern "C" fn(
        *mut zend_uchar,
        *mut size_t,
        *const zend_uchar,
        size_t,
    ) -> enum_func_status,
>;
pub type func_mysqlnd_pfc__decode = Option<
    unsafe extern "C" fn(*mut zend_uchar, size_t, *const zend_uchar, size_t) -> enum_func_status,
>;
pub type func_mysqlnd_pfc__set_client_option = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_PFC,
        enum_mysqlnd_client_option,
        *const ::core::ffi::c_char,
    ) -> enum_func_status,
>;
pub type func_mysqlnd_pfc__reset = Option<
    unsafe extern "C" fn(*mut MYSQLND_PFC, *mut MYSQLND_STATS, *mut MYSQLND_ERROR_INFO) -> (),
>;
pub type func_mysqlnd_pfc__dtor = Option<
    unsafe extern "C" fn(*mut MYSQLND_PFC, *mut MYSQLND_STATS, *mut MYSQLND_ERROR_INFO) -> (),
>;
pub type func_mysqlnd_pfc__init = Option<
    unsafe extern "C" fn(*mut MYSQLND_PFC, *mut MYSQLND_STATS, *mut MYSQLND_ERROR_INFO) -> (),
>;
pub type MYSQLND_READ_BUFFER = st_mysqlnd_read_buffer;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_read_buffer {
    pub data: *mut zend_uchar,
    pub offset: size_t,
    pub size: size_t,
    pub len: size_t,
    pub is_empty: Option<unsafe extern "C" fn(*const st_mysqlnd_read_buffer) -> bool>,
    pub read:
        Option<unsafe extern "C" fn(*mut st_mysqlnd_read_buffer, size_t, *mut zend_uchar) -> ()>,
    pub bytes_left: Option<unsafe extern "C" fn(*const st_mysqlnd_read_buffer) -> size_t>,
    pub free_buffer: Option<unsafe extern "C" fn(*mut *mut st_mysqlnd_read_buffer) -> ()>,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_plugin_header {
    pub plugin_api_version: ::core::ffi::c_uint,
    pub plugin_name: *const ::core::ffi::c_char,
    pub plugin_version: zend_ulong,
    pub plugin_string_version: *const ::core::ffi::c_char,
    pub plugin_license: *const ::core::ffi::c_char,
    pub plugin_author: *const ::core::ffi::c_char,
    pub plugin_stats: C2RustUnnamed_17,
    pub m: C2RustUnnamed_16,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_16 {
    pub plugin_shutdown: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> enum_func_status>,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_17 {
    pub values: *mut MYSQLND_STATS,
    pub names: *const MYSQLND_STRING,
}
pub type func_mysqlnd_conn_data__connect_handshake = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_CONN_DATA,
        *const MYSQLND_CSTRING,
        *const MYSQLND_CSTRING,
        *const MYSQLND_CSTRING,
        *const MYSQLND_CSTRING,
        ::core::ffi::c_uint,
    ) -> enum_func_status,
>;
pub type func_mysqlnd_conn_data__get_updated_connect_flags = Option<
    unsafe extern "C" fn(*mut MYSQLND_CONN_DATA, ::core::ffi::c_uint) -> ::core::ffi::c_uint,
>;
pub type func_mysqlnd_conn_data__execute_init_commands =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA) -> enum_func_status>;
pub type func_mysqlnd_conn_data__tx_savepoint_release = Option<
    unsafe extern "C" fn(*mut MYSQLND_CONN_DATA, *const ::core::ffi::c_char) -> enum_func_status,
>;
pub type func_mysqlnd_conn_data__tx_savepoint = Option<
    unsafe extern "C" fn(*mut MYSQLND_CONN_DATA, *const ::core::ffi::c_char) -> enum_func_status,
>;
pub type func_mysqlnd_conn_data__tx_cor_options_to_string = Option<
    unsafe extern "C" fn(*const MYSQLND_CONN_DATA, *mut smart_str, ::core::ffi::c_uint) -> (),
>;
pub type func_mysqlnd_conn_data__tx_commit_or_rollback = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_CONN_DATA,
        bool,
        ::core::ffi::c_uint,
        *const ::core::ffi::c_char,
    ) -> enum_func_status,
>;
pub type func_mysqlnd_conn_data__tx_begin = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_CONN_DATA,
        ::core::ffi::c_uint,
        *const ::core::ffi::c_char,
    ) -> enum_func_status,
>;
pub type func_mysqlnd_conn_data__tx_rollback =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA) -> enum_func_status>;
pub type func_mysqlnd_conn_data__tx_commit =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA) -> enum_func_status>;
pub type func_mysqlnd_conn_data__set_autocommit =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA, ::core::ffi::c_uint) -> enum_func_status>;
pub type func_mysqlnd_conn_data__result_init =
    Option<unsafe extern "C" fn(::core::ffi::c_uint) -> *mut MYSQLND_RES>;
pub type MYSQLND_RES = st_mysqlnd_res;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_res {
    pub conn: *mut MYSQLND_CONN_DATA,
    pub type_0: enum_mysqlnd_res_type,
    pub field_count: ::core::ffi::c_uint,
    pub row_data: *mut zval,
    pub free_row_data: bool,
    pub meta: *mut MYSQLND_RES_METADATA,
    pub stored_data: *mut MYSQLND_RES_BUFFERED,
    pub unbuf: *mut MYSQLND_RES_UNBUFFERED,
    pub memory_pool: *mut MYSQLND_MEMORY_POOL,
    pub m: st_mysqlnd_res_methods,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_res_methods {
    pub fetch_row: mysqlnd_fetch_row_func,
    pub use_result: func_mysqlnd_res__use_result,
    pub store_result: func_mysqlnd_res__store_result,
    pub fetch_into: func_mysqlnd_res__fetch_into,
    pub fetch_row_c: func_mysqlnd_res__fetch_row_c,
    pub num_rows: func_mysqlnd_res__num_rows,
    pub num_fields: func_mysqlnd_res__num_fields,
    pub skip_result: func_mysqlnd_res__skip_result,
    pub seek_data: func_mysqlnd_res__seek_data,
    pub seek_field: func_mysqlnd_res__seek_field,
    pub field_tell: func_mysqlnd_res__field_tell,
    pub fetch_field: func_mysqlnd_res__fetch_field,
    pub fetch_field_direct: func_mysqlnd_res__fetch_field_direct,
    pub fetch_fields: func_mysqlnd_res__fetch_fields,
    pub read_result_metadata: func_mysqlnd_res__read_result_metadata,
    pub fetch_lengths: func_mysqlnd_res__fetch_lengths,
    pub store_result_fetch_data: func_mysqlnd_res__store_result_fetch_data,
    pub free_result_buffers: func_mysqlnd_res__free_result_buffers,
    pub free_result: func_mysqlnd_res__free_result,
    pub free_result_contents: func_mysqlnd_res__free_result_contents,
    pub result_meta_init: func_mysqlnd_res__result_meta_init,
    pub unused1: *mut ::core::ffi::c_void,
    pub unused2: *mut ::core::ffi::c_void,
    pub unused3: *mut ::core::ffi::c_void,
    pub unused4: *mut ::core::ffi::c_void,
    pub unused5: *mut ::core::ffi::c_void,
}
pub type func_mysqlnd_res__result_meta_init = Option<
    unsafe extern "C" fn(*mut MYSQLND_RES, ::core::ffi::c_uint) -> *mut MYSQLND_RES_METADATA,
>;
pub type MYSQLND_RES_METADATA = st_mysqlnd_result_metadata;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_result_metadata {
    pub fields: *mut MYSQLND_FIELD,
    pub m: *mut st_mysqlnd_res_meta_methods,
    pub current_field: ::core::ffi::c_uint,
    pub field_count: ::core::ffi::c_uint,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_res_meta_methods {
    pub fetch_field: func_mysqlnd_res_meta__fetch_field,
    pub fetch_field_direct: func_mysqlnd_res_meta__fetch_field_direct,
    pub fetch_fields: func_mysqlnd_res_meta__fetch_fields,
    pub field_tell: func_mysqlnd_res_meta__field_tell,
    pub field_seek: func_mysqlnd_res_meta__field_seek,
    pub read_metadata: func_mysqlnd_res_meta__read_metadata,
    pub clone_metadata: func_mysqlnd_res_meta__clone_metadata,
    pub free_metadata: func_mysqlnd_res_meta__free_metadata,
}
pub type func_mysqlnd_res_meta__free_metadata =
    Option<unsafe extern "C" fn(*mut MYSQLND_RES_METADATA) -> ()>;
pub type func_mysqlnd_res_meta__clone_metadata = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_RES,
        *const MYSQLND_RES_METADATA,
    ) -> *mut MYSQLND_RES_METADATA,
>;
pub type func_mysqlnd_res_meta__read_metadata = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_RES_METADATA,
        *mut MYSQLND_CONN_DATA,
        *mut MYSQLND_RES,
    ) -> enum_func_status,
>;
pub type func_mysqlnd_res_meta__field_seek = Option<
    unsafe extern "C" fn(*mut MYSQLND_RES_METADATA, MYSQLND_FIELD_OFFSET) -> MYSQLND_FIELD_OFFSET,
>;
pub type MYSQLND_FIELD_OFFSET = ::core::ffi::c_uint;
pub type func_mysqlnd_res_meta__field_tell =
    Option<unsafe extern "C" fn(*const MYSQLND_RES_METADATA) -> MYSQLND_FIELD_OFFSET>;
pub type func_mysqlnd_res_meta__fetch_fields =
    Option<unsafe extern "C" fn(*mut MYSQLND_RES_METADATA) -> *const MYSQLND_FIELD>;
pub type func_mysqlnd_res_meta__fetch_field_direct = Option<
    unsafe extern "C" fn(*const MYSQLND_RES_METADATA, MYSQLND_FIELD_OFFSET) -> *const MYSQLND_FIELD,
>;
pub type func_mysqlnd_res_meta__fetch_field =
    Option<unsafe extern "C" fn(*mut MYSQLND_RES_METADATA) -> *const MYSQLND_FIELD>;
pub type func_mysqlnd_res__free_result_contents =
    Option<unsafe extern "C" fn(*mut MYSQLND_RES) -> ()>;
pub type func_mysqlnd_res__free_result =
    Option<unsafe extern "C" fn(*mut MYSQLND_RES, bool) -> enum_func_status>;
pub type func_mysqlnd_res__free_result_buffers =
    Option<unsafe extern "C" fn(*mut MYSQLND_RES) -> ()>;
pub type func_mysqlnd_res__store_result_fetch_data = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_CONN_DATA,
        *mut MYSQLND_RES,
        *mut MYSQLND_RES_METADATA,
        *mut *mut MYSQLND_ROW_BUFFER,
        bool,
    ) -> enum_func_status,
>;
pub type func_mysqlnd_res__fetch_lengths =
    Option<unsafe extern "C" fn(*const MYSQLND_RES) -> *const size_t>;
pub type func_mysqlnd_res__read_result_metadata =
    Option<unsafe extern "C" fn(*mut MYSQLND_RES, *mut MYSQLND_CONN_DATA) -> enum_func_status>;
pub type func_mysqlnd_res__fetch_fields =
    Option<unsafe extern "C" fn(*mut MYSQLND_RES) -> *const MYSQLND_FIELD>;
pub type func_mysqlnd_res__fetch_field_direct =
    Option<unsafe extern "C" fn(*mut MYSQLND_RES, MYSQLND_FIELD_OFFSET) -> *const MYSQLND_FIELD>;
pub type func_mysqlnd_res__fetch_field =
    Option<unsafe extern "C" fn(*mut MYSQLND_RES) -> *const MYSQLND_FIELD>;
pub type func_mysqlnd_res__field_tell =
    Option<unsafe extern "C" fn(*const MYSQLND_RES) -> MYSQLND_FIELD_OFFSET>;
pub type func_mysqlnd_res__seek_field =
    Option<unsafe extern "C" fn(*mut MYSQLND_RES, MYSQLND_FIELD_OFFSET) -> MYSQLND_FIELD_OFFSET>;
pub type func_mysqlnd_res__seek_data =
    Option<unsafe extern "C" fn(*mut MYSQLND_RES, uint64_t) -> enum_func_status>;
pub type func_mysqlnd_res__skip_result = Option<unsafe extern "C" fn(*mut MYSQLND_RES) -> ()>;
pub type func_mysqlnd_res__num_fields =
    Option<unsafe extern "C" fn(*const MYSQLND_RES) -> ::core::ffi::c_uint>;
pub type func_mysqlnd_res__num_rows = Option<unsafe extern "C" fn(*const MYSQLND_RES) -> uint64_t>;
pub type func_mysqlnd_res__fetch_row_c =
    Option<unsafe extern "C" fn(*mut MYSQLND_RES) -> MYSQLND_ROW_C>;
pub type MYSQLND_ROW_C = *mut *mut ::core::ffi::c_char;
pub type func_mysqlnd_res__fetch_into =
    Option<unsafe extern "C" fn(*mut MYSQLND_RES, ::core::ffi::c_uint, *mut zval) -> ()>;
pub type func_mysqlnd_res__store_result = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_RES,
        *mut MYSQLND_CONN_DATA,
        *mut MYSQLND_STMT_DATA,
    ) -> *mut MYSQLND_RES,
>;
pub type MYSQLND_STMT_DATA = st_mysqlnd_stmt_data;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_stmt_data {
    pub conn: *mut MYSQLND_CONN_DATA,
    pub stmt_id: zend_ulong,
    pub flags: zend_ulong,
    pub state: enum_mysqlnd_stmt_state,
    pub result: *mut MYSQLND_RES,
    pub field_count: ::core::ffi::c_uint,
    pub param_count: ::core::ffi::c_uint,
    pub send_types_to_server: ::core::ffi::c_uchar,
    pub param_bind: *mut MYSQLND_PARAM_BIND,
    pub result_bind: *mut MYSQLND_RESULT_BIND,
    pub upsert_status: *mut MYSQLND_UPSERT_STATUS,
    pub upsert_status_impl: MYSQLND_UPSERT_STATUS,
    pub error_info: *mut MYSQLND_ERROR_INFO,
    pub error_info_impl: MYSQLND_ERROR_INFO,
    pub update_max_length: bool,
    pub cursor_exists: bool,
    pub default_rset_handler: mysqlnd_stmt_use_or_store_func,
    pub execute_read_cb: zval,
    pub execute_err_cb: zval,
    pub in_execute_read_cb: bool,
    pub in_execute_err_cb: bool,
    pub execute_cmd_buffer: MYSQLND_CMD_BUFFER,
    pub execute_count: ::core::ffi::c_uint,
}
pub type mysqlnd_stmt_use_or_store_func =
    Option<unsafe extern "C" fn(*mut MYSQLND_STMT) -> *mut MYSQLND_RES>;
pub type MYSQLND_STMT = st_mysqlnd_stmt;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_stmt {
    pub data: *mut MYSQLND_STMT_DATA,
    pub m: *mut st_mysqlnd_stmt_methods,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_stmt_methods {
    pub prepare: func_mysqlnd_stmt__prepare,
    pub send_execute: func_mysqlnd_stmt__send_execute,
    pub execute: func_mysqlnd_stmt__execute,
    pub use_result: func_mysqlnd_stmt__use_result,
    pub store_result: func_mysqlnd_stmt__store_result,
    pub get_result: func_mysqlnd_stmt__get_result,
    pub more_results: func_mysqlnd_stmt__more_results,
    pub next_result: func_mysqlnd_stmt__next_result,
    pub free_result: func_mysqlnd_stmt__free_result,
    pub seek_data: func_mysqlnd_stmt__seek_data,
    pub reset: func_mysqlnd_stmt__reset,
    pub close_on_server: func_mysqlnd_stmt__close_on_server,
    pub dtor: func_mysqlnd_stmt__dtor,
    pub fetch: func_mysqlnd_stmt__fetch,
    pub bind_parameters: func_mysqlnd_stmt__bind_parameters,
    pub bind_one_parameter: func_mysqlnd_stmt__bind_one_parameter,
    pub refresh_bind_param: func_mysqlnd_stmt__refresh_bind_param,
    pub bind_result: func_mysqlnd_stmt__bind_result,
    pub bind_one_result: func_mysqlnd_stmt__bind_one_result,
    pub send_long_data: func_mysqlnd_stmt__send_long_data,
    pub get_result_metadata: func_mysqlnd_stmt__get_result_metadata,
    pub get_last_insert_id: func_mysqlnd_stmt__get_last_insert_id,
    pub get_affected_rows: func_mysqlnd_stmt__get_affected_rows,
    pub get_num_rows: func_mysqlnd_stmt__get_num_rows,
    pub get_param_count: func_mysqlnd_stmt__get_param_count,
    pub get_field_count: func_mysqlnd_stmt__get_field_count,
    pub get_warning_count: func_mysqlnd_stmt__get_warning_count,
    pub get_error_no: func_mysqlnd_stmt__get_error_no,
    pub get_error_str: func_mysqlnd_stmt__get_error_str,
    pub get_sqlstate: func_mysqlnd_stmt__get_sqlstate,
    pub get_attribute: func_mysqlnd_stmt__get_attribute,
    pub set_attribute: func_mysqlnd_stmt__set_attribute,
    pub alloc_parameter_bind: func_mysqlnd_stmt__alloc_param_bind,
    pub alloc_result_bind: func_mysqlnd_stmt__alloc_result_bind,
    pub free_parameter_bind: func_mysqlnd_stmt__free_parameter_bind,
    pub free_result_bind: func_mysqlnd_stmt__free_result_bind,
    pub get_server_status: func_mysqlnd_stmt__server_status,
    pub generate_execute_request: func_mysqlnd_stmt__generate_execute_request,
    pub parse_execute_response: func_mysqlnd_stmt__parse_execute_response,
    pub free_stmt_content: func_mysqlnd_stmt__free_stmt_content,
    pub flush: func_mysqlnd_stmt__flush,
    pub free_stmt_result: func_mysqlnd_stmt__free_stmt_result,
}
pub type func_mysqlnd_stmt__free_stmt_result =
    Option<unsafe extern "C" fn(*mut MYSQLND_STMT) -> ()>;
pub type func_mysqlnd_stmt__flush =
    Option<unsafe extern "C" fn(*mut MYSQLND_STMT) -> enum_func_status>;
pub type func_mysqlnd_stmt__free_stmt_content =
    Option<unsafe extern "C" fn(*mut MYSQLND_STMT) -> ()>;
pub type func_mysqlnd_stmt__parse_execute_response = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_STMT,
        enum_mysqlnd_parse_exec_response_type,
    ) -> enum_func_status,
>;
pub type func_mysqlnd_stmt__generate_execute_request = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_STMT,
        *mut *mut zend_uchar,
        *mut size_t,
        *mut bool,
    ) -> enum_func_status,
>;
pub type func_mysqlnd_stmt__server_status =
    Option<unsafe extern "C" fn(*const MYSQLND_STMT) -> ::core::ffi::c_uint>;
pub type func_mysqlnd_stmt__free_result_bind =
    Option<unsafe extern "C" fn(*mut MYSQLND_STMT, *mut MYSQLND_RESULT_BIND) -> ()>;
pub type MYSQLND_RESULT_BIND = st_mysqlnd_result_bind;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_result_bind {
    pub zv: zval,
    pub bound: bool,
}
pub type func_mysqlnd_stmt__free_parameter_bind =
    Option<unsafe extern "C" fn(*mut MYSQLND_STMT, *mut MYSQLND_PARAM_BIND) -> ()>;
pub type MYSQLND_PARAM_BIND = st_mysqlnd_param_bind;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_param_bind {
    pub zv: zval,
    pub type_0: zend_uchar,
    pub flags: enum_param_bind_flags,
}
pub type func_mysqlnd_stmt__alloc_result_bind =
    Option<unsafe extern "C" fn(*mut MYSQLND_STMT) -> *mut MYSQLND_RESULT_BIND>;
pub type func_mysqlnd_stmt__alloc_param_bind =
    Option<unsafe extern "C" fn(*mut MYSQLND_STMT) -> *mut MYSQLND_PARAM_BIND>;
pub type func_mysqlnd_stmt__set_attribute = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_STMT,
        mysqlnd_stmt_attr,
        *const ::core::ffi::c_void,
    ) -> enum_func_status,
>;
pub type func_mysqlnd_stmt__get_attribute = Option<
    unsafe extern "C" fn(
        *const MYSQLND_STMT,
        mysqlnd_stmt_attr,
        *mut ::core::ffi::c_void,
    ) -> enum_func_status,
>;
pub type func_mysqlnd_stmt__get_sqlstate =
    Option<unsafe extern "C" fn(*const MYSQLND_STMT) -> *const ::core::ffi::c_char>;
pub type func_mysqlnd_stmt__get_error_str =
    Option<unsafe extern "C" fn(*const MYSQLND_STMT) -> *const ::core::ffi::c_char>;
pub type func_mysqlnd_stmt__get_error_no =
    Option<unsafe extern "C" fn(*const MYSQLND_STMT) -> ::core::ffi::c_uint>;
pub type func_mysqlnd_stmt__get_warning_count =
    Option<unsafe extern "C" fn(*const MYSQLND_STMT) -> ::core::ffi::c_uint>;
pub type func_mysqlnd_stmt__get_field_count =
    Option<unsafe extern "C" fn(*const MYSQLND_STMT) -> ::core::ffi::c_uint>;
pub type func_mysqlnd_stmt__get_param_count =
    Option<unsafe extern "C" fn(*const MYSQLND_STMT) -> ::core::ffi::c_uint>;
pub type func_mysqlnd_stmt__get_num_rows =
    Option<unsafe extern "C" fn(*const MYSQLND_STMT) -> uint64_t>;
pub type func_mysqlnd_stmt__get_affected_rows =
    Option<unsafe extern "C" fn(*const MYSQLND_STMT) -> uint64_t>;
pub type func_mysqlnd_stmt__get_last_insert_id =
    Option<unsafe extern "C" fn(*const MYSQLND_STMT) -> uint64_t>;
pub type func_mysqlnd_stmt__get_result_metadata =
    Option<unsafe extern "C" fn(*mut MYSQLND_STMT) -> *mut MYSQLND_RES>;
pub type func_mysqlnd_stmt__send_long_data = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_STMT,
        ::core::ffi::c_uint,
        *const ::core::ffi::c_char,
        zend_ulong,
    ) -> enum_func_status,
>;
pub type func_mysqlnd_stmt__bind_one_result =
    Option<unsafe extern "C" fn(*mut MYSQLND_STMT, ::core::ffi::c_uint) -> enum_func_status>;
pub type func_mysqlnd_stmt__bind_result =
    Option<unsafe extern "C" fn(*mut MYSQLND_STMT, *mut MYSQLND_RESULT_BIND) -> enum_func_status>;
pub type func_mysqlnd_stmt__refresh_bind_param =
    Option<unsafe extern "C" fn(*mut MYSQLND_STMT) -> enum_func_status>;
pub type func_mysqlnd_stmt__bind_one_parameter = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_STMT,
        ::core::ffi::c_uint,
        *mut zval,
        zend_uchar,
    ) -> enum_func_status,
>;
pub type func_mysqlnd_stmt__bind_parameters =
    Option<unsafe extern "C" fn(*mut MYSQLND_STMT, *mut MYSQLND_PARAM_BIND) -> enum_func_status>;
pub type func_mysqlnd_stmt__fetch =
    Option<unsafe extern "C" fn(*mut MYSQLND_STMT, *mut bool) -> enum_func_status>;
pub type func_mysqlnd_stmt__dtor =
    Option<unsafe extern "C" fn(*mut MYSQLND_STMT, bool) -> enum_func_status>;
pub type func_mysqlnd_stmt__close_on_server =
    Option<unsafe extern "C" fn(*mut MYSQLND_STMT, bool) -> enum_func_status>;
pub type func_mysqlnd_stmt__reset =
    Option<unsafe extern "C" fn(*mut MYSQLND_STMT) -> enum_func_status>;
pub type func_mysqlnd_stmt__seek_data =
    Option<unsafe extern "C" fn(*const MYSQLND_STMT, uint64_t) -> enum_func_status>;
pub type func_mysqlnd_stmt__free_result =
    Option<unsafe extern "C" fn(*mut MYSQLND_STMT) -> enum_func_status>;
pub type func_mysqlnd_stmt__next_result =
    Option<unsafe extern "C" fn(*mut MYSQLND_STMT) -> enum_func_status>;
pub type func_mysqlnd_stmt__more_results =
    Option<unsafe extern "C" fn(*const MYSQLND_STMT) -> bool>;
pub type func_mysqlnd_stmt__get_result =
    Option<unsafe extern "C" fn(*mut MYSQLND_STMT) -> *mut MYSQLND_RES>;
pub type func_mysqlnd_stmt__store_result =
    Option<unsafe extern "C" fn(*mut MYSQLND_STMT) -> *mut MYSQLND_RES>;
pub type func_mysqlnd_stmt__use_result =
    Option<unsafe extern "C" fn(*mut MYSQLND_STMT) -> *mut MYSQLND_RES>;
pub type func_mysqlnd_stmt__execute =
    Option<unsafe extern "C" fn(*mut MYSQLND_STMT) -> enum_func_status>;
pub type func_mysqlnd_stmt__send_execute = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_STMT,
        enum_mysqlnd_send_execute_type,
        *mut zval,
        *mut zval,
    ) -> enum_func_status,
>;
pub type func_mysqlnd_stmt__prepare = Option<
    unsafe extern "C" fn(*mut MYSQLND_STMT, *const ::core::ffi::c_char, size_t) -> enum_func_status,
>;
pub type func_mysqlnd_res__use_result =
    Option<unsafe extern "C" fn(*mut MYSQLND_RES, *mut MYSQLND_STMT_DATA) -> *mut MYSQLND_RES>;
pub type mysqlnd_fetch_row_func = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_RES,
        *mut *mut zval,
        ::core::ffi::c_uint,
        *mut bool,
    ) -> enum_func_status,
>;
pub type MYSQLND_RES_UNBUFFERED = st_mysqlnd_unbuffered_result;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_unbuffered_result {
    pub m: st_mysqlnd_result_unbuffered_methods,
    pub row_count: uint64_t,
    pub last_row_buffer: MYSQLND_ROW_BUFFER,
    pub lengths: *mut size_t,
    pub result_set_memory_pool: *mut MYSQLND_MEMORY_POOL,
    pub row_packet: *mut st_mysqlnd_packet_row,
    pub field_count: ::core::ffi::c_uint,
    pub eof_reached: bool,
    pub stmt: *mut MYSQLND_STMT_DATA,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_packet_row {
    pub header: MYSQLND_PACKET_HEADER,
    pub field_count: uint32_t,
    pub eof: bool,
    pub warning_count: uint16_t,
    pub server_status: uint16_t,
    pub row_buffer: MYSQLND_ROW_BUFFER,
    pub result_set_memory_pool: *mut MYSQLND_MEMORY_POOL,
    pub binary_protocol: bool,
    pub fields_metadata: *mut MYSQLND_FIELD,
    pub error_info: MYSQLND_ERROR_INFO,
}
pub type MYSQLND_PACKET_HEADER = st_mysqlnd_packet_header;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_packet_header {
    pub size: size_t,
    pub packet_no: zend_uchar,
    pub m: *mut mysqlnd_packet_methods,
}
pub type mysqlnd_packet_methods = st_mysqlnd_packet_methods;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_packet_methods {
    pub read_from_net: Option<
        unsafe extern "C" fn(*mut MYSQLND_CONN_DATA, *mut ::core::ffi::c_void) -> enum_func_status,
    >,
    pub write_to_net:
        Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA, *mut ::core::ffi::c_void) -> size_t>,
    pub free_mem: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_result_unbuffered_methods {
    pub fetch_row: mysqlnd_fetch_row_func,
    pub row_decoder: func_mysqlnd_res__row_decoder,
    pub num_rows: func_mysqlnd_result_unbuffered__num_rows,
    pub fetch_lengths: func_mysqlnd_result_unbuffered__fetch_lengths,
    pub free_result: func_mysqlnd_result_unbuffered__free_result,
}
pub type func_mysqlnd_result_unbuffered__free_result =
    Option<unsafe extern "C" fn(*mut MYSQLND_RES_UNBUFFERED, *mut MYSQLND_STATS) -> ()>;
pub type func_mysqlnd_result_unbuffered__fetch_lengths =
    Option<unsafe extern "C" fn(*const MYSQLND_RES_UNBUFFERED) -> *const size_t>;
pub type func_mysqlnd_result_unbuffered__num_rows =
    Option<unsafe extern "C" fn(*const MYSQLND_RES_UNBUFFERED) -> uint64_t>;
pub type func_mysqlnd_res__row_decoder = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_ROW_BUFFER,
        *mut zval,
        ::core::ffi::c_uint,
        *const MYSQLND_FIELD,
        bool,
        *mut MYSQLND_STATS,
    ) -> enum_func_status,
>;
pub type MYSQLND_RES_BUFFERED = st_mysqlnd_buffered_result;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_buffered_result {
    pub m: st_mysqlnd_result_buffered_methods,
    pub row_buffers: *mut MYSQLND_ROW_BUFFER,
    pub row_count: uint64_t,
    pub lengths: *mut size_t,
    pub result_set_memory_pool: *mut MYSQLND_MEMORY_POOL,
    pub references: ::core::ffi::c_uint,
    pub error_info: MYSQLND_ERROR_INFO,
    pub field_count: ::core::ffi::c_uint,
    pub stmt: *mut MYSQLND_STMT_DATA,
    pub current_row: uint64_t,
    pub unused1: *mut ::core::ffi::c_void,
    pub unused2: *mut ::core::ffi::c_void,
    pub unused3: *mut ::core::ffi::c_void,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_result_buffered_methods {
    pub fetch_row: mysqlnd_fetch_row_func,
    pub row_decoder: func_mysqlnd_res__row_decoder,
    pub num_rows: func_mysqlnd_result_buffered__num_rows,
    pub fetch_lengths: func_mysqlnd_result_buffered__fetch_lengths,
    pub data_seek: func_mysqlnd_result_buffered__data_seek,
    pub free_result: func_mysqlnd_result_buffered__free_result,
}
pub type func_mysqlnd_result_buffered__free_result =
    Option<unsafe extern "C" fn(*mut MYSQLND_RES_BUFFERED) -> ()>;
pub type func_mysqlnd_result_buffered__data_seek =
    Option<unsafe extern "C" fn(*mut MYSQLND_RES_BUFFERED, uint64_t) -> enum_func_status>;
pub type func_mysqlnd_result_buffered__fetch_lengths =
    Option<unsafe extern "C" fn(*const MYSQLND_RES_BUFFERED) -> *const size_t>;
pub type func_mysqlnd_result_buffered__num_rows =
    Option<unsafe extern "C" fn(*const MYSQLND_RES_BUFFERED) -> uint64_t>;
pub type func_mysqlnd_conn_data__ssl_set = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_CONN_DATA,
        *const ::core::ffi::c_char,
        *const ::core::ffi::c_char,
        *const ::core::ffi::c_char,
        *const ::core::ffi::c_char,
        *const ::core::ffi::c_char,
    ) -> enum_func_status,
>;
pub type func_mysqlnd_conn_data__send_close =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA) -> enum_func_status>;
pub type func_mysqlnd_conn_data__end_psession =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA) -> ()>;
pub type func_mysqlnd_conn_data__restart_psession =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA) -> ()>;
pub type func_mysqlnd_conn_data__free_reference =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA) -> enum_func_status>;
pub type func_mysqlnd_conn_data__get_reference =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA) -> *mut MYSQLND_CONN_DATA>;
pub type func_mysqlnd_conn_data__query_read_result_set_header =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA, *mut MYSQLND_STMT) -> enum_func_status>;
pub type func_mysqlnd_conn_data__dtor = Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA) -> ()>;
pub type func_mysqlnd_conn_data__free_options =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA) -> ()>;
pub type func_mysqlnd_conn_data__free_contents =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA) -> ()>;
pub type func_mysqlnd_conn_data__set_client_option = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_CONN_DATA,
        enum_mysqlnd_client_option,
        *const ::core::ffi::c_char,
    ) -> enum_func_status,
>;
pub type func_mysqlnd_conn_data__set_server_option = Option<
    unsafe extern "C" fn(*mut MYSQLND_CONN_DATA, enum_mysqlnd_server_option) -> enum_func_status,
>;
pub type func_mysqlnd_conn_data__get_server_status =
    Option<unsafe extern "C" fn(*const MYSQLND_CONN_DATA) -> ::core::ffi::c_uint>;
pub type func_mysqlnd_conn_data__get_field_count =
    Option<unsafe extern "C" fn(*const MYSQLND_CONN_DATA) -> ::core::ffi::c_uint>;
pub type func_mysqlnd_conn_data__get_warning_count =
    Option<unsafe extern "C" fn(*const MYSQLND_CONN_DATA) -> ::core::ffi::c_uint>;
pub type func_mysqlnd_conn_data__get_affected_rows =
    Option<unsafe extern "C" fn(*const MYSQLND_CONN_DATA) -> uint64_t>;
pub type func_mysqlnd_conn_data__get_last_insert_id =
    Option<unsafe extern "C" fn(*const MYSQLND_CONN_DATA) -> uint64_t>;
pub type func_mysqlnd_conn_data__list_method = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_CONN_DATA,
        *const ::core::ffi::c_char,
        *const ::core::ffi::c_char,
        *const ::core::ffi::c_char,
    ) -> *mut MYSQLND_RES,
>;
pub type func_mysqlnd_conn_data__charset_name =
    Option<unsafe extern "C" fn(*const MYSQLND_CONN_DATA) -> *const ::core::ffi::c_char>;
pub type func_mysqlnd_conn_data__get_last_message =
    Option<unsafe extern "C" fn(*const MYSQLND_CONN_DATA) -> *const ::core::ffi::c_char>;
pub type func_mysqlnd_conn_data__get_protocol_information =
    Option<unsafe extern "C" fn(*const MYSQLND_CONN_DATA) -> ::core::ffi::c_uint>;
pub type func_mysqlnd_conn_data__get_host_information =
    Option<unsafe extern "C" fn(*const MYSQLND_CONN_DATA) -> *const ::core::ffi::c_char>;
pub type func_mysqlnd_conn_data__get_server_statistics =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA, *mut *mut zend_string) -> enum_func_status>;
pub type func_mysqlnd_conn_data__get_server_information =
    Option<unsafe extern "C" fn(*const MYSQLND_CONN_DATA) -> *const ::core::ffi::c_char>;
pub type func_mysqlnd_conn_data__get_server_version =
    Option<unsafe extern "C" fn(*const MYSQLND_CONN_DATA) -> zend_ulong>;
pub type func_mysqlnd_conn_data__get_statistics =
    Option<unsafe extern "C" fn(*const MYSQLND_CONN_DATA, *mut zval) -> ()>;
pub type func_mysqlnd_conn_data__get_thread_id =
    Option<unsafe extern "C" fn(*const MYSQLND_CONN_DATA) -> uint64_t>;
pub type func_mysqlnd_conn_data__get_sqlstate =
    Option<unsafe extern "C" fn(*const MYSQLND_CONN_DATA) -> *const ::core::ffi::c_char>;
pub type func_mysqlnd_conn_data__get_error_str =
    Option<unsafe extern "C" fn(*const MYSQLND_CONN_DATA) -> *const ::core::ffi::c_char>;
pub type func_mysqlnd_conn_data__get_error_no =
    Option<unsafe extern "C" fn(*const MYSQLND_CONN_DATA) -> ::core::ffi::c_uint>;
pub type func_mysqlnd_conn_data__change_user = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_CONN_DATA,
        *const ::core::ffi::c_char,
        *const ::core::ffi::c_char,
        *const ::core::ffi::c_char,
        bool,
        size_t,
    ) -> enum_func_status,
>;
pub type func_mysqlnd_conn_data__server_dump_debug_information =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA) -> enum_func_status>;
pub type func_mysqlnd_conn_data__select_db = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_CONN_DATA,
        *const ::core::ffi::c_char,
        size_t,
    ) -> enum_func_status,
>;
pub type func_mysqlnd_conn_data__kill_connection =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA, ::core::ffi::c_uint) -> enum_func_status>;
pub type func_mysqlnd_conn_data__ping =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA) -> enum_func_status>;
pub type func_mysqlnd_conn_data__refresh_server =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA, uint8_t) -> enum_func_status>;
pub type func_mysqlnd_conn_data__stmt_init =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA) -> *mut MYSQLND_STMT>;
pub type func_mysqlnd_conn_data__more_results =
    Option<unsafe extern "C" fn(*const MYSQLND_CONN_DATA) -> bool>;
pub type func_mysqlnd_conn_data__next_result =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA) -> enum_func_status>;
pub type func_mysqlnd_conn_data__store_result =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA) -> *mut MYSQLND_RES>;
pub type func_mysqlnd_conn_data__use_result =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA) -> *mut MYSQLND_RES>;
pub type func_mysqlnd_conn_data__reap_query =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA) -> enum_func_status>;
pub type func_mysqlnd_conn_data__send_query = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_CONN_DATA,
        *const ::core::ffi::c_char,
        size_t,
        *mut zval,
        *mut zval,
    ) -> enum_func_status,
>;
pub type func_mysqlnd_conn_data__query = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_CONN_DATA,
        *const ::core::ffi::c_char,
        size_t,
    ) -> enum_func_status,
>;
pub type func_mysqlnd_conn_data__set_charset = Option<
    unsafe extern "C" fn(*mut MYSQLND_CONN_DATA, *const ::core::ffi::c_char) -> enum_func_status,
>;
pub type func_mysqlnd_conn_data__escape_string = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_CONN_DATA,
        *mut ::core::ffi::c_char,
        *const ::core::ffi::c_char,
        size_t,
    ) -> zend_ulong,
>;
pub type func_mysqlnd_conn_data__connect = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_CONN_DATA,
        MYSQLND_CSTRING,
        MYSQLND_CSTRING,
        MYSQLND_CSTRING,
        MYSQLND_CSTRING,
        ::core::ffi::c_uint,
        MYSQLND_CSTRING,
        ::core::ffi::c_uint,
    ) -> enum_func_status,
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_command_methods {
    pub set_option: func_mysqlnd_execute_com_set_option,
    pub debug: func_mysqlnd_execute_com_debug,
    pub init_db: func_mysqlnd_execute_com_init_db,
    pub ping: func_mysqlnd_execute_com_ping,
    pub statistics: func_mysqlnd_execute_com_statistics,
    pub process_kill: func_mysqlnd_execute_com_process_kill,
    pub refresh: func_mysqlnd_execute_com_refresh,
    pub quit: func_mysqlnd_execute_com_quit,
    pub query: func_mysqlnd_execute_com_query,
    pub change_user: func_mysqlnd_execute_com_change_user,
    pub reap_result: func_mysqlnd_execute_com_reap_result,
    pub stmt_prepare: func_mysqlnd_execute_com_stmt_prepare,
    pub stmt_execute: func_mysqlnd_execute_com_stmt_execute,
    pub stmt_fetch: func_mysqlnd_execute_com_stmt_fetch,
    pub stmt_reset: func_mysqlnd_execute_com_stmt_reset,
    pub stmt_send_long_data: func_mysqlnd_execute_com_stmt_send_long_data,
    pub stmt_close: func_mysqlnd_execute_com_stmt_close,
    pub enable_ssl: func_mysqlnd_execute_com_enable_ssl,
    pub handshake: func_mysqlnd_execute_com_handshake,
}
pub type func_mysqlnd_execute_com_handshake = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_CONN_DATA,
        MYSQLND_CSTRING,
        MYSQLND_CSTRING,
        MYSQLND_CSTRING,
        size_t,
    ) -> enum_func_status,
>;
pub type func_mysqlnd_execute_com_enable_ssl = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_CONN_DATA,
        size_t,
        size_t,
        ::core::ffi::c_uint,
    ) -> enum_func_status,
>;
pub type func_mysqlnd_execute_com_stmt_close =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA, zend_ulong) -> enum_func_status>;
pub type func_mysqlnd_execute_com_stmt_send_long_data =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA, MYSQLND_CSTRING) -> enum_func_status>;
pub type func_mysqlnd_execute_com_stmt_reset =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA, zend_ulong) -> enum_func_status>;
pub type func_mysqlnd_execute_com_stmt_fetch =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA, MYSQLND_CSTRING) -> enum_func_status>;
pub type func_mysqlnd_execute_com_stmt_execute =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA, MYSQLND_CSTRING) -> enum_func_status>;
pub type func_mysqlnd_execute_com_stmt_prepare =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA, MYSQLND_CSTRING) -> enum_func_status>;
pub type func_mysqlnd_execute_com_reap_result =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA) -> enum_func_status>;
pub type func_mysqlnd_execute_com_change_user =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA, MYSQLND_CSTRING, bool) -> enum_func_status>;
pub type func_mysqlnd_execute_com_query =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA, MYSQLND_CSTRING) -> enum_func_status>;
pub type func_mysqlnd_execute_com_quit =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA) -> enum_func_status>;
pub type func_mysqlnd_execute_com_refresh =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA, uint8_t) -> enum_func_status>;
pub type func_mysqlnd_execute_com_process_kill = Option<
    unsafe extern "C" fn(*mut MYSQLND_CONN_DATA, ::core::ffi::c_uint, bool) -> enum_func_status,
>;
pub type func_mysqlnd_execute_com_statistics =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA, *mut *mut zend_string) -> enum_func_status>;
pub type func_mysqlnd_execute_com_ping =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA) -> enum_func_status>;
pub type func_mysqlnd_execute_com_init_db =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA, MYSQLND_CSTRING) -> enum_func_status>;
pub type func_mysqlnd_execute_com_debug =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA) -> enum_func_status>;
pub type func_mysqlnd_execute_com_set_option = Option<
    unsafe extern "C" fn(*mut MYSQLND_CONN_DATA, enum_mysqlnd_server_option) -> enum_func_status,
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_object_factory_methods {
    pub get_connection: func_mysqlnd_object_factory__get_connection,
    pub clone_connection_object: func_mysqlnd_object_factory__clone_connection_object,
    pub get_prepared_statement: func_mysqlnd_object_factory__get_prepared_statement,
    pub get_protocol_frame_codec: func_mysqlnd_object_factory__get_pfc,
    pub get_vio: func_mysqlnd_object_factory__get_vio,
    pub get_protocol_payload_decoder_factory:
        func_mysqlnd_object_factory__get_protocol_payload_decoder_factory,
}
pub type func_mysqlnd_object_factory__get_protocol_payload_decoder_factory = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_CONN_DATA,
        bool,
    ) -> *mut MYSQLND_PROTOCOL_PAYLOAD_DECODER_FACTORY,
>;
pub type MYSQLND_PROTOCOL_PAYLOAD_DECODER_FACTORY = st_mysqlnd_protocol_payload_decoder_factory;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_protocol_payload_decoder_factory {
    pub conn: *mut MYSQLND_CONN_DATA,
    pub persistent: bool,
    pub m: st_mysqlnd_protocol_payload_decoder_factory_methods,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_protocol_payload_decoder_factory_methods {
    pub init_greet_packet: func_mysqlnd_protocol_payload_decoder_factory__init_greet_packet,
    pub init_auth_packet: func_mysqlnd_protocol_payload_decoder_factory__init_auth_packet,
    pub init_auth_response_packet:
        func_mysqlnd_protocol_payload_decoder_factory__init_auth_response_packet,
    pub init_change_auth_response_packet:
        func_mysqlnd_protocol_payload_decoder_factory__init_change_auth_response_packet,
    pub init_ok_packet: func_mysqlnd_protocol_payload_decoder_factory__init_ok_packet,
    pub init_command_packet: func_mysqlnd_protocol_payload_decoder_factory__init_command_packet,
    pub init_eof_packet: func_mysqlnd_protocol_payload_decoder_factory__init_eof_packet,
    pub init_rset_header_packet:
        func_mysqlnd_protocol_payload_decoder_factory__init_rset_header_packet,
    pub init_result_field_packet:
        func_mysqlnd_protocol_payload_decoder_factory__init_result_field_packet,
    pub init_row_packet: func_mysqlnd_protocol_payload_decoder_factory__init_row_packet,
    pub init_stats_packet: func_mysqlnd_protocol_payload_decoder_factory__init_stats_packet,
    pub init_prepare_response_packet:
        func_mysqlnd_protocol_payload_decoder_factory__init_prepare_response_packet,
    pub init_change_user_response_packet:
        func_mysqlnd_protocol_payload_decoder_factory__init_change_user_response_packet,
    pub init_sha256_pk_request_packet:
        func_mysqlnd_protocol_payload_decoder_factory__init_sha256_pk_request_packet,
    pub init_sha256_pk_request_response_packet:
        func_mysqlnd_protocol_payload_decoder_factory__init_sha256_pk_request_response_packet,
    pub init_cached_sha2_result_packet:
        func_mysqlnd_protocol_payload_decoder_factory__init_cached_sha2_result_packet,
    pub send_command: func_mysqlnd_protocol_payload_decoder_factory__send_command,
    pub send_command_handle_response:
        func_mysqlnd_protocol_payload_decoder_factory__send_command_handle_response,
    pub send_command_handle_OK:
        func_mysqlnd_protocol_payload_decoder_factory__send_command_handle_OK,
    pub send_command_handle_EOF:
        func_mysqlnd_protocol_payload_decoder_factory__send_command_handle_EOF,
}
pub type func_mysqlnd_protocol_payload_decoder_factory__send_command_handle_EOF = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_PROTOCOL_PAYLOAD_DECODER_FACTORY,
        *mut MYSQLND_ERROR_INFO,
        *mut MYSQLND_UPSERT_STATUS,
    ) -> enum_func_status,
>;
pub type func_mysqlnd_protocol_payload_decoder_factory__send_command_handle_OK = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_PROTOCOL_PAYLOAD_DECODER_FACTORY,
        *mut MYSQLND_ERROR_INFO,
        *mut MYSQLND_UPSERT_STATUS,
        bool,
        *mut MYSQLND_STRING,
    ) -> enum_func_status,
>;
pub type func_mysqlnd_protocol_payload_decoder_factory__send_command_handle_response = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_PROTOCOL_PAYLOAD_DECODER_FACTORY,
        mysqlnd_packet_type,
        bool,
        php_mysqlnd_server_command,
        bool,
        *mut MYSQLND_ERROR_INFO,
        *mut MYSQLND_UPSERT_STATUS,
        *mut MYSQLND_STRING,
    ) -> enum_func_status,
>;
pub type func_mysqlnd_protocol_payload_decoder_factory__send_command = Option<
    unsafe extern "C" fn(
        *mut MYSQLND_PROTOCOL_PAYLOAD_DECODER_FACTORY,
        php_mysqlnd_server_command,
        *const zend_uchar,
        size_t,
        bool,
        *mut MYSQLND_CONNECTION_STATE,
        *mut MYSQLND_ERROR_INFO,
        *mut MYSQLND_UPSERT_STATUS,
        *mut MYSQLND_STATS,
        func_mysqlnd_conn_data__send_close,
        *mut ::core::ffi::c_void,
    ) -> enum_func_status,
>;
pub type MYSQLND_CONNECTION_STATE = st_mysqlnd_connection_state;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_connection_state {
    pub state: mysqlnd_connection_state,
    pub m: *mut st_mysqlnd_connection_state_methods,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_connection_state_methods {
    pub get: func_mysqlnd_connection_state__get,
    pub set: func_mysqlnd_connection_state__set,
}
pub type func_mysqlnd_connection_state__set =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONNECTION_STATE, mysqlnd_connection_state) -> ()>;
pub type func_mysqlnd_connection_state__get =
    Option<unsafe extern "C" fn(*const MYSQLND_CONNECTION_STATE) -> mysqlnd_connection_state>;
pub type func_mysqlnd_protocol_payload_decoder_factory__init_cached_sha2_result_packet =
    Option<unsafe extern "C" fn(*mut st_mysqlnd_packet_cached_sha2_result) -> ()>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_packet_cached_sha2_result {
    pub header: MYSQLND_PACKET_HEADER,
    pub response_code: uint8_t,
    pub result: uint8_t,
    pub request: uint8_t,
    pub password: *mut zend_uchar,
    pub password_len: size_t,
    pub new_auth_protocol: *mut ::core::ffi::c_char,
    pub new_auth_protocol_len: size_t,
    pub new_auth_protocol_data: *mut zend_uchar,
    pub new_auth_protocol_data_len: size_t,
    pub error: [::core::ffi::c_char; 513],
    pub sqlstate: [::core::ffi::c_char; 6],
    pub error_no: ::core::ffi::c_uint,
}
pub type func_mysqlnd_protocol_payload_decoder_factory__init_sha256_pk_request_response_packet =
    Option<unsafe extern "C" fn(*mut st_mysqlnd_packet_sha256_pk_request_response) -> ()>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_packet_sha256_pk_request_response {
    pub header: MYSQLND_PACKET_HEADER,
    pub public_key: *mut zend_uchar,
    pub public_key_len: size_t,
}
pub type func_mysqlnd_protocol_payload_decoder_factory__init_sha256_pk_request_packet =
    Option<unsafe extern "C" fn(*mut st_mysqlnd_packet_sha256_pk_request) -> ()>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_packet_sha256_pk_request {
    pub header: MYSQLND_PACKET_HEADER,
}
pub type func_mysqlnd_protocol_payload_decoder_factory__init_change_user_response_packet =
    Option<unsafe extern "C" fn(*mut st_mysqlnd_packet_chg_user_resp) -> ()>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_packet_chg_user_resp {
    pub header: MYSQLND_PACKET_HEADER,
    pub response_code: uint32_t,
    pub server_capabilities: uint16_t,
    pub error_info: MYSQLND_ERROR_INFO,
    pub server_asked_323_auth: bool,
    pub new_auth_protocol: *mut ::core::ffi::c_char,
    pub new_auth_protocol_len: size_t,
    pub new_auth_protocol_data: *mut zend_uchar,
    pub new_auth_protocol_data_len: size_t,
}
pub type func_mysqlnd_protocol_payload_decoder_factory__init_prepare_response_packet =
    Option<unsafe extern "C" fn(*mut st_mysqlnd_packet_prepare_response) -> ()>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_packet_prepare_response {
    pub header: MYSQLND_PACKET_HEADER,
    pub error_code: ::core::ffi::c_uchar,
    pub stmt_id: zend_ulong,
    pub field_count: ::core::ffi::c_uint,
    pub param_count: ::core::ffi::c_uint,
    pub warning_count: ::core::ffi::c_uint,
    pub error_info: MYSQLND_ERROR_INFO,
}
pub type func_mysqlnd_protocol_payload_decoder_factory__init_stats_packet =
    Option<unsafe extern "C" fn(*mut st_mysqlnd_packet_stats) -> ()>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_packet_stats {
    pub header: MYSQLND_PACKET_HEADER,
    pub message: MYSQLND_STRING,
}
pub type func_mysqlnd_protocol_payload_decoder_factory__init_row_packet =
    Option<unsafe extern "C" fn(*mut st_mysqlnd_packet_row) -> ()>;
pub type func_mysqlnd_protocol_payload_decoder_factory__init_result_field_packet =
    Option<unsafe extern "C" fn(*mut st_mysqlnd_packet_res_field) -> ()>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_packet_res_field {
    pub header: MYSQLND_PACKET_HEADER,
    pub memory_pool: *mut MYSQLND_MEMORY_POOL,
    pub metadata: *mut MYSQLND_FIELD,
    pub skip_parsing: bool,
    pub error_info: MYSQLND_ERROR_INFO,
}
pub type func_mysqlnd_protocol_payload_decoder_factory__init_rset_header_packet =
    Option<unsafe extern "C" fn(*mut st_mysqlnd_packet_rset_header) -> ()>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_packet_rset_header {
    pub header: MYSQLND_PACKET_HEADER,
    pub field_count: zend_ulong,
    pub warning_count: uint16_t,
    pub server_status: uint16_t,
    pub affected_rows: uint64_t,
    pub last_insert_id: uint64_t,
    pub info_or_local_file: MYSQLND_STRING,
    pub error_info: MYSQLND_ERROR_INFO,
}
pub type func_mysqlnd_protocol_payload_decoder_factory__init_eof_packet =
    Option<unsafe extern "C" fn(*mut st_mysqlnd_packet_eof) -> ()>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_packet_eof {
    pub header: MYSQLND_PACKET_HEADER,
    pub field_count: uint8_t,
    pub warning_count: uint16_t,
    pub server_status: uint16_t,
    pub error: [::core::ffi::c_char; 513],
    pub sqlstate: [::core::ffi::c_char; 6],
    pub error_no: ::core::ffi::c_uint,
}
pub type func_mysqlnd_protocol_payload_decoder_factory__init_command_packet =
    Option<unsafe extern "C" fn(*mut st_mysqlnd_packet_command) -> ()>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_packet_command {
    pub header: MYSQLND_PACKET_HEADER,
    pub command: php_mysqlnd_server_command,
    pub argument: MYSQLND_CSTRING,
}
pub type func_mysqlnd_protocol_payload_decoder_factory__init_ok_packet =
    Option<unsafe extern "C" fn(*mut st_mysqlnd_packet_ok) -> ()>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_packet_ok {
    pub header: MYSQLND_PACKET_HEADER,
    pub field_count: uint8_t,
    pub affected_rows: uint64_t,
    pub last_insert_id: uint64_t,
    pub server_status: uint16_t,
    pub warning_count: uint16_t,
    pub message: *mut ::core::ffi::c_char,
    pub message_len: size_t,
    pub error: [::core::ffi::c_char; 513],
    pub sqlstate: [::core::ffi::c_char; 6],
    pub error_no: ::core::ffi::c_uint,
}
pub type func_mysqlnd_protocol_payload_decoder_factory__init_change_auth_response_packet =
    Option<unsafe extern "C" fn(*mut st_mysqlnd_packet_change_auth_response) -> ()>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_packet_change_auth_response {
    pub header: MYSQLND_PACKET_HEADER,
    pub auth_data: *const zend_uchar,
    pub auth_data_len: size_t,
}
pub type func_mysqlnd_protocol_payload_decoder_factory__init_auth_response_packet =
    Option<unsafe extern "C" fn(*mut st_mysqlnd_packet_auth_response) -> ()>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_packet_auth_response {
    pub header: MYSQLND_PACKET_HEADER,
    pub response_code: uint8_t,
    pub affected_rows: uint64_t,
    pub last_insert_id: uint64_t,
    pub server_status: uint16_t,
    pub warning_count: uint16_t,
    pub message: *mut ::core::ffi::c_char,
    pub message_len: size_t,
    pub error: [::core::ffi::c_char; 513],
    pub sqlstate: [::core::ffi::c_char; 6],
    pub error_no: ::core::ffi::c_uint,
    pub new_auth_protocol: *mut ::core::ffi::c_char,
    pub new_auth_protocol_len: size_t,
    pub new_auth_protocol_data: *mut zend_uchar,
    pub new_auth_protocol_data_len: size_t,
}
pub type func_mysqlnd_protocol_payload_decoder_factory__init_auth_packet =
    Option<unsafe extern "C" fn(*mut st_mysqlnd_packet_auth) -> ()>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_packet_auth {
    pub header: MYSQLND_PACKET_HEADER,
    pub user: *const ::core::ffi::c_char,
    pub auth_data: *const zend_uchar,
    pub auth_data_len: size_t,
    pub db: *const ::core::ffi::c_char,
    pub auth_plugin_name: *const ::core::ffi::c_char,
    pub client_flags: uint32_t,
    pub max_packet_size: uint32_t,
    pub charset_no: uint8_t,
    pub send_auth_data: bool,
    pub is_change_user_packet: bool,
    pub silent: bool,
    pub connect_attr: *mut HashTable,
    pub db_len: size_t,
}
pub type func_mysqlnd_protocol_payload_decoder_factory__init_greet_packet =
    Option<unsafe extern "C" fn(*mut st_mysqlnd_packet_greet) -> ()>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_packet_greet {
    pub header: MYSQLND_PACKET_HEADER,
    pub protocol_version: uint8_t,
    pub server_version: *mut ::core::ffi::c_char,
    pub thread_id: uint32_t,
    pub intern_auth_plugin_data: [::core::ffi::c_char; 20],
    pub authentication_plugin_data: MYSQLND_STRING,
    pub server_capabilities: uint32_t,
    pub charset_no: uint8_t,
    pub server_status: uint16_t,
    pub pre41: bool,
    pub error: [::core::ffi::c_char; 513],
    pub sqlstate: [::core::ffi::c_char; 6],
    pub error_no: ::core::ffi::c_uint,
    pub auth_protocol: *mut ::core::ffi::c_char,
}
pub type func_mysqlnd_object_factory__get_vio = Option<
    unsafe extern "C" fn(bool, *mut MYSQLND_STATS, *mut MYSQLND_ERROR_INFO) -> *mut MYSQLND_VIO,
>;
pub type func_mysqlnd_object_factory__get_pfc = Option<
    unsafe extern "C" fn(bool, *mut MYSQLND_STATS, *mut MYSQLND_ERROR_INFO) -> *mut MYSQLND_PFC,
>;
pub type func_mysqlnd_object_factory__get_prepared_statement =
    Option<unsafe extern "C" fn(*mut MYSQLND_CONN_DATA) -> *mut MYSQLND_STMT>;
pub type func_mysqlnd_object_factory__clone_connection_object =
    Option<unsafe extern "C" fn(*mut MYSQLND) -> *mut MYSQLND>;
pub type func_mysqlnd_object_factory__get_connection =
    Option<unsafe extern "C" fn(*mut st_mysqlnd_object_factory_methods, bool) -> *mut MYSQLND>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_debug {
    pub stream: *mut php_stream,
    pub flags: ::core::ffi::c_uint,
    pub nest_level_limit: ::core::ffi::c_uint,
    pub pid: ::core::ffi::c_int,
    pub file_name: *mut ::core::ffi::c_char,
    pub call_stack: zend_stack,
    pub call_time_stack: zend_stack,
    pub not_filtered_functions: HashTable,
    pub function_profiles: HashTable,
    pub m: *mut st_mysqlnd_debug_methods,
    pub skip_functions: *mut *const ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_debug_methods {
    pub open: Option<unsafe extern "C" fn(*mut MYSQLND_DEBUG, bool) -> enum_func_status>,
    pub set_mode:
        Option<unsafe extern "C" fn(*mut MYSQLND_DEBUG, *const ::core::ffi::c_char) -> ()>,
    pub log: Option<
        unsafe extern "C" fn(
            *mut MYSQLND_DEBUG,
            ::core::ffi::c_uint,
            *const ::core::ffi::c_char,
            ::core::ffi::c_uint,
            *const ::core::ffi::c_char,
            *const ::core::ffi::c_char,
        ) -> enum_func_status,
    >,
    pub log_va: Option<
        unsafe extern "C" fn(
            *mut MYSQLND_DEBUG,
            ::core::ffi::c_uint,
            *const ::core::ffi::c_char,
            ::core::ffi::c_uint,
            *const ::core::ffi::c_char,
            *const ::core::ffi::c_char,
            ...
        ) -> enum_func_status,
    >,
    pub func_enter: Option<
        unsafe extern "C" fn(
            *mut MYSQLND_DEBUG,
            ::core::ffi::c_uint,
            *const ::core::ffi::c_char,
            *const ::core::ffi::c_char,
            ::core::ffi::c_uint,
        ) -> bool,
    >,
    pub func_leave: Option<
        unsafe extern "C" fn(
            *mut MYSQLND_DEBUG,
            ::core::ffi::c_uint,
            *const ::core::ffi::c_char,
            uint64_t,
        ) -> enum_func_status,
    >,
    pub close: Option<unsafe extern "C" fn(*mut MYSQLND_DEBUG) -> enum_func_status>,
    pub free_handle: Option<unsafe extern "C" fn(*mut MYSQLND_DEBUG) -> enum_func_status>,
}
pub type MYSQLND_DEBUG = st_mysqlnd_debug;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_mysqlnd_globals {
    pub debug: *mut ::core::ffi::c_char,
    pub trace_alloc_settings: *mut ::core::ffi::c_char,
    pub dbg: *mut MYSQLND_DEBUG,
    pub trace_alloc: *mut MYSQLND_DEBUG,
    pub net_cmd_buffer_size: zend_long,
    pub net_read_buffer_size: zend_long,
    pub log_mask: zend_long,
    pub net_read_timeout: zend_long,
    pub mempool_default_size: zend_long,
    pub sha256_server_public_key: *mut ::core::ffi::c_char,
    pub collect_statistics: bool,
    pub collect_memory_statistics: bool,
}
pub type zend_mysqlnd_globals = _zend_mysqlnd_globals;
pub type MYSQLND_PACKET_EOF = st_mysqlnd_packet_eof;
pub type MYSQLND_PACKET_RES_FIELD = st_mysqlnd_packet_res_field;
pub type MYSQLND_PACKET_ROW = st_mysqlnd_packet_row;
pub type MYSQLND_PACKET_PREPARE_RESPONSE = st_mysqlnd_packet_prepare_response;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_allocator_methods {
    pub m_emalloc: Option<unsafe extern "C" fn(size_t) -> *mut ::core::ffi::c_void>,
    pub m_pemalloc: Option<unsafe extern "C" fn(size_t, bool) -> *mut ::core::ffi::c_void>,
    pub m_ecalloc:
        Option<unsafe extern "C" fn(::core::ffi::c_uint, size_t) -> *mut ::core::ffi::c_void>,
    pub m_pecalloc:
        Option<unsafe extern "C" fn(::core::ffi::c_uint, size_t, bool) -> *mut ::core::ffi::c_void>,
    pub m_erealloc:
        Option<unsafe extern "C" fn(*mut ::core::ffi::c_void, size_t) -> *mut ::core::ffi::c_void>,
    pub m_perealloc: Option<
        unsafe extern "C" fn(*mut ::core::ffi::c_void, size_t, bool) -> *mut ::core::ffi::c_void,
    >,
    pub m_efree: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
    pub m_pefree: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void, bool) -> ()>,
    pub m_pememdup: Option<
        unsafe extern "C" fn(*const ::core::ffi::c_char, size_t, bool) -> *mut ::core::ffi::c_char,
    >,
    pub m_pestrndup: Option<
        unsafe extern "C" fn(*const ::core::ffi::c_char, size_t, bool) -> *mut ::core::ffi::c_char,
    >,
    pub m_pestrdup:
        Option<unsafe extern "C" fn(*const ::core::ffi::c_char, bool) -> *mut ::core::ffi::c_char>,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mnd_stmt_xetters {
    pub get: Option<unsafe extern "C" fn() -> *mut st_mysqlnd_stmt_methods>,
    pub set: Option<unsafe extern "C" fn(*mut st_mysqlnd_stmt_methods) -> ()>,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_plugin_methods_xetters {
    pub object_factory: st_mnd_object_factory_xetters,
    pub connection: st_mnd_connection_xetters,
    pub connection_data: st_mnd_connection_data_xetters,
    pub result: st_mnd_result_xetters,
    pub unbuffered_result: st_mnd_unbuffered_result_xetters,
    pub buffered_result: st_mnd_buffered_result_xetters,
    pub statement: st_mnd_stmt_xetters,
    pub protocol: st_mnd_protocol_xetters,
    pub pfc: st_mnd_pfc_xetters,
    pub vio: st_mnd_vio_xetters,
    pub error_info: st_mnd_error_info_xetters,
    pub command: st_mnd_command_xetters,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mnd_command_xetters {
    pub get: Option<unsafe extern "C" fn() -> *mut st_mysqlnd_command_methods>,
    pub set: Option<unsafe extern "C" fn(*mut st_mysqlnd_command_methods) -> ()>,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mnd_error_info_xetters {
    pub get: Option<unsafe extern "C" fn() -> *mut st_mysqlnd_error_info_methods>,
    pub set: Option<unsafe extern "C" fn(*mut st_mysqlnd_error_info_methods) -> ()>,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mnd_vio_xetters {
    pub get: Option<unsafe extern "C" fn() -> *mut st_mysqlnd_vio_methods>,
    pub set: Option<unsafe extern "C" fn(*mut st_mysqlnd_vio_methods) -> ()>,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mnd_pfc_xetters {
    pub get: Option<unsafe extern "C" fn() -> *mut st_mysqlnd_protocol_packet_frame_codec_methods>,
    pub set:
        Option<unsafe extern "C" fn(*mut st_mysqlnd_protocol_packet_frame_codec_methods) -> ()>,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mnd_protocol_xetters {
    pub get:
        Option<unsafe extern "C" fn() -> *mut st_mysqlnd_protocol_payload_decoder_factory_methods>,
    pub set: Option<
        unsafe extern "C" fn(*mut st_mysqlnd_protocol_payload_decoder_factory_methods) -> (),
    >,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mnd_buffered_result_xetters {
    pub get: Option<unsafe extern "C" fn() -> *mut st_mysqlnd_result_buffered_methods>,
    pub set: Option<unsafe extern "C" fn(*mut st_mysqlnd_result_buffered_methods) -> ()>,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mnd_unbuffered_result_xetters {
    pub get: Option<unsafe extern "C" fn() -> *mut st_mysqlnd_result_unbuffered_methods>,
    pub set: Option<unsafe extern "C" fn(*mut st_mysqlnd_result_unbuffered_methods) -> ()>,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mnd_result_xetters {
    pub get: Option<unsafe extern "C" fn() -> *mut st_mysqlnd_res_methods>,
    pub set: Option<unsafe extern "C" fn(*mut st_mysqlnd_res_methods) -> ()>,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mnd_connection_data_xetters {
    pub get: Option<unsafe extern "C" fn() -> *mut st_mysqlnd_conn_data_methods>,
    pub set: Option<unsafe extern "C" fn(*mut st_mysqlnd_conn_data_methods) -> ()>,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mnd_connection_xetters {
    pub get: Option<unsafe extern "C" fn() -> *mut st_mysqlnd_conn_methods>,
    pub set: Option<unsafe extern "C" fn(*mut st_mysqlnd_conn_methods) -> ()>,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mnd_object_factory_xetters {
    pub get: Option<unsafe extern "C" fn() -> *mut st_mysqlnd_object_factory_methods>,
    pub set: Option<unsafe extern "C" fn(*mut st_mysqlnd_object_factory_methods) -> ()>,
}
pub const IS_UNDEF: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_get_type(mut pz: *const zval) -> uint8_t {
    return (*pz).u1.v.type_0;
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
#[inline(always)]
unsafe extern "C" fn zval_ptr_dtor_nogc(mut zval_ptr: *mut zval) {
    if php_zend_type_core::value_is_nonzero((*zval_ptr).u1.v.type_flags as ::core::ffi::c_int)
        && zval_delref_p(zval_ptr) == 0
    {
        rc_dtor_func((*zval_ptr).value.counted);
    }
}
pub const TRUE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const FALSE: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const MYSQLND_SQLSTATE_NULL: [::core::ffi::c_char; 6] =
    unsafe { ::core::mem::transmute::<[u8; 6], [::core::ffi::c_char; 6]>(*b"00000\0") };
pub const MYSQLND_STMT_ID_LENGTH: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const SERVER_MORE_RESULTS_EXISTS: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const SERVER_STATUS_CURSOR_EXISTS: ::core::ffi::c_int = 64 as ::core::ffi::c_int;
pub const SERVER_PS_OUT_PARAMS: ::core::ffi::c_int = 4096 as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn DBG_INF(msg: *const ::core::ffi::c_char) {}
#[inline]
unsafe extern "C" fn DBG_ERR(msg: *const ::core::ffi::c_char) {}
#[inline]
unsafe extern "C" fn DBG_INF_FMT(format: *const ::core::ffi::c_char, mut args: ...) {}
#[inline]
unsafe extern "C" fn DBG_ENTER(func_name: *const ::core::ffi::c_char) {}
#[no_mangle]
pub static mut mysqlnd_not_bound_as_blob: *const ::core::ffi::c_char =
    b"Can't send long data for non-string/non-binary data types\0" as *const u8
        as *const ::core::ffi::c_char;
#[no_mangle]
pub static mut mysqlnd_stmt_not_prepared: *const ::core::ffi::c_char =
    b"Statement not prepared\0" as *const u8 as *const ::core::ffi::c_char;
unsafe extern "C" fn mysqlnd_stmt_send_cursor_fetch_command(
    mut stmt: *const MYSQLND_STMT_DATA,
    mut max_rows: ::core::ffi::c_uint,
) -> enum_func_status {
    let mut conn: *mut MYSQLND_CONN_DATA = (*stmt).conn;
    let mut buf: [zend_uchar; 8] = [0; 8];
    let payload: MYSQLND_CSTRING = st_mysqlnd_const_string {
        s: &raw mut buf as *mut zend_uchar as *const ::core::ffi::c_char,
        l: ::core::mem::size_of::<[zend_uchar; 8]>() as size_t,
    };
    *(&raw mut buf as *mut zend_uchar as *mut ::core::ffi::c_char) =
        (*stmt).stmt_id as ::core::ffi::c_char;
    *(&raw mut buf as *mut zend_uchar as *mut ::core::ffi::c_char)
        .offset(1 as ::core::ffi::c_int as isize) =
        ((*stmt).stmt_id >> 8 as ::core::ffi::c_int) as ::core::ffi::c_char;
    *(&raw mut buf as *mut zend_uchar as *mut ::core::ffi::c_char)
        .offset(2 as ::core::ffi::c_int as isize) =
        ((*stmt).stmt_id >> 16 as ::core::ffi::c_int) as ::core::ffi::c_char;
    *(&raw mut buf as *mut zend_uchar as *mut ::core::ffi::c_char)
        .offset(3 as ::core::ffi::c_int as isize) =
        ((*stmt).stmt_id >> 24 as ::core::ffi::c_int) as ::core::ffi::c_char;
    *((&raw mut buf as *mut zend_uchar).offset(4 as ::core::ffi::c_int as isize)
        as *mut ::core::ffi::c_char) = max_rows as ::core::ffi::c_char;
    *((&raw mut buf as *mut zend_uchar).offset(4 as ::core::ffi::c_int as isize)
        as *mut ::core::ffi::c_char)
        .offset(1 as ::core::ffi::c_int as isize) =
        (max_rows >> 8 as ::core::ffi::c_int) as ::core::ffi::c_char;
    *((&raw mut buf as *mut zend_uchar).offset(4 as ::core::ffi::c_int as isize)
        as *mut ::core::ffi::c_char)
        .offset(2 as ::core::ffi::c_int as isize) =
        (max_rows >> 16 as ::core::ffi::c_int) as ::core::ffi::c_char;
    *((&raw mut buf as *mut zend_uchar).offset(4 as ::core::ffi::c_int as isize)
        as *mut ::core::ffi::c_char)
        .offset(3 as ::core::ffi::c_int as isize) =
        (max_rows >> 24 as ::core::ffi::c_int) as ::core::ffi::c_char;
    if (*(*conn).command)
        .stmt_fetch
        .expect("non-null function pointer")(conn, payload) as ::core::ffi::c_uint
        == FAIL as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if (*(*conn).error_info).error_no != 0 {
            (*(*(*stmt).error_info).m)
                .set_client_error
                .expect("non-null function pointer")(
                (*stmt).error_info,
                (*(*conn).error_info).error_no,
                &raw mut (*(*conn).error_info).sqlstate as *mut ::core::ffi::c_char,
                &raw mut (*(*conn).error_info).error as *mut ::core::ffi::c_char,
            );
        } else {
            (*(*(*stmt).error_info).m)
                .reset
                .expect("non-null function pointer")((*stmt).error_info);
        };
        return FAIL;
    }
    return PASS;
}
unsafe extern "C" fn mysqlnd_stmt_check_state(mut stmt: *const MYSQLND_STMT_DATA) -> bool {
    let mut conn: *const MYSQLND_CONN_DATA = (*stmt).conn;
    if (*stmt).state as ::core::ffi::c_uint
        != MYSQLND_STMT_WAITING_USE_OR_STORE as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return 0 as ::core::ffi::c_int != 0;
    }
    if (*stmt).cursor_exists {
        return (*(*conn).state.m).get.expect("non-null function pointer")(&raw const (*conn).state)
            as ::core::ffi::c_uint
            == CONN_READY as ::core::ffi::c_int as ::core::ffi::c_uint;
    } else {
        return (*(*conn).state.m).get.expect("non-null function pointer")(&raw const (*conn).state)
            as ::core::ffi::c_uint
            == CONN_FETCHING_DATA as ::core::ffi::c_int as ::core::ffi::c_uint;
    };
}
unsafe extern "C" fn mysqlnd_mysqlnd_stmt_store_result_pub(
    s: *mut MYSQLND_STMT,
) -> *mut MYSQLND_RES {
    let mut ret: enum_func_status = PASS;
    let mut stmt: *mut MYSQLND_STMT_DATA = if php_zend_type_core::ptr_is_present(s.is_null()) {
        (*s).data
    } else {
        ::core::ptr::null_mut::<MYSQLND_STMT_DATA>()
    };
    let mut conn: *mut MYSQLND_CONN_DATA = if php_zend_type_core::ptr_is_present(stmt.is_null()) {
        (*stmt).conn
    } else {
        ::core::ptr::null_mut::<MYSQLND_CONN_DATA>()
    };
    let mut result: *mut MYSQLND_RES = ::core::ptr::null_mut::<MYSQLND_RES>();
    DBG_ENTER(b"mysqlnd_stmt::store_result\0" as *const u8 as *const ::core::ffi::c_char);
    if php_zend_type_core::ptr_is_absent(stmt.is_null()) || php_zend_type_core::ptr_is_absent(conn.is_null()) || php_zend_type_core::ptr_is_absent((*stmt).result.is_null()) {
        return ::core::ptr::null_mut::<MYSQLND_RES>();
    }
    DBG_INF_FMT(
        b"stmt=%lu\0" as *const u8 as *const ::core::ffi::c_char,
        (*stmt).stmt_id,
    );
    if php_zend_type_core::value_is_zero((*stmt).field_count) {
        return ::core::ptr::null_mut::<MYSQLND_RES>();
    }
    if !mysqlnd_stmt_check_state(stmt) {
        if 2014 as ::core::ffi::c_int != 0 {
            (*(*(*stmt).error_info).m)
                .set_client_error
                .expect("non-null function pointer")(
                (*stmt).error_info,
                2014 as ::core::ffi::c_uint,
                b"HY000\0" as *const u8 as *const ::core::ffi::c_char,
                mysqlnd_out_of_sync,
            );
        } else {
            (*(*(*stmt).error_info).m)
                .reset
                .expect("non-null function pointer")((*stmt).error_info);
        };
        return ::core::ptr::null_mut::<MYSQLND_RES>();
    }
    (*stmt).default_rset_handler = (*(*s).m).store_result as mysqlnd_stmt_use_or_store_func;
    (*(*(*stmt).error_info).m)
        .reset
        .expect("non-null function pointer")((*stmt).error_info);
    (*(*(*conn).error_info).m)
        .reset
        .expect("non-null function pointer")((*conn).error_info);
    let mut _s: enum_mysqlnd_collected_stats = STAT_PS_BUFFERED_SETS;
    let mut _p_s: *mut MYSQLND_STATS = mysqlnd_global_stats;
    if php_zend_type_core::value_is_nonzero(mysqlnd_globals.collect_statistics as ::core::ffi::c_int)
        && php_zend_type_core::ptr_is_present(_p_s.is_null())
        && _s as size_t != (*_p_s).count
    {
        let ref mut fresh14 = *(&raw mut (*_p_s).values as *mut uint64_t).offset(_s as isize);
        *fresh14 = (*fresh14).wrapping_add(1 as uint64_t);
    }
    let mut _s_0: enum_mysqlnd_collected_stats = STAT_PS_BUFFERED_SETS;
    let mut _p_s_0: *mut MYSQLND_STATS = (*conn).stats;
    if php_zend_type_core::value_is_nonzero(mysqlnd_globals.collect_statistics as ::core::ffi::c_int)
        && php_zend_type_core::ptr_is_present(_p_s_0.is_null())
        && _s_0 as size_t != (*_p_s_0).count
    {
        let ref mut fresh15 = *(&raw mut (*_p_s_0).values as *mut uint64_t).offset(_s_0 as isize);
        *fresh15 = (*fresh15).wrapping_add(1 as uint64_t);
    }
    if (*stmt).cursor_exists {
        if mysqlnd_stmt_send_cursor_fetch_command(
            stmt,
            -(1 as ::core::ffi::c_int) as ::core::ffi::c_uint,
        ) as ::core::ffi::c_uint
            == FAIL as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            return ::core::ptr::null_mut::<MYSQLND_RES>();
        }
    }
    result = (*stmt).result;
    (*result).type_0 = MYSQLND_RES_PS_BUF;
    (*result).stored_data = mysqlnd_result_buffered_init(result, (*result).field_count, stmt);
    if php_zend_type_core::ptr_is_absent((*result).stored_data.is_null()) {
        if 2008 as ::core::ffi::c_int != 0 {
            (*(*(*conn).error_info).m)
                .set_client_error
                .expect("non-null function pointer")(
                (*conn).error_info,
                2008 as ::core::ffi::c_uint,
                b"HY000\0" as *const u8 as *const ::core::ffi::c_char,
                mysqlnd_out_of_memory,
            );
        } else {
            (*(*(*conn).error_info).m)
                .reset
                .expect("non-null function pointer")((*conn).error_info);
        };
        return ::core::ptr::null_mut::<MYSQLND_RES>();
    }
    ret = (*result)
        .m
        .store_result_fetch_data
        .expect("non-null function pointer")(
        conn,
        result,
        (*result).meta,
        &raw mut (*(*result).stored_data).row_buffers,
        php_zend_type_core::value_is_nonzero(TRUE),
    );
    if PASS as ::core::ffi::c_int as ::core::ffi::c_uint == ret as ::core::ffi::c_uint {
        (*(*result).stored_data).current_row = 0 as uint64_t;
        (*(*stmt).upsert_status).affected_rows = (*(*(*stmt).result).stored_data).row_count;
        (*stmt).state = MYSQLND_STMT_USE_OR_STORE_CALLED;
    } else {
        if (*(*result).stored_data).error_info.error_no != 0 {
            (*(*(*conn).error_info).m)
                .set_client_error
                .expect("non-null function pointer")(
                (*conn).error_info,
                (*(*result).stored_data).error_info.error_no,
                &raw mut (*(*result).stored_data).error_info.sqlstate as *mut ::core::ffi::c_char,
                &raw mut (*(*result).stored_data).error_info.error as *mut ::core::ffi::c_char,
            );
        } else {
            (*(*(*conn).error_info).m)
                .reset
                .expect("non-null function pointer")((*conn).error_info);
        };
        if (*(*result).stored_data).error_info.error_no != 0 {
            (*(*(*stmt).error_info).m)
                .set_client_error
                .expect("non-null function pointer")(
                (*stmt).error_info,
                (*(*result).stored_data).error_info.error_no,
                &raw mut (*(*result).stored_data).error_info.sqlstate as *mut ::core::ffi::c_char,
                &raw mut (*(*result).stored_data).error_info.error as *mut ::core::ffi::c_char,
            );
        } else {
            (*(*(*stmt).error_info).m)
                .reset
                .expect("non-null function pointer")((*stmt).error_info);
        };
        (*(*stmt).result)
            .m
            .free_result_contents
            .expect("non-null function pointer")((*stmt).result);
        (*stmt).result = ::core::ptr::null_mut::<MYSQLND_RES>();
        (*stmt).state = MYSQLND_STMT_PREPARED;
        return ::core::ptr::null_mut::<MYSQLND_RES>();
    }
    return result;
}
unsafe extern "C" fn mysqlnd_mysqlnd_stmt_get_result_pub(s: *mut MYSQLND_STMT) -> *mut MYSQLND_RES {
    let mut stmt: *mut MYSQLND_STMT_DATA = if php_zend_type_core::ptr_is_present(s.is_null()) {
        (*s).data
    } else {
        ::core::ptr::null_mut::<MYSQLND_STMT_DATA>()
    };
    let mut conn: *mut MYSQLND_CONN_DATA = if php_zend_type_core::ptr_is_present(stmt.is_null()) {
        (*stmt).conn
    } else {
        ::core::ptr::null_mut::<MYSQLND_CONN_DATA>()
    };
    let mut result: *mut MYSQLND_RES = ::core::ptr::null_mut::<MYSQLND_RES>();
    DBG_ENTER(b"mysqlnd_stmt::get_result\0" as *const u8 as *const ::core::ffi::c_char);
    if php_zend_type_core::ptr_is_absent(stmt.is_null()) || php_zend_type_core::ptr_is_absent(conn.is_null()) || php_zend_type_core::ptr_is_absent((*stmt).result.is_null()) {
        return ::core::ptr::null_mut::<MYSQLND_RES>();
    }
    DBG_INF_FMT(
        b"stmt=%lu\0" as *const u8 as *const ::core::ffi::c_char,
        (*stmt).stmt_id,
    );
    if php_zend_type_core::value_is_zero((*stmt).field_count) {
        return ::core::ptr::null_mut::<MYSQLND_RES>();
    }
    if !mysqlnd_stmt_check_state(stmt) {
        if 2014 as ::core::ffi::c_int != 0 {
            (*(*(*stmt).error_info).m)
                .set_client_error
                .expect("non-null function pointer")(
                (*stmt).error_info,
                2014 as ::core::ffi::c_uint,
                b"HY000\0" as *const u8 as *const ::core::ffi::c_char,
                mysqlnd_out_of_sync,
            );
        } else {
            (*(*(*stmt).error_info).m)
                .reset
                .expect("non-null function pointer")((*stmt).error_info);
        };
        return ::core::ptr::null_mut::<MYSQLND_RES>();
    }
    (*(*(*stmt).error_info).m)
        .reset
        .expect("non-null function pointer")((*stmt).error_info);
    (*(*(*conn).error_info).m)
        .reset
        .expect("non-null function pointer")((*conn).error_info);
    let mut _s: enum_mysqlnd_collected_stats = STAT_BUFFERED_SETS;
    let mut _p_s: *mut MYSQLND_STATS = mysqlnd_global_stats;
    if php_zend_type_core::value_is_nonzero(mysqlnd_globals.collect_statistics as ::core::ffi::c_int)
        && php_zend_type_core::ptr_is_present(_p_s.is_null())
        && _s as size_t != (*_p_s).count
    {
        let ref mut fresh12 = *(&raw mut (*_p_s).values as *mut uint64_t).offset(_s as isize);
        *fresh12 = (*fresh12).wrapping_add(1 as uint64_t);
    }
    let mut _s_0: enum_mysqlnd_collected_stats = STAT_BUFFERED_SETS;
    let mut _p_s_0: *mut MYSQLND_STATS = (*conn).stats;
    if php_zend_type_core::value_is_nonzero(mysqlnd_globals.collect_statistics as ::core::ffi::c_int)
        && php_zend_type_core::ptr_is_present(_p_s_0.is_null())
        && _s_0 as size_t != (*_p_s_0).count
    {
        let ref mut fresh13 = *(&raw mut (*_p_s_0).values as *mut uint64_t).offset(_s_0 as isize);
        *fresh13 = (*fresh13).wrapping_add(1 as uint64_t);
    }
    if (*stmt).cursor_exists {
        if mysqlnd_stmt_send_cursor_fetch_command(
            stmt,
            -(1 as ::core::ffi::c_int) as ::core::ffi::c_uint,
        ) as ::core::ffi::c_uint
            == FAIL as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            return ::core::ptr::null_mut::<MYSQLND_RES>();
        }
    }
    result =
        (*(*conn).m).result_init.expect("non-null function pointer")((*(*stmt).result).field_count);
    if php_zend_type_core::ptr_is_absent(result.is_null()) {
        if 2008 as ::core::ffi::c_int != 0 {
            (*(*(*conn).error_info).m)
                .set_client_error
                .expect("non-null function pointer")(
                (*conn).error_info,
                2008 as ::core::ffi::c_uint,
                b"HY000\0" as *const u8 as *const ::core::ffi::c_char,
                mysqlnd_out_of_memory,
            );
        } else {
            (*(*(*conn).error_info).m)
                .reset
                .expect("non-null function pointer")((*conn).error_info);
        };
    } else {
        (*result).meta =
            (*(*(*(*stmt).result).meta).m)
                .clone_metadata
                .expect("non-null function pointer")(result, (*(*stmt).result).meta);
        if php_zend_type_core::ptr_is_absent((*result).meta.is_null()) {
            if 2008 as ::core::ffi::c_int != 0 {
                (*(*(*conn).error_info).m)
                    .set_client_error
                    .expect("non-null function pointer")(
                    (*conn).error_info,
                    2008 as ::core::ffi::c_uint,
                    b"HY000\0" as *const u8 as *const ::core::ffi::c_char,
                    mysqlnd_out_of_memory,
                );
            } else {
                (*(*(*conn).error_info).m)
                    .reset
                    .expect("non-null function pointer")((*conn).error_info);
            };
        } else if !(*result).m.store_result.expect("non-null function pointer")(result, conn, stmt)
            .is_null()
        {
            (*(*stmt).upsert_status).affected_rows = (*(*result).stored_data).row_count;
            (*stmt).state = MYSQLND_STMT_PREPARED;
            (*result).type_0 = MYSQLND_RES_PS_BUF;
            return result;
        } else {
            if (*(*conn).error_info).error_no != 0 {
                (*(*(*stmt).error_info).m)
                    .set_client_error
                    .expect("non-null function pointer")(
                    (*stmt).error_info,
                    (*(*conn).error_info).error_no,
                    &raw mut (*(*conn).error_info).sqlstate as *mut ::core::ffi::c_char,
                    &raw mut (*(*conn).error_info).error as *mut ::core::ffi::c_char,
                );
            } else {
                (*(*(*stmt).error_info).m)
                    .reset
                    .expect("non-null function pointer")((*stmt).error_info);
            };
            (*stmt).state = MYSQLND_STMT_PREPARED;
        }
    }
    if php_zend_type_core::ptr_is_present(result.is_null()) {
        (*result).m.free_result.expect("non-null function pointer")(result, php_zend_type_core::value_is_nonzero(TRUE));
    }
    return ::core::ptr::null_mut::<MYSQLND_RES>();
}
unsafe extern "C" fn mysqlnd_mysqlnd_stmt_more_results_pub(mut s: *const MYSQLND_STMT) -> bool {
    let mut stmt: *mut MYSQLND_STMT_DATA = if php_zend_type_core::ptr_is_present(s.is_null()) {
        (*s).data
    } else {
        ::core::ptr::null_mut::<MYSQLND_STMT_DATA>()
    };
    let mut conn: *mut MYSQLND_CONN_DATA = if php_zend_type_core::ptr_is_present(stmt.is_null()) {
        (*stmt).conn
    } else {
        ::core::ptr::null_mut::<MYSQLND_CONN_DATA>()
    };
    DBG_ENTER(b"mysqlnd_stmt::more_results\0" as *const u8 as *const ::core::ffi::c_char);
    return if php_zend_type_core::ptr_is_present(stmt.is_null())
        && php_zend_type_core::ptr_is_present(conn.is_null())
        && (*(*conn).m)
            .get_server_status
            .expect("non-null function pointer")(conn)
            & 8 as ::core::ffi::c_uint
            != 0
    {
        1 as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    } != 0;
}
unsafe extern "C" fn mysqlnd_mysqlnd_stmt_next_result_pub(
    mut s: *mut MYSQLND_STMT,
) -> enum_func_status {
    let mut stmt: *mut MYSQLND_STMT_DATA = if php_zend_type_core::ptr_is_present(s.is_null()) {
        (*s).data
    } else {
        ::core::ptr::null_mut::<MYSQLND_STMT_DATA>()
    };
    let mut conn: *mut MYSQLND_CONN_DATA = if php_zend_type_core::ptr_is_present(stmt.is_null()) {
        (*stmt).conn
    } else {
        ::core::ptr::null_mut::<MYSQLND_CONN_DATA>()
    };
    DBG_ENTER(b"mysqlnd_stmt::next_result\0" as *const u8 as *const ::core::ffi::c_char);
    if php_zend_type_core::ptr_is_absent(stmt.is_null()) || php_zend_type_core::ptr_is_absent(conn.is_null()) || php_zend_type_core::ptr_is_absent((*stmt).result.is_null()) {
        return FAIL;
    }
    DBG_INF_FMT(
        b"stmt=%lu\0" as *const u8 as *const ::core::ffi::c_char,
        (*stmt).stmt_id,
    );
    if (*(*conn).state.m).get.expect("non-null function pointer")(&raw mut (*conn).state)
        as ::core::ffi::c_uint
        != CONN_NEXT_RESULT_PENDING as ::core::ffi::c_int as ::core::ffi::c_uint
        || php_zend_type_core::flags_are_clear((*(*conn).upsert_status).server_status, SERVER_MORE_RESULTS_EXISTS as ::core::ffi::c_uint)
    {
        return FAIL;
    }
    DBG_INF_FMT(
        b"server_status=%u cursor=%u\0" as *const u8 as *const ::core::ffi::c_char,
        (*(*conn).upsert_status).server_status,
        (*(*conn).upsert_status).server_status & SERVER_STATUS_CURSOR_EXISTS as ::core::ffi::c_uint,
    );
    (*(*s).m)
        .free_stmt_result
        .expect("non-null function pointer")(s);
    let mut ret: enum_func_status = (*(*s).m)
        .parse_execute_response
        .expect("non-null function pointer")(
        s, MYSQLND_PARSE_EXEC_RESPONSE_IMPLICIT_NEXT_RESULT
    );
    return ret;
}
unsafe extern "C" fn mysqlnd_stmt_skip_metadata(mut s: *mut MYSQLND_STMT) -> enum_func_status {
    let mut stmt: *mut MYSQLND_STMT_DATA = if php_zend_type_core::ptr_is_present(s.is_null()) {
        (*s).data
    } else {
        ::core::ptr::null_mut::<MYSQLND_STMT_DATA>()
    };
    let mut conn: *mut MYSQLND_CONN_DATA = if php_zend_type_core::ptr_is_present(stmt.is_null()) {
        (*stmt).conn
    } else {
        ::core::ptr::null_mut::<MYSQLND_CONN_DATA>()
    };
    let mut i: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    let mut ret: enum_func_status = FAIL;
    let mut field_packet: MYSQLND_PACKET_RES_FIELD = st_mysqlnd_packet_res_field {
        header: st_mysqlnd_packet_header {
            size: 0,
            packet_no: 0,
            m: ::core::ptr::null_mut::<mysqlnd_packet_methods>(),
        },
        memory_pool: ::core::ptr::null_mut::<MYSQLND_MEMORY_POOL>(),
        metadata: ::core::ptr::null_mut::<MYSQLND_FIELD>(),
        skip_parsing: false,
        error_info: st_mysqlnd_error_info {
            error: [0; 513],
            sqlstate: [0; 6],
            error_no: 0,
            error_list: _zend_llist {
                head: ::core::ptr::null_mut::<zend_llist_element>(),
                tail: ::core::ptr::null_mut::<zend_llist_element>(),
                count: 0,
                size: 0,
                dtor: None,
                persistent: 0,
                traverse_ptr: ::core::ptr::null_mut::<zend_llist_element>(),
            },
            persistent: false,
            m: ::core::ptr::null_mut::<st_mysqlnd_error_info_methods>(),
        },
    };
    let mut pool: *mut MYSQLND_MEMORY_POOL = ::core::ptr::null_mut::<MYSQLND_MEMORY_POOL>();
    DBG_ENTER(b"mysqlnd_stmt_skip_metadata\0" as *const u8 as *const ::core::ffi::c_char);
    if php_zend_type_core::ptr_is_absent(stmt.is_null()) || php_zend_type_core::ptr_is_absent(conn.is_null()) {
        return FAIL;
    }
    pool = mysqlnd_mempool_create(mysqlnd_globals.mempool_default_size as size_t);
    if php_zend_type_core::ptr_is_absent(pool.is_null()) {
        return FAIL;
    }
    DBG_INF_FMT(
        b"stmt=%lu\0" as *const u8 as *const ::core::ffi::c_char,
        (*stmt).stmt_id,
    );
    (*(*conn).payload_decoder_factory)
        .m
        .init_result_field_packet
        .expect("non-null function pointer")(&raw mut field_packet);
    field_packet.memory_pool = pool;
    ret = PASS;
    field_packet.skip_parsing = php_zend_type_core::value_is_nonzero(TRUE);
    while i < (*stmt).param_count {
        if FAIL as ::core::ffi::c_int as ::core::ffi::c_uint
            == (*field_packet.header.m)
                .read_from_net
                .expect("non-null function pointer")(
                conn,
                &raw mut field_packet as *mut ::core::ffi::c_void,
            ) as ::core::ffi::c_uint
        {
            ret = FAIL;
            break;
        } else {
            i = i.wrapping_add(1);
        }
    }
    DBG_INF_FMT(
        b"PACKET_FREE(%p)\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut field_packet,
    );
    if (*field_packet.header.m).free_mem.is_some() {
        (*field_packet.header.m)
            .free_mem
            .expect("non-null function pointer")(
            &raw mut field_packet as *mut ::core::ffi::c_void
        );
    }
    mysqlnd_mempool_destroy(pool);
    return ret;
}
unsafe extern "C" fn mysqlnd_stmt_read_prepare_response(
    mut s: *mut MYSQLND_STMT,
) -> enum_func_status {
    let mut stmt: *mut MYSQLND_STMT_DATA = if php_zend_type_core::ptr_is_present(s.is_null()) {
        (*s).data
    } else {
        ::core::ptr::null_mut::<MYSQLND_STMT_DATA>()
    };
    let mut conn: *mut MYSQLND_CONN_DATA = if php_zend_type_core::ptr_is_present(stmt.is_null()) {
        (*stmt).conn
    } else {
        ::core::ptr::null_mut::<MYSQLND_CONN_DATA>()
    };
    let mut prepare_resp: MYSQLND_PACKET_PREPARE_RESPONSE = st_mysqlnd_packet_prepare_response {
        header: st_mysqlnd_packet_header {
            size: 0,
            packet_no: 0,
            m: ::core::ptr::null_mut::<mysqlnd_packet_methods>(),
        },
        error_code: 0,
        stmt_id: 0,
        field_count: 0,
        param_count: 0,
        warning_count: 0,
        error_info: st_mysqlnd_error_info {
            error: [0; 513],
            sqlstate: [0; 6],
            error_no: 0,
            error_list: _zend_llist {
                head: ::core::ptr::null_mut::<zend_llist_element>(),
                tail: ::core::ptr::null_mut::<zend_llist_element>(),
                count: 0,
                size: 0,
                dtor: None,
                persistent: 0,
                traverse_ptr: ::core::ptr::null_mut::<zend_llist_element>(),
            },
            persistent: false,
            m: ::core::ptr::null_mut::<st_mysqlnd_error_info_methods>(),
        },
    };
    let mut ret: enum_func_status = FAIL;
    DBG_ENTER(b"mysqlnd_stmt_read_prepare_response\0" as *const u8 as *const ::core::ffi::c_char);
    if php_zend_type_core::ptr_is_absent(stmt.is_null()) || php_zend_type_core::ptr_is_absent(conn.is_null()) {
        return FAIL;
    }
    DBG_INF_FMT(
        b"stmt=%lu\0" as *const u8 as *const ::core::ffi::c_char,
        (*stmt).stmt_id,
    );
    (*(*conn).payload_decoder_factory)
        .m
        .init_prepare_response_packet
        .expect("non-null function pointer")(&raw mut prepare_resp);
    if !(FAIL as ::core::ffi::c_int as ::core::ffi::c_uint
        == (*prepare_resp.header.m)
            .read_from_net
            .expect("non-null function pointer")(
            conn,
            &raw mut prepare_resp as *mut ::core::ffi::c_void,
        ) as ::core::ffi::c_uint)
    {
        if 0xff as ::core::ffi::c_int == prepare_resp.error_code as ::core::ffi::c_int {
            if php_zend_type_core::value_is_nonzero(prepare_resp.error_info.error_no) {
                (*(*(*stmt).error_info).m)
                    .set_client_error
                    .expect("non-null function pointer")(
                    (*stmt).error_info,
                    prepare_resp.error_info.error_no,
                    &raw mut prepare_resp.error_info.sqlstate as *mut ::core::ffi::c_char,
                    &raw mut prepare_resp.error_info.error as *mut ::core::ffi::c_char,
                );
            } else {
                (*(*(*stmt).error_info).m)
                    .reset
                    .expect("non-null function pointer")((*stmt).error_info);
            };
            if php_zend_type_core::value_is_nonzero(prepare_resp.error_info.error_no) {
                (*(*(*conn).error_info).m)
                    .set_client_error
                    .expect("non-null function pointer")(
                    (*conn).error_info,
                    prepare_resp.error_info.error_no,
                    &raw mut prepare_resp.error_info.sqlstate as *mut ::core::ffi::c_char,
                    &raw mut prepare_resp.error_info.error as *mut ::core::ffi::c_char,
                );
            } else {
                (*(*(*conn).error_info).m)
                    .reset
                    .expect("non-null function pointer")((*conn).error_info);
            };
        } else {
            ret = PASS;
            (*stmt).stmt_id = prepare_resp.stmt_id;
            (*(*conn).upsert_status).warning_count = prepare_resp.warning_count;
            (*(*stmt).upsert_status).affected_rows = 0 as uint64_t;
            (*conn).field_count = prepare_resp.field_count;
            (*stmt).field_count = (*conn).field_count;
            (*stmt).param_count = prepare_resp.param_count;
        }
    }
    DBG_INF_FMT(
        b"PACKET_FREE(%p)\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut prepare_resp,
    );
    if (*prepare_resp.header.m).free_mem.is_some() {
        (*prepare_resp.header.m)
            .free_mem
            .expect("non-null function pointer")(
            &raw mut prepare_resp as *mut ::core::ffi::c_void
        );
    }
    return ret;
}
unsafe extern "C" fn mysqlnd_stmt_prepare_read_eof(mut s: *mut MYSQLND_STMT) -> enum_func_status {
    let mut stmt: *mut MYSQLND_STMT_DATA = if php_zend_type_core::ptr_is_present(s.is_null()) {
        (*s).data
    } else {
        ::core::ptr::null_mut::<MYSQLND_STMT_DATA>()
    };
    let mut conn: *mut MYSQLND_CONN_DATA = if php_zend_type_core::ptr_is_present(stmt.is_null()) {
        (*stmt).conn
    } else {
        ::core::ptr::null_mut::<MYSQLND_CONN_DATA>()
    };
    let mut fields_eof: MYSQLND_PACKET_EOF = st_mysqlnd_packet_eof {
        header: st_mysqlnd_packet_header {
            size: 0,
            packet_no: 0,
            m: ::core::ptr::null_mut::<mysqlnd_packet_methods>(),
        },
        field_count: 0,
        warning_count: 0,
        server_status: 0,
        error: [0; 513],
        sqlstate: [0; 6],
        error_no: 0,
    };
    let mut ret: enum_func_status = FAIL;
    DBG_ENTER(b"mysqlnd_stmt_prepare_read_eof\0" as *const u8 as *const ::core::ffi::c_char);
    if php_zend_type_core::ptr_is_absent(stmt.is_null()) || php_zend_type_core::ptr_is_absent(conn.is_null()) {
        return FAIL;
    }
    DBG_INF_FMT(
        b"stmt=%lu\0" as *const u8 as *const ::core::ffi::c_char,
        (*stmt).stmt_id,
    );
    (*(*conn).payload_decoder_factory)
        .m
        .init_eof_packet
        .expect("non-null function pointer")(&raw mut fields_eof);
    ret = (*fields_eof.header.m)
        .read_from_net
        .expect("non-null function pointer")(
        conn, &raw mut fields_eof as *mut ::core::ffi::c_void
    );
    if FAIL as ::core::ffi::c_int as ::core::ffi::c_uint == ret as ::core::ffi::c_uint {
        if php_zend_type_core::ptr_is_present((*stmt).result.is_null()) {
            (*(*stmt).result)
                .m
                .free_result_contents
                .expect("non-null function pointer")((*stmt).result);
            (*(*conn).m)
                .free_reference
                .expect("non-null function pointer")(conn);
            mysqlnd_allocator
                .m_efree
                .expect("non-null function pointer")(
                (*stmt).execute_cmd_buffer.buffer as *mut ::core::ffi::c_void,
            );
            memset(
                stmt as *mut ::core::ffi::c_void,
                0 as ::core::ffi::c_int,
                ::core::mem::size_of::<MYSQLND_STMT_DATA>() as size_t,
            );
            (*stmt).state = MYSQLND_STMT_INITTED;
        }
    } else {
        (*(*stmt).upsert_status).server_status = fields_eof.server_status as ::core::ffi::c_uint;
        (*(*stmt).upsert_status).warning_count = fields_eof.warning_count as ::core::ffi::c_uint;
        (*stmt).state = MYSQLND_STMT_PREPARED;
    }
    return ret;
}
unsafe extern "C" fn mysqlnd_mysqlnd_stmt_prepare_pub(
    s: *mut MYSQLND_STMT,
    query: *const ::core::ffi::c_char,
    query_len: size_t,
) -> enum_func_status {
    let mut current_block: u64;
    let mut stmt: *mut MYSQLND_STMT_DATA = if php_zend_type_core::ptr_is_present(s.is_null()) {
        (*s).data
    } else {
        ::core::ptr::null_mut::<MYSQLND_STMT_DATA>()
    };
    let mut conn: *mut MYSQLND_CONN_DATA = if php_zend_type_core::ptr_is_present(stmt.is_null()) {
        (*stmt).conn
    } else {
        ::core::ptr::null_mut::<MYSQLND_CONN_DATA>()
    };
    DBG_ENTER(b"mysqlnd_stmt::prepare\0" as *const u8 as *const ::core::ffi::c_char);
    if php_zend_type_core::ptr_is_absent(stmt.is_null()) || php_zend_type_core::ptr_is_absent(conn.is_null()) {
        return FAIL;
    }
    DBG_INF_FMT(
        b"stmt=%lu\0" as *const u8 as *const ::core::ffi::c_char,
        (*stmt).stmt_id,
    );
    DBG_INF_FMT(
        b"query=%s\0" as *const u8 as *const ::core::ffi::c_char,
        query,
    );
    (*(*(*stmt).upsert_status).m)
        .set_affected_rows_to_error
        .expect("non-null function pointer")((*stmt).upsert_status);
    (*(*(*conn).upsert_status).m)
        .set_affected_rows_to_error
        .expect("non-null function pointer")((*conn).upsert_status);
    (*(*(*stmt).error_info).m)
        .reset
        .expect("non-null function pointer")((*stmt).error_info);
    (*(*(*conn).error_info).m)
        .reset
        .expect("non-null function pointer")((*conn).error_info);
    if (*stmt).state as ::core::ffi::c_uint
        > MYSQLND_STMT_INITTED as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        let mut s_to_prepare: *mut MYSQLND_STMT =
            (*(*conn).m).stmt_init.expect("non-null function pointer")(conn);
        if php_zend_type_core::ptr_is_absent(s_to_prepare.is_null()) {
            current_block = 10426113612851065900;
        } else {
            let mut stmt_to_prepare: *mut MYSQLND_STMT_DATA = (*s_to_prepare).data;
            let mut real_size: size_t = (::core::mem::size_of::<MYSQLND_STMT>() as size_t)
                .wrapping_add(
                    (mysqlnd_plugin_count() as size_t)
                        .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t),
                );
            let mut tmp_swap: *mut ::core::ffi::c_char = mysqlnd_allocator
                .m_emalloc
                .expect("non-null function pointer")(
                real_size
            ) as *mut ::core::ffi::c_char;
            memcpy(
                tmp_swap as *mut ::core::ffi::c_void,
                s as *const ::core::ffi::c_void,
                real_size,
            );
            memcpy(
                s as *mut ::core::ffi::c_void,
                s_to_prepare as *const ::core::ffi::c_void,
                real_size,
            );
            memcpy(
                s_to_prepare as *mut ::core::ffi::c_void,
                tmp_swap as *const ::core::ffi::c_void,
                real_size,
            );
            mysqlnd_allocator
                .m_efree
                .expect("non-null function pointer")(
                tmp_swap as *mut ::core::ffi::c_void
            );
            let mut tmp_swap_data: *mut MYSQLND_STMT_DATA = stmt_to_prepare;
            stmt_to_prepare = stmt;
            stmt = tmp_swap_data;
            (*(*s_to_prepare).m)
                .dtor
                .expect("non-null function pointer")(s_to_prepare, php_zend_type_core::value_is_nonzero(TRUE));
            current_block = 5143058163439228106;
        }
    } else {
        current_block = 5143058163439228106;
    }
    match current_block {
        5143058163439228106 => {
            let mut ret: enum_func_status = FAIL;
            let query_string: MYSQLND_CSTRING = st_mysqlnd_const_string {
                s: query,
                l: query_len,
            };
            ret = (*(*conn).command)
                .stmt_prepare
                .expect("non-null function pointer")(conn, query_string);
            if FAIL as ::core::ffi::c_int as ::core::ffi::c_uint == ret as ::core::ffi::c_uint {
                if (*(*conn).error_info).error_no != 0 {
                    (*(*(*stmt).error_info).m)
                        .set_client_error
                        .expect("non-null function pointer")(
                        (*stmt).error_info,
                        (*(*conn).error_info).error_no,
                        &raw mut (*(*conn).error_info).sqlstate as *mut ::core::ffi::c_char,
                        &raw mut (*(*conn).error_info).error as *mut ::core::ffi::c_char,
                    );
                } else {
                    (*(*(*stmt).error_info).m)
                        .reset
                        .expect("non-null function pointer")((*stmt).error_info);
                };
            } else if !(FAIL as ::core::ffi::c_int as ::core::ffi::c_uint
                == mysqlnd_stmt_read_prepare_response(s) as ::core::ffi::c_uint)
            {
                if php_zend_type_core::value_is_nonzero((*stmt).param_count) {
                    if FAIL as ::core::ffi::c_int as ::core::ffi::c_uint
                        == mysqlnd_stmt_skip_metadata(s) as ::core::ffi::c_uint
                        || FAIL as ::core::ffi::c_int as ::core::ffi::c_uint
                            == mysqlnd_stmt_prepare_read_eof(s) as ::core::ffi::c_uint
                    {
                        current_block = 10426113612851065900;
                    } else {
                        current_block = 2719512138335094285;
                    }
                } else {
                    current_block = 2719512138335094285;
                }
                match current_block {
                    10426113612851065900 => {}
                    _ => {
                        if php_zend_type_core::value_is_nonzero((*stmt).field_count) {
                            let mut result: *mut MYSQLND_RES =
                                (*(*conn).m).result_init.expect("non-null function pointer")(
                                    (*stmt).field_count,
                                );
                            if php_zend_type_core::ptr_is_absent(result.is_null()) {
                                if 2008 as ::core::ffi::c_int != 0 {
                                    (*(*(*conn).error_info).m)
                                        .set_client_error
                                        .expect("non-null function pointer")(
                                        (*conn).error_info,
                                        2008 as ::core::ffi::c_uint,
                                        b"HY000\0" as *const u8 as *const ::core::ffi::c_char,
                                        mysqlnd_out_of_memory,
                                    );
                                } else {
                                    (*(*(*conn).error_info).m)
                                        .reset
                                        .expect("non-null function pointer")(
                                        (*conn).error_info
                                    );
                                };
                                current_block = 10426113612851065900;
                            } else {
                                (*stmt).result = result;
                                (*result).conn = (*(*conn).m)
                                    .get_reference
                                    .expect("non-null function pointer")(
                                    conn
                                );
                                (*result).type_0 = MYSQLND_RES_PS_BUF;
                                if FAIL as ::core::ffi::c_int as ::core::ffi::c_uint
                                    == (*result)
                                        .m
                                        .read_result_metadata
                                        .expect("non-null function pointer")(
                                        result, conn
                                    ) as ::core::ffi::c_uint
                                    || FAIL as ::core::ffi::c_int as ::core::ffi::c_uint
                                        == mysqlnd_stmt_prepare_read_eof(s) as ::core::ffi::c_uint
                                {
                                    current_block = 10426113612851065900;
                                } else {
                                    current_block = 5494826135382683477;
                                }
                            }
                        } else {
                            current_block = 5494826135382683477;
                        }
                        match current_block {
                            10426113612851065900 => {}
                            _ => {
                                (*stmt).state = MYSQLND_STMT_PREPARED;
                                DBG_INF(b"PASS\0" as *const u8 as *const ::core::ffi::c_char);
                                return PASS;
                            }
                        }
                    }
                }
            }
        }
        _ => {}
    }
    DBG_INF(b"FAIL\0" as *const u8 as *const ::core::ffi::c_char);
    return FAIL;
}
unsafe extern "C" fn mysqlnd_stmt_execute_parse_response(
    s: *mut MYSQLND_STMT,
    mut type_0: enum_mysqlnd_parse_exec_response_type,
) -> enum_func_status {
    let mut stmt: *mut MYSQLND_STMT_DATA = if php_zend_type_core::ptr_is_present(s.is_null()) {
        (*s).data
    } else {
        ::core::ptr::null_mut::<MYSQLND_STMT_DATA>()
    };
    let mut conn: *mut MYSQLND_CONN_DATA = if php_zend_type_core::ptr_is_present(stmt.is_null()) {
        (*stmt).conn
    } else {
        ::core::ptr::null_mut::<MYSQLND_CONN_DATA>()
    };
    let mut ret: enum_func_status = PASS;
    DBG_ENTER(b"mysqlnd_stmt_execute_parse_response\0" as *const u8 as *const ::core::ffi::c_char);
    if php_zend_type_core::ptr_is_absent(stmt.is_null()) || php_zend_type_core::ptr_is_absent(conn.is_null()) {
        return FAIL;
    }
    (*(*conn).state.m).set.expect("non-null function pointer")(
        &raw mut (*conn).state,
        CONN_QUERY_SENT,
    );
    ret = (*(*conn).m)
        .query_read_result_set_header
        .expect("non-null function pointer")(conn, s);
    if ret as ::core::ffi::c_uint == FAIL as ::core::ffi::c_int as ::core::ffi::c_uint {
        if (*(*conn).error_info).error_no != 0 {
            (*(*(*stmt).error_info).m)
                .set_client_error
                .expect("non-null function pointer")(
                (*stmt).error_info,
                (*(*conn).error_info).error_no,
                &raw mut (*(*conn).error_info).sqlstate as *mut ::core::ffi::c_char,
                &raw mut (*(*conn).error_info).error as *mut ::core::ffi::c_char,
            );
        } else {
            (*(*(*stmt).error_info).m)
                .reset
                .expect("non-null function pointer")((*stmt).error_info);
        };
        (*(*(*stmt).upsert_status).m)
            .reset
            .expect("non-null function pointer")((*stmt).upsert_status);
        (*(*stmt).upsert_status).affected_rows = (*(*conn).upsert_status).affected_rows;
        (*(*conn).state.m).get.expect("non-null function pointer")(&raw mut (*conn).state)
            as ::core::ffi::c_uint
            == CONN_QUIT_SENT as ::core::ffi::c_int as ::core::ffi::c_uint;
        (*stmt).state = MYSQLND_STMT_PREPARED;
        (*stmt).send_types_to_server = 1 as ::core::ffi::c_uchar;
    } else {
        (*(*(*stmt).error_info).m)
            .reset
            .expect("non-null function pointer")((*stmt).error_info);
        (*(*(*conn).error_info).m)
            .reset
            .expect("non-null function pointer")((*conn).error_info);
        (*(*stmt).upsert_status).warning_count = (*(*conn).upsert_status).warning_count;
        (*(*stmt).upsert_status).affected_rows = (*(*conn).upsert_status).affected_rows;
        (*(*stmt).upsert_status).server_status = (*(*conn).upsert_status).server_status;
        (*(*stmt).upsert_status).last_insert_id = (*(*conn).upsert_status).last_insert_id;
        (*stmt).state = MYSQLND_STMT_EXECUTED;
        if (*conn).last_query_type as ::core::ffi::c_uint
            == QUERY_UPSERT as ::core::ffi::c_int as ::core::ffi::c_uint
            || (*conn).last_query_type as ::core::ffi::c_uint
                == QUERY_LOAD_LOCAL as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            (*stmt).field_count = (*conn).field_count;
            DBG_INF(b"PASS\0" as *const u8 as *const ::core::ffi::c_char);
            return PASS;
        }
        (*(*stmt).result).type_0 = MYSQLND_RES_PS_BUF;
        if (*(*stmt).result).conn.is_null() {
            (*(*stmt).result).conn = (*(*conn).m)
                .get_reference
                .expect("non-null function pointer")(conn);
        }
        if php_zend_type_core::ptr_is_present((*stmt).result_bind.is_null()) && (*conn).field_count != (*stmt).field_count {
            if (*conn).field_count < (*stmt).field_count {
                let mut i: ::core::ffi::c_uint = (*conn).field_count;
                while i < (*stmt).field_count {
                    zval_ptr_dtor(&raw mut (*(*stmt).result_bind.offset(i as isize)).zv);
                    i = i.wrapping_add(1);
                }
            }
            (*stmt).result_bind = mysqlnd_allocator
                .m_erealloc
                .expect("non-null function pointer")(
                (*stmt).result_bind as *mut ::core::ffi::c_void,
                ((*conn).field_count as size_t)
                    .wrapping_mul(::core::mem::size_of::<MYSQLND_RESULT_BIND>() as size_t),
            ) as *mut MYSQLND_RESULT_BIND;
            if (*conn).field_count > (*stmt).field_count {
                let mut i_0: ::core::ffi::c_uint = (*stmt).field_count;
                while i_0 < (*conn).field_count {
                    (*(*stmt).result_bind.offset(i_0 as isize)).zv.u1.type_info =
                        IS_UNDEF as uint32_t;
                    (*(*stmt).result_bind.offset(i_0 as isize)).bound = false_0 != 0;
                    i_0 = i_0.wrapping_add(1);
                }
            }
        }
        (*(*stmt).result).field_count = (*conn).field_count;
        (*stmt).field_count = (*(*stmt).result).field_count;
        if php_zend_type_core::value_is_nonzero((*stmt).field_count) {
            (*stmt).state = MYSQLND_STMT_WAITING_USE_OR_STORE;
            DBG_INF_FMT(
                b"server_status=%u cursor=%u\0" as *const u8 as *const ::core::ffi::c_char,
                (*(*stmt).upsert_status).server_status,
                (*(*stmt).upsert_status).server_status
                    & SERVER_STATUS_CURSOR_EXISTS as ::core::ffi::c_uint,
            );
            if (*stmt).flags & CURSOR_TYPE_READ_ONLY as ::core::ffi::c_int as zend_ulong != 0 {
                if php_zend_type_core::flags_any_set((*(*stmt).upsert_status).server_status, SERVER_STATUS_CURSOR_EXISTS as ::core::ffi::c_uint)
                {
                    DBG_INF(b"cursor exists\0" as *const u8 as *const ::core::ffi::c_char);
                    (*stmt).cursor_exists = php_zend_type_core::value_is_nonzero(TRUE);
                    (*(*conn).state.m).set.expect("non-null function pointer")(
                        &raw mut (*conn).state,
                        CONN_READY,
                    );
                    (*stmt).default_rset_handler =
                        (*(*s).m).use_result as mysqlnd_stmt_use_or_store_func;
                    DBG_INF(b"use_result\0" as *const u8 as *const ::core::ffi::c_char);
                } else {
                    DBG_INF(
                        b"asked for cursor but got none\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    (*stmt).default_rset_handler =
                        (*(*s).m).store_result as mysqlnd_stmt_use_or_store_func;
                    DBG_INF(b"store_result\0" as *const u8 as *const ::core::ffi::c_char);
                }
            } else {
                DBG_INF(b"no cursor\0" as *const u8 as *const ::core::ffi::c_char);
                (*stmt).default_rset_handler =
                    (*(*s).m).use_result as mysqlnd_stmt_use_or_store_func;
                DBG_INF(b"use_result\0" as *const u8 as *const ::core::ffi::c_char);
            }
        }
    }
    if php_zend_type_core::flags_any_set((*(*stmt).upsert_status).server_status, SERVER_PS_OUT_PARAMS as ::core::ffi::c_uint) {
        (*(*s).m)
            .free_stmt_content
            .expect("non-null function pointer")(s);
        DBG_INF(b"PS OUT Variable RSet, skipping\0" as *const u8 as *const ::core::ffi::c_char);
        ret = mysqlnd_stmt_execute_parse_response(
            s,
            MYSQLND_PARSE_EXEC_RESPONSE_IMPLICIT_OUT_VARIABLES,
        );
    }
    DBG_INF_FMT(
        b"server_status=%u cursor=%u\0" as *const u8 as *const ::core::ffi::c_char,
        (*(*stmt).upsert_status).server_status,
        (*(*stmt).upsert_status).server_status & SERVER_STATUS_CURSOR_EXISTS as ::core::ffi::c_uint,
    );
    if ret as ::core::ffi::c_uint == PASS as ::core::ffi::c_int as ::core::ffi::c_uint
        && (*conn).last_query_type as ::core::ffi::c_uint
            == QUERY_UPSERT as ::core::ffi::c_int as ::core::ffi::c_uint
        && (*(*stmt).upsert_status).affected_rows != 0
    {
        let mut _s: enum_mysqlnd_collected_stats = STAT_ROWS_AFFECTED_PS;
        let mut _p_s: *mut MYSQLND_STATS = mysqlnd_global_stats;
        if php_zend_type_core::value_is_nonzero(mysqlnd_globals.collect_statistics as ::core::ffi::c_int)
            && php_zend_type_core::ptr_is_present(_p_s.is_null())
            && _s as size_t != (*_p_s).count
        {
            let mut v: uint64_t = (*(*stmt).upsert_status).affected_rows;
            let ref mut fresh2 = *(&raw mut (*_p_s).values as *mut uint64_t).offset(_s as isize);
            *fresh2 = (*fresh2).wrapping_add(v);
        }
        let mut _s_0: enum_mysqlnd_collected_stats = STAT_ROWS_AFFECTED_PS;
        let mut _p_s_0: *mut MYSQLND_STATS = (*conn).stats;
        if php_zend_type_core::value_is_nonzero(mysqlnd_globals.collect_statistics as ::core::ffi::c_int)
            && php_zend_type_core::ptr_is_present(_p_s_0.is_null())
            && _s_0 as size_t != (*_p_s_0).count
        {
            let mut v_0: uint64_t = (*(*stmt).upsert_status).affected_rows;
            let ref mut fresh3 =
                *(&raw mut (*_p_s_0).values as *mut uint64_t).offset(_s_0 as isize);
            *fresh3 = (*fresh3).wrapping_add(v_0);
        }
    }
    DBG_INF(
        if ret as ::core::ffi::c_uint == PASS as ::core::ffi::c_int as ::core::ffi::c_uint {
            b"PASS\0" as *const u8 as *const ::core::ffi::c_char
        } else {
            b"FAIL\0" as *const u8 as *const ::core::ffi::c_char
        },
    );
    return ret;
}
unsafe extern "C" fn mysqlnd_mysqlnd_stmt_execute_pub(s: *mut MYSQLND_STMT) -> enum_func_status {
    DBG_ENTER(b"mysqlnd_stmt::execute\0" as *const u8 as *const ::core::ffi::c_char);
    if FAIL as ::core::ffi::c_int as ::core::ffi::c_uint
        == (*(*s).m).send_execute.expect("non-null function pointer")(
            s,
            MYSQLND_SEND_EXECUTE_IMPLICIT,
            ::core::ptr::null_mut::<zval>(),
            ::core::ptr::null_mut::<zval>(),
        ) as ::core::ffi::c_uint
        || FAIL as ::core::ffi::c_int as ::core::ffi::c_uint
            == (*(*s).m)
                .parse_execute_response
                .expect("non-null function pointer")(
                s, MYSQLND_PARSE_EXEC_RESPONSE_IMPLICIT
            ) as ::core::ffi::c_uint
    {
        return FAIL;
    }
    return PASS;
}
unsafe extern "C" fn mysqlnd_mysqlnd_stmt_send_execute_pub(
    s: *mut MYSQLND_STMT,
    type_0: enum_mysqlnd_send_execute_type,
    mut read_cb: *mut zval,
    mut err_cb: *mut zval,
) -> enum_func_status {
    let mut stmt: *mut MYSQLND_STMT_DATA = if php_zend_type_core::ptr_is_present(s.is_null()) {
        (*s).data
    } else {
        ::core::ptr::null_mut::<MYSQLND_STMT_DATA>()
    };
    let mut conn: *mut MYSQLND_CONN_DATA = if php_zend_type_core::ptr_is_present(stmt.is_null()) {
        (*stmt).conn
    } else {
        ::core::ptr::null_mut::<MYSQLND_CONN_DATA>()
    };
    let mut ret: enum_func_status = PASS;
    let mut request: *mut zend_uchar = ::core::ptr::null_mut::<zend_uchar>();
    let mut request_len: size_t = 0;
    let mut free_request: bool = false;
    DBG_ENTER(b"mysqlnd_stmt::send_execute\0" as *const u8 as *const ::core::ffi::c_char);
    if php_zend_type_core::ptr_is_absent(stmt.is_null()) || php_zend_type_core::ptr_is_absent(conn.is_null()) {
        return FAIL;
    }
    DBG_INF_FMT(
        b"stmt=%lu\0" as *const u8 as *const ::core::ffi::c_char,
        (*stmt).stmt_id,
    );
    (*(*(*stmt).upsert_status).m)
        .set_affected_rows_to_error
        .expect("non-null function pointer")((*stmt).upsert_status);
    (*(*(*conn).upsert_status).m)
        .set_affected_rows_to_error
        .expect("non-null function pointer")((*conn).upsert_status);
    if php_zend_type_core::ptr_is_present((*stmt).result.is_null())
        && (*stmt).state as ::core::ffi::c_uint
            >= MYSQLND_STMT_PREPARED as ::core::ffi::c_int as ::core::ffi::c_uint
        && php_zend_type_core::value_is_nonzero((*stmt).field_count)
    {
        (*(*s).m).flush.expect("non-null function pointer")(s);
        if php_zend_type_core::ptr_is_present((*stmt).result.is_null()) {
            (*(*stmt).result)
                .m
                .free_result_buffers
                .expect("non-null function pointer")((*stmt).result);
        }
        (*stmt).state = MYSQLND_STMT_PREPARED;
    } else if ((*stmt).state as ::core::ffi::c_uint)
        < MYSQLND_STMT_PREPARED as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if 2014 as ::core::ffi::c_int != 0 {
            (*(*(*stmt).error_info).m)
                .set_client_error
                .expect("non-null function pointer")(
                (*stmt).error_info,
                2014 as ::core::ffi::c_uint,
                b"HY000\0" as *const u8 as *const ::core::ffi::c_char,
                mysqlnd_out_of_sync,
            );
        } else {
            (*(*(*stmt).error_info).m)
                .reset
                .expect("non-null function pointer")((*stmt).error_info);
        };
        DBG_INF(b"FAIL\0" as *const u8 as *const ::core::ffi::c_char);
        return FAIL;
    }
    if php_zend_type_core::value_is_nonzero((*stmt).param_count) {
        let mut i: ::core::ffi::c_uint = 0;
        let mut not_bound: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
        if php_zend_type_core::ptr_is_absent((*stmt).param_bind.is_null()) {
            if 2031 as ::core::ffi::c_int != 0 {
                (*(*(*stmt).error_info).m)
                    .set_client_error
                    .expect("non-null function pointer")(
                    (*stmt).error_info,
                    2031 as ::core::ffi::c_uint,
                    b"HY000\0" as *const u8 as *const ::core::ffi::c_char,
                    b"No data supplied for parameters in prepared statement\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            } else {
                (*(*(*stmt).error_info).m)
                    .reset
                    .expect("non-null function pointer")((*stmt).error_info);
            };
            DBG_INF(b"FAIL\0" as *const u8 as *const ::core::ffi::c_char);
            return FAIL;
        }
        i = 0 as ::core::ffi::c_uint;
        while i < (*stmt).param_count {
            if zval_get_type(&raw mut (*(*stmt).param_bind.offset(i as isize)).zv)
                as ::core::ffi::c_int
                == IS_UNDEF
            {
                not_bound = not_bound.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        if php_zend_type_core::value_is_nonzero(not_bound) {
            let mut msg: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
            zend_spprintf(
                &raw mut msg,
                0 as size_t,
                b"No data supplied for %u parameter%s in prepared statement\0" as *const u8
                    as *const ::core::ffi::c_char,
                not_bound,
                if not_bound > 1 as ::core::ffi::c_uint {
                    b"s\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
            );
            if 2031 as ::core::ffi::c_int != 0 {
                (*(*(*stmt).error_info).m)
                    .set_client_error
                    .expect("non-null function pointer")(
                    (*stmt).error_info,
                    2031 as ::core::ffi::c_uint,
                    b"HY000\0" as *const u8 as *const ::core::ffi::c_char,
                    msg,
                );
            } else {
                (*(*(*stmt).error_info).m)
                    .reset
                    .expect("non-null function pointer")((*stmt).error_info);
            };
            if php_zend_type_core::ptr_is_present(msg.is_null()) {
                _efree(msg as *mut ::core::ffi::c_void);
            }
            DBG_INF(b"FAIL\0" as *const u8 as *const ::core::ffi::c_char);
            return FAIL;
        }
    }
    ret = (*(*s).m)
        .generate_execute_request
        .expect("non-null function pointer")(
        s,
        &raw mut request,
        &raw mut request_len,
        &raw mut free_request,
    );
    if ret as ::core::ffi::c_uint == PASS as ::core::ffi::c_int as ::core::ffi::c_uint {
        let payload: MYSQLND_CSTRING = st_mysqlnd_const_string {
            s: request as *const ::core::ffi::c_char,
            l: request_len,
        };
        ret = (*(*conn).command)
            .stmt_execute
            .expect("non-null function pointer")(conn, payload);
    } else {
        if 2000 as ::core::ffi::c_int != 0 {
            (*(*(*stmt).error_info).m)
                .set_client_error
                .expect("non-null function pointer")(
                (*stmt).error_info,
                2000 as ::core::ffi::c_uint,
                b"HY000\0" as *const u8 as *const ::core::ffi::c_char,
                b"Couldn't generate the request. Possibly OOM.\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        } else {
            (*(*(*stmt).error_info).m)
                .reset
                .expect("non-null function pointer")((*stmt).error_info);
        };
    }
    if free_request {
        mysqlnd_allocator
            .m_efree
            .expect("non-null function pointer")(request as *mut ::core::ffi::c_void);
    }
    if ret as ::core::ffi::c_uint == FAIL as ::core::ffi::c_int as ::core::ffi::c_uint {
        if (*(*conn).error_info).error_no != 0 {
            (*(*(*stmt).error_info).m)
                .set_client_error
                .expect("non-null function pointer")(
                (*stmt).error_info,
                (*(*conn).error_info).error_no,
                &raw mut (*(*conn).error_info).sqlstate as *mut ::core::ffi::c_char,
                &raw mut (*(*conn).error_info).error as *mut ::core::ffi::c_char,
            );
        } else {
            (*(*(*stmt).error_info).m)
                .reset
                .expect("non-null function pointer")((*stmt).error_info);
        };
        DBG_INF(b"FAIL\0" as *const u8 as *const ::core::ffi::c_char);
        return FAIL;
    }
    (*stmt).execute_count = (*stmt).execute_count.wrapping_add(1);
    return PASS;
}
unsafe extern "C" fn mysqlnd_mysqlnd_stmt_use_result_pub(
    mut s: *mut MYSQLND_STMT,
) -> *mut MYSQLND_RES {
    let mut stmt: *mut MYSQLND_STMT_DATA = if php_zend_type_core::ptr_is_present(s.is_null()) {
        (*s).data
    } else {
        ::core::ptr::null_mut::<MYSQLND_STMT_DATA>()
    };
    let mut conn: *mut MYSQLND_CONN_DATA = if php_zend_type_core::ptr_is_present(stmt.is_null()) {
        (*stmt).conn
    } else {
        ::core::ptr::null_mut::<MYSQLND_CONN_DATA>()
    };
    let mut result: *mut MYSQLND_RES = ::core::ptr::null_mut::<MYSQLND_RES>();
    DBG_ENTER(b"mysqlnd_stmt::use_result\0" as *const u8 as *const ::core::ffi::c_char);
    if php_zend_type_core::ptr_is_absent(stmt.is_null()) || php_zend_type_core::ptr_is_absent(conn.is_null()) || php_zend_type_core::ptr_is_absent((*stmt).result.is_null()) {
        return ::core::ptr::null_mut::<MYSQLND_RES>();
    }
    DBG_INF_FMT(
        b"stmt=%lu\0" as *const u8 as *const ::core::ffi::c_char,
        (*stmt).stmt_id,
    );
    if php_zend_type_core::value_is_zero((*stmt).field_count) || !mysqlnd_stmt_check_state(stmt) {
        if 2014 as ::core::ffi::c_int != 0 {
            (*(*(*conn).error_info).m)
                .set_client_error
                .expect("non-null function pointer")(
                (*conn).error_info,
                2014 as ::core::ffi::c_uint,
                b"HY000\0" as *const u8 as *const ::core::ffi::c_char,
                mysqlnd_out_of_sync,
            );
        } else {
            (*(*(*conn).error_info).m)
                .reset
                .expect("non-null function pointer")((*conn).error_info);
        };
        DBG_ERR(b"command out of sync\0" as *const u8 as *const ::core::ffi::c_char);
        return ::core::ptr::null_mut::<MYSQLND_RES>();
    }
    (*(*(*stmt).error_info).m)
        .reset
        .expect("non-null function pointer")((*stmt).error_info);
    let mut _s: enum_mysqlnd_collected_stats = STAT_PS_UNBUFFERED_SETS;
    let mut _p_s: *mut MYSQLND_STATS = mysqlnd_global_stats;
    if php_zend_type_core::value_is_nonzero(mysqlnd_globals.collect_statistics as ::core::ffi::c_int)
        && php_zend_type_core::ptr_is_present(_p_s.is_null())
        && _s as size_t != (*_p_s).count
    {
        let ref mut fresh16 = *(&raw mut (*_p_s).values as *mut uint64_t).offset(_s as isize);
        *fresh16 = (*fresh16).wrapping_add(1 as uint64_t);
    }
    let mut _s_0: enum_mysqlnd_collected_stats = STAT_PS_UNBUFFERED_SETS;
    let mut _p_s_0: *mut MYSQLND_STATS = (*conn).stats;
    if php_zend_type_core::value_is_nonzero(mysqlnd_globals.collect_statistics as ::core::ffi::c_int)
        && php_zend_type_core::ptr_is_present(_p_s_0.is_null())
        && _s_0 as size_t != (*_p_s_0).count
    {
        let ref mut fresh17 = *(&raw mut (*_p_s_0).values as *mut uint64_t).offset(_s_0 as isize);
        *fresh17 = (*fresh17).wrapping_add(1 as uint64_t);
    }
    result = (*stmt).result;
    (*result).m.use_result.expect("non-null function pointer")((*stmt).result, stmt);
    if (*stmt).cursor_exists {
        (*(*result).unbuf).m.fetch_row = Some(
            mysqlnd_fetch_stmt_row_cursor
                as unsafe extern "C" fn(
                    *mut MYSQLND_RES,
                    *mut *mut zval,
                    ::core::ffi::c_uint,
                    *mut bool,
                ) -> enum_func_status,
        ) as mysqlnd_fetch_row_func;
    }
    (*stmt).state = MYSQLND_STMT_USE_OR_STORE_CALLED;
    DBG_INF_FMT(b"%p\0" as *const u8 as *const ::core::ffi::c_char, result);
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn mysqlnd_fetch_stmt_row_cursor(
    mut result: *mut MYSQLND_RES,
    mut row_ptr: *mut *mut zval,
    flags: ::core::ffi::c_uint,
    mut fetched_anything: *mut bool,
) -> enum_func_status {
    let mut ret: enum_func_status = PASS;
    let mut stmt: *mut MYSQLND_STMT_DATA = (*(*result).unbuf).stmt;
    let mut conn: *mut MYSQLND_CONN_DATA = (*stmt).conn;
    let mut row_packet: *mut MYSQLND_PACKET_ROW = ::core::ptr::null_mut::<MYSQLND_PACKET_ROW>();
    let mut checkpoint: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
    DBG_ENTER(b"mysqlnd_fetch_stmt_row_cursor\0" as *const u8 as *const ::core::ffi::c_char);
    if php_zend_type_core::ptr_is_absent((*stmt).conn.is_null()) || php_zend_type_core::ptr_is_absent((*result).conn.is_null()) {
        DBG_ERR(b"no statement\0" as *const u8 as *const ::core::ffi::c_char);
        return FAIL;
    }
    DBG_INF_FMT(
        b"stmt=%lu flags=%u\0" as *const u8 as *const ::core::ffi::c_char,
        (*stmt).stmt_id,
        flags,
    );
    if ((*stmt).state as ::core::ffi::c_uint)
        < MYSQLND_STMT_USER_FETCHING as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if 2014 as ::core::ffi::c_int != 0 {
            (*(*(*conn).error_info).m)
                .set_client_error
                .expect("non-null function pointer")(
                (*conn).error_info,
                2014 as ::core::ffi::c_uint,
                b"HY000\0" as *const u8 as *const ::core::ffi::c_char,
                mysqlnd_out_of_sync,
            );
        } else {
            (*(*(*conn).error_info).m)
                .reset
                .expect("non-null function pointer")((*conn).error_info);
        };
        DBG_ERR(b"command out of sync\0" as *const u8 as *const ::core::ffi::c_char);
        return FAIL;
    }
    row_packet = (*(*result).unbuf).row_packet as *mut MYSQLND_PACKET_ROW;
    if php_zend_type_core::ptr_is_absent(row_packet.is_null()) {
        return FAIL;
    }
    (*(*(*stmt).error_info).m)
        .reset
        .expect("non-null function pointer")((*stmt).error_info);
    (*(*(*conn).error_info).m)
        .reset
        .expect("non-null function pointer")((*conn).error_info);
    if mysqlnd_stmt_send_cursor_fetch_command(stmt, 1 as ::core::ffi::c_uint) as ::core::ffi::c_uint
        == FAIL as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return FAIL;
    }
    checkpoint = (*(*result).memory_pool).checkpoint;
    mysqlnd_mempool_save_state((*result).memory_pool);
    (*(*(*stmt).upsert_status).m)
        .reset
        .expect("non-null function pointer")((*stmt).upsert_status);
    ret = (*(*row_packet).header.m)
        .read_from_net
        .expect("non-null function pointer")(conn, row_packet as *mut ::core::ffi::c_void);
    if PASS as ::core::ffi::c_int as ::core::ffi::c_uint == ret as ::core::ffi::c_uint
        && !(*row_packet).eof
    {
        if php_zend_type_core::ptr_is_present(row_ptr.is_null()) {
            (*(*result).unbuf).last_row_buffer = (*row_packet).row_buffer;
            (*row_packet).row_buffer.ptr = NULL;
            *row_ptr = (*result).row_data;
            if PASS as ::core::ffi::c_int as ::core::ffi::c_uint
                != (*(*result).unbuf)
                    .m
                    .row_decoder
                    .expect("non-null function pointer")(
                    &raw mut (*(*result).unbuf).last_row_buffer,
                    (*result).row_data,
                    (*row_packet).field_count as ::core::ffi::c_uint,
                    (*row_packet).fields_metadata,
                    (*(*conn).options).int_and_float_native,
                    (*conn).stats,
                ) as ::core::ffi::c_uint
            {
                mysqlnd_mempool_restore_state((*result).memory_pool);
                (*(*result).memory_pool).checkpoint = checkpoint;
                return FAIL;
            }
        } else {
            DBG_INF(b"skipping extraction\0" as *const u8 as *const ::core::ffi::c_char);
            (*row_packet).row_buffer.ptr = NULL;
        }
        ret = (*(*row_packet).header.m)
            .read_from_net
            .expect("non-null function pointer")(
            conn, row_packet as *mut ::core::ffi::c_void
        );
        let mut _s: enum_mysqlnd_collected_stats = STAT_ROWS_FETCHED_FROM_CLIENT_PS_CURSOR;
        let mut _p_s: *mut MYSQLND_STATS = mysqlnd_global_stats;
        if php_zend_type_core::value_is_nonzero(mysqlnd_globals.collect_statistics as ::core::ffi::c_int)
            && php_zend_type_core::ptr_is_present(_p_s.is_null())
            && _s as size_t != (*_p_s).count
        {
            let ref mut fresh0 = *(&raw mut (*_p_s).values as *mut uint64_t).offset(_s as isize);
            *fresh0 = (*fresh0).wrapping_add(1 as uint64_t);
        }
        let mut _s_0: enum_mysqlnd_collected_stats = STAT_ROWS_FETCHED_FROM_CLIENT_PS_CURSOR;
        let mut _p_s_0: *mut MYSQLND_STATS = (*conn).stats;
        if php_zend_type_core::value_is_nonzero(mysqlnd_globals.collect_statistics as ::core::ffi::c_int)
            && php_zend_type_core::ptr_is_present(_p_s_0.is_null())
            && _s_0 as size_t != (*_p_s_0).count
        {
            let ref mut fresh1 =
                *(&raw mut (*_p_s_0).values as *mut uint64_t).offset(_s_0 as isize);
            *fresh1 = (*fresh1).wrapping_add(1 as uint64_t);
        }
        (*(*result).unbuf).row_count = (*(*result).unbuf).row_count.wrapping_add(1);
        *fetched_anything = php_zend_type_core::value_is_nonzero(TRUE);
    } else {
        *fetched_anything = php_zend_type_core::value_is_nonzero(FALSE);
        (*(*stmt).upsert_status).warning_count = (*row_packet).warning_count as ::core::ffi::c_uint;
        (*(*conn).upsert_status).warning_count = (*row_packet).warning_count as ::core::ffi::c_uint;
        (*(*stmt).upsert_status).server_status = (*row_packet).server_status as ::core::ffi::c_uint;
        (*(*conn).upsert_status).server_status = (*row_packet).server_status as ::core::ffi::c_uint;
        (*(*result).unbuf).eof_reached = (*row_packet).eof;
    }
    (*(*stmt).upsert_status).warning_count = (*row_packet).warning_count as ::core::ffi::c_uint;
    (*(*conn).upsert_status).warning_count = (*row_packet).warning_count as ::core::ffi::c_uint;
    (*(*stmt).upsert_status).server_status = (*row_packet).server_status as ::core::ffi::c_uint;
    (*(*conn).upsert_status).server_status = (*row_packet).server_status as ::core::ffi::c_uint;
    mysqlnd_mempool_restore_state((*result).memory_pool);
    (*(*result).memory_pool).checkpoint = checkpoint;
    DBG_INF_FMT(
        b"ret=%s fetched=%u server_status=%u warnings=%u eof=%u\0" as *const u8
            as *const ::core::ffi::c_char,
        if ret as ::core::ffi::c_uint == PASS as ::core::ffi::c_int as ::core::ffi::c_uint {
            b"PASS\0" as *const u8 as *const ::core::ffi::c_char
        } else {
            b"FAIL\0" as *const u8 as *const ::core::ffi::c_char
        },
        *fetched_anything as ::core::ffi::c_int,
        (*row_packet).server_status as ::core::ffi::c_int,
        (*row_packet).warning_count as ::core::ffi::c_int,
        (*(*result).unbuf).eof_reached as ::core::ffi::c_int,
    );
    return ret;
}
unsafe extern "C" fn mysqlnd_mysqlnd_stmt_fetch_pub(
    s: *mut MYSQLND_STMT,
    fetched_anything: *mut bool,
) -> enum_func_status {
    let mut stmt: *mut MYSQLND_STMT_DATA = if php_zend_type_core::ptr_is_present(s.is_null()) {
        (*s).data
    } else {
        ::core::ptr::null_mut::<MYSQLND_STMT_DATA>()
    };
    let mut conn: *mut MYSQLND_CONN_DATA = if php_zend_type_core::ptr_is_present(stmt.is_null()) {
        (*stmt).conn
    } else {
        ::core::ptr::null_mut::<MYSQLND_CONN_DATA>()
    };
    let mut ret: enum_func_status = PASS;
    DBG_ENTER(b"mysqlnd_stmt::fetch\0" as *const u8 as *const ::core::ffi::c_char);
    if php_zend_type_core::ptr_is_absent(stmt.is_null()) || php_zend_type_core::ptr_is_absent((*stmt).conn.is_null()) {
        return FAIL;
    }
    DBG_INF_FMT(
        b"stmt=%lu\0" as *const u8 as *const ::core::ffi::c_char,
        (*stmt).stmt_id,
    );
    if php_zend_type_core::ptr_is_absent((*stmt).result.is_null())
        || ((*stmt).state as ::core::ffi::c_uint)
            < MYSQLND_STMT_WAITING_USE_OR_STORE as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if 2014 as ::core::ffi::c_int != 0 {
            (*(*(*stmt).error_info).m)
                .set_client_error
                .expect("non-null function pointer")(
                (*stmt).error_info,
                2014 as ::core::ffi::c_uint,
                b"HY000\0" as *const u8 as *const ::core::ffi::c_char,
                mysqlnd_out_of_sync,
            );
        } else {
            (*(*(*stmt).error_info).m)
                .reset
                .expect("non-null function pointer")((*stmt).error_info);
        };
        DBG_ERR(b"command out of sync\0" as *const u8 as *const ::core::ffi::c_char);
        return FAIL;
    } else if (*stmt).state as ::core::ffi::c_uint
        == MYSQLND_STMT_WAITING_USE_OR_STORE as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        (*stmt)
            .default_rset_handler
            .expect("non-null function pointer")(s);
    }
    (*stmt).state = MYSQLND_STMT_USER_FETCHING;
    (*(*(*stmt).error_info).m)
        .reset
        .expect("non-null function pointer")((*stmt).error_info);
    (*(*(*conn).error_info).m)
        .reset
        .expect("non-null function pointer")((*conn).error_info);
    if php_zend_type_core::ptr_is_present((*stmt).result_bind.is_null()) {
        let mut row_data: *mut zval = ::core::ptr::null_mut::<zval>();
        ret = (*(*stmt).result)
            .m
            .fetch_row
            .expect("non-null function pointer")(
            (*stmt).result,
            &raw mut row_data,
            0 as ::core::ffi::c_uint,
            fetched_anything,
        );
        if ret as ::core::ffi::c_uint == PASS as ::core::ffi::c_int as ::core::ffi::c_uint
            && php_zend_type_core::value_is_nonzero(*fetched_anything as ::core::ffi::c_int)
        {
            let mut field_count: ::core::ffi::c_uint = (*(*stmt).result).field_count;
            let mut i: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
            while i < field_count {
                let mut resultzv: *mut zval = &raw mut (*(*stmt).result_bind.offset(i as isize)).zv;
                if (*(*stmt).result_bind.offset(i as isize)).bound as ::core::ffi::c_int == TRUE {
                    DBG_INF_FMT(
                        b"i=%u type=%u\0" as *const u8 as *const ::core::ffi::c_char,
                        i,
                        zval_get_type(row_data.offset(i as isize) as *mut zval)
                            as ::core::ffi::c_int,
                    );
                    let mut current_block_26: u64;
                    let mut _zv: *mut zval = resultzv;
                    if 0 as ::core::ffi::c_int != 0
                        || (zval_get_type(_zv) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
                            as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                    {
                        let mut ref_0: *mut zend_reference = (*_zv).value.ref_0;
                        if php_zend_type_core::ptr_is_present((*ref_0).sources.ptr.is_null()) as ::core::ffi::c_int
                            as ::core::ffi::c_long
                            != 0
                        {
                            zend_try_assign_typed_ref_zval_ex(
                                ref_0,
                                row_data.offset(i as isize) as *mut zval,
                                0 as ::core::ffi::c_int != 0,
                            );
                            current_block_26 = 15897653523371991391;
                        } else {
                            _zv = &raw mut (*ref_0).val as *mut zval;
                            current_block_26 = 11298138898191919651;
                        }
                    } else {
                        current_block_26 = 11298138898191919651;
                    }
                    match current_block_26 {
                        11298138898191919651 => {
                            zval_ptr_safe_dtor(_zv as *mut zval);
                            let mut _z1: *mut zval = _zv;
                            let mut _z2: *const zval = row_data.offset(i as isize) as *mut zval;
                            let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
                            let mut _t: uint32_t = (*_z2).u1.type_info;
                            (*_z1).value.counted = _gc;
                            (*_z1).u1.type_info = _t;
                        }
                        _ => {}
                    }
                } else {
                    zval_ptr_dtor_nogc(row_data.offset(i as isize) as *mut zval);
                }
                i = i.wrapping_add(1);
            }
        }
    } else {
        ret = (*(*stmt).result)
            .m
            .fetch_row
            .expect("non-null function pointer")(
            (*stmt).result,
            ::core::ptr::null_mut::<*mut zval>(),
            0 as ::core::ffi::c_uint,
            fetched_anything,
        );
    }
    return ret;
}
unsafe extern "C" fn mysqlnd_mysqlnd_stmt_reset_pub(s: *mut MYSQLND_STMT) -> enum_func_status {
    let mut ret: enum_func_status = PASS;
    let mut stmt: *mut MYSQLND_STMT_DATA = if php_zend_type_core::ptr_is_present(s.is_null()) {
        (*s).data
    } else {
        ::core::ptr::null_mut::<MYSQLND_STMT_DATA>()
    };
    let mut conn: *mut MYSQLND_CONN_DATA = if php_zend_type_core::ptr_is_present(stmt.is_null()) {
        (*stmt).conn
    } else {
        ::core::ptr::null_mut::<MYSQLND_CONN_DATA>()
    };
    DBG_ENTER(b"mysqlnd_stmt::reset\0" as *const u8 as *const ::core::ffi::c_char);
    if php_zend_type_core::ptr_is_absent(stmt.is_null()) || php_zend_type_core::ptr_is_absent(conn.is_null()) {
        return FAIL;
    }
    DBG_INF_FMT(
        b"stmt=%lu\0" as *const u8 as *const ::core::ffi::c_char,
        (*stmt).stmt_id,
    );
    (*(*(*stmt).error_info).m)
        .reset
        .expect("non-null function pointer")((*stmt).error_info);
    (*(*(*conn).error_info).m)
        .reset
        .expect("non-null function pointer")((*conn).error_info);
    if php_zend_type_core::value_is_nonzero((*stmt).stmt_id) {
        let mut conn_0: *mut MYSQLND_CONN_DATA = (*stmt).conn;
        if php_zend_type_core::ptr_is_present((*stmt).param_bind.is_null()) {
            let mut i: ::core::ffi::c_uint = 0;
            DBG_INF(b"resetting long data\0" as *const u8 as *const ::core::ffi::c_char);
            i = 0 as ::core::ffi::c_uint;
            while i < (*stmt).param_count {
                if (*(*stmt).param_bind.offset(i as isize)).flags as ::core::ffi::c_uint
                    & MYSQLND_PARAM_BIND_BLOB_USED as ::core::ffi::c_int as ::core::ffi::c_uint
                    != 0
                {
                    let ref mut fresh11 = (*(*stmt).param_bind.offset(i as isize)).flags;
                    *fresh11 = ::core::mem::transmute::<::core::ffi::c_uint, enum_param_bind_flags>(
                        *fresh11 as ::core::ffi::c_uint
                            & !(MYSQLND_PARAM_BIND_BLOB_USED as ::core::ffi::c_int)
                                as ::core::ffi::c_uint,
                    );
                }
                i = i.wrapping_add(1);
            }
        }
        (*(*s).m).flush.expect("non-null function pointer")(s);
        if (*(*conn_0).state.m).get.expect("non-null function pointer")(&raw mut (*conn_0).state)
            as ::core::ffi::c_uint
            == CONN_READY as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            let mut stmt_id: size_t = (*stmt).stmt_id as size_t;
            ret = (*(*(*stmt).conn).command)
                .stmt_reset
                .expect("non-null function pointer")(
                (*stmt).conn, stmt_id as zend_ulong
            );
            if ret as ::core::ffi::c_uint == FAIL as ::core::ffi::c_int as ::core::ffi::c_uint {
                if (*(*conn_0).error_info).error_no != 0 {
                    (*(*(*stmt).error_info).m)
                        .set_client_error
                        .expect("non-null function pointer")(
                        (*stmt).error_info,
                        (*(*conn_0).error_info).error_no,
                        &raw mut (*(*conn_0).error_info).sqlstate as *mut ::core::ffi::c_char,
                        &raw mut (*(*conn_0).error_info).error as *mut ::core::ffi::c_char,
                    );
                } else {
                    (*(*(*stmt).error_info).m)
                        .reset
                        .expect("non-null function pointer")((*stmt).error_info);
                };
            }
        }
        *(*stmt).upsert_status = *(*conn_0).upsert_status;
    }
    DBG_INF(
        if ret as ::core::ffi::c_uint == PASS as ::core::ffi::c_int as ::core::ffi::c_uint {
            b"PASS\0" as *const u8 as *const ::core::ffi::c_char
        } else {
            b"FAIL\0" as *const u8 as *const ::core::ffi::c_char
        },
    );
    return ret;
}
unsafe extern "C" fn mysqlnd_mysqlnd_stmt_flush_pub(s: *mut MYSQLND_STMT) -> enum_func_status {
    let mut ret: enum_func_status = PASS;
    let mut stmt: *mut MYSQLND_STMT_DATA = if php_zend_type_core::ptr_is_present(s.is_null()) {
        (*s).data
    } else {
        ::core::ptr::null_mut::<MYSQLND_STMT_DATA>()
    };
    let mut conn: *mut MYSQLND_CONN_DATA = if php_zend_type_core::ptr_is_present(stmt.is_null()) {
        (*stmt).conn
    } else {
        ::core::ptr::null_mut::<MYSQLND_CONN_DATA>()
    };
    DBG_ENTER(b"mysqlnd_stmt::flush\0" as *const u8 as *const ::core::ffi::c_char);
    if php_zend_type_core::ptr_is_absent(stmt.is_null()) || php_zend_type_core::ptr_is_absent(conn.is_null()) {
        return FAIL;
    }
    DBG_INF_FMT(
        b"stmt=%lu\0" as *const u8 as *const ::core::ffi::c_char,
        (*stmt).stmt_id,
    );
    if php_zend_type_core::value_is_nonzero((*stmt).stmt_id) {
        loop {
            if (*stmt).state as ::core::ffi::c_uint
                == MYSQLND_STMT_WAITING_USE_OR_STORE as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                DBG_INF(b"fetching result set header\0" as *const u8 as *const ::core::ffi::c_char);
                (*stmt)
                    .default_rset_handler
                    .expect("non-null function pointer")(s);
                (*stmt).state = MYSQLND_STMT_USER_FETCHING;
            }
            if php_zend_type_core::ptr_is_present((*stmt).result.is_null()) {
                DBG_INF(b"skipping result\0" as *const u8 as *const ::core::ffi::c_char);
                (*(*stmt).result)
                    .m
                    .skip_result
                    .expect("non-null function pointer")((*stmt).result);
            }
            if !((*(*s).m).more_results.expect("non-null function pointer")(s)
                as ::core::ffi::c_int
                != 0
                && (*(*s).m).next_result.expect("non-null function pointer")(s)
                    as ::core::ffi::c_uint
                    == PASS as ::core::ffi::c_int as ::core::ffi::c_uint)
            {
                break;
            }
        }
    }
    DBG_INF(
        if ret as ::core::ffi::c_uint == PASS as ::core::ffi::c_int as ::core::ffi::c_uint {
            b"PASS\0" as *const u8 as *const ::core::ffi::c_char
        } else {
            b"FAIL\0" as *const u8 as *const ::core::ffi::c_char
        },
    );
    return ret;
}
unsafe extern "C" fn mysqlnd_mysqlnd_stmt_send_long_data_pub(
    s: *mut MYSQLND_STMT,
    mut param_no: ::core::ffi::c_uint,
    data: *const ::core::ffi::c_char,
    mut data_length: zend_ulong,
) -> enum_func_status {
    let mut ret: enum_func_status = FAIL;
    let mut stmt: *mut MYSQLND_STMT_DATA = if php_zend_type_core::ptr_is_present(s.is_null()) {
        (*s).data
    } else {
        ::core::ptr::null_mut::<MYSQLND_STMT_DATA>()
    };
    let mut conn: *mut MYSQLND_CONN_DATA = if php_zend_type_core::ptr_is_present(stmt.is_null()) {
        (*stmt).conn
    } else {
        ::core::ptr::null_mut::<MYSQLND_CONN_DATA>()
    };
    let mut cmd_buf: *mut zend_uchar = ::core::ptr::null_mut::<zend_uchar>();
    DBG_ENTER(b"mysqlnd_stmt::send_long_data\0" as *const u8 as *const ::core::ffi::c_char);
    if php_zend_type_core::ptr_is_absent(stmt.is_null()) || php_zend_type_core::ptr_is_absent(conn.is_null()) {
        return FAIL;
    }
    DBG_INF_FMT(
        b"stmt=%lu param_no=%u data_len=%lu\0" as *const u8 as *const ::core::ffi::c_char,
        (*stmt).stmt_id,
        param_no,
        data_length,
    );
    (*(*(*stmt).error_info).m)
        .reset
        .expect("non-null function pointer")((*stmt).error_info);
    (*(*(*conn).error_info).m)
        .reset
        .expect("non-null function pointer")((*conn).error_info);
    if ((*stmt).state as ::core::ffi::c_uint)
        < MYSQLND_STMT_PREPARED as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if 2030 as ::core::ffi::c_int != 0 {
            (*(*(*stmt).error_info).m)
                .set_client_error
                .expect("non-null function pointer")(
                (*stmt).error_info,
                2030 as ::core::ffi::c_uint,
                b"HY000\0" as *const u8 as *const ::core::ffi::c_char,
                mysqlnd_stmt_not_prepared,
            );
        } else {
            (*(*(*stmt).error_info).m)
                .reset
                .expect("non-null function pointer")((*stmt).error_info);
        };
        DBG_ERR(b"not prepared\0" as *const u8 as *const ::core::ffi::c_char);
        return FAIL;
    }
    if php_zend_type_core::ptr_is_absent((*stmt).param_bind.is_null()) {
        if 2014 as ::core::ffi::c_int != 0 {
            (*(*(*stmt).error_info).m)
                .set_client_error
                .expect("non-null function pointer")(
                (*stmt).error_info,
                2014 as ::core::ffi::c_uint,
                b"HY000\0" as *const u8 as *const ::core::ffi::c_char,
                mysqlnd_out_of_sync,
            );
        } else {
            (*(*(*stmt).error_info).m)
                .reset
                .expect("non-null function pointer")((*stmt).error_info);
        };
        DBG_ERR(b"command out of sync\0" as *const u8 as *const ::core::ffi::c_char);
        return FAIL;
    }
    if param_no >= (*stmt).param_count {
        if 2034 as ::core::ffi::c_int != 0 {
            (*(*(*stmt).error_info).m)
                .set_client_error
                .expect("non-null function pointer")(
                (*stmt).error_info,
                2034 as ::core::ffi::c_uint,
                b"HY000\0" as *const u8 as *const ::core::ffi::c_char,
                b"Invalid parameter number\0" as *const u8 as *const ::core::ffi::c_char,
            );
        } else {
            (*(*(*stmt).error_info).m)
                .reset
                .expect("non-null function pointer")((*stmt).error_info);
        };
        DBG_ERR(b"invalid param_no\0" as *const u8 as *const ::core::ffi::c_char);
        return FAIL;
    }
    if (*(*stmt).param_bind.offset(param_no as isize)).type_0 as ::core::ffi::c_int
        != MYSQL_TYPE_LONG_BLOB as ::core::ffi::c_int
    {
        if 2035 as ::core::ffi::c_int != 0 {
            (*(*(*stmt).error_info).m)
                .set_client_error
                .expect("non-null function pointer")(
                (*stmt).error_info,
                2035 as ::core::ffi::c_uint,
                b"HY000\0" as *const u8 as *const ::core::ffi::c_char,
                mysqlnd_not_bound_as_blob,
            );
        } else {
            (*(*(*stmt).error_info).m)
                .reset
                .expect("non-null function pointer")((*stmt).error_info);
        };
        DBG_ERR(b"param_no is not of a blob type\0" as *const u8 as *const ::core::ffi::c_char);
        return FAIL;
    }
    if (*(*conn).state.m).get.expect("non-null function pointer")(&raw mut (*conn).state)
        as ::core::ffi::c_uint
        == CONN_READY as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        let packet_len: size_t = ((MYSQLND_STMT_ID_LENGTH + 2 as ::core::ffi::c_int) as size_t)
            .wrapping_add(data_length as size_t);
        cmd_buf = mysqlnd_allocator
            .m_emalloc
            .expect("non-null function pointer")(packet_len) as *mut zend_uchar;
        if php_zend_type_core::ptr_is_present(cmd_buf.is_null()) {
            let ref mut fresh4 = (*(*stmt).param_bind.offset(param_no as isize)).flags;
            *fresh4 = ::core::mem::transmute::<::core::ffi::c_uint, enum_param_bind_flags>(
                *fresh4 as ::core::ffi::c_uint
                    | MYSQLND_PARAM_BIND_BLOB_USED as ::core::ffi::c_int as ::core::ffi::c_uint,
            );
            *(cmd_buf as *mut ::core::ffi::c_char) = (*stmt).stmt_id as ::core::ffi::c_char;
            *(cmd_buf as *mut ::core::ffi::c_char).offset(1 as ::core::ffi::c_int as isize) =
                ((*stmt).stmt_id >> 8 as ::core::ffi::c_int) as ::core::ffi::c_char;
            *(cmd_buf as *mut ::core::ffi::c_char).offset(2 as ::core::ffi::c_int as isize) =
                ((*stmt).stmt_id >> 16 as ::core::ffi::c_int) as ::core::ffi::c_char;
            *(cmd_buf as *mut ::core::ffi::c_char).offset(3 as ::core::ffi::c_int as isize) =
                ((*stmt).stmt_id >> 24 as ::core::ffi::c_int) as ::core::ffi::c_char;
            let mut def_temp: uint32_t = param_no as uint32_t;
            *cmd_buf.offset(4 as ::core::ffi::c_int as isize) = def_temp as zend_uchar;
            *cmd_buf
                .offset(4 as ::core::ffi::c_int as isize)
                .offset(1 as ::core::ffi::c_int as isize) =
                (def_temp >> 8 as ::core::ffi::c_int) as zend_uchar;
            memcpy(
                cmd_buf
                    .offset(MYSQLND_STMT_ID_LENGTH as isize)
                    .offset(2 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_void,
                data as *const ::core::ffi::c_void,
                data_length as size_t,
            );
            let payload: MYSQLND_CSTRING = st_mysqlnd_const_string {
                s: cmd_buf as *const ::core::ffi::c_char,
                l: packet_len,
            };
            ret = (*(*conn).command)
                .stmt_send_long_data
                .expect("non-null function pointer")(conn, payload);
            if ret as ::core::ffi::c_uint == FAIL as ::core::ffi::c_int as ::core::ffi::c_uint {
                if (*(*conn).error_info).error_no != 0 {
                    (*(*(*stmt).error_info).m)
                        .set_client_error
                        .expect("non-null function pointer")(
                        (*stmt).error_info,
                        (*(*conn).error_info).error_no,
                        &raw mut (*(*conn).error_info).sqlstate as *mut ::core::ffi::c_char,
                        &raw mut (*(*conn).error_info).error as *mut ::core::ffi::c_char,
                    );
                } else {
                    (*(*(*stmt).error_info).m)
                        .reset
                        .expect("non-null function pointer")((*stmt).error_info);
                };
            }
            mysqlnd_allocator
                .m_efree
                .expect("non-null function pointer")(
                cmd_buf as *mut ::core::ffi::c_void
            );
        } else {
            ret = FAIL;
            if 2008 as ::core::ffi::c_int != 0 {
                (*(*(*stmt).error_info).m)
                    .set_client_error
                    .expect("non-null function pointer")(
                    (*stmt).error_info,
                    2008 as ::core::ffi::c_uint,
                    b"HY000\0" as *const u8 as *const ::core::ffi::c_char,
                    mysqlnd_out_of_memory,
                );
            } else {
                (*(*(*stmt).error_info).m)
                    .reset
                    .expect("non-null function pointer")((*stmt).error_info);
            };
            if 2008 as ::core::ffi::c_int != 0 {
                (*(*(*conn).error_info).m)
                    .set_client_error
                    .expect("non-null function pointer")(
                    (*conn).error_info,
                    2008 as ::core::ffi::c_uint,
                    b"HY000\0" as *const u8 as *const ::core::ffi::c_char,
                    mysqlnd_out_of_memory,
                );
            } else {
                (*(*(*conn).error_info).m)
                    .reset
                    .expect("non-null function pointer")((*conn).error_info);
            };
        }
    }
    DBG_INF(
        if ret as ::core::ffi::c_uint == PASS as ::core::ffi::c_int as ::core::ffi::c_uint {
            b"PASS\0" as *const u8 as *const ::core::ffi::c_char
        } else {
            b"FAIL\0" as *const u8 as *const ::core::ffi::c_char
        },
    );
    return ret;
}
unsafe extern "C" fn mysqlnd_mysqlnd_stmt_bind_parameters_pub(
    s: *mut MYSQLND_STMT,
    param_bind: *mut MYSQLND_PARAM_BIND,
) -> enum_func_status {
    let mut stmt: *mut MYSQLND_STMT_DATA = if php_zend_type_core::ptr_is_present(s.is_null()) {
        (*s).data
    } else {
        ::core::ptr::null_mut::<MYSQLND_STMT_DATA>()
    };
    let mut conn: *mut MYSQLND_CONN_DATA = if php_zend_type_core::ptr_is_present(stmt.is_null()) {
        (*stmt).conn
    } else {
        ::core::ptr::null_mut::<MYSQLND_CONN_DATA>()
    };
    DBG_ENTER(b"mysqlnd_stmt::bind_param\0" as *const u8 as *const ::core::ffi::c_char);
    if php_zend_type_core::ptr_is_absent(stmt.is_null()) || php_zend_type_core::ptr_is_absent(conn.is_null()) {
        return FAIL;
    }
    DBG_INF_FMT(
        b"stmt=%lu param_count=%u\0" as *const u8 as *const ::core::ffi::c_char,
        (*stmt).stmt_id,
        (*stmt).param_count,
    );
    if ((*stmt).state as ::core::ffi::c_uint)
        < MYSQLND_STMT_PREPARED as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if 2030 as ::core::ffi::c_int != 0 {
            (*(*(*stmt).error_info).m)
                .set_client_error
                .expect("non-null function pointer")(
                (*stmt).error_info,
                2030 as ::core::ffi::c_uint,
                b"HY000\0" as *const u8 as *const ::core::ffi::c_char,
                mysqlnd_stmt_not_prepared,
            );
        } else {
            (*(*(*stmt).error_info).m)
                .reset
                .expect("non-null function pointer")((*stmt).error_info);
        };
        DBG_ERR(b"not prepared\0" as *const u8 as *const ::core::ffi::c_char);
        if php_zend_type_core::ptr_is_present(param_bind.is_null()) {
            (*(*s).m)
                .free_parameter_bind
                .expect("non-null function pointer")(s, param_bind);
        }
        return FAIL;
    }
    (*(*(*stmt).error_info).m)
        .reset
        .expect("non-null function pointer")((*stmt).error_info);
    (*(*(*conn).error_info).m)
        .reset
        .expect("non-null function pointer")((*conn).error_info);
    if php_zend_type_core::value_is_nonzero((*stmt).param_count) {
        let mut i: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
        if php_zend_type_core::ptr_is_absent(param_bind.is_null()) {
            if 2014 as ::core::ffi::c_int != 0 {
                (*(*(*stmt).error_info).m)
                    .set_client_error
                    .expect("non-null function pointer")(
                    (*stmt).error_info,
                    2014 as ::core::ffi::c_uint,
                    b"HY000\0" as *const u8 as *const ::core::ffi::c_char,
                    b"Re-binding (still) not supported\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            } else {
                (*(*(*stmt).error_info).m)
                    .reset
                    .expect("non-null function pointer")((*stmt).error_info);
            };
            DBG_ERR(
                b"Re-binding (still) not supported\0" as *const u8 as *const ::core::ffi::c_char,
            );
            return FAIL;
        } else if php_zend_type_core::ptr_is_present((*stmt).param_bind.is_null()) {
            DBG_INF(b"Binding\0" as *const u8 as *const ::core::ffi::c_char);
            i = 0 as ::core::ffi::c_uint;
            while i < (*stmt).param_count {
                zval_ptr_dtor(&raw mut (*(*stmt).param_bind.offset(i as isize)).zv);
                i = i.wrapping_add(1);
            }
            if (*stmt).param_bind != param_bind {
                (*(*s).m)
                    .free_parameter_bind
                    .expect("non-null function pointer")(s, (*stmt).param_bind);
            }
        }
        (*stmt).param_bind = param_bind;
        i = 0 as ::core::ffi::c_uint;
        while i < (*stmt).param_count {
            DBG_INF_FMT(
                b"%u is of type %u\0" as *const u8 as *const ::core::ffi::c_char,
                i,
                (*(*stmt).param_bind.offset(i as isize)).type_0 as ::core::ffi::c_int,
            );
            let mut _pz: *mut zval = &raw mut (*(*stmt).param_bind.offset(i as isize)).zv;
            if php_zend_type_core::value_is_nonzero((*_pz).u1.v.type_flags as ::core::ffi::c_int) {
                zval_addref_p(_pz as *mut zval);
            }
            (*(*stmt).param_bind.offset(i as isize)).flags = 0 as enum_param_bind_flags;
            if (*(*stmt).param_bind.offset(i as isize)).type_0 as ::core::ffi::c_int
                == MYSQL_TYPE_LONG_BLOB as ::core::ffi::c_int
            {
                let ref mut fresh6 = (*(*stmt).param_bind.offset(i as isize)).flags;
                *fresh6 = ::core::mem::transmute::<::core::ffi::c_uint, enum_param_bind_flags>(
                    *fresh6 as ::core::ffi::c_uint
                        & !(MYSQLND_PARAM_BIND_BLOB_USED as ::core::ffi::c_int)
                            as ::core::ffi::c_uint,
                );
            }
            i = i.wrapping_add(1);
        }
        (*stmt).send_types_to_server = 1 as ::core::ffi::c_uchar;
    } else if php_zend_type_core::ptr_is_present(param_bind.is_null()) && param_bind != (*stmt).param_bind {
        (*(*s).m)
            .free_parameter_bind
            .expect("non-null function pointer")(s, param_bind);
    }
    DBG_INF(b"PASS\0" as *const u8 as *const ::core::ffi::c_char);
    return PASS;
}
unsafe extern "C" fn mysqlnd_mysqlnd_stmt_bind_one_parameter_pub(
    s: *mut MYSQLND_STMT,
    mut param_no: ::core::ffi::c_uint,
    zv: *mut zval,
    mut type_0: zend_uchar,
) -> enum_func_status {
    let mut stmt: *mut MYSQLND_STMT_DATA = if php_zend_type_core::ptr_is_present(s.is_null()) {
        (*s).data
    } else {
        ::core::ptr::null_mut::<MYSQLND_STMT_DATA>()
    };
    let mut conn: *mut MYSQLND_CONN_DATA = if php_zend_type_core::ptr_is_present(stmt.is_null()) {
        (*stmt).conn
    } else {
        ::core::ptr::null_mut::<MYSQLND_CONN_DATA>()
    };
    DBG_ENTER(b"mysqlnd_stmt::bind_one_parameter\0" as *const u8 as *const ::core::ffi::c_char);
    if php_zend_type_core::ptr_is_absent(stmt.is_null()) || php_zend_type_core::ptr_is_absent(conn.is_null()) {
        return FAIL;
    }
    DBG_INF_FMT(
        b"stmt=%lu param_no=%u param_count=%u type=%u\0" as *const u8 as *const ::core::ffi::c_char,
        (*stmt).stmt_id,
        param_no,
        (*stmt).param_count,
        type_0 as ::core::ffi::c_int,
    );
    if ((*stmt).state as ::core::ffi::c_uint)
        < MYSQLND_STMT_PREPARED as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if 2030 as ::core::ffi::c_int != 0 {
            (*(*(*stmt).error_info).m)
                .set_client_error
                .expect("non-null function pointer")(
                (*stmt).error_info,
                2030 as ::core::ffi::c_uint,
                b"HY000\0" as *const u8 as *const ::core::ffi::c_char,
                mysqlnd_stmt_not_prepared,
            );
        } else {
            (*(*(*stmt).error_info).m)
                .reset
                .expect("non-null function pointer")((*stmt).error_info);
        };
        DBG_ERR(b"not prepared\0" as *const u8 as *const ::core::ffi::c_char);
        return FAIL;
    }
    if param_no >= (*stmt).param_count {
        if 2034 as ::core::ffi::c_int != 0 {
            (*(*(*stmt).error_info).m)
                .set_client_error
                .expect("non-null function pointer")(
                (*stmt).error_info,
                2034 as ::core::ffi::c_uint,
                b"HY000\0" as *const u8 as *const ::core::ffi::c_char,
                b"Invalid parameter number\0" as *const u8 as *const ::core::ffi::c_char,
            );
        } else {
            (*(*(*stmt).error_info).m)
                .reset
                .expect("non-null function pointer")((*stmt).error_info);
        };
        DBG_ERR(b"invalid param_no\0" as *const u8 as *const ::core::ffi::c_char);
        return FAIL;
    }
    (*(*(*stmt).error_info).m)
        .reset
        .expect("non-null function pointer")((*stmt).error_info);
    (*(*(*conn).error_info).m)
        .reset
        .expect("non-null function pointer")((*conn).error_info);
    if php_zend_type_core::value_is_nonzero((*stmt).param_count) {
        if php_zend_type_core::ptr_is_absent((*stmt).param_bind.is_null()) {
            (*stmt).param_bind = mysqlnd_allocator
                .m_ecalloc
                .expect("non-null function pointer")(
                (*stmt).param_count,
                ::core::mem::size_of::<MYSQLND_PARAM_BIND>() as size_t,
            ) as *mut MYSQLND_PARAM_BIND;
            if php_zend_type_core::ptr_is_absent((*stmt).param_bind.is_null()) {
                return FAIL;
            }
        }
        let mut _pz: *mut zval = zv;
        if php_zend_type_core::value_is_nonzero((*_pz).u1.v.type_flags as ::core::ffi::c_int) {
            zval_addref_p(_pz as *mut zval);
        }
        DBG_INF(b"Binding\0" as *const u8 as *const ::core::ffi::c_char);
        zval_ptr_dtor(&raw mut (*(*stmt).param_bind.offset(param_no as isize)).zv);
        if type_0 as ::core::ffi::c_int == MYSQL_TYPE_LONG_BLOB as ::core::ffi::c_int {
            let ref mut fresh5 = (*(*stmt).param_bind.offset(param_no as isize)).flags;
            *fresh5 = ::core::mem::transmute::<::core::ffi::c_uint, enum_param_bind_flags>(
                *fresh5 as ::core::ffi::c_uint
                    & !(MYSQLND_PARAM_BIND_BLOB_USED as ::core::ffi::c_int) as ::core::ffi::c_uint,
            );
        }
        let mut _z1: *mut zval = &raw mut (*(*stmt).param_bind.offset(param_no as isize)).zv;
        let mut _z2: *const zval = zv;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
        (*(*stmt).param_bind.offset(param_no as isize)).type_0 = type_0;
        (*stmt).send_types_to_server = 1 as ::core::ffi::c_uchar;
    }
    DBG_INF(b"PASS\0" as *const u8 as *const ::core::ffi::c_char);
    return PASS;
}
unsafe extern "C" fn mysqlnd_mysqlnd_stmt_refresh_bind_param_pub(
    s: *mut MYSQLND_STMT,
) -> enum_func_status {
    let mut stmt: *mut MYSQLND_STMT_DATA = if php_zend_type_core::ptr_is_present(s.is_null()) {
        (*s).data
    } else {
        ::core::ptr::null_mut::<MYSQLND_STMT_DATA>()
    };
    let mut conn: *mut MYSQLND_CONN_DATA = if php_zend_type_core::ptr_is_present(stmt.is_null()) {
        (*stmt).conn
    } else {
        ::core::ptr::null_mut::<MYSQLND_CONN_DATA>()
    };
    DBG_ENTER(b"mysqlnd_stmt::refresh_bind_param\0" as *const u8 as *const ::core::ffi::c_char);
    if php_zend_type_core::ptr_is_absent(stmt.is_null()) || php_zend_type_core::ptr_is_absent(conn.is_null()) {
        return FAIL;
    }
    DBG_INF_FMT(
        b"stmt=%lu param_count=%u\0" as *const u8 as *const ::core::ffi::c_char,
        (*stmt).stmt_id,
        (*stmt).param_count,
    );
    if ((*stmt).state as ::core::ffi::c_uint)
        < MYSQLND_STMT_PREPARED as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if 2030 as ::core::ffi::c_int != 0 {
            (*(*(*stmt).error_info).m)
                .set_client_error
                .expect("non-null function pointer")(
                (*stmt).error_info,
                2030 as ::core::ffi::c_uint,
                b"HY000\0" as *const u8 as *const ::core::ffi::c_char,
                mysqlnd_stmt_not_prepared,
            );
        } else {
            (*(*(*stmt).error_info).m)
                .reset
                .expect("non-null function pointer")((*stmt).error_info);
        };
        DBG_ERR(b"not prepared\0" as *const u8 as *const ::core::ffi::c_char);
        return FAIL;
    }
    (*(*(*stmt).error_info).m)
        .reset
        .expect("non-null function pointer")((*stmt).error_info);
    (*(*(*conn).error_info).m)
        .reset
        .expect("non-null function pointer")((*conn).error_info);
    if php_zend_type_core::value_is_nonzero((*stmt).param_count) {
        (*stmt).send_types_to_server = 1 as ::core::ffi::c_uchar;
    }
    return PASS;
}
unsafe extern "C" fn mysqlnd_mysqlnd_stmt_bind_result_pub(
    s: *mut MYSQLND_STMT,
    result_bind: *mut MYSQLND_RESULT_BIND,
) -> enum_func_status {
    let mut stmt: *mut MYSQLND_STMT_DATA = if php_zend_type_core::ptr_is_present(s.is_null()) {
        (*s).data
    } else {
        ::core::ptr::null_mut::<MYSQLND_STMT_DATA>()
    };
    let mut conn: *mut MYSQLND_CONN_DATA = if php_zend_type_core::ptr_is_present(stmt.is_null()) {
        (*stmt).conn
    } else {
        ::core::ptr::null_mut::<MYSQLND_CONN_DATA>()
    };
    DBG_ENTER(b"mysqlnd_stmt::bind_result\0" as *const u8 as *const ::core::ffi::c_char);
    if php_zend_type_core::ptr_is_absent(stmt.is_null()) || php_zend_type_core::ptr_is_absent(conn.is_null()) {
        return FAIL;
    }
    DBG_INF_FMT(
        b"stmt=%lu field_count=%u\0" as *const u8 as *const ::core::ffi::c_char,
        (*stmt).stmt_id,
        (*stmt).field_count,
    );
    if ((*stmt).state as ::core::ffi::c_uint)
        < MYSQLND_STMT_PREPARED as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if 2030 as ::core::ffi::c_int != 0 {
            (*(*(*stmt).error_info).m)
                .set_client_error
                .expect("non-null function pointer")(
                (*stmt).error_info,
                2030 as ::core::ffi::c_uint,
                b"HY000\0" as *const u8 as *const ::core::ffi::c_char,
                mysqlnd_stmt_not_prepared,
            );
        } else {
            (*(*(*stmt).error_info).m)
                .reset
                .expect("non-null function pointer")((*stmt).error_info);
        };
        if php_zend_type_core::ptr_is_present(result_bind.is_null()) {
            (*(*s).m)
                .free_result_bind
                .expect("non-null function pointer")(s, result_bind);
        }
        DBG_ERR(b"not prepared\0" as *const u8 as *const ::core::ffi::c_char);
        return FAIL;
    }
    (*(*(*stmt).error_info).m)
        .reset
        .expect("non-null function pointer")((*stmt).error_info);
    (*(*(*conn).error_info).m)
        .reset
        .expect("non-null function pointer")((*conn).error_info);
    if php_zend_type_core::value_is_nonzero((*stmt).field_count) {
        let mut i: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
        if php_zend_type_core::ptr_is_absent(result_bind.is_null()) {
            DBG_ERR(b"no result bind passed\0" as *const u8 as *const ::core::ffi::c_char);
            return FAIL;
        }
        mysqlnd_stmt_separate_result_bind(s);
        (*stmt).result_bind = result_bind;
        i = 0 as ::core::ffi::c_uint;
        while i < (*stmt).field_count {
            let mut _pz: *mut zval = &raw mut (*(*stmt).result_bind.offset(i as isize)).zv;
            if php_zend_type_core::value_is_nonzero((*_pz).u1.v.type_flags as ::core::ffi::c_int) {
                zval_addref_p(_pz as *mut zval);
            }
            DBG_INF_FMT(
                b"ref of %p = %u\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut (*(*stmt).result_bind.offset(i as isize)).zv,
                if (*(*stmt).result_bind.offset(i as isize)).zv.u1.v.type_flags
                    as ::core::ffi::c_int
                    != 0 as ::core::ffi::c_int
                {
                    zval_refcount_p(&raw mut (*(*stmt).result_bind.offset(i as isize)).zv)
                } else {
                    0 as uint32_t
                },
            );
            (*(*stmt).result_bind.offset(i as isize)).bound = php_zend_type_core::value_is_nonzero(TRUE);
            i = i.wrapping_add(1);
        }
    } else if php_zend_type_core::ptr_is_present(result_bind.is_null()) {
        (*(*s).m)
            .free_result_bind
            .expect("non-null function pointer")(s, result_bind);
    }
    DBG_INF(b"PASS\0" as *const u8 as *const ::core::ffi::c_char);
    return PASS;
}
unsafe extern "C" fn mysqlnd_mysqlnd_stmt_bind_one_result_pub(
    s: *mut MYSQLND_STMT,
    mut param_no: ::core::ffi::c_uint,
) -> enum_func_status {
    let mut stmt: *mut MYSQLND_STMT_DATA = if php_zend_type_core::ptr_is_present(s.is_null()) {
        (*s).data
    } else {
        ::core::ptr::null_mut::<MYSQLND_STMT_DATA>()
    };
    let mut conn: *mut MYSQLND_CONN_DATA = if php_zend_type_core::ptr_is_present(stmt.is_null()) {
        (*stmt).conn
    } else {
        ::core::ptr::null_mut::<MYSQLND_CONN_DATA>()
    };
    DBG_ENTER(b"mysqlnd_stmt::bind_one_result\0" as *const u8 as *const ::core::ffi::c_char);
    if php_zend_type_core::ptr_is_absent(stmt.is_null()) || php_zend_type_core::ptr_is_absent(conn.is_null()) {
        return FAIL;
    }
    DBG_INF_FMT(
        b"stmt=%lu field_count=%u\0" as *const u8 as *const ::core::ffi::c_char,
        (*stmt).stmt_id,
        (*stmt).field_count,
    );
    if ((*stmt).state as ::core::ffi::c_uint)
        < MYSQLND_STMT_PREPARED as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if 2030 as ::core::ffi::c_int != 0 {
            (*(*(*stmt).error_info).m)
                .set_client_error
                .expect("non-null function pointer")(
                (*stmt).error_info,
                2030 as ::core::ffi::c_uint,
                b"HY000\0" as *const u8 as *const ::core::ffi::c_char,
                mysqlnd_stmt_not_prepared,
            );
        } else {
            (*(*(*stmt).error_info).m)
                .reset
                .expect("non-null function pointer")((*stmt).error_info);
        };
        DBG_ERR(b"not prepared\0" as *const u8 as *const ::core::ffi::c_char);
        return FAIL;
    }
    if param_no >= (*stmt).field_count {
        if 2034 as ::core::ffi::c_int != 0 {
            (*(*(*stmt).error_info).m)
                .set_client_error
                .expect("non-null function pointer")(
                (*stmt).error_info,
                2034 as ::core::ffi::c_uint,
                b"HY000\0" as *const u8 as *const ::core::ffi::c_char,
                b"Invalid parameter number\0" as *const u8 as *const ::core::ffi::c_char,
            );
        } else {
            (*(*(*stmt).error_info).m)
                .reset
                .expect("non-null function pointer")((*stmt).error_info);
        };
        DBG_ERR(b"invalid param_no\0" as *const u8 as *const ::core::ffi::c_char);
        return FAIL;
    }
    (*(*(*stmt).error_info).m)
        .reset
        .expect("non-null function pointer")((*stmt).error_info);
    (*(*(*conn).error_info).m)
        .reset
        .expect("non-null function pointer")((*conn).error_info);
    if php_zend_type_core::value_is_nonzero((*stmt).field_count) {
        if php_zend_type_core::ptr_is_absent((*stmt).result_bind.is_null()) {
            (*stmt).result_bind = mysqlnd_allocator
                .m_ecalloc
                .expect("non-null function pointer")(
                (*stmt).field_count,
                ::core::mem::size_of::<MYSQLND_RESULT_BIND>() as size_t,
            ) as *mut MYSQLND_RESULT_BIND;
        }
        if (*(*stmt).result_bind.offset(param_no as isize)).bound {
            zval_ptr_dtor(&raw mut (*(*stmt).result_bind.offset(param_no as isize)).zv);
        }
        (*(*stmt).result_bind.offset(param_no as isize))
            .zv
            .u1
            .type_info = IS_NULL as uint32_t;
        (*(*stmt).result_bind.offset(param_no as isize)).bound = php_zend_type_core::value_is_nonzero(TRUE);
    }
    DBG_INF(b"PASS\0" as *const u8 as *const ::core::ffi::c_char);
    return PASS;
}
unsafe extern "C" fn mysqlnd_mysqlnd_stmt_insert_id_pub(s: *const MYSQLND_STMT) -> uint64_t {
    let mut stmt: *mut MYSQLND_STMT_DATA = if php_zend_type_core::ptr_is_present(s.is_null()) {
        (*s).data
    } else {
        ::core::ptr::null_mut::<MYSQLND_STMT_DATA>()
    };
    return if php_zend_type_core::ptr_is_present(stmt.is_null()) {
        (*(*stmt).upsert_status).last_insert_id
    } else {
        0 as uint64_t
    };
}
unsafe extern "C" fn mysqlnd_mysqlnd_stmt_affected_rows_pub(s: *const MYSQLND_STMT) -> uint64_t {
    let mut stmt: *mut MYSQLND_STMT_DATA = if php_zend_type_core::ptr_is_present(s.is_null()) {
        (*s).data
    } else {
        ::core::ptr::null_mut::<MYSQLND_STMT_DATA>()
    };
    return if php_zend_type_core::ptr_is_present(stmt.is_null()) {
        (*(*stmt).upsert_status).affected_rows
    } else {
        0 as uint64_t
    };
}
unsafe extern "C" fn mysqlnd_mysqlnd_stmt_num_rows_pub(s: *const MYSQLND_STMT) -> uint64_t {
    let mut stmt: *mut MYSQLND_STMT_DATA = if php_zend_type_core::ptr_is_present(s.is_null()) {
        (*s).data
    } else {
        ::core::ptr::null_mut::<MYSQLND_STMT_DATA>()
    };
    return if php_zend_type_core::ptr_is_present(stmt.is_null()) && php_zend_type_core::ptr_is_present((*stmt).result.is_null()) {
        (*(*stmt).result)
            .m
            .num_rows
            .expect("non-null function pointer")((*stmt).result)
    } else {
        0 as uint64_t
    };
}
unsafe extern "C" fn mysqlnd_mysqlnd_stmt_warning_count_pub(
    s: *const MYSQLND_STMT,
) -> ::core::ffi::c_uint {
    let mut stmt: *mut MYSQLND_STMT_DATA = if php_zend_type_core::ptr_is_present(s.is_null()) {
        (*s).data
    } else {
        ::core::ptr::null_mut::<MYSQLND_STMT_DATA>()
    };
    return if php_zend_type_core::ptr_is_present(stmt.is_null()) {
        (*(*stmt).upsert_status).warning_count
    } else {
        0 as ::core::ffi::c_uint
    };
}
unsafe extern "C" fn mysqlnd_mysqlnd_stmt_server_status_pub(
    s: *const MYSQLND_STMT,
) -> ::core::ffi::c_uint {
    let mut stmt: *mut MYSQLND_STMT_DATA = if php_zend_type_core::ptr_is_present(s.is_null()) {
        (*s).data
    } else {
        ::core::ptr::null_mut::<MYSQLND_STMT_DATA>()
    };
    return if php_zend_type_core::ptr_is_present(stmt.is_null()) {
        (*(*stmt).upsert_status).server_status
    } else {
        0 as ::core::ffi::c_uint
    };
}
unsafe extern "C" fn mysqlnd_mysqlnd_stmt_field_count_pub(
    s: *const MYSQLND_STMT,
) -> ::core::ffi::c_uint {
    let mut stmt: *mut MYSQLND_STMT_DATA = if php_zend_type_core::ptr_is_present(s.is_null()) {
        (*s).data
    } else {
        ::core::ptr::null_mut::<MYSQLND_STMT_DATA>()
    };
    return if php_zend_type_core::ptr_is_present(stmt.is_null()) {
        (*stmt).field_count
    } else {
        0 as ::core::ffi::c_uint
    };
}
unsafe extern "C" fn mysqlnd_mysqlnd_stmt_param_count_pub(
    s: *const MYSQLND_STMT,
) -> ::core::ffi::c_uint {
    let mut stmt: *mut MYSQLND_STMT_DATA = if php_zend_type_core::ptr_is_present(s.is_null()) {
        (*s).data
    } else {
        ::core::ptr::null_mut::<MYSQLND_STMT_DATA>()
    };
    return if php_zend_type_core::ptr_is_present(stmt.is_null()) {
        (*stmt).param_count
    } else {
        0 as ::core::ffi::c_uint
    };
}
unsafe extern "C" fn mysqlnd_mysqlnd_stmt_errno_pub(s: *const MYSQLND_STMT) -> ::core::ffi::c_uint {
    let mut stmt: *mut MYSQLND_STMT_DATA = if php_zend_type_core::ptr_is_present(s.is_null()) {
        (*s).data
    } else {
        ::core::ptr::null_mut::<MYSQLND_STMT_DATA>()
    };
    return if php_zend_type_core::ptr_is_present(stmt.is_null()) {
        (*(*stmt).error_info).error_no
    } else {
        0 as ::core::ffi::c_uint
    };
}
unsafe extern "C" fn mysqlnd_mysqlnd_stmt_error_pub(
    s: *const MYSQLND_STMT,
) -> *const ::core::ffi::c_char {
    let mut stmt: *mut MYSQLND_STMT_DATA = if php_zend_type_core::ptr_is_present(s.is_null()) {
        (*s).data
    } else {
        ::core::ptr::null_mut::<MYSQLND_STMT_DATA>()
    };
    return if php_zend_type_core::ptr_is_present(stmt.is_null()) {
        &raw mut (*(*stmt).error_info).error as *mut ::core::ffi::c_char
    } else {
        ::core::ptr::null_mut::<::core::ffi::c_char>()
    };
}
unsafe extern "C" fn mysqlnd_mysqlnd_stmt_sqlstate_pub(
    s: *const MYSQLND_STMT,
) -> *const ::core::ffi::c_char {
    let mut stmt: *mut MYSQLND_STMT_DATA = if php_zend_type_core::ptr_is_present(s.is_null()) {
        (*s).data
    } else {
        ::core::ptr::null_mut::<MYSQLND_STMT_DATA>()
    };
    return if php_zend_type_core::ptr_is_present(stmt.is_null())
        && (*(*stmt).error_info).sqlstate[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
            != 0
    {
        &raw mut (*(*stmt).error_info).sqlstate as *mut ::core::ffi::c_char
            as *const ::core::ffi::c_char
    } else {
        MYSQLND_SQLSTATE_NULL.as_ptr()
    };
}
unsafe extern "C" fn mysqlnd_mysqlnd_stmt_data_seek_pub(
    s: *const MYSQLND_STMT,
    mut row: uint64_t,
) -> enum_func_status {
    let mut stmt: *mut MYSQLND_STMT_DATA = if php_zend_type_core::ptr_is_present(s.is_null()) {
        (*s).data
    } else {
        ::core::ptr::null_mut::<MYSQLND_STMT_DATA>()
    };
    return (if php_zend_type_core::ptr_is_present(stmt.is_null()) && php_zend_type_core::ptr_is_present((*stmt).result.is_null()) {
        (*(*stmt).result)
            .m
            .seek_data
            .expect("non-null function pointer")((*stmt).result, row) as ::core::ffi::c_uint
    } else {
        FAIL as ::core::ffi::c_int as ::core::ffi::c_uint
    }) as enum_func_status;
}
unsafe extern "C" fn mysqlnd_mysqlnd_stmt_result_metadata_pub(
    s: *mut MYSQLND_STMT,
) -> *mut MYSQLND_RES {
    let mut stmt: *mut MYSQLND_STMT_DATA = if php_zend_type_core::ptr_is_present(s.is_null()) {
        (*s).data
    } else {
        ::core::ptr::null_mut::<MYSQLND_STMT_DATA>()
    };
    let mut conn: *mut MYSQLND_CONN_DATA = if php_zend_type_core::ptr_is_present(stmt.is_null()) {
        (*stmt).conn
    } else {
        ::core::ptr::null_mut::<MYSQLND_CONN_DATA>()
    };
    let mut result_meta: *mut MYSQLND_RES = ::core::ptr::null_mut::<MYSQLND_RES>();
    DBG_ENTER(b"mysqlnd_stmt::result_metadata\0" as *const u8 as *const ::core::ffi::c_char);
    if php_zend_type_core::ptr_is_absent(stmt.is_null()) || php_zend_type_core::ptr_is_absent(conn.is_null()) {
        return ::core::ptr::null_mut::<MYSQLND_RES>();
    }
    DBG_INF_FMT(
        b"stmt=%lu field_count=%u\0" as *const u8 as *const ::core::ffi::c_char,
        (*stmt).stmt_id,
        (*stmt).field_count,
    );
    if php_zend_type_core::value_is_zero((*stmt).field_count) || php_zend_type_core::ptr_is_absent((*stmt).result.is_null()) || (*(*stmt).result).meta.is_null() {
        DBG_INF(b"NULL\0" as *const u8 as *const ::core::ffi::c_char);
        return ::core::ptr::null_mut::<MYSQLND_RES>();
    }
    result_meta = (*(*conn).m).result_init.expect("non-null function pointer")((*stmt).field_count);
    if php_zend_type_core::ptr_is_present(result_meta.is_null()) {
        (*result_meta).type_0 = MYSQLND_RES_NORMAL;
        (*result_meta).unbuf =
            mysqlnd_result_unbuffered_init(result_meta, (*stmt).field_count, stmt);
        if php_zend_type_core::ptr_is_present((*result_meta).unbuf.is_null()) {
            (*(*result_meta).unbuf).eof_reached = php_zend_type_core::value_is_nonzero(TRUE);
            (*result_meta).meta = (*(*(*(*stmt).result).meta).m)
                .clone_metadata
                .expect("non-null function pointer")(
                result_meta, (*(*stmt).result).meta
            );
            if php_zend_type_core::ptr_is_present((*result_meta).meta.is_null()) {
                DBG_INF_FMT(
                    b"result_meta=%p\0" as *const u8 as *const ::core::ffi::c_char,
                    result_meta,
                );
                return result_meta;
            }
        }
    }
    if 2008 as ::core::ffi::c_int != 0 {
        (*(*(*conn).error_info).m)
            .set_client_error
            .expect("non-null function pointer")(
            (*conn).error_info,
            2008 as ::core::ffi::c_uint,
            b"HY000\0" as *const u8 as *const ::core::ffi::c_char,
            mysqlnd_out_of_memory,
        );
    } else {
        (*(*(*conn).error_info).m)
            .reset
            .expect("non-null function pointer")((*conn).error_info);
    };
    if php_zend_type_core::ptr_is_present(result_meta.is_null()) {
        (*result_meta)
            .m
            .free_result
            .expect("non-null function pointer")(result_meta, php_zend_type_core::value_is_nonzero(TRUE));
    }
    return ::core::ptr::null_mut::<MYSQLND_RES>();
}
unsafe extern "C" fn mysqlnd_mysqlnd_stmt_attr_set_pub(
    s: *mut MYSQLND_STMT,
    mut attr_type: mysqlnd_stmt_attr,
    value: *const ::core::ffi::c_void,
) -> enum_func_status {
    let mut stmt: *mut MYSQLND_STMT_DATA = if php_zend_type_core::ptr_is_present(s.is_null()) {
        (*s).data
    } else {
        ::core::ptr::null_mut::<MYSQLND_STMT_DATA>()
    };
    DBG_ENTER(b"mysqlnd_stmt::attr_set\0" as *const u8 as *const ::core::ffi::c_char);
    if php_zend_type_core::ptr_is_absent(stmt.is_null()) {
        return FAIL;
    }
    DBG_INF_FMT(
        b"stmt=%lu attr_type=%u\0" as *const u8 as *const ::core::ffi::c_char,
        (*stmt).stmt_id,
        attr_type as ::core::ffi::c_uint,
    );
    match attr_type as ::core::ffi::c_uint {
        0 => {
            let mut bval: zend_uchar = *(value as *mut zend_uchar);
            (*stmt).update_max_length = if php_zend_type_core::value_is_nonzero(bval as ::core::ffi::c_int) {
                TRUE
            } else {
                FALSE
            } != 0;
        }
        1 => {
            let mut ival: ::core::ffi::c_ulong = *(value as *mut ::core::ffi::c_ulong);
            if ival > CURSOR_TYPE_READ_ONLY as ::core::ffi::c_int as ::core::ffi::c_ulong {
                if 2054 as ::core::ffi::c_int != 0 {
                    (*(*(*stmt).error_info).m)
                        .set_client_error
                        .expect("non-null function pointer")(
                        (*stmt).error_info,
                        2054 as ::core::ffi::c_uint,
                        b"HY000\0" as *const u8 as *const ::core::ffi::c_char,
                        b"Not implemented\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                } else {
                    (*(*(*stmt).error_info).m)
                        .reset
                        .expect("non-null function pointer")((*stmt).error_info);
                };
                DBG_INF(b"FAIL\0" as *const u8 as *const ::core::ffi::c_char);
                return FAIL;
            }
            (*stmt).flags = ival as zend_ulong;
        }
        _ => {
            if 2054 as ::core::ffi::c_int != 0 {
                (*(*(*stmt).error_info).m)
                    .set_client_error
                    .expect("non-null function pointer")(
                    (*stmt).error_info,
                    2054 as ::core::ffi::c_uint,
                    b"HY000\0" as *const u8 as *const ::core::ffi::c_char,
                    b"Not implemented\0" as *const u8 as *const ::core::ffi::c_char,
                );
            } else {
                (*(*(*stmt).error_info).m)
                    .reset
                    .expect("non-null function pointer")((*stmt).error_info);
            };
            return FAIL;
        }
    }
    DBG_INF(b"PASS\0" as *const u8 as *const ::core::ffi::c_char);
    return PASS;
}
unsafe extern "C" fn mysqlnd_mysqlnd_stmt_attr_get_pub(
    s: *const MYSQLND_STMT,
    mut attr_type: mysqlnd_stmt_attr,
    value: *mut ::core::ffi::c_void,
) -> enum_func_status {
    let mut stmt: *mut MYSQLND_STMT_DATA = if php_zend_type_core::ptr_is_present(s.is_null()) {
        (*s).data
    } else {
        ::core::ptr::null_mut::<MYSQLND_STMT_DATA>()
    };
    DBG_ENTER(b"mysqlnd_stmt::attr_get\0" as *const u8 as *const ::core::ffi::c_char);
    if php_zend_type_core::ptr_is_absent(stmt.is_null()) {
        return FAIL;
    }
    DBG_INF_FMT(
        b"stmt=%lu attr_type=%u\0" as *const u8 as *const ::core::ffi::c_char,
        (*stmt).stmt_id,
        attr_type as ::core::ffi::c_uint,
    );
    match attr_type as ::core::ffi::c_uint {
        0 => {
            *(value as *mut bool) = (*stmt).update_max_length;
            DBG_INF_FMT(
                b"value=%d\0" as *const u8 as *const ::core::ffi::c_char,
                *(value as *mut bool) as ::core::ffi::c_int,
            );
        }
        1 => {
            *(value as *mut ::core::ffi::c_ulong) = (*stmt).flags as ::core::ffi::c_ulong;
            DBG_INF_FMT(
                b"value=%lu\0" as *const u8 as *const ::core::ffi::c_char,
                *(value as *mut ::core::ffi::c_ulong),
            );
        }
        _ => return FAIL,
    }
    return PASS;
}
unsafe extern "C" fn mysqlnd_mysqlnd_stmt_free_result_pub(
    s: *mut MYSQLND_STMT,
) -> enum_func_status {
    let mut stmt: *mut MYSQLND_STMT_DATA = if php_zend_type_core::ptr_is_present(s.is_null()) {
        (*s).data
    } else {
        ::core::ptr::null_mut::<MYSQLND_STMT_DATA>()
    };
    let mut conn: *mut MYSQLND_CONN_DATA = if php_zend_type_core::ptr_is_present(stmt.is_null()) {
        (*stmt).conn
    } else {
        ::core::ptr::null_mut::<MYSQLND_CONN_DATA>()
    };
    DBG_ENTER(b"mysqlnd_stmt::free_result\0" as *const u8 as *const ::core::ffi::c_char);
    if php_zend_type_core::ptr_is_absent(stmt.is_null()) || php_zend_type_core::ptr_is_absent(conn.is_null()) {
        return FAIL;
    }
    DBG_INF_FMT(
        b"stmt=%lu\0" as *const u8 as *const ::core::ffi::c_char,
        (*stmt).stmt_id,
    );
    if php_zend_type_core::ptr_is_absent((*stmt).result.is_null()) {
        DBG_INF(b"no result\0" as *const u8 as *const ::core::ffi::c_char);
        return PASS;
    }
    if (*stmt).state as ::core::ffi::c_uint
        == MYSQLND_STMT_WAITING_USE_OR_STORE as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        DBG_INF(b"fetching result set header\0" as *const u8 as *const ::core::ffi::c_char);
        (*stmt).default_rset_handler = (*(*s).m).use_result as mysqlnd_stmt_use_or_store_func;
        (*stmt)
            .default_rset_handler
            .expect("non-null function pointer")(s);
    }
    if (*stmt).state as ::core::ffi::c_uint
        > MYSQLND_STMT_WAITING_USE_OR_STORE as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        DBG_INF(b"skipping result\0" as *const u8 as *const ::core::ffi::c_char);
        (*(*stmt).result)
            .m
            .skip_result
            .expect("non-null function pointer")((*stmt).result);
        mysqlnd_stmt_separate_result_bind(s);
        (*(*stmt).result)
            .m
            .free_result_buffers
            .expect("non-null function pointer")((*stmt).result);
    }
    if (*stmt).state as ::core::ffi::c_uint
        > MYSQLND_STMT_PREPARED as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        (*stmt).state = MYSQLND_STMT_PREPARED;
    }
    return PASS;
}
unsafe extern "C" fn mysqlnd_stmt_separate_result_bind(s: *mut MYSQLND_STMT) {
    let mut stmt: *mut MYSQLND_STMT_DATA = if php_zend_type_core::ptr_is_present(s.is_null()) {
        (*s).data
    } else {
        ::core::ptr::null_mut::<MYSQLND_STMT_DATA>()
    };
    let mut i: ::core::ffi::c_uint = 0;
    DBG_ENTER(b"mysqlnd_stmt_separate_result_bind\0" as *const u8 as *const ::core::ffi::c_char);
    if php_zend_type_core::ptr_is_absent(stmt.is_null()) {
        return;
    }
    DBG_INF_FMT(
        b"stmt=%lu result_bind=%p field_count=%u\0" as *const u8 as *const ::core::ffi::c_char,
        (*stmt).stmt_id,
        (*stmt).result_bind,
        (*stmt).field_count,
    );
    if php_zend_type_core::ptr_is_absent((*stmt).result_bind.is_null()) {
        return;
    }
    i = 0 as ::core::ffi::c_uint;
    while i < (*stmt).field_count {
        if (*(*stmt).result_bind.offset(i as isize)).bound as ::core::ffi::c_int == TRUE {
            DBG_INF_FMT(
                b"%u has refcount=%u\0" as *const u8 as *const ::core::ffi::c_char,
                i,
                if (*(*stmt).result_bind.offset(i as isize)).zv.u1.v.type_flags
                    as ::core::ffi::c_int
                    != 0 as ::core::ffi::c_int
                {
                    zval_refcount_p(&raw mut (*(*stmt).result_bind.offset(i as isize)).zv)
                } else {
                    0 as uint32_t
                },
            );
            zval_ptr_dtor(&raw mut (*(*stmt).result_bind.offset(i as isize)).zv);
        }
        i = i.wrapping_add(1);
    }
    (*(*s).m)
        .free_result_bind
        .expect("non-null function pointer")(s, (*stmt).result_bind);
    (*stmt).result_bind = ::core::ptr::null_mut::<MYSQLND_RESULT_BIND>();
}
unsafe extern "C" fn mysqlnd_mysqlnd_stmt_free_stmt_result_pub(s: *mut MYSQLND_STMT) {
    let mut stmt: *mut MYSQLND_STMT_DATA = if php_zend_type_core::ptr_is_present(s.is_null()) {
        (*s).data
    } else {
        ::core::ptr::null_mut::<MYSQLND_STMT_DATA>()
    };
    DBG_ENTER(b"mysqlnd_stmt::free_stmt_result\0" as *const u8 as *const ::core::ffi::c_char);
    if php_zend_type_core::ptr_is_absent(stmt.is_null()) {
        return;
    }
    mysqlnd_stmt_separate_result_bind(s);
    if php_zend_type_core::ptr_is_present((*stmt).result.is_null()) {
        (*(*stmt).result)
            .m
            .free_result
            .expect("non-null function pointer")((*stmt).result, php_zend_type_core::value_is_nonzero(TRUE));
        (*stmt).result = ::core::ptr::null_mut::<MYSQLND_RES>();
    }
    zend_llist_clean(&raw mut (*(*stmt).error_info).error_list);
}
unsafe extern "C" fn mysqlnd_mysqlnd_stmt_free_stmt_content_pub(s: *mut MYSQLND_STMT) {
    let mut stmt: *mut MYSQLND_STMT_DATA = if php_zend_type_core::ptr_is_present(s.is_null()) {
        (*s).data
    } else {
        ::core::ptr::null_mut::<MYSQLND_STMT_DATA>()
    };
    DBG_ENTER(b"mysqlnd_stmt::free_stmt_content\0" as *const u8 as *const ::core::ffi::c_char);
    if php_zend_type_core::ptr_is_absent(stmt.is_null()) {
        return;
    }
    DBG_INF_FMT(
        b"stmt=%lu param_bind=%p param_count=%u\0" as *const u8 as *const ::core::ffi::c_char,
        (*stmt).stmt_id,
        (*stmt).param_bind,
        (*stmt).param_count,
    );
    if php_zend_type_core::ptr_is_present((*stmt).param_bind.is_null()) {
        let mut i: ::core::ffi::c_uint = 0;
        i = 0 as ::core::ffi::c_uint;
        while i < (*stmt).param_count {
            zval_ptr_dtor(&raw mut (*(*stmt).param_bind.offset(i as isize)).zv);
            i = i.wrapping_add(1);
        }
        (*(*s).m)
            .free_parameter_bind
            .expect("non-null function pointer")(s, (*stmt).param_bind);
        (*stmt).param_bind = ::core::ptr::null_mut::<MYSQLND_PARAM_BIND>();
    }
    (*(*s).m)
        .free_stmt_result
        .expect("non-null function pointer")(s);
}
unsafe extern "C" fn mysqlnd_mysqlnd_stmt_close_on_server_priv(
    s: *mut MYSQLND_STMT,
    mut implicit: bool,
) -> enum_func_status {
    let mut stmt: *mut MYSQLND_STMT_DATA = if php_zend_type_core::ptr_is_present(s.is_null()) {
        (*s).data
    } else {
        ::core::ptr::null_mut::<MYSQLND_STMT_DATA>()
    };
    let mut conn: *mut MYSQLND_CONN_DATA = if php_zend_type_core::ptr_is_present(stmt.is_null()) {
        (*stmt).conn
    } else {
        ::core::ptr::null_mut::<MYSQLND_CONN_DATA>()
    };
    let mut statistic: enum_mysqlnd_collected_stats = STAT_LAST;
    let mut ret: enum_func_status = PASS;
    DBG_ENTER(b"mysqlnd_stmt::close_on_server\0" as *const u8 as *const ::core::ffi::c_char);
    if php_zend_type_core::ptr_is_absent(stmt.is_null()) || php_zend_type_core::ptr_is_absent(conn.is_null()) {
        return FAIL;
    }
    DBG_INF_FMT(
        b"stmt=%lu\0" as *const u8 as *const ::core::ffi::c_char,
        (*stmt).stmt_id,
    );
    (*(*(*stmt).error_info).m)
        .reset
        .expect("non-null function pointer")((*stmt).error_info);
    (*(*(*conn).error_info).m)
        .reset
        .expect("non-null function pointer")((*conn).error_info);
    loop {
        if (*stmt).state as ::core::ffi::c_uint
            == MYSQLND_STMT_WAITING_USE_OR_STORE as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            DBG_INF(b"fetching result set header\0" as *const u8 as *const ::core::ffi::c_char);
            (*stmt)
                .default_rset_handler
                .expect("non-null function pointer")(s);
            (*stmt).state = MYSQLND_STMT_USER_FETCHING;
        }
        if php_zend_type_core::ptr_is_present((*stmt).result.is_null()) {
            DBG_INF(b"skipping result\0" as *const u8 as *const ::core::ffi::c_char);
            (*(*stmt).result)
                .m
                .skip_result
                .expect("non-null function pointer")((*stmt).result);
        }
        if !((*(*s).m).more_results.expect("non-null function pointer")(s) as ::core::ffi::c_int
            != 0
            && (*(*s).m).next_result.expect("non-null function pointer")(s) as ::core::ffi::c_uint
                == PASS as ::core::ffi::c_int as ::core::ffi::c_uint)
        {
            break;
        }
    }
    if php_zend_type_core::value_is_nonzero((*stmt).stmt_id) {
        let mut _s: enum_mysqlnd_collected_stats =
            (if php_zend_type_core::value_is_one(implicit as ::core::ffi::c_int) {
                STAT_FREE_RESULT_IMPLICIT as ::core::ffi::c_int
            } else {
                STAT_FREE_RESULT_EXPLICIT as ::core::ffi::c_int
            }) as enum_mysqlnd_collected_stats;
        let mut _p_s: *mut MYSQLND_STATS = mysqlnd_global_stats;
        if php_zend_type_core::value_is_nonzero(mysqlnd_globals.collect_statistics as ::core::ffi::c_int)
            && php_zend_type_core::ptr_is_present(_p_s.is_null())
            && _s as size_t != (*_p_s).count
        {
            let ref mut fresh8 = *(&raw mut (*_p_s).values as *mut uint64_t).offset(_s as isize);
            *fresh8 = (*fresh8).wrapping_add(1 as uint64_t);
        }
        if (*(*conn).state.m).get.expect("non-null function pointer")(&raw mut (*conn).state)
            as ::core::ffi::c_uint
            == CONN_READY as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            ret = (*(*conn).command)
                .stmt_close
                .expect("non-null function pointer")(conn, (*stmt).stmt_id);
        }
    }
    match (*stmt).execute_count {
        0 => {
            statistic = STAT_PS_PREPARED_NEVER_EXECUTED;
        }
        1 => {
            statistic = STAT_PS_PREPARED_ONCE_USED;
        }
        _ => {}
    }
    if statistic as ::core::ffi::c_uint != STAT_LAST as ::core::ffi::c_int as ::core::ffi::c_uint {
        let mut _s_0: enum_mysqlnd_collected_stats = statistic;
        let mut _p_s_0: *mut MYSQLND_STATS = mysqlnd_global_stats;
        if php_zend_type_core::value_is_nonzero(mysqlnd_globals.collect_statistics as ::core::ffi::c_int)
            && php_zend_type_core::ptr_is_present(_p_s_0.is_null())
            && _s_0 as size_t != (*_p_s_0).count
        {
            let ref mut fresh9 =
                *(&raw mut (*_p_s_0).values as *mut uint64_t).offset(_s_0 as isize);
            *fresh9 = (*fresh9).wrapping_add(1 as uint64_t);
        }
        let mut _s_1: enum_mysqlnd_collected_stats = statistic;
        let mut _p_s_1: *mut MYSQLND_STATS = (*conn).stats;
        if php_zend_type_core::value_is_nonzero(mysqlnd_globals.collect_statistics as ::core::ffi::c_int)
            && php_zend_type_core::ptr_is_present(_p_s_1.is_null())
            && _s_1 as size_t != (*_p_s_1).count
        {
            let ref mut fresh10 =
                *(&raw mut (*_p_s_1).values as *mut uint64_t).offset(_s_1 as isize);
            *fresh10 = (*fresh10).wrapping_add(1 as uint64_t);
        }
    }
    if php_zend_type_core::ptr_is_present((*stmt).execute_cmd_buffer.buffer.is_null()) {
        mysqlnd_allocator
            .m_efree
            .expect("non-null function pointer")(
            (*stmt).execute_cmd_buffer.buffer as *mut ::core::ffi::c_void,
        );
        (*stmt).execute_cmd_buffer.buffer = ::core::ptr::null_mut::<zend_uchar>();
    }
    (*(*s).m)
        .free_stmt_content
        .expect("non-null function pointer")(s);
    if php_zend_type_core::ptr_is_present(conn.is_null()) {
        (*(*conn).m)
            .free_reference
            .expect("non-null function pointer")(conn);
        (*stmt).conn = ::core::ptr::null_mut::<MYSQLND_CONN_DATA>();
    }
    return ret;
}
unsafe extern "C" fn mysqlnd_mysqlnd_stmt_dtor_pub(
    s: *mut MYSQLND_STMT,
    mut implicit: bool,
) -> enum_func_status {
    let mut stmt: *mut MYSQLND_STMT_DATA = if php_zend_type_core::ptr_is_present(s.is_null()) {
        (*s).data
    } else {
        ::core::ptr::null_mut::<MYSQLND_STMT_DATA>()
    };
    let mut ret: enum_func_status = FAIL;
    DBG_ENTER(b"mysqlnd_stmt::dtor\0" as *const u8 as *const ::core::ffi::c_char);
    if php_zend_type_core::ptr_is_present(stmt.is_null()) {
        DBG_INF_FMT(
            b"stmt=%p\0" as *const u8 as *const ::core::ffi::c_char,
            stmt,
        );
        let mut _s: enum_mysqlnd_collected_stats =
            (if php_zend_type_core::value_is_one(implicit as ::core::ffi::c_int) {
                STAT_STMT_CLOSE_IMPLICIT as ::core::ffi::c_int
            } else {
                STAT_STMT_CLOSE_EXPLICIT as ::core::ffi::c_int
            }) as enum_mysqlnd_collected_stats;
        let mut _p_s: *mut MYSQLND_STATS = mysqlnd_global_stats;
        if php_zend_type_core::value_is_nonzero(mysqlnd_globals.collect_statistics as ::core::ffi::c_int)
            && php_zend_type_core::ptr_is_present(_p_s.is_null())
            && _s as size_t != (*_p_s).count
        {
            let ref mut fresh7 = *(&raw mut (*_p_s).values as *mut uint64_t).offset(_s as isize);
            *fresh7 = (*fresh7).wrapping_add(1 as uint64_t);
        }
        ret = (*(*s).m)
            .close_on_server
            .expect("non-null function pointer")(s, implicit);
        mysqlnd_allocator
            .m_efree
            .expect("non-null function pointer")(stmt as *mut ::core::ffi::c_void);
    }
    mysqlnd_allocator
        .m_efree
        .expect("non-null function pointer")(s as *mut ::core::ffi::c_void);
    DBG_INF(
        if ret as ::core::ffi::c_uint == PASS as ::core::ffi::c_int as ::core::ffi::c_uint {
            b"PASS\0" as *const u8 as *const ::core::ffi::c_char
        } else {
            b"FAIL\0" as *const u8 as *const ::core::ffi::c_char
        },
    );
    return ret;
}
unsafe extern "C" fn mysqlnd_mysqlnd_stmt_alloc_param_bind_pub(
    s: *mut MYSQLND_STMT,
) -> *mut MYSQLND_PARAM_BIND {
    let mut stmt: *mut MYSQLND_STMT_DATA = if php_zend_type_core::ptr_is_present(s.is_null()) {
        (*s).data
    } else {
        ::core::ptr::null_mut::<MYSQLND_STMT_DATA>()
    };
    DBG_ENTER(b"mysqlnd_stmt::alloc_param_bind\0" as *const u8 as *const ::core::ffi::c_char);
    if php_zend_type_core::ptr_is_absent(stmt.is_null()) {
        return ::core::ptr::null_mut::<MYSQLND_PARAM_BIND>();
    }
    return mysqlnd_allocator
        .m_ecalloc
        .expect("non-null function pointer")(
        (*stmt).param_count,
        ::core::mem::size_of::<MYSQLND_PARAM_BIND>() as size_t,
    ) as *mut MYSQLND_PARAM_BIND;
}
unsafe extern "C" fn mysqlnd_mysqlnd_stmt_alloc_result_bind_pub(
    s: *mut MYSQLND_STMT,
) -> *mut MYSQLND_RESULT_BIND {
    let mut stmt: *mut MYSQLND_STMT_DATA = if php_zend_type_core::ptr_is_present(s.is_null()) {
        (*s).data
    } else {
        ::core::ptr::null_mut::<MYSQLND_STMT_DATA>()
    };
    DBG_ENTER(b"mysqlnd_stmt::alloc_result_bind\0" as *const u8 as *const ::core::ffi::c_char);
    if php_zend_type_core::ptr_is_absent(stmt.is_null()) {
        return ::core::ptr::null_mut::<MYSQLND_RESULT_BIND>();
    }
    return mysqlnd_allocator
        .m_ecalloc
        .expect("non-null function pointer")(
        (*stmt).field_count,
        ::core::mem::size_of::<MYSQLND_RESULT_BIND>() as size_t,
    ) as *mut MYSQLND_RESULT_BIND;
}
#[no_mangle]
pub unsafe extern "C" fn mysqlnd_mysqlnd_stmt_free_parameter_bind_pub(
    s: *mut MYSQLND_STMT,
    mut param_bind: *mut MYSQLND_PARAM_BIND,
) {
    let mut stmt: *mut MYSQLND_STMT_DATA = if php_zend_type_core::ptr_is_present(s.is_null()) {
        (*s).data
    } else {
        ::core::ptr::null_mut::<MYSQLND_STMT_DATA>()
    };
    if php_zend_type_core::ptr_is_present(stmt.is_null()) {
        mysqlnd_allocator
            .m_efree
            .expect("non-null function pointer")(param_bind as *mut ::core::ffi::c_void);
    }
}
#[no_mangle]
pub unsafe extern "C" fn mysqlnd_mysqlnd_stmt_free_result_bind_pub(
    s: *mut MYSQLND_STMT,
    mut result_bind: *mut MYSQLND_RESULT_BIND,
) {
    let mut stmt: *mut MYSQLND_STMT_DATA = if php_zend_type_core::ptr_is_present(s.is_null()) {
        (*s).data
    } else {
        ::core::ptr::null_mut::<MYSQLND_STMT_DATA>()
    };
    if php_zend_type_core::ptr_is_present(stmt.is_null()) {
        mysqlnd_allocator
            .m_efree
            .expect("non-null function pointer")(result_bind as *mut ::core::ffi::c_void);
    }
}
#[no_mangle]
pub static mut mysqlnd_mysqlnd_stmt_methods: st_mysqlnd_stmt_methods = unsafe {
    st_mysqlnd_stmt_methods {
        prepare: Some(
            mysqlnd_mysqlnd_stmt_prepare_pub
                as unsafe extern "C" fn(
                    *mut MYSQLND_STMT,
                    *const ::core::ffi::c_char,
                    size_t,
                ) -> enum_func_status,
        ),
        send_execute: Some(
            mysqlnd_mysqlnd_stmt_send_execute_pub
                as unsafe extern "C" fn(
                    *mut MYSQLND_STMT,
                    enum_mysqlnd_send_execute_type,
                    *mut zval,
                    *mut zval,
                ) -> enum_func_status,
        ),
        execute: Some(
            mysqlnd_mysqlnd_stmt_execute_pub
                as unsafe extern "C" fn(*mut MYSQLND_STMT) -> enum_func_status,
        ),
        use_result: Some(
            mysqlnd_mysqlnd_stmt_use_result_pub
                as unsafe extern "C" fn(*mut MYSQLND_STMT) -> *mut MYSQLND_RES,
        ),
        store_result: Some(
            mysqlnd_mysqlnd_stmt_store_result_pub
                as unsafe extern "C" fn(*mut MYSQLND_STMT) -> *mut MYSQLND_RES,
        ),
        get_result: Some(
            mysqlnd_mysqlnd_stmt_get_result_pub
                as unsafe extern "C" fn(*mut MYSQLND_STMT) -> *mut MYSQLND_RES,
        ),
        more_results: Some(
            mysqlnd_mysqlnd_stmt_more_results_pub
                as unsafe extern "C" fn(*const MYSQLND_STMT) -> bool,
        ),
        next_result: Some(
            mysqlnd_mysqlnd_stmt_next_result_pub
                as unsafe extern "C" fn(*mut MYSQLND_STMT) -> enum_func_status,
        ),
        free_result: Some(
            mysqlnd_mysqlnd_stmt_free_result_pub
                as unsafe extern "C" fn(*mut MYSQLND_STMT) -> enum_func_status,
        ),
        seek_data: Some(
            mysqlnd_mysqlnd_stmt_data_seek_pub
                as unsafe extern "C" fn(*const MYSQLND_STMT, uint64_t) -> enum_func_status,
        ),
        reset: Some(
            mysqlnd_mysqlnd_stmt_reset_pub
                as unsafe extern "C" fn(*mut MYSQLND_STMT) -> enum_func_status,
        ),
        close_on_server: Some(
            mysqlnd_mysqlnd_stmt_close_on_server_priv
                as unsafe extern "C" fn(*mut MYSQLND_STMT, bool) -> enum_func_status,
        ),
        dtor: Some(
            mysqlnd_mysqlnd_stmt_dtor_pub
                as unsafe extern "C" fn(*mut MYSQLND_STMT, bool) -> enum_func_status,
        ),
        fetch: Some(
            mysqlnd_mysqlnd_stmt_fetch_pub
                as unsafe extern "C" fn(*mut MYSQLND_STMT, *mut bool) -> enum_func_status,
        ),
        bind_parameters: Some(
            mysqlnd_mysqlnd_stmt_bind_parameters_pub
                as unsafe extern "C" fn(
                    *mut MYSQLND_STMT,
                    *mut MYSQLND_PARAM_BIND,
                ) -> enum_func_status,
        ),
        bind_one_parameter: Some(
            mysqlnd_mysqlnd_stmt_bind_one_parameter_pub
                as unsafe extern "C" fn(
                    *mut MYSQLND_STMT,
                    ::core::ffi::c_uint,
                    *mut zval,
                    zend_uchar,
                ) -> enum_func_status,
        ),
        refresh_bind_param: Some(
            mysqlnd_mysqlnd_stmt_refresh_bind_param_pub
                as unsafe extern "C" fn(*mut MYSQLND_STMT) -> enum_func_status,
        ),
        bind_result: Some(
            mysqlnd_mysqlnd_stmt_bind_result_pub
                as unsafe extern "C" fn(
                    *mut MYSQLND_STMT,
                    *mut MYSQLND_RESULT_BIND,
                ) -> enum_func_status,
        ),
        bind_one_result: Some(
            mysqlnd_mysqlnd_stmt_bind_one_result_pub
                as unsafe extern "C" fn(*mut MYSQLND_STMT, ::core::ffi::c_uint) -> enum_func_status,
        ),
        send_long_data: Some(
            mysqlnd_mysqlnd_stmt_send_long_data_pub
                as unsafe extern "C" fn(
                    *mut MYSQLND_STMT,
                    ::core::ffi::c_uint,
                    *const ::core::ffi::c_char,
                    zend_ulong,
                ) -> enum_func_status,
        ),
        get_result_metadata: Some(
            mysqlnd_mysqlnd_stmt_result_metadata_pub
                as unsafe extern "C" fn(*mut MYSQLND_STMT) -> *mut MYSQLND_RES,
        ),
        get_last_insert_id: Some(
            mysqlnd_mysqlnd_stmt_insert_id_pub
                as unsafe extern "C" fn(*const MYSQLND_STMT) -> uint64_t,
        ),
        get_affected_rows: Some(
            mysqlnd_mysqlnd_stmt_affected_rows_pub
                as unsafe extern "C" fn(*const MYSQLND_STMT) -> uint64_t,
        ),
        get_num_rows: Some(
            mysqlnd_mysqlnd_stmt_num_rows_pub
                as unsafe extern "C" fn(*const MYSQLND_STMT) -> uint64_t,
        ),
        get_param_count: Some(
            mysqlnd_mysqlnd_stmt_param_count_pub
                as unsafe extern "C" fn(*const MYSQLND_STMT) -> ::core::ffi::c_uint,
        ),
        get_field_count: Some(
            mysqlnd_mysqlnd_stmt_field_count_pub
                as unsafe extern "C" fn(*const MYSQLND_STMT) -> ::core::ffi::c_uint,
        ),
        get_warning_count: Some(
            mysqlnd_mysqlnd_stmt_warning_count_pub
                as unsafe extern "C" fn(*const MYSQLND_STMT) -> ::core::ffi::c_uint,
        ),
        get_error_no: Some(
            mysqlnd_mysqlnd_stmt_errno_pub
                as unsafe extern "C" fn(*const MYSQLND_STMT) -> ::core::ffi::c_uint,
        ),
        get_error_str: Some(
            mysqlnd_mysqlnd_stmt_error_pub
                as unsafe extern "C" fn(*const MYSQLND_STMT) -> *const ::core::ffi::c_char,
        ),
        get_sqlstate: Some(
            mysqlnd_mysqlnd_stmt_sqlstate_pub
                as unsafe extern "C" fn(*const MYSQLND_STMT) -> *const ::core::ffi::c_char,
        ),
        get_attribute: Some(
            mysqlnd_mysqlnd_stmt_attr_get_pub
                as unsafe extern "C" fn(
                    *const MYSQLND_STMT,
                    mysqlnd_stmt_attr,
                    *mut ::core::ffi::c_void,
                ) -> enum_func_status,
        ),
        set_attribute: Some(
            mysqlnd_mysqlnd_stmt_attr_set_pub
                as unsafe extern "C" fn(
                    *mut MYSQLND_STMT,
                    mysqlnd_stmt_attr,
                    *const ::core::ffi::c_void,
                ) -> enum_func_status,
        ),
        alloc_parameter_bind: Some(
            mysqlnd_mysqlnd_stmt_alloc_param_bind_pub
                as unsafe extern "C" fn(*mut MYSQLND_STMT) -> *mut MYSQLND_PARAM_BIND,
        ),
        alloc_result_bind: Some(
            mysqlnd_mysqlnd_stmt_alloc_result_bind_pub
                as unsafe extern "C" fn(*mut MYSQLND_STMT) -> *mut MYSQLND_RESULT_BIND,
        ),
        free_parameter_bind: Some(
            mysqlnd_mysqlnd_stmt_free_parameter_bind_pub
                as unsafe extern "C" fn(*mut MYSQLND_STMT, *mut MYSQLND_PARAM_BIND) -> (),
        ),
        free_result_bind: Some(
            mysqlnd_mysqlnd_stmt_free_result_bind_pub
                as unsafe extern "C" fn(*mut MYSQLND_STMT, *mut MYSQLND_RESULT_BIND) -> (),
        ),
        get_server_status: Some(
            mysqlnd_mysqlnd_stmt_server_status_pub
                as unsafe extern "C" fn(*const MYSQLND_STMT) -> ::core::ffi::c_uint,
        ),
        generate_execute_request: Some(
            mysqlnd_stmt_execute_generate_request
                as unsafe extern "C" fn(
                    *mut MYSQLND_STMT,
                    *mut *mut zend_uchar,
                    *mut size_t,
                    *mut bool,
                ) -> enum_func_status,
        ),
        parse_execute_response: Some(
            mysqlnd_stmt_execute_parse_response
                as unsafe extern "C" fn(
                    *mut MYSQLND_STMT,
                    enum_mysqlnd_parse_exec_response_type,
                ) -> enum_func_status,
        ),
        free_stmt_content: Some(
            mysqlnd_mysqlnd_stmt_free_stmt_content_pub
                as unsafe extern "C" fn(*mut MYSQLND_STMT) -> (),
        ),
        flush: Some(
            mysqlnd_mysqlnd_stmt_flush_pub
                as unsafe extern "C" fn(*mut MYSQLND_STMT) -> enum_func_status,
        ),
        free_stmt_result: Some(
            mysqlnd_mysqlnd_stmt_free_stmt_result_pub
                as unsafe extern "C" fn(*mut MYSQLND_STMT) -> (),
        ),
    }
};
#[no_mangle]
pub unsafe extern "C" fn _mysqlnd_init_ps_subsystem() {
    mysqlnd_plugin_methods_xetters
        .statement
        .set
        .expect("non-null function pointer")(&raw mut mysqlnd_mysqlnd_stmt_methods);
    _mysqlnd_init_ps_fetch_subsystem();
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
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
