extern "C" {





    fn pow(__x: ::core::ffi::c_double, __y: ::core::ffi::c_double) -> ::core::ffi::c_double;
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
    fn zend_strpprintf(
        max_len: size_t,
        format: *const ::core::ffi::c_char,
        ...
    ) -> *mut zend_string;
    fn _safe_emalloc(nmemb: size_t, size: size_t, offset: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_malloc(nmemb: size_t, size: size_t, offset: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_femalloc(nmemb: size_t, size: size_t, offset: size_t) -> *mut ::core::ffi::c_void;
    static mut zend_empty_string: *mut zend_string;
    static mut zend_one_char_string: [*mut zend_string; 256];
    fn zval_ptr_dtor(zval_ptr: *mut zval);
    fn zend_gcvt(
        value: ::core::ffi::c_double,
        ndigit: ::core::ffi::c_int,
        dec_point: ::core::ffi::c_char,
        exponent: ::core::ffi::c_char,
        buf: *mut ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn zend_strtod(
        s00: *const ::core::ffi::c_char,
        se: *mut *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_double;
    fn _convert_to_string(op: *mut zval);
    fn convert_to_long(op: *mut zval);
    fn convert_to_double(op: *mut zval);
    fn zval_get_double_func(op: *const zval) -> ::core::ffi::c_double;
    fn _try_convert_to_string(op: *mut zval) -> bool;
    fn zend_u64_to_str(num: uint64_t) -> *mut zend_string;
    fn php_error_docref(
        docref: *const ::core::ffi::c_char,
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn ap_php_snprintf(
        _: *mut ::core::ffi::c_char,
        _: size_t,
        _: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn php_mysqlnd_net_field_length(
        packet: *mut *const zend_uchar,
        remaining_size: size_t,
    ) -> zend_ulong;
    fn php_mysqlnd_net_store_length(packet: *mut zend_uchar, length: uint64_t) -> *mut zend_uchar;
    static mysqlnd_out_of_memory: *const ::core::ffi::c_char;
    static mut mysqlnd_allocator: st_mysqlnd_allocator_methods;
}
pub type __int8_t = i8;
pub type __uint8_t = u8;
pub type __int16_t = i16;
pub type __uint16_t = u16;
pub type __int32_t = i32;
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
pub type size_t = usize;
pub type ssize_t = isize;
pub type int8_t = __int8_t;
pub type int16_t = __int16_t;
pub type int32_t = __int32_t;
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
pub type mysqlnd_connection_close_type = ::core::ffi::c_uint;
pub const MYSQLND_CLOSE_LAST: mysqlnd_connection_close_type = 3;
pub const MYSQLND_CLOSE_DISCONNECTED: mysqlnd_connection_close_type = 2;
pub const MYSQLND_CLOSE_IMPLICIT: mysqlnd_connection_close_type = 1;
pub const MYSQLND_CLOSE_EXPLICIT: mysqlnd_connection_close_type = 0;
pub type enum_connection_close_type = mysqlnd_connection_close_type;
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
pub type ps_field_fetch_func = Option<
    unsafe extern "C" fn(
        *mut zval,
        *const MYSQLND_FIELD,
        ::core::ffi::c_uint,
        *mut *const zend_uchar,
    ) -> (),
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_perm_bind {
    pub func: ps_field_fetch_func,
    pub pack_len: ::core::ffi::c_int,
    pub php_type: ::core::ffi::c_uint,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_time {
    pub year: ::core::ffi::c_uint,
    pub month: ::core::ffi::c_uint,
    pub day: ::core::ffi::c_uint,
    pub hour: ::core::ffi::c_uint,
    pub minute: ::core::ffi::c_uint,
    pub second: ::core::ffi::c_uint,
    pub second_part: zend_ulong,
    pub neg: bool,
    pub time_type: mysqlnd_timestamp_type,
}
pub type mysqlnd_timestamp_type = ::core::ffi::c_int;
pub const MYSQLND_TIMESTAMP_TIME: mysqlnd_timestamp_type = 2;
pub const MYSQLND_TIMESTAMP_DATETIME: mysqlnd_timestamp_type = 1;
pub const MYSQLND_TIMESTAMP_DATE: mysqlnd_timestamp_type = 0;
pub const MYSQLND_TIMESTAMP_ERROR: mysqlnd_timestamp_type = -1;
pub const MYSQLND_TIMESTAMP_NONE: mysqlnd_timestamp_type = -2;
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
pub const INT64_MIN: i64 = i64::MIN;
pub const INT64_MAX: i64 = i64::MAX;
pub const ZEND_LONG_MAX: zend_long = zend_long::MAX;
pub const ZEND_LONG_MIN: zend_long = zend_long::MIN;
pub const IS_UNDEF: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_LONG: ::core::ffi::c_int = 4;
pub const IS_DOUBLE: ::core::ffi::c_int = 5;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_REFERENCE: ::core::ffi::c_int = 10;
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
pub const GC_IMMUTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
pub const GC_PERSISTENT: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int;
pub const GC_STRING: ::core::ffi::c_int = IS_STRING | GC_NOT_COLLECTABLE << GC_FLAGS_SHIFT;
pub const IS_TYPE_REFCOUNTED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const IS_INTERNED_STRING_EX: ::core::ffi::c_int = IS_STRING;
pub const IS_STRING_EX: ::core::ffi::c_int = IS_STRING | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT;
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
unsafe extern "C" fn zend_string_safe_falloc(
    mut n: size_t,
    mut m: size_t,
    mut l: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> *mut zend_string {
    let mut ret: *mut zend_string = (if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
        _safe_malloc(
            n,
            m,
            (24 as size_t)
                .wrapping_add(l)
                .wrapping_add(1 as size_t)
                .wrapping_add(8 as ::core::ffi::c_int as size_t)
                .wrapping_sub(1 as size_t)
                & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
        )
    } else if php_zend_type_core::value_is_nonzero(fallible as ::core::ffi::c_int) {
        _safe_femalloc(
            n,
            m,
            (24 as size_t)
                .wrapping_add(l)
                .wrapping_add(1 as size_t)
                .wrapping_add(8 as ::core::ffi::c_int as size_t)
                .wrapping_sub(1 as size_t)
                & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
        )
    } else {
        _safe_emalloc(
            n,
            m,
            (24 as size_t)
                .wrapping_add(l)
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
    (*ret).len = n.wrapping_mul(m).wrapping_add(l);
    return ret;
}
#[inline(always)]
unsafe extern "C" fn zend_string_finit(
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> *mut zend_string {
    let mut ret: *mut zend_string =
        zend_string_safe_falloc(len, 1 as size_t, 0 as size_t, persistent, fallible);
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
        str as *const ::core::ffi::c_void,
        len,
    );
    *(&raw mut (*ret).val as *mut ::core::ffi::c_char).offset(len as isize) =
        '\0' as i32 as ::core::ffi::c_char;
    return ret;
}
#[inline(always)]
unsafe extern "C" fn zend_string_finit_fast(
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut fallible: bool,
) -> *mut zend_string {
    if len > 1 as size_t {
        return zend_string_finit(str, len, 0 as ::core::ffi::c_int != 0, fallible);
    } else if php_zend_type_core::value_is_zero(len) {
        return zend_empty_string;
    } else {
        return zend_one_char_string[*str as zend_uchar as usize];
    };
}
#[inline(always)]
unsafe extern "C" fn zend_string_init_fast(
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
) -> *mut zend_string {
    return zend_string_finit_fast(str, len, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn zval_get_double(mut op: *const zval) -> ::core::ffi::c_double {
    return if (zval_get_type(op) as ::core::ffi::c_int == 5 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        (*op).value.dval
    } else {
        zval_get_double_func(op)
    };
}
#[inline(always)]
unsafe extern "C" fn try_convert_to_string(mut op: *mut zval) -> bool {
    if zval_get_type(op) as ::core::ffi::c_int == IS_STRING {
        return 1 as ::core::ffi::c_int != 0;
    }
    return _try_convert_to_string(op);
}
pub const UNSIGNED_FLAG: ::core::ffi::c_int = 32 as ::core::ffi::c_int;
pub const ZEROFILL_FLAG: ::core::ffi::c_int = 64 as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn DBG_INF(msg: *const ::core::ffi::c_char) {}
#[inline]
unsafe extern "C" fn DBG_INF_FMT(format: *const ::core::ffi::c_char, mut args: ...) {}
#[inline]
unsafe extern "C" fn DBG_ENTER(func_name: *const ::core::ffi::c_char) {}
#[no_mangle]
pub static mut mysqlnd_ps_fetch_functions: [st_mysqlnd_perm_bind; 256] = [st_mysqlnd_perm_bind {
    func: None,
    pack_len: 0,
    php_type: 0,
}; 256];
pub const MYSQLND_PS_SKIP_RESULT_W_LEN: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
pub const MYSQLND_PS_SKIP_RESULT_STR: ::core::ffi::c_int = -(2 as ::core::ffi::c_int);
#[inline]
unsafe extern "C" fn ps_fetch_over_read_error(mut row: *mut *const zend_uchar) {
    php_error_docref(
        ::core::ptr::null::<::core::ffi::c_char>(),
        E_WARNING,
        b"Malformed server packet. Field length pointing after the end of packet\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    *row = ::core::ptr::null::<zend_uchar>();
}
#[inline]
unsafe extern "C" fn ps_fetch_is_packet_over_read_with_variable_length(
    pack_len: ::core::ffi::c_uint,
    mut row: *mut *const zend_uchar,
    mut p: *const zend_uchar,
    mut length: ::core::ffi::c_uint,
) -> bool {
    if pack_len == 0 as ::core::ffi::c_uint {
        return false_0 != 0;
    }
    let mut length_len: size_t = (*row).offset_from(p) as ::core::ffi::c_long as size_t;
    if length as size_t > (pack_len as size_t).wrapping_sub(length_len) {
        ps_fetch_over_read_error(row);
        return true_0 != 0;
    }
    return false_0 != 0;
}
#[inline]
unsafe extern "C" fn ps_fetch_is_packet_over_read_with_static_length(
    pack_len: ::core::ffi::c_uint,
    mut row: *mut *const zend_uchar,
    mut length: ::core::ffi::c_uint,
) -> bool {
    if pack_len > 0 as ::core::ffi::c_uint && length > pack_len {
        ps_fetch_over_read_error(row);
        return true_0 != 0;
    }
    return false_0 != 0;
}
#[inline]
unsafe extern "C" fn ps_fetch_is_length_too_short(
    mut row: *mut *const zend_uchar,
    length: zend_ulong,
    min_length: ::core::ffi::c_uint,
) -> bool {
    if (length < min_length as zend_ulong) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Malformed server packet. Field length is too short for the field type\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        *row = ::core::ptr::null::<zend_uchar>();
        return true_0 != 0;
    }
    return false_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn ps_fetch_from_1_to_8_bytes(
    mut zv: *mut zval,
    field: *const MYSQLND_FIELD,
    pack_len: ::core::ffi::c_uint,
    mut row: *mut *const zend_uchar,
    mut byte_count: ::core::ffi::c_uint,
) {
    if ps_fetch_is_packet_over_read_with_static_length(pack_len, row, byte_count)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        return;
    }
    let mut is_bit: bool = (*field).type_0 as ::core::ffi::c_uint
        == MYSQL_TYPE_BIT as ::core::ffi::c_int as ::core::ffi::c_uint;
    DBG_ENTER(b"ps_fetch_from_1_to_8_bytes\0" as *const u8 as *const ::core::ffi::c_char);
    DBG_INF_FMT(
        b"zv=%p byte_count=%u\0" as *const u8 as *const ::core::ffi::c_char,
        zv,
        byte_count,
    );
    if php_zend_type_core::flags_any_set((*field).flags, UNSIGNED_FLAG as ::core::ffi::c_uint) {
        let mut uval: uint64_t = 0 as uint64_t;
        match byte_count {
            8 => {
                uval = if php_zend_type_core::value_is_nonzero(is_bit as ::core::ffi::c_int) {
                    ((*(*row as *mut ::core::ffi::c_uchar).offset(7 as ::core::ffi::c_int as isize)
                        as uint32_t)
                        .wrapping_add(
                            (*(*row as *mut ::core::ffi::c_uchar)
                                .offset(6 as ::core::ffi::c_int as isize)
                                as uint32_t)
                                << 8 as ::core::ffi::c_int,
                        )
                        .wrapping_add(
                            (*(*row as *mut ::core::ffi::c_uchar)
                                .offset(5 as ::core::ffi::c_int as isize)
                                as uint32_t)
                                << 16 as ::core::ffi::c_int,
                        )
                        .wrapping_add(
                            (*(*row as *mut ::core::ffi::c_uchar)
                                .offset(4 as ::core::ffi::c_int as isize)
                                as uint32_t)
                                << 24 as ::core::ffi::c_int,
                        ) as uint64_t)
                        .wrapping_add(
                            ((*(*row as *mut ::core::ffi::c_uchar)
                                .offset(3 as ::core::ffi::c_int as isize)
                                as uint32_t)
                                .wrapping_add(
                                    (*(*row as *mut ::core::ffi::c_uchar)
                                        .offset(2 as ::core::ffi::c_int as isize)
                                        as uint32_t)
                                        << 8 as ::core::ffi::c_int,
                                )
                                .wrapping_add(
                                    (*(*row as *mut ::core::ffi::c_uchar)
                                        .offset(1 as ::core::ffi::c_int as isize)
                                        as uint32_t)
                                        << 16 as ::core::ffi::c_int,
                                )
                                .wrapping_add(
                                    (*(*row as *mut ::core::ffi::c_uchar)
                                        .offset(0 as ::core::ffi::c_int as isize)
                                        as uint32_t)
                                        << 24 as ::core::ffi::c_int,
                                ) as uint64_t)
                                << 32 as ::core::ffi::c_int,
                        )
                } else {
                    ((*(*row).offset(0 as ::core::ffi::c_int as isize) as uint32_t)
                        .wrapping_add(
                            (*(*row).offset(1 as ::core::ffi::c_int as isize) as uint32_t)
                                << 8 as ::core::ffi::c_int,
                        )
                        .wrapping_add(
                            (*(*row).offset(2 as ::core::ffi::c_int as isize) as uint32_t)
                                << 16 as ::core::ffi::c_int,
                        )
                        .wrapping_add(
                            (*(*row).offset(3 as ::core::ffi::c_int as isize) as uint32_t)
                                << 24 as ::core::ffi::c_int,
                        ) as uint64_t)
                        .wrapping_add(
                            ((*(*row).offset(4 as ::core::ffi::c_int as isize) as uint32_t)
                                .wrapping_add(
                                    (*(*row).offset(5 as ::core::ffi::c_int as isize) as uint32_t)
                                        << 8 as ::core::ffi::c_int,
                                )
                                .wrapping_add(
                                    (*(*row).offset(6 as ::core::ffi::c_int as isize) as uint32_t)
                                        << 16 as ::core::ffi::c_int,
                                )
                                .wrapping_add(
                                    (*(*row).offset(7 as ::core::ffi::c_int as isize) as uint32_t)
                                        << 24 as ::core::ffi::c_int,
                                ) as uint64_t)
                                << 32 as ::core::ffi::c_int,
                        )
                };
            }
            7 => {
                uval = ((*(*row as *mut ::core::ffi::c_uchar)
                    .offset(6 as ::core::ffi::c_int as isize) as uint32_t)
                    .wrapping_add(
                        (*(*row as *mut ::core::ffi::c_uchar)
                            .offset(5 as ::core::ffi::c_int as isize)
                            as uint32_t)
                            << 8 as ::core::ffi::c_int,
                    )
                    .wrapping_add(
                        (*(*row as *mut ::core::ffi::c_uchar)
                            .offset(4 as ::core::ffi::c_int as isize)
                            as uint32_t)
                            << 16 as ::core::ffi::c_int,
                    )
                    .wrapping_add(
                        (*(*row as *mut ::core::ffi::c_uchar)
                            .offset(3 as ::core::ffi::c_int as isize)
                            as uint32_t)
                            << 24 as ::core::ffi::c_int,
                    ) as uint64_t)
                    .wrapping_add(
                        ((*(*row as *mut ::core::ffi::c_uchar)
                            .offset(2 as ::core::ffi::c_int as isize)
                            as uint32_t)
                            .wrapping_add(
                                (*(*row as *mut ::core::ffi::c_uchar)
                                    .offset(1 as ::core::ffi::c_int as isize)
                                    as uint32_t)
                                    << 8 as ::core::ffi::c_int,
                            )
                            .wrapping_add(
                                (*(*row as *mut ::core::ffi::c_uchar)
                                    .offset(0 as ::core::ffi::c_int as isize)
                                    as uint32_t)
                                    << 16 as ::core::ffi::c_int,
                            ) as uint64_t)
                            << 32 as ::core::ffi::c_int,
                    );
            }
            6 => {
                uval = ((*(*row as *mut ::core::ffi::c_uchar)
                    .offset(5 as ::core::ffi::c_int as isize) as uint32_t)
                    .wrapping_add(
                        (*(*row as *mut ::core::ffi::c_uchar)
                            .offset(4 as ::core::ffi::c_int as isize)
                            as uint32_t)
                            << 8 as ::core::ffi::c_int,
                    )
                    .wrapping_add(
                        (*(*row as *mut ::core::ffi::c_uchar)
                            .offset(3 as ::core::ffi::c_int as isize)
                            as uint32_t)
                            << 16 as ::core::ffi::c_int,
                    )
                    .wrapping_add(
                        (*(*row as *mut ::core::ffi::c_uchar)
                            .offset(2 as ::core::ffi::c_int as isize)
                            as uint32_t)
                            << 24 as ::core::ffi::c_int,
                    ) as uint64_t)
                    .wrapping_add(
                        ((*(*row as *mut ::core::ffi::c_uchar)
                            .offset(1 as ::core::ffi::c_int as isize)
                            as uint32_t)
                            .wrapping_add(
                                (*(*row as *mut ::core::ffi::c_uchar)
                                    .offset(0 as ::core::ffi::c_int as isize)
                                    as uint32_t)
                                    << 8 as ::core::ffi::c_int,
                            ) as uint64_t)
                            << 32 as ::core::ffi::c_int,
                    );
            }
            5 => {
                uval = ((*(*row as *mut ::core::ffi::c_uchar)
                    .offset(4 as ::core::ffi::c_int as isize) as uint32_t)
                    .wrapping_add(
                        (*(*row as *mut ::core::ffi::c_uchar)
                            .offset(3 as ::core::ffi::c_int as isize)
                            as uint32_t)
                            << 8 as ::core::ffi::c_int,
                    )
                    .wrapping_add(
                        (*(*row as *mut ::core::ffi::c_uchar)
                            .offset(2 as ::core::ffi::c_int as isize)
                            as uint32_t)
                            << 16 as ::core::ffi::c_int,
                    )
                    .wrapping_add(
                        (*(*row as *mut ::core::ffi::c_uchar)
                            .offset(1 as ::core::ffi::c_int as isize)
                            as uint32_t)
                            << 24 as ::core::ffi::c_int,
                    ) as uint64_t)
                    .wrapping_add(
                        (*(*row as *mut ::core::ffi::c_uchar)
                            .offset(0 as ::core::ffi::c_int as isize)
                            as uint64_t)
                            << 32 as ::core::ffi::c_int,
                    );
            }
            4 => {
                uval = if php_zend_type_core::value_is_nonzero(is_bit as ::core::ffi::c_int) {
                    (*(*row as *mut ::core::ffi::c_uchar).offset(3 as ::core::ffi::c_int as isize)
                        as uint32_t)
                        .wrapping_add(
                            (*(*row as *mut ::core::ffi::c_uchar)
                                .offset(2 as ::core::ffi::c_int as isize)
                                as uint32_t)
                                << 8 as ::core::ffi::c_int,
                        )
                        .wrapping_add(
                            (*(*row as *mut ::core::ffi::c_uchar)
                                .offset(1 as ::core::ffi::c_int as isize)
                                as uint32_t)
                                << 16 as ::core::ffi::c_int,
                        )
                        .wrapping_add(
                            (*(*row as *mut ::core::ffi::c_uchar)
                                .offset(0 as ::core::ffi::c_int as isize)
                                as uint32_t)
                                << 24 as ::core::ffi::c_int,
                        ) as uint64_t
                } else {
                    (*(*row).offset(0 as ::core::ffi::c_int as isize) as uint32_t)
                        .wrapping_add(
                            (*(*row).offset(1 as ::core::ffi::c_int as isize) as uint32_t)
                                << 8 as ::core::ffi::c_int,
                        )
                        .wrapping_add(
                            (*(*row).offset(2 as ::core::ffi::c_int as isize) as uint32_t)
                                << 16 as ::core::ffi::c_int,
                        )
                        .wrapping_add(
                            (*(*row).offset(3 as ::core::ffi::c_int as isize) as uint32_t)
                                << 24 as ::core::ffi::c_int,
                        ) as uint64_t
                };
            }
            3 => {
                uval = if php_zend_type_core::value_is_nonzero(is_bit as ::core::ffi::c_int) {
                    (*(*row as *mut ::core::ffi::c_uchar).offset(2 as ::core::ffi::c_int as isize)
                        as uint32_t)
                        .wrapping_add(
                            (*(*row as *mut ::core::ffi::c_uchar)
                                .offset(1 as ::core::ffi::c_int as isize)
                                as uint32_t)
                                << 8 as ::core::ffi::c_int,
                        )
                        .wrapping_add(
                            (*(*row as *mut ::core::ffi::c_uchar)
                                .offset(0 as ::core::ffi::c_int as isize)
                                as uint32_t)
                                << 16 as ::core::ffi::c_int,
                        ) as uint64_t
                } else {
                    (*(*row).offset(0 as ::core::ffi::c_int as isize) as uint32_t)
                        .wrapping_add(
                            (*(*row).offset(1 as ::core::ffi::c_int as isize) as uint32_t)
                                << 8 as ::core::ffi::c_int,
                        )
                        .wrapping_add(
                            (*(*row).offset(2 as ::core::ffi::c_int as isize) as uint32_t)
                                << 16 as ::core::ffi::c_int,
                        ) as uint64_t
                };
            }
            2 => {
                uval = if php_zend_type_core::value_is_nonzero(is_bit as ::core::ffi::c_int) {
                    (*(*row as *mut ::core::ffi::c_uchar).offset(1 as ::core::ffi::c_int as isize)
                        as uint16_t as ::core::ffi::c_int
                        + ((*(*row as *mut ::core::ffi::c_uchar)
                            .offset(0 as ::core::ffi::c_int as isize)
                            as uint16_t as ::core::ffi::c_int)
                            << 8 as ::core::ffi::c_int)) as uint16_t as uint64_t
                } else {
                    (*(*row).offset(0 as ::core::ffi::c_int as isize) as uint16_t
                        as ::core::ffi::c_int
                        + ((*(*row).offset(1 as ::core::ffi::c_int as isize) as uint16_t
                            as ::core::ffi::c_int)
                            << 8 as ::core::ffi::c_int)) as uint16_t as uint64_t
                };
            }
            1 => {
                uval = *(*row as *mut uint8_t) as uint64_t;
            }
            _ => {}
        }
        if php_zend_type_core::flags_any_set((*field).flags, ZEROFILL_FLAG as ::core::ffi::c_uint) {
            DBG_INF(b"stringify due to zerofill\0" as *const u8 as *const ::core::ffi::c_char);
            let mut __z: *mut zval = zv;
            let mut __s: *mut zend_string = zend_strpprintf(
                0 as size_t,
                b"%0*lu\0" as *const u8 as *const ::core::ffi::c_char,
                (*field).length as ::core::ffi::c_int,
                uval,
            );
            (*__z).value.str_0 = __s as *mut zend_string;
            (*__z).u1.type_info =
                (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
                    IS_INTERNED_STRING_EX
                } else {
                    IS_STRING_EX
                }) as uint32_t;
        } else if byte_count < 8 as ::core::ffi::c_uint
            || uval as ::core::ffi::c_ulonglong <= 9223372036854775807 as ::core::ffi::c_ulonglong
        {
            let mut __z_0: *mut zval = zv;
            (*__z_0).value.lval = uval as zend_long;
            (*__z_0).u1.type_info = IS_LONG as uint32_t;
        } else {
            DBG_INF(b"stringify\0" as *const u8 as *const ::core::ffi::c_char);
            let mut __z_1: *mut zval = zv;
            let mut __s_0: *mut zend_string = zend_u64_to_str(uval);
            (*__z_1).value.str_0 = __s_0 as *mut zend_string;
            (*__z_1).u1.type_info =
                (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s_0).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
                    IS_INTERNED_STRING_EX
                } else {
                    IS_STRING_EX
                }) as uint32_t;
        }
    } else {
        let mut lval: int64_t = 0 as int64_t;
        match byte_count {
            8 => {
                lval = ((*(*row).offset(0 as ::core::ffi::c_int as isize) as uint32_t)
                    .wrapping_add(
                        (*(*row).offset(1 as ::core::ffi::c_int as isize) as uint32_t)
                            << 8 as ::core::ffi::c_int,
                    )
                    .wrapping_add(
                        (*(*row).offset(2 as ::core::ffi::c_int as isize) as uint32_t)
                            << 16 as ::core::ffi::c_int,
                    )
                    .wrapping_add(
                        (*(*row).offset(3 as ::core::ffi::c_int as isize) as uint32_t)
                            << 24 as ::core::ffi::c_int,
                    ) as uint64_t)
                    .wrapping_add(
                        ((*(*row).offset(4 as ::core::ffi::c_int as isize) as uint32_t)
                            .wrapping_add(
                                (*(*row).offset(5 as ::core::ffi::c_int as isize) as uint32_t)
                                    << 8 as ::core::ffi::c_int,
                            )
                            .wrapping_add(
                                (*(*row).offset(6 as ::core::ffi::c_int as isize) as uint32_t)
                                    << 16 as ::core::ffi::c_int,
                            )
                            .wrapping_add(
                                (*(*row).offset(7 as ::core::ffi::c_int as isize) as uint32_t)
                                    << 24 as ::core::ffi::c_int,
                            ) as uint64_t)
                            << 32 as ::core::ffi::c_int,
                    ) as int64_t;
            }
            4 => {
                lval = (*(*row).offset(0 as ::core::ffi::c_int as isize) as uint32_t)
                    .wrapping_add(
                        (*(*row).offset(1 as ::core::ffi::c_int as isize) as uint32_t)
                            << 8 as ::core::ffi::c_int,
                    )
                    .wrapping_add(
                        (*(*row).offset(2 as ::core::ffi::c_int as isize) as uint32_t)
                            << 16 as ::core::ffi::c_int,
                    )
                    .wrapping_add(
                        (*(*row).offset(3 as ::core::ffi::c_int as isize) as uint32_t)
                            << 24 as ::core::ffi::c_int,
                    ) as int32_t as int64_t;
            }
            3 => {
                lval = (if *(*row).offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    & 128 as ::core::ffi::c_int
                    != 0
                {
                    (255 as ::core::ffi::c_long as uint32_t) << 24 as ::core::ffi::c_int
                        | (*(*row).offset(2 as ::core::ffi::c_int as isize) as uint32_t)
                            << 16 as ::core::ffi::c_int
                        | (*(*row).offset(1 as ::core::ffi::c_int as isize) as uint32_t)
                            << 8 as ::core::ffi::c_int
                        | *(*row).offset(0 as ::core::ffi::c_int as isize) as uint32_t
                } else {
                    (*(*row).offset(2 as ::core::ffi::c_int as isize) as uint32_t)
                        << 16 as ::core::ffi::c_int
                        | (*(*row).offset(1 as ::core::ffi::c_int as isize) as uint32_t)
                            << 8 as ::core::ffi::c_int
                        | *(*row).offset(0 as ::core::ffi::c_int as isize) as uint32_t
                }) as int32_t as int64_t;
            }
            2 => {
                lval = (*(*row).offset(0 as ::core::ffi::c_int as isize) as int16_t
                    as ::core::ffi::c_int
                    + ((*(*row).offset(1 as ::core::ffi::c_int as isize) as int16_t
                        as ::core::ffi::c_int)
                        << 8 as ::core::ffi::c_int)) as int16_t as int64_t;
            }
            1 => {
                lval = *(*row as *mut int8_t) as int64_t;
            }
            _ => {}
        }
        let mut __z_2: *mut zval = zv;
        (*__z_2).value.lval = lval;
        (*__z_2).u1.type_info = IS_LONG as uint32_t;
    }
    *row = (*row).offset(byte_count as isize);
}
unsafe extern "C" fn ps_fetch_null(
    mut zv: *mut zval,
    field: *const MYSQLND_FIELD,
    pack_len: ::core::ffi::c_uint,
    mut row: *mut *const zend_uchar,
) {
    (*zv).u1.type_info = IS_NULL as uint32_t;
}
unsafe extern "C" fn ps_fetch_int8(
    mut zv: *mut zval,
    field: *const MYSQLND_FIELD,
    pack_len: ::core::ffi::c_uint,
    mut row: *mut *const zend_uchar,
) {
    ps_fetch_from_1_to_8_bytes(zv, field, pack_len, row, 1 as ::core::ffi::c_uint);
}
unsafe extern "C" fn ps_fetch_int16(
    mut zv: *mut zval,
    field: *const MYSQLND_FIELD,
    pack_len: ::core::ffi::c_uint,
    mut row: *mut *const zend_uchar,
) {
    ps_fetch_from_1_to_8_bytes(zv, field, pack_len, row, 2 as ::core::ffi::c_uint);
}
unsafe extern "C" fn ps_fetch_int32(
    mut zv: *mut zval,
    field: *const MYSQLND_FIELD,
    pack_len: ::core::ffi::c_uint,
    mut row: *mut *const zend_uchar,
) {
    ps_fetch_from_1_to_8_bytes(zv, field, pack_len, row, 4 as ::core::ffi::c_uint);
}
unsafe extern "C" fn ps_fetch_int64(
    mut zv: *mut zval,
    field: *const MYSQLND_FIELD,
    pack_len: ::core::ffi::c_uint,
    mut row: *mut *const zend_uchar,
) {
    ps_fetch_from_1_to_8_bytes(zv, field, pack_len, row, 8 as ::core::ffi::c_uint);
}
unsafe extern "C" fn ps_fetch_float(
    mut zv: *mut zval,
    field: *const MYSQLND_FIELD,
    pack_len: ::core::ffi::c_uint,
    mut row: *mut *const zend_uchar,
) {
    let mut fval: ::core::ffi::c_float = 0.;
    let mut dval: ::core::ffi::c_double = 0.;
    DBG_ENTER(b"ps_fetch_float\0" as *const u8 as *const ::core::ffi::c_char);
    if ps_fetch_is_packet_over_read_with_static_length(pack_len, row, 4 as ::core::ffi::c_uint)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        return;
    }
    memcpy(
        &raw mut fval as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        *row as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_float>() as size_t,
    );
    *row = (*row).offset(4 as ::core::ffi::c_int as isize);
    DBG_INF_FMT(
        b"value=%f\0" as *const u8 as *const ::core::ffi::c_char,
        fval as ::core::ffi::c_double,
    );
    dval = mysql_float_to_double(
        fval,
        if (*field).decimals >= NOT_FIXED_DEC as ::core::ffi::c_uint {
            -(1 as ::core::ffi::c_int)
        } else {
            (*field).decimals as ::core::ffi::c_int
        },
    );
    let mut __z: *mut zval = zv;
    (*__z).value.dval = dval;
    (*__z).u1.type_info = IS_DOUBLE as uint32_t;
}
pub const NOT_FIXED_DEC: ::core::ffi::c_int = 31 as ::core::ffi::c_int;
unsafe extern "C" fn ps_fetch_double(
    mut zv: *mut zval,
    field: *const MYSQLND_FIELD,
    pack_len: ::core::ffi::c_uint,
    mut row: *mut *const zend_uchar,
) {
    let mut value: ::core::ffi::c_double = 0.;
    DBG_ENTER(b"ps_fetch_double\0" as *const u8 as *const ::core::ffi::c_char);
    if ps_fetch_is_packet_over_read_with_static_length(pack_len, row, 8 as ::core::ffi::c_uint)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        return;
    }
    memcpy(
        &raw mut value as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        *row as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
    );
    let mut __z: *mut zval = zv;
    (*__z).value.dval = value;
    (*__z).u1.type_info = IS_DOUBLE as uint32_t;
    *row = (*row).offset(8 as ::core::ffi::c_int as isize);
    DBG_INF_FMT(
        b"value=%f\0" as *const u8 as *const ::core::ffi::c_char,
        value,
    );
}
unsafe extern "C" fn ps_fetch_time(
    mut zv: *mut zval,
    field: *const MYSQLND_FIELD,
    pack_len: ::core::ffi::c_uint,
    mut row: *mut *const zend_uchar,
) {
    let mut t: st_mysqlnd_time = st_mysqlnd_time {
        year: 0,
        month: 0,
        day: 0,
        hour: 0,
        minute: 0,
        second: 0,
        second_part: 0,
        neg: false,
        time_type: MYSQLND_TIMESTAMP_DATE,
    };
    let mut length: zend_ulong = 0;
    let mut p: *const zend_uchar = *row;
    DBG_ENTER(b"ps_fetch_time\0" as *const u8 as *const ::core::ffi::c_char);
    length = php_mysqlnd_net_field_length(row, pack_len as size_t);
    if php_zend_type_core::value_is_nonzero(length) {
        if ps_fetch_is_packet_over_read_with_variable_length(
            pack_len,
            row,
            p,
            length as ::core::ffi::c_uint,
        ) as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            return;
        }
        if ps_fetch_is_length_too_short(row, length, 8 as ::core::ffi::c_uint) as ::core::ffi::c_int
            as ::core::ffi::c_long
            != 0
        {
            return;
        }
        let mut to: *const zend_uchar = *row;
        t.time_type = MYSQLND_TIMESTAMP_TIME;
        t.neg = *to.offset(0 as ::core::ffi::c_int as isize) != 0;
        t.day = (*to
            .offset(1 as ::core::ffi::c_int as isize)
            .offset(0 as ::core::ffi::c_int as isize) as uint32_t)
            .wrapping_add(
                (*to.offset(1 as ::core::ffi::c_int as isize)
                    .offset(1 as ::core::ffi::c_int as isize) as uint32_t)
                    << 8 as ::core::ffi::c_int,
            )
            .wrapping_add(
                (*to.offset(1 as ::core::ffi::c_int as isize)
                    .offset(2 as ::core::ffi::c_int as isize) as uint32_t)
                    << 16 as ::core::ffi::c_int,
            )
            .wrapping_add(
                (*to.offset(1 as ::core::ffi::c_int as isize)
                    .offset(3 as ::core::ffi::c_int as isize) as uint32_t)
                    << 24 as ::core::ffi::c_int,
            ) as int32_t as zend_ulong as ::core::ffi::c_uint;
        t.hour = *to.offset(5 as ::core::ffi::c_int as isize) as ::core::ffi::c_uint;
        t.minute = *to.offset(6 as ::core::ffi::c_int as isize) as ::core::ffi::c_uint;
        t.second = *to.offset(7 as ::core::ffi::c_int as isize) as ::core::ffi::c_uint;
        t.second_part = if length >= 12 as zend_ulong {
            (*to.offset(8 as ::core::ffi::c_int as isize)
                .offset(0 as ::core::ffi::c_int as isize) as uint32_t)
                .wrapping_add(
                    (*to.offset(8 as ::core::ffi::c_int as isize)
                        .offset(1 as ::core::ffi::c_int as isize) as uint32_t)
                        << 8 as ::core::ffi::c_int,
                )
                .wrapping_add(
                    (*to.offset(8 as ::core::ffi::c_int as isize)
                        .offset(2 as ::core::ffi::c_int as isize) as uint32_t)
                        << 16 as ::core::ffi::c_int,
                )
                .wrapping_add(
                    (*to.offset(8 as ::core::ffi::c_int as isize)
                        .offset(3 as ::core::ffi::c_int as isize) as uint32_t)
                        << 24 as ::core::ffi::c_int,
                ) as int32_t as zend_ulong
        } else {
            0 as zend_ulong
        };
        t.month = 0 as ::core::ffi::c_uint;
        t.year = t.month;
        if php_zend_type_core::value_is_nonzero(t.day) {
            t.hour = t
                .hour
                .wrapping_add(t.day.wrapping_mul(24 as ::core::ffi::c_uint));
            t.day = 0 as ::core::ffi::c_uint;
        }
        *row = (*row).offset(length as isize);
    } else {
        memset(
            &raw mut t as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<st_mysqlnd_time>() as size_t,
        );
        t.time_type = MYSQLND_TIMESTAMP_TIME;
    }
    if (*field).decimals > 0 as ::core::ffi::c_uint && (*field).decimals < 7 as ::core::ffi::c_uint
    {
        let mut __z: *mut zval = zv;
        let mut __s: *mut zend_string = zend_strpprintf(
            0 as size_t,
            b"%s%02u:%02u:%02u.%0*u\0" as *const u8 as *const ::core::ffi::c_char,
            if php_zend_type_core::value_is_nonzero(t.neg as ::core::ffi::c_int) {
                b"-\0" as *const u8 as *const ::core::ffi::c_char
            } else {
                b"\0" as *const u8 as *const ::core::ffi::c_char
            },
            t.hour,
            t.minute,
            t.second,
            (*field).decimals,
            (t.second_part as ::core::ffi::c_double
                / pow(
                    10 as ::core::ffi::c_int as ::core::ffi::c_double,
                    (6 as ::core::ffi::c_uint).wrapping_sub((*field).decimals)
                        as ::core::ffi::c_double,
                )) as uint32_t,
        );
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info =
            (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
                IS_INTERNED_STRING_EX
            } else {
                IS_STRING_EX
            }) as uint32_t;
    } else {
        let mut __z_0: *mut zval = zv;
        let mut __s_0: *mut zend_string = zend_strpprintf(
            0 as size_t,
            b"%s%02u:%02u:%02u\0" as *const u8 as *const ::core::ffi::c_char,
            if php_zend_type_core::value_is_nonzero(t.neg as ::core::ffi::c_int) {
                b"-\0" as *const u8 as *const ::core::ffi::c_char
            } else {
                b"\0" as *const u8 as *const ::core::ffi::c_char
            },
            t.hour,
            t.minute,
            t.second,
        );
        (*__z_0).value.str_0 = __s_0 as *mut zend_string;
        (*__z_0).u1.type_info =
            (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s_0).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
                IS_INTERNED_STRING_EX
            } else {
                IS_STRING_EX
            }) as uint32_t;
    };
}
unsafe extern "C" fn ps_fetch_date(
    mut zv: *mut zval,
    field: *const MYSQLND_FIELD,
    pack_len: ::core::ffi::c_uint,
    mut row: *mut *const zend_uchar,
) {
    let mut t: st_mysqlnd_time = st_mysqlnd_time {
        year: 0 as ::core::ffi::c_uint,
        month: 0,
        day: 0,
        hour: 0,
        minute: 0,
        second: 0,
        second_part: 0,
        neg: false,
        time_type: MYSQLND_TIMESTAMP_DATE,
    };
    let mut length: zend_ulong = 0;
    let mut p: *const zend_uchar = *row;
    DBG_ENTER(b"ps_fetch_date\0" as *const u8 as *const ::core::ffi::c_char);
    length = php_mysqlnd_net_field_length(row, pack_len as size_t);
    if php_zend_type_core::value_is_nonzero(length) {
        if ps_fetch_is_packet_over_read_with_variable_length(
            pack_len,
            row,
            p,
            length as ::core::ffi::c_uint,
        ) as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            return;
        }
        if ps_fetch_is_length_too_short(row, length, 4 as ::core::ffi::c_uint) as ::core::ffi::c_int
            as ::core::ffi::c_long
            != 0
        {
            return;
        }
        let mut to: *const zend_uchar = *row;
        t.time_type = MYSQLND_TIMESTAMP_DATE;
        t.neg = 0 as ::core::ffi::c_int != 0;
        t.second = 0 as ::core::ffi::c_uint;
        t.minute = t.second;
        t.hour = t.minute;
        t.second_part = t.hour as zend_ulong;
        t.year = (*to.offset(0 as ::core::ffi::c_int as isize) as int16_t as ::core::ffi::c_int
            + ((*to.offset(1 as ::core::ffi::c_int as isize) as int16_t as ::core::ffi::c_int)
                << 8 as ::core::ffi::c_int)) as int16_t as ::core::ffi::c_uint;
        t.month = *to.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_uint;
        t.day = *to.offset(3 as ::core::ffi::c_int as isize) as ::core::ffi::c_uint;
        *row = (*row).offset(length as isize);
    } else {
        memset(
            &raw mut t as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<st_mysqlnd_time>() as size_t,
        );
        t.time_type = MYSQLND_TIMESTAMP_DATE;
    }
    let mut __z: *mut zval = zv;
    let mut __s: *mut zend_string = zend_strpprintf(
        0 as size_t,
        b"%04u-%02u-%02u\0" as *const u8 as *const ::core::ffi::c_char,
        t.year,
        t.month,
        t.day,
    );
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info =
        (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
            IS_INTERNED_STRING_EX
        } else {
            IS_STRING_EX
        }) as uint32_t;
}
unsafe extern "C" fn ps_fetch_datetime(
    mut zv: *mut zval,
    field: *const MYSQLND_FIELD,
    pack_len: ::core::ffi::c_uint,
    mut row: *mut *const zend_uchar,
) {
    let mut t: st_mysqlnd_time = st_mysqlnd_time {
        year: 0,
        month: 0,
        day: 0,
        hour: 0,
        minute: 0,
        second: 0,
        second_part: 0,
        neg: false,
        time_type: MYSQLND_TIMESTAMP_DATE,
    };
    let mut length: zend_ulong = 0;
    let mut p: *const zend_uchar = *row;
    DBG_ENTER(b"ps_fetch_datetime\0" as *const u8 as *const ::core::ffi::c_char);
    length = php_mysqlnd_net_field_length(row, pack_len as size_t);
    if php_zend_type_core::value_is_nonzero(length) {
        if ps_fetch_is_packet_over_read_with_variable_length(
            pack_len,
            row,
            p,
            length as ::core::ffi::c_uint,
        ) as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            return;
        }
        if ps_fetch_is_length_too_short(row, length, 4 as ::core::ffi::c_uint) as ::core::ffi::c_int
            as ::core::ffi::c_long
            != 0
        {
            return;
        }
        let mut to: *const zend_uchar = *row;
        t.time_type = MYSQLND_TIMESTAMP_DATETIME;
        t.neg = 0 as ::core::ffi::c_int != 0;
        t.year = (*to.offset(0 as ::core::ffi::c_int as isize) as int16_t as ::core::ffi::c_int
            + ((*to.offset(1 as ::core::ffi::c_int as isize) as int16_t as ::core::ffi::c_int)
                << 8 as ::core::ffi::c_int)) as int16_t as ::core::ffi::c_uint;
        t.month = *to.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_uint;
        t.day = *to.offset(3 as ::core::ffi::c_int as isize) as ::core::ffi::c_uint;
        if length >= 7 as zend_ulong {
            t.hour = *to.offset(4 as ::core::ffi::c_int as isize) as ::core::ffi::c_uint;
            t.minute = *to.offset(5 as ::core::ffi::c_int as isize) as ::core::ffi::c_uint;
            t.second = *to.offset(6 as ::core::ffi::c_int as isize) as ::core::ffi::c_uint;
        } else {
            t.second = 0 as ::core::ffi::c_uint;
            t.minute = t.second;
            t.hour = t.minute;
        }
        t.second_part = if length >= 11 as zend_ulong {
            (*to.offset(7 as ::core::ffi::c_int as isize)
                .offset(0 as ::core::ffi::c_int as isize) as uint32_t)
                .wrapping_add(
                    (*to.offset(7 as ::core::ffi::c_int as isize)
                        .offset(1 as ::core::ffi::c_int as isize) as uint32_t)
                        << 8 as ::core::ffi::c_int,
                )
                .wrapping_add(
                    (*to.offset(7 as ::core::ffi::c_int as isize)
                        .offset(2 as ::core::ffi::c_int as isize) as uint32_t)
                        << 16 as ::core::ffi::c_int,
                )
                .wrapping_add(
                    (*to.offset(7 as ::core::ffi::c_int as isize)
                        .offset(3 as ::core::ffi::c_int as isize) as uint32_t)
                        << 24 as ::core::ffi::c_int,
                ) as int32_t as zend_ulong
        } else {
            0 as zend_ulong
        };
        *row = (*row).offset(length as isize);
    } else {
        memset(
            &raw mut t as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<st_mysqlnd_time>() as size_t,
        );
        t.time_type = MYSQLND_TIMESTAMP_DATETIME;
    }
    if (*field).decimals > 0 as ::core::ffi::c_uint && (*field).decimals < 7 as ::core::ffi::c_uint
    {
        let mut __z: *mut zval = zv;
        let mut __s: *mut zend_string = zend_strpprintf(
            0 as size_t,
            b"%04u-%02u-%02u %02u:%02u:%02u.%0*u\0" as *const u8 as *const ::core::ffi::c_char,
            t.year,
            t.month,
            t.day,
            t.hour,
            t.minute,
            t.second,
            (*field).decimals,
            (t.second_part as ::core::ffi::c_double
                / pow(
                    10 as ::core::ffi::c_int as ::core::ffi::c_double,
                    (6 as ::core::ffi::c_uint).wrapping_sub((*field).decimals)
                        as ::core::ffi::c_double,
                )) as uint32_t,
        );
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info =
            (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
                IS_INTERNED_STRING_EX
            } else {
                IS_STRING_EX
            }) as uint32_t;
    } else {
        let mut __z_0: *mut zval = zv;
        let mut __s_0: *mut zend_string = zend_strpprintf(
            0 as size_t,
            b"%04u-%02u-%02u %02u:%02u:%02u\0" as *const u8 as *const ::core::ffi::c_char,
            t.year,
            t.month,
            t.day,
            t.hour,
            t.minute,
            t.second,
        );
        (*__z_0).value.str_0 = __s_0 as *mut zend_string;
        (*__z_0).u1.type_info =
            (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s_0).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
                IS_INTERNED_STRING_EX
            } else {
                IS_STRING_EX
            }) as uint32_t;
    };
}
unsafe extern "C" fn ps_fetch_string(
    mut zv: *mut zval,
    field: *const MYSQLND_FIELD,
    pack_len: ::core::ffi::c_uint,
    mut row: *mut *const zend_uchar,
) {
    let mut p: *const zend_uchar = *row;
    let length: zend_ulong = php_mysqlnd_net_field_length(row, pack_len as size_t) as zend_ulong;
    if ps_fetch_is_packet_over_read_with_variable_length(
        pack_len,
        row,
        p,
        length as ::core::ffi::c_uint,
    ) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        return;
    }
    DBG_ENTER(b"ps_fetch_string\0" as *const u8 as *const ::core::ffi::c_char);
    DBG_INF_FMT(
        b"len = %lu\0" as *const u8 as *const ::core::ffi::c_char,
        length,
    );
    DBG_INF(b"copying from the row buffer\0" as *const u8 as *const ::core::ffi::c_char);
    let mut __z: *mut zval = zv;
    let mut __s: *mut zend_string =
        zend_string_init_fast(*row as *mut ::core::ffi::c_char, length as size_t)
            as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info =
        (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
            IS_INTERNED_STRING_EX
        } else {
            IS_STRING_EX
        }) as uint32_t;
    *row = (*row).offset(length as isize);
}
unsafe extern "C" fn ps_fetch_bit(
    mut zv: *mut zval,
    field: *const MYSQLND_FIELD,
    pack_len: ::core::ffi::c_uint,
    mut row: *mut *const zend_uchar,
) {
    let mut p: *const zend_uchar = *row;
    let length: zend_ulong = php_mysqlnd_net_field_length(row, pack_len as size_t) as zend_ulong;
    if ps_fetch_is_packet_over_read_with_variable_length(
        pack_len,
        row,
        p,
        length as ::core::ffi::c_uint,
    ) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        return;
    }
    ps_fetch_from_1_to_8_bytes(zv, field, pack_len, row, length as ::core::ffi::c_uint);
}
#[no_mangle]
pub unsafe extern "C" fn _mysqlnd_init_ps_fetch_subsystem() {
    memset(
        &raw mut mysqlnd_ps_fetch_functions as *mut st_mysqlnd_perm_bind
            as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<[st_mysqlnd_perm_bind; 256]>() as size_t,
    );
    mysqlnd_ps_fetch_functions[MYSQL_TYPE_NULL as ::core::ffi::c_int as usize].func = Some(
        ps_fetch_null
            as unsafe extern "C" fn(
                *mut zval,
                *const MYSQLND_FIELD,
                ::core::ffi::c_uint,
                *mut *const zend_uchar,
            ) -> (),
    )
        as ps_field_fetch_func;
    mysqlnd_ps_fetch_functions[MYSQL_TYPE_NULL as ::core::ffi::c_int as usize].pack_len =
        0 as ::core::ffi::c_int;
    mysqlnd_ps_fetch_functions[MYSQL_TYPE_NULL as ::core::ffi::c_int as usize].php_type =
        IS_NULL as ::core::ffi::c_uint;
    mysqlnd_ps_fetch_functions[MYSQL_TYPE_TINY as ::core::ffi::c_int as usize].func = Some(
        ps_fetch_int8
            as unsafe extern "C" fn(
                *mut zval,
                *const MYSQLND_FIELD,
                ::core::ffi::c_uint,
                *mut *const zend_uchar,
            ) -> (),
    )
        as ps_field_fetch_func;
    mysqlnd_ps_fetch_functions[MYSQL_TYPE_TINY as ::core::ffi::c_int as usize].pack_len =
        1 as ::core::ffi::c_int;
    mysqlnd_ps_fetch_functions[MYSQL_TYPE_TINY as ::core::ffi::c_int as usize].php_type =
        IS_LONG as ::core::ffi::c_uint;
    mysqlnd_ps_fetch_functions[MYSQL_TYPE_SHORT as ::core::ffi::c_int as usize].func = Some(
        ps_fetch_int16
            as unsafe extern "C" fn(
                *mut zval,
                *const MYSQLND_FIELD,
                ::core::ffi::c_uint,
                *mut *const zend_uchar,
            ) -> (),
    )
        as ps_field_fetch_func;
    mysqlnd_ps_fetch_functions[MYSQL_TYPE_SHORT as ::core::ffi::c_int as usize].pack_len =
        2 as ::core::ffi::c_int;
    mysqlnd_ps_fetch_functions[MYSQL_TYPE_SHORT as ::core::ffi::c_int as usize].php_type =
        IS_LONG as ::core::ffi::c_uint;
    mysqlnd_ps_fetch_functions[MYSQL_TYPE_YEAR as ::core::ffi::c_int as usize].func = Some(
        ps_fetch_int16
            as unsafe extern "C" fn(
                *mut zval,
                *const MYSQLND_FIELD,
                ::core::ffi::c_uint,
                *mut *const zend_uchar,
            ) -> (),
    )
        as ps_field_fetch_func;
    mysqlnd_ps_fetch_functions[MYSQL_TYPE_YEAR as ::core::ffi::c_int as usize].pack_len =
        2 as ::core::ffi::c_int;
    mysqlnd_ps_fetch_functions[MYSQL_TYPE_YEAR as ::core::ffi::c_int as usize].php_type =
        IS_LONG as ::core::ffi::c_uint;
    mysqlnd_ps_fetch_functions[MYSQL_TYPE_INT24 as ::core::ffi::c_int as usize].func = Some(
        ps_fetch_int32
            as unsafe extern "C" fn(
                *mut zval,
                *const MYSQLND_FIELD,
                ::core::ffi::c_uint,
                *mut *const zend_uchar,
            ) -> (),
    )
        as ps_field_fetch_func;
    mysqlnd_ps_fetch_functions[MYSQL_TYPE_INT24 as ::core::ffi::c_int as usize].pack_len =
        4 as ::core::ffi::c_int;
    mysqlnd_ps_fetch_functions[MYSQL_TYPE_INT24 as ::core::ffi::c_int as usize].php_type =
        IS_LONG as ::core::ffi::c_uint;
    mysqlnd_ps_fetch_functions[MYSQL_TYPE_LONG as ::core::ffi::c_int as usize].func = Some(
        ps_fetch_int32
            as unsafe extern "C" fn(
                *mut zval,
                *const MYSQLND_FIELD,
                ::core::ffi::c_uint,
                *mut *const zend_uchar,
            ) -> (),
    )
        as ps_field_fetch_func;
    mysqlnd_ps_fetch_functions[MYSQL_TYPE_LONG as ::core::ffi::c_int as usize].pack_len =
        4 as ::core::ffi::c_int;
    mysqlnd_ps_fetch_functions[MYSQL_TYPE_LONG as ::core::ffi::c_int as usize].php_type =
        IS_LONG as ::core::ffi::c_uint;
    mysqlnd_ps_fetch_functions[MYSQL_TYPE_LONGLONG as ::core::ffi::c_int as usize].func = Some(
        ps_fetch_int64
            as unsafe extern "C" fn(
                *mut zval,
                *const MYSQLND_FIELD,
                ::core::ffi::c_uint,
                *mut *const zend_uchar,
            ) -> (),
    )
        as ps_field_fetch_func;
    mysqlnd_ps_fetch_functions[MYSQL_TYPE_LONGLONG as ::core::ffi::c_int as usize].pack_len =
        8 as ::core::ffi::c_int;
    mysqlnd_ps_fetch_functions[MYSQL_TYPE_LONGLONG as ::core::ffi::c_int as usize].php_type =
        IS_LONG as ::core::ffi::c_uint;
    mysqlnd_ps_fetch_functions[MYSQL_TYPE_FLOAT as ::core::ffi::c_int as usize].func = Some(
        ps_fetch_float
            as unsafe extern "C" fn(
                *mut zval,
                *const MYSQLND_FIELD,
                ::core::ffi::c_uint,
                *mut *const zend_uchar,
            ) -> (),
    )
        as ps_field_fetch_func;
    mysqlnd_ps_fetch_functions[MYSQL_TYPE_FLOAT as ::core::ffi::c_int as usize].pack_len =
        4 as ::core::ffi::c_int;
    mysqlnd_ps_fetch_functions[MYSQL_TYPE_FLOAT as ::core::ffi::c_int as usize].php_type =
        IS_DOUBLE as ::core::ffi::c_uint;
    mysqlnd_ps_fetch_functions[MYSQL_TYPE_DOUBLE as ::core::ffi::c_int as usize].func = Some(
        ps_fetch_double
            as unsafe extern "C" fn(
                *mut zval,
                *const MYSQLND_FIELD,
                ::core::ffi::c_uint,
                *mut *const zend_uchar,
            ) -> (),
    )
        as ps_field_fetch_func;
    mysqlnd_ps_fetch_functions[MYSQL_TYPE_DOUBLE as ::core::ffi::c_int as usize].pack_len =
        8 as ::core::ffi::c_int;
    mysqlnd_ps_fetch_functions[MYSQL_TYPE_DOUBLE as ::core::ffi::c_int as usize].php_type =
        IS_DOUBLE as ::core::ffi::c_uint;
    mysqlnd_ps_fetch_functions[MYSQL_TYPE_TIME as ::core::ffi::c_int as usize].func = Some(
        ps_fetch_time
            as unsafe extern "C" fn(
                *mut zval,
                *const MYSQLND_FIELD,
                ::core::ffi::c_uint,
                *mut *const zend_uchar,
            ) -> (),
    )
        as ps_field_fetch_func;
    mysqlnd_ps_fetch_functions[MYSQL_TYPE_TIME as ::core::ffi::c_int as usize].pack_len =
        MYSQLND_PS_SKIP_RESULT_W_LEN;
    mysqlnd_ps_fetch_functions[MYSQL_TYPE_TIME as ::core::ffi::c_int as usize].php_type =
        IS_STRING as ::core::ffi::c_uint;
    mysqlnd_ps_fetch_functions[MYSQL_TYPE_DATE as ::core::ffi::c_int as usize].func = Some(
        ps_fetch_date
            as unsafe extern "C" fn(
                *mut zval,
                *const MYSQLND_FIELD,
                ::core::ffi::c_uint,
                *mut *const zend_uchar,
            ) -> (),
    )
        as ps_field_fetch_func;
    mysqlnd_ps_fetch_functions[MYSQL_TYPE_DATE as ::core::ffi::c_int as usize].pack_len =
        MYSQLND_PS_SKIP_RESULT_W_LEN;
    mysqlnd_ps_fetch_functions[MYSQL_TYPE_DATE as ::core::ffi::c_int as usize].php_type =
        IS_STRING as ::core::ffi::c_uint;
    mysqlnd_ps_fetch_functions[MYSQL_TYPE_NEWDATE as ::core::ffi::c_int as usize].func = Some(
        ps_fetch_string
            as unsafe extern "C" fn(
                *mut zval,
                *const MYSQLND_FIELD,
                ::core::ffi::c_uint,
                *mut *const zend_uchar,
            ) -> (),
    )
        as ps_field_fetch_func;
    mysqlnd_ps_fetch_functions[MYSQL_TYPE_NEWDATE as ::core::ffi::c_int as usize].pack_len =
        MYSQLND_PS_SKIP_RESULT_W_LEN;
    mysqlnd_ps_fetch_functions[MYSQL_TYPE_NEWDATE as ::core::ffi::c_int as usize].php_type =
        IS_STRING as ::core::ffi::c_uint;
    mysqlnd_ps_fetch_functions[MYSQL_TYPE_DATETIME as ::core::ffi::c_int as usize].func = Some(
        ps_fetch_datetime
            as unsafe extern "C" fn(
                *mut zval,
                *const MYSQLND_FIELD,
                ::core::ffi::c_uint,
                *mut *const zend_uchar,
            ) -> (),
    )
        as ps_field_fetch_func;
    mysqlnd_ps_fetch_functions[MYSQL_TYPE_DATETIME as ::core::ffi::c_int as usize].pack_len =
        MYSQLND_PS_SKIP_RESULT_W_LEN;
    mysqlnd_ps_fetch_functions[MYSQL_TYPE_DATETIME as ::core::ffi::c_int as usize].php_type =
        IS_STRING as ::core::ffi::c_uint;
    mysqlnd_ps_fetch_functions[MYSQL_TYPE_TIMESTAMP as ::core::ffi::c_int as usize].func = Some(
        ps_fetch_datetime
            as unsafe extern "C" fn(
                *mut zval,
                *const MYSQLND_FIELD,
                ::core::ffi::c_uint,
                *mut *const zend_uchar,
            ) -> (),
    )
        as ps_field_fetch_func;
    mysqlnd_ps_fetch_functions[MYSQL_TYPE_TIMESTAMP as ::core::ffi::c_int as usize].pack_len =
        MYSQLND_PS_SKIP_RESULT_W_LEN;
    mysqlnd_ps_fetch_functions[MYSQL_TYPE_TIMESTAMP as ::core::ffi::c_int as usize].php_type =
        IS_STRING as ::core::ffi::c_uint;
    mysqlnd_ps_fetch_functions[MYSQL_TYPE_VECTOR as ::core::ffi::c_int as usize].func = Some(
        ps_fetch_string
            as unsafe extern "C" fn(
                *mut zval,
                *const MYSQLND_FIELD,
                ::core::ffi::c_uint,
                *mut *const zend_uchar,
            ) -> (),
    )
        as ps_field_fetch_func;
    mysqlnd_ps_fetch_functions[MYSQL_TYPE_VECTOR as ::core::ffi::c_int as usize].pack_len =
        MYSQLND_PS_SKIP_RESULT_STR;
    mysqlnd_ps_fetch_functions[MYSQL_TYPE_VECTOR as ::core::ffi::c_int as usize].php_type =
        IS_STRING as ::core::ffi::c_uint;
    mysqlnd_ps_fetch_functions[MYSQL_TYPE_JSON as ::core::ffi::c_int as usize].func = Some(
        ps_fetch_string
            as unsafe extern "C" fn(
                *mut zval,
                *const MYSQLND_FIELD,
                ::core::ffi::c_uint,
                *mut *const zend_uchar,
            ) -> (),
    )
        as ps_field_fetch_func;
    mysqlnd_ps_fetch_functions[MYSQL_TYPE_JSON as ::core::ffi::c_int as usize].pack_len =
        MYSQLND_PS_SKIP_RESULT_STR;
    mysqlnd_ps_fetch_functions[MYSQL_TYPE_JSON as ::core::ffi::c_int as usize].php_type =
        IS_STRING as ::core::ffi::c_uint;
    mysqlnd_ps_fetch_functions[MYSQL_TYPE_TINY_BLOB as ::core::ffi::c_int as usize].func = Some(
        ps_fetch_string
            as unsafe extern "C" fn(
                *mut zval,
                *const MYSQLND_FIELD,
                ::core::ffi::c_uint,
                *mut *const zend_uchar,
            ) -> (),
    )
        as ps_field_fetch_func;
    mysqlnd_ps_fetch_functions[MYSQL_TYPE_TINY_BLOB as ::core::ffi::c_int as usize].pack_len =
        MYSQLND_PS_SKIP_RESULT_STR;
    mysqlnd_ps_fetch_functions[MYSQL_TYPE_TINY_BLOB as ::core::ffi::c_int as usize].php_type =
        IS_STRING as ::core::ffi::c_uint;
    mysqlnd_ps_fetch_functions[MYSQL_TYPE_BLOB as ::core::ffi::c_int as usize].func = Some(
        ps_fetch_string
            as unsafe extern "C" fn(
                *mut zval,
                *const MYSQLND_FIELD,
                ::core::ffi::c_uint,
                *mut *const zend_uchar,
            ) -> (),
    )
        as ps_field_fetch_func;
    mysqlnd_ps_fetch_functions[MYSQL_TYPE_BLOB as ::core::ffi::c_int as usize].pack_len =
        MYSQLND_PS_SKIP_RESULT_STR;
    mysqlnd_ps_fetch_functions[MYSQL_TYPE_BLOB as ::core::ffi::c_int as usize].php_type =
        IS_STRING as ::core::ffi::c_uint;
    mysqlnd_ps_fetch_functions[MYSQL_TYPE_MEDIUM_BLOB as ::core::ffi::c_int as usize].func = Some(
        ps_fetch_string
            as unsafe extern "C" fn(
                *mut zval,
                *const MYSQLND_FIELD,
                ::core::ffi::c_uint,
                *mut *const zend_uchar,
            ) -> (),
    )
        as ps_field_fetch_func;
    mysqlnd_ps_fetch_functions[MYSQL_TYPE_MEDIUM_BLOB as ::core::ffi::c_int as usize].pack_len =
        MYSQLND_PS_SKIP_RESULT_STR;
    mysqlnd_ps_fetch_functions[MYSQL_TYPE_MEDIUM_BLOB as ::core::ffi::c_int as usize].php_type =
        IS_STRING as ::core::ffi::c_uint;
    mysqlnd_ps_fetch_functions[MYSQL_TYPE_LONG_BLOB as ::core::ffi::c_int as usize].func = Some(
        ps_fetch_string
            as unsafe extern "C" fn(
                *mut zval,
                *const MYSQLND_FIELD,
                ::core::ffi::c_uint,
                *mut *const zend_uchar,
            ) -> (),
    )
        as ps_field_fetch_func;
    mysqlnd_ps_fetch_functions[MYSQL_TYPE_LONG_BLOB as ::core::ffi::c_int as usize].pack_len =
        MYSQLND_PS_SKIP_RESULT_STR;
    mysqlnd_ps_fetch_functions[MYSQL_TYPE_LONG_BLOB as ::core::ffi::c_int as usize].php_type =
        IS_STRING as ::core::ffi::c_uint;
    mysqlnd_ps_fetch_functions[MYSQL_TYPE_BIT as ::core::ffi::c_int as usize].func = Some(
        ps_fetch_bit
            as unsafe extern "C" fn(
                *mut zval,
                *const MYSQLND_FIELD,
                ::core::ffi::c_uint,
                *mut *const zend_uchar,
            ) -> (),
    )
        as ps_field_fetch_func;
    mysqlnd_ps_fetch_functions[MYSQL_TYPE_BIT as ::core::ffi::c_int as usize].pack_len =
        8 as ::core::ffi::c_int;
    mysqlnd_ps_fetch_functions[MYSQL_TYPE_BIT as ::core::ffi::c_int as usize].php_type =
        IS_LONG as ::core::ffi::c_uint;
    mysqlnd_ps_fetch_functions[MYSQL_TYPE_VAR_STRING as ::core::ffi::c_int as usize].func = Some(
        ps_fetch_string
            as unsafe extern "C" fn(
                *mut zval,
                *const MYSQLND_FIELD,
                ::core::ffi::c_uint,
                *mut *const zend_uchar,
            ) -> (),
    )
        as ps_field_fetch_func;
    mysqlnd_ps_fetch_functions[MYSQL_TYPE_VAR_STRING as ::core::ffi::c_int as usize].pack_len =
        MYSQLND_PS_SKIP_RESULT_STR;
    mysqlnd_ps_fetch_functions[MYSQL_TYPE_VAR_STRING as ::core::ffi::c_int as usize].php_type =
        IS_STRING as ::core::ffi::c_uint;
    mysqlnd_ps_fetch_functions[MYSQL_TYPE_VARCHAR as ::core::ffi::c_int as usize].func = Some(
        ps_fetch_string
            as unsafe extern "C" fn(
                *mut zval,
                *const MYSQLND_FIELD,
                ::core::ffi::c_uint,
                *mut *const zend_uchar,
            ) -> (),
    )
        as ps_field_fetch_func;
    mysqlnd_ps_fetch_functions[MYSQL_TYPE_VARCHAR as ::core::ffi::c_int as usize].pack_len =
        MYSQLND_PS_SKIP_RESULT_STR;
    mysqlnd_ps_fetch_functions[MYSQL_TYPE_VARCHAR as ::core::ffi::c_int as usize].php_type =
        IS_STRING as ::core::ffi::c_uint;
    mysqlnd_ps_fetch_functions[MYSQL_TYPE_STRING as ::core::ffi::c_int as usize].func = Some(
        ps_fetch_string
            as unsafe extern "C" fn(
                *mut zval,
                *const MYSQLND_FIELD,
                ::core::ffi::c_uint,
                *mut *const zend_uchar,
            ) -> (),
    )
        as ps_field_fetch_func;
    mysqlnd_ps_fetch_functions[MYSQL_TYPE_STRING as ::core::ffi::c_int as usize].pack_len =
        MYSQLND_PS_SKIP_RESULT_STR;
    mysqlnd_ps_fetch_functions[MYSQL_TYPE_STRING as ::core::ffi::c_int as usize].php_type =
        IS_STRING as ::core::ffi::c_uint;
    mysqlnd_ps_fetch_functions[MYSQL_TYPE_DECIMAL as ::core::ffi::c_int as usize].func = Some(
        ps_fetch_string
            as unsafe extern "C" fn(
                *mut zval,
                *const MYSQLND_FIELD,
                ::core::ffi::c_uint,
                *mut *const zend_uchar,
            ) -> (),
    )
        as ps_field_fetch_func;
    mysqlnd_ps_fetch_functions[MYSQL_TYPE_DECIMAL as ::core::ffi::c_int as usize].pack_len =
        MYSQLND_PS_SKIP_RESULT_STR;
    mysqlnd_ps_fetch_functions[MYSQL_TYPE_DECIMAL as ::core::ffi::c_int as usize].php_type =
        IS_STRING as ::core::ffi::c_uint;
    mysqlnd_ps_fetch_functions[MYSQL_TYPE_NEWDECIMAL as ::core::ffi::c_int as usize].func = Some(
        ps_fetch_string
            as unsafe extern "C" fn(
                *mut zval,
                *const MYSQLND_FIELD,
                ::core::ffi::c_uint,
                *mut *const zend_uchar,
            ) -> (),
    )
        as ps_field_fetch_func;
    mysqlnd_ps_fetch_functions[MYSQL_TYPE_NEWDECIMAL as ::core::ffi::c_int as usize].pack_len =
        MYSQLND_PS_SKIP_RESULT_STR;
    mysqlnd_ps_fetch_functions[MYSQL_TYPE_NEWDECIMAL as ::core::ffi::c_int as usize].php_type =
        IS_STRING as ::core::ffi::c_uint;
    mysqlnd_ps_fetch_functions[MYSQL_TYPE_ENUM as ::core::ffi::c_int as usize].func = Some(
        ps_fetch_string
            as unsafe extern "C" fn(
                *mut zval,
                *const MYSQLND_FIELD,
                ::core::ffi::c_uint,
                *mut *const zend_uchar,
            ) -> (),
    )
        as ps_field_fetch_func;
    mysqlnd_ps_fetch_functions[MYSQL_TYPE_ENUM as ::core::ffi::c_int as usize].pack_len =
        MYSQLND_PS_SKIP_RESULT_STR;
    mysqlnd_ps_fetch_functions[MYSQL_TYPE_ENUM as ::core::ffi::c_int as usize].php_type =
        IS_STRING as ::core::ffi::c_uint;
    mysqlnd_ps_fetch_functions[MYSQL_TYPE_SET as ::core::ffi::c_int as usize].func = Some(
        ps_fetch_string
            as unsafe extern "C" fn(
                *mut zval,
                *const MYSQLND_FIELD,
                ::core::ffi::c_uint,
                *mut *const zend_uchar,
            ) -> (),
    )
        as ps_field_fetch_func;
    mysqlnd_ps_fetch_functions[MYSQL_TYPE_SET as ::core::ffi::c_int as usize].pack_len =
        MYSQLND_PS_SKIP_RESULT_STR;
    mysqlnd_ps_fetch_functions[MYSQL_TYPE_SET as ::core::ffi::c_int as usize].php_type =
        IS_STRING as ::core::ffi::c_uint;
    mysqlnd_ps_fetch_functions[MYSQL_TYPE_GEOMETRY as ::core::ffi::c_int as usize].func = Some(
        ps_fetch_string
            as unsafe extern "C" fn(
                *mut zval,
                *const MYSQLND_FIELD,
                ::core::ffi::c_uint,
                *mut *const zend_uchar,
            ) -> (),
    )
        as ps_field_fetch_func;
    mysqlnd_ps_fetch_functions[MYSQL_TYPE_GEOMETRY as ::core::ffi::c_int as usize].pack_len =
        MYSQLND_PS_SKIP_RESULT_STR;
    mysqlnd_ps_fetch_functions[MYSQL_TYPE_GEOMETRY as ::core::ffi::c_int as usize].php_type =
        IS_STRING as ::core::ffi::c_uint;
}
unsafe extern "C" fn mysqlnd_stmt_copy_it(
    mut copies: *mut *mut zval,
    mut original: *mut zval,
    mut param_count: ::core::ffi::c_uint,
    mut current: ::core::ffi::c_uint,
) -> enum_func_status {
    if php_zend_type_core::ptr_is_absent((*copies).is_null()) {
        *copies = mysqlnd_allocator
            .m_ecalloc
            .expect("non-null function pointer")(
            param_count,
            ::core::mem::size_of::<zval>() as size_t,
        ) as *mut zval;
    }
    if php_zend_type_core::ptr_is_present((*copies).is_null()) {
        let mut _z1: *mut zval = (*copies).offset(current as isize) as *mut zval;
        let mut _z2: *const zval = original;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
        if php_zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
            zend_gc_addref(&raw mut (*_gc).gc);
        }
        return PASS;
    }
    return FAIL;
}
unsafe extern "C" fn mysqlnd_stmt_free_copies(
    mut stmt: *mut MYSQLND_STMT_DATA,
    mut copies: *mut zval,
) {
    if php_zend_type_core::ptr_is_present(copies.is_null()) {
        let mut i: ::core::ffi::c_uint = 0;
        i = 0 as ::core::ffi::c_uint;
        while i < (*stmt).param_count {
            zval_ptr_dtor(copies.offset(i as isize) as *mut zval);
            i = i.wrapping_add(1);
        }
        mysqlnd_allocator
            .m_efree
            .expect("non-null function pointer")(copies as *mut ::core::ffi::c_void);
    }
}
unsafe extern "C" fn mysqlnd_stmt_execute_check_n_enlarge_buffer(
    mut buf: *mut *mut zend_uchar,
    mut p: *mut *mut zend_uchar,
    mut buf_len: *mut size_t,
    provided_buffer: *mut zend_uchar,
    mut needed_bytes: size_t,
) -> enum_func_status {
    let overalloc: size_t = 5 as size_t;
    let mut left: size_t =
        (*buf_len).wrapping_sub((*p).offset_from(*buf) as ::core::ffi::c_long as size_t);
    if left < needed_bytes.wrapping_add(overalloc) {
        let offset: size_t = (*p).offset_from(*buf) as ::core::ffi::c_long as size_t;
        let mut tmp_buf: *mut zend_uchar = ::core::ptr::null_mut::<zend_uchar>();
        *buf_len = offset.wrapping_add(needed_bytes).wrapping_add(overalloc);
        tmp_buf = mysqlnd_allocator
            .m_emalloc
            .expect("non-null function pointer")(*buf_len) as *mut zend_uchar;
        if php_zend_type_core::ptr_is_absent(tmp_buf.is_null()) {
            return FAIL;
        }
        memcpy(
            tmp_buf as *mut ::core::ffi::c_void,
            *buf as *const ::core::ffi::c_void,
            offset,
        );
        if *buf != provided_buffer {
            mysqlnd_allocator
                .m_efree
                .expect("non-null function pointer")(*buf as *mut ::core::ffi::c_void);
        }
        *buf = tmp_buf;
        *p = (*buf).offset(offset as isize);
    }
    return PASS;
}
unsafe extern "C" fn mysqlnd_stmt_execute_prepare_param_types(
    mut stmt: *mut MYSQLND_STMT_DATA,
    mut copies_param: *mut *mut zval,
    mut resend_types_next_time: *mut ::core::ffi::c_int,
) -> enum_func_status {
    let mut current_block: u64;
    let mut i: ::core::ffi::c_uint = 0;
    DBG_ENTER(
        b"mysqlnd_stmt_execute_prepare_param_types\0" as *const u8 as *const ::core::ffi::c_char,
    );
    i = 0 as ::core::ffi::c_uint;
    loop {
        if !(i < (*stmt).param_count) {
            current_block = 15089075282327824602;
            break;
        }
        let current_type: ::core::ffi::c_short =
            (*(*stmt).param_bind.offset(i as isize)).type_0 as ::core::ffi::c_short;
        let mut parameter: *mut zval = &raw mut (*(*stmt).param_bind.offset(i as isize)).zv;
        if (zval_get_type(parameter) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            parameter = &raw mut (*(*parameter).value.ref_0).val as *mut zval;
        }
        if !(zval_get_type(parameter) as ::core::ffi::c_int == IS_NULL)
            && (current_type as ::core::ffi::c_int == MYSQL_TYPE_LONG as ::core::ffi::c_int
                || current_type as ::core::ffi::c_int == MYSQL_TYPE_LONGLONG as ::core::ffi::c_int
                || current_type as ::core::ffi::c_int == MYSQL_TYPE_TINY as ::core::ffi::c_int)
        {
            if zval_get_type(parameter) as ::core::ffi::c_int != IS_LONG
                && PASS as ::core::ffi::c_int as ::core::ffi::c_uint
                    != mysqlnd_stmt_copy_it(copies_param, parameter, (*stmt).param_count, i)
                        as ::core::ffi::c_uint
            {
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
                current_block = 10500589887261299442;
                break;
            } else if zval_get_type(parameter) as ::core::ffi::c_int != IS_LONG {
                let mut tmp_data: *mut zval = if php_zend_type_core::ptr_is_present((*copies_param).is_null())
                    && !(zval_get_type((*copies_param).offset(i as isize) as *mut zval)
                        as ::core::ffi::c_int
                        == IS_UNDEF)
                {
                    (*copies_param).offset(i as isize) as *mut zval
                } else {
                    parameter
                };
                let mut d: ::core::ffi::c_double = zval_get_double(tmp_data);
                if d >= ZEND_LONG_MAX as ::core::ffi::c_double
                    || d < ZEND_LONG_MIN as ::core::ffi::c_double
                {
                    *resend_types_next_time = 1 as ::core::ffi::c_int;
                    (*stmt).send_types_to_server = *resend_types_next_time as ::core::ffi::c_uchar;
                    if zval_get_type(tmp_data) as ::core::ffi::c_int != IS_STRING {
                        _convert_to_string(tmp_data as *mut zval);
                    }
                } else {
                    convert_to_long(tmp_data as *mut zval);
                }
            }
        }
        i = i.wrapping_add(1);
    }
    match current_block {
        10500589887261299442 => return FAIL,
        _ => return PASS,
    };
}
unsafe extern "C" fn mysqlnd_stmt_execute_store_types(
    mut stmt: *mut MYSQLND_STMT_DATA,
    mut copies: *mut zval,
    mut p: *mut *mut zend_uchar,
) {
    let mut i: ::core::ffi::c_uint = 0;
    i = 0 as ::core::ffi::c_uint;
    while i < (*stmt).param_count {
        let mut current_type: ::core::ffi::c_short =
            (*(*stmt).param_bind.offset(i as isize)).type_0 as ::core::ffi::c_short;
        let mut parameter: *mut zval = &raw mut (*(*stmt).param_bind.offset(i as isize)).zv;
        if current_type as ::core::ffi::c_int == MYSQL_TYPE_LONG as ::core::ffi::c_int {
            current_type = MYSQL_TYPE_LONGLONG as ::core::ffi::c_int as ::core::ffi::c_short;
        }
        if (zval_get_type(parameter) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            parameter = &raw mut (*(*parameter).value.ref_0).val as *mut zval;
        }
        if !(zval_get_type(parameter) as ::core::ffi::c_int == IS_NULL)
            && (current_type as ::core::ffi::c_int == MYSQL_TYPE_LONG as ::core::ffi::c_int
                || current_type as ::core::ffi::c_int == MYSQL_TYPE_LONGLONG as ::core::ffi::c_int)
        {
            if zval_get_type(parameter) as ::core::ffi::c_int != IS_LONG {
                let mut tmp_data: *const zval = if php_zend_type_core::ptr_is_present(copies.is_null())
                    && !(zval_get_type(copies.offset(i as isize) as *mut zval)
                        as ::core::ffi::c_int
                        == IS_UNDEF)
                {
                    copies.offset(i as isize) as *mut zval
                } else {
                    parameter
                };
                if zval_get_type(tmp_data) as ::core::ffi::c_int == IS_STRING {
                    current_type =
                        MYSQL_TYPE_VAR_STRING as ::core::ffi::c_int as ::core::ffi::c_short;
                }
            }
        }
        let mut def_temp: uint32_t = current_type as uint32_t;
        **p = def_temp as zend_uchar;
        *(*p).offset(1 as ::core::ffi::c_int as isize) =
            (def_temp >> 8 as ::core::ffi::c_int) as zend_uchar;
        *p = (*p).offset(2 as ::core::ffi::c_int as isize);
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn mysqlnd_stmt_execute_calculate_param_values_size(
    mut stmt: *mut MYSQLND_STMT_DATA,
    mut copies_param: *mut *mut zval,
    mut data_size: *mut size_t,
) -> enum_func_status {
    let mut current_block: u64;
    let mut i: ::core::ffi::c_uint = 0;
    DBG_ENTER(
        b"mysqlnd_stmt_execute_calculate_param_values_size\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    i = 0 as ::core::ffi::c_uint;
    's_7: loop {
        if !(i < (*stmt).param_count) {
            current_block = 16799951812150840583;
            break;
        }
        let mut is_longlong: ::core::ffi::c_ushort = 0 as ::core::ffi::c_ushort;
        let mut j: ::core::ffi::c_uint = 0;
        let mut bind_var: *mut zval = ::core::ptr::null_mut::<zval>();
        let mut the_var: *mut zval = &raw mut (*(*stmt).param_bind.offset(i as isize)).zv;
        bind_var = the_var;
        if (zval_get_type(the_var) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            the_var = &raw mut (*(*the_var).value.ref_0).val as *mut zval;
        }
        if !((*(*stmt).param_bind.offset(i as isize)).type_0 as ::core::ffi::c_int
            != MYSQL_TYPE_LONG_BLOB as ::core::ffi::c_int
            && zval_get_type(the_var) as ::core::ffi::c_int == IS_NULL)
        {
            if zval_get_type(bind_var) as ::core::ffi::c_int == IS_REFERENCE {
                j = i.wrapping_add(1 as ::core::ffi::c_uint);
                while j < (*stmt).param_count {
                    if zval_get_type(&raw mut (*(*stmt).param_bind.offset(j as isize)).zv)
                        as ::core::ffi::c_int
                        == IS_REFERENCE
                        && &raw mut (*(*(*stmt).param_bind.offset(j as isize)).zv.value.ref_0).val
                            == the_var
                    {
                        if !(php_zend_type_core::ptr_is_absent((*copies_param).is_null())
                            || zval_get_type((*copies_param).offset(i as isize) as *mut zval)
                                as ::core::ffi::c_int
                                == IS_UNDEF)
                        {
                            break;
                        }
                        if !(PASS as ::core::ffi::c_int as ::core::ffi::c_uint
                            != mysqlnd_stmt_copy_it(copies_param, the_var, (*stmt).param_count, i)
                                as ::core::ffi::c_uint)
                        {
                            break;
                        }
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
                                .expect("non-null function pointer")(
                                (*stmt).error_info
                            );
                        };
                        current_block = 12012965996921560869;
                        break 's_7;
                    } else {
                        j = j.wrapping_add(1);
                    }
                }
            }
            match (*(*stmt).param_bind.offset(i as isize)).type_0 as ::core::ffi::c_int {
                5 => {
                    current_block = 11122158168256653641;
                    match current_block {
                        11122158168256653641 => {
                            *data_size = (*data_size).wrapping_add(8 as size_t);
                            if zval_get_type(the_var) as ::core::ffi::c_int != IS_DOUBLE {
                                if php_zend_type_core::ptr_is_absent((*copies_param).is_null())
                                    || zval_get_type((*copies_param).offset(i as isize) as *mut zval)
                                        as ::core::ffi::c_int
                                        == IS_UNDEF
                                {
                                    if PASS as ::core::ffi::c_int as ::core::ffi::c_uint
                                        != mysqlnd_stmt_copy_it(
                                            copies_param,
                                            the_var,
                                            (*stmt).param_count,
                                            i,
                                        )
                                            as ::core::ffi::c_uint
                                    {
                                        if 2008 as ::core::ffi::c_int != 0 {
                                            (*(*(*stmt).error_info).m)
                                                .set_client_error
                                                .expect("non-null function pointer")(
                                                (*stmt).error_info,
                                                2008 as ::core::ffi::c_uint,
                                                b"HY000\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                mysqlnd_out_of_memory,
                                            );
                                        } else {
                                            (*(*(*stmt).error_info).m)
                                                .reset
                                                .expect("non-null function pointer")(
                                                (*stmt).error_info,
                                            );
                                        };
                                        current_block = 12012965996921560869;
                                        break;
                                    } else {
                                        current_block = 12237857397564741460;
                                    }
                                } else {
                                    current_block = 12237857397564741460;
                                }
                            } else {
                                current_block = 12237857397564741460;
                            }
                        }
                        7441235341530175160 => {
                            is_longlong = 4 as ::core::ffi::c_ushort;
                            current_block = 15925075030174552612;
                        }
                        9824693891555012828 => {
                            if (*(*stmt).param_bind.offset(i as isize)).flags as ::core::ffi::c_uint & MYSQLND_PARAM_BIND_BLOB_USED as ::core::ffi::c_int
                                    as ::core::ffi::c_uint
                                == 0
                            {
                                *data_size = (*data_size).wrapping_add(1);
                            }
                            current_block = 12237857397564741460;
                        }
                        _ => {}
                    }
                    match current_block {
                        12237857397564741460 => {}
                        _ => {
                            match current_block {
                                15925075030174552612 => {
                                    let mut tmp_data: *mut zval = if php_zend_type_core::ptr_is_present((*copies_param).is_null())
                                        && !(zval_get_type(
                                            (*copies_param).offset(i as isize) as *mut zval
                                        )
                                            as ::core::ffi::c_int
                                            == IS_UNDEF)
                                    {
                                        (*copies_param).offset(i as isize) as *mut zval
                                    } else {
                                        the_var
                                    };
                                    if zval_get_type(tmp_data) as ::core::ffi::c_int == IS_STRING {
                                        current_block = 15168350208012686244;
                                    } else {
                                        convert_to_long(tmp_data as *mut zval);
                                        *data_size = (*data_size).wrapping_add(
                                            (4 as ::core::ffi::c_int
                                                + is_longlong as ::core::ffi::c_int)
                                                as size_t,
                                        );
                                        current_block = 12237857397564741460;
                                    }
                                }
                                _ => {}
                            }
                            match current_block {
                                12237857397564741460 => {}
                                _ => {
                                    *data_size = (*data_size).wrapping_add(8 as size_t);
                                    if zval_get_type(the_var) as ::core::ffi::c_int != IS_STRING {
                                        if php_zend_type_core::ptr_is_absent((*copies_param).is_null())
                                            || zval_get_type(
                                                (*copies_param).offset(i as isize) as *mut zval
                                            )
                                                as ::core::ffi::c_int
                                                == IS_UNDEF
                                        {
                                            if PASS as ::core::ffi::c_int as ::core::ffi::c_uint
                                                != mysqlnd_stmt_copy_it(
                                                    copies_param,
                                                    the_var,
                                                    (*stmt).param_count,
                                                    i,
                                                )
                                                    as ::core::ffi::c_uint
                                            {
                                                if 2008 as ::core::ffi::c_int != 0 {
                                                    (*(*(*stmt).error_info).m)
                                                        .set_client_error
                                                        .expect("non-null function pointer")(
                                                        (*stmt).error_info,
                                                        2008 as ::core::ffi::c_uint,
                                                        b"HY000\0" as *const u8
                                                            as *const ::core::ffi::c_char,
                                                        mysqlnd_out_of_memory,
                                                    );
                                                } else {
                                                    (*(*(*stmt).error_info).m)
                                                        .reset
                                                        .expect("non-null function pointer")(
                                                        (*stmt).error_info,
                                                    );
                                                };
                                                current_block = 12012965996921560869;
                                                break;
                                            }
                                        }
                                        the_var = (*copies_param).offset(i as isize) as *mut zval;
                                    }
                                    if !try_convert_to_string(the_var as *mut zval) {
                                        current_block = 12012965996921560869;
                                        break;
                                    }
                                    *data_size =
                                        (*data_size).wrapping_add((*(*the_var).value.str_0).len);
                                }
                            }
                        }
                    }
                }
                8 => {
                    current_block = 7441235341530175160;
                    match current_block {
                        11122158168256653641 => {
                            *data_size = (*data_size).wrapping_add(8 as size_t);
                            if zval_get_type(the_var) as ::core::ffi::c_int != IS_DOUBLE {
                                if php_zend_type_core::ptr_is_absent((*copies_param).is_null())
                                    || zval_get_type((*copies_param).offset(i as isize) as *mut zval)
                                        as ::core::ffi::c_int
                                        == IS_UNDEF
                                {
                                    if PASS as ::core::ffi::c_int as ::core::ffi::c_uint
                                        != mysqlnd_stmt_copy_it(
                                            copies_param,
                                            the_var,
                                            (*stmt).param_count,
                                            i,
                                        )
                                            as ::core::ffi::c_uint
                                    {
                                        if 2008 as ::core::ffi::c_int != 0 {
                                            (*(*(*stmt).error_info).m)
                                                .set_client_error
                                                .expect("non-null function pointer")(
                                                (*stmt).error_info,
                                                2008 as ::core::ffi::c_uint,
                                                b"HY000\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                mysqlnd_out_of_memory,
                                            );
                                        } else {
                                            (*(*(*stmt).error_info).m)
                                                .reset
                                                .expect("non-null function pointer")(
                                                (*stmt).error_info,
                                            );
                                        };
                                        current_block = 12012965996921560869;
                                        break;
                                    } else {
                                        current_block = 12237857397564741460;
                                    }
                                } else {
                                    current_block = 12237857397564741460;
                                }
                            } else {
                                current_block = 12237857397564741460;
                            }
                        }
                        7441235341530175160 => {
                            is_longlong = 4 as ::core::ffi::c_ushort;
                            current_block = 15925075030174552612;
                        }
                        9824693891555012828 => {
                            if (*(*stmt).param_bind.offset(i as isize)).flags as ::core::ffi::c_uint & MYSQLND_PARAM_BIND_BLOB_USED as ::core::ffi::c_int
                                    as ::core::ffi::c_uint
                                == 0
                            {
                                *data_size = (*data_size).wrapping_add(1);
                            }
                            current_block = 12237857397564741460;
                        }
                        _ => {}
                    }
                    match current_block {
                        12237857397564741460 => {}
                        _ => {
                            match current_block {
                                15925075030174552612 => {
                                    let mut tmp_data: *mut zval = if php_zend_type_core::ptr_is_present((*copies_param).is_null())
                                        && !(zval_get_type(
                                            (*copies_param).offset(i as isize) as *mut zval
                                        )
                                            as ::core::ffi::c_int
                                            == IS_UNDEF)
                                    {
                                        (*copies_param).offset(i as isize) as *mut zval
                                    } else {
                                        the_var
                                    };
                                    if zval_get_type(tmp_data) as ::core::ffi::c_int == IS_STRING {
                                        current_block = 15168350208012686244;
                                    } else {
                                        convert_to_long(tmp_data as *mut zval);
                                        *data_size = (*data_size).wrapping_add(
                                            (4 as ::core::ffi::c_int
                                                + is_longlong as ::core::ffi::c_int)
                                                as size_t,
                                        );
                                        current_block = 12237857397564741460;
                                    }
                                }
                                _ => {}
                            }
                            match current_block {
                                12237857397564741460 => {}
                                _ => {
                                    *data_size = (*data_size).wrapping_add(8 as size_t);
                                    if zval_get_type(the_var) as ::core::ffi::c_int != IS_STRING {
                                        if php_zend_type_core::ptr_is_absent((*copies_param).is_null())
                                            || zval_get_type(
                                                (*copies_param).offset(i as isize) as *mut zval
                                            )
                                                as ::core::ffi::c_int
                                                == IS_UNDEF
                                        {
                                            if PASS as ::core::ffi::c_int as ::core::ffi::c_uint
                                                != mysqlnd_stmt_copy_it(
                                                    copies_param,
                                                    the_var,
                                                    (*stmt).param_count,
                                                    i,
                                                )
                                                    as ::core::ffi::c_uint
                                            {
                                                if 2008 as ::core::ffi::c_int != 0 {
                                                    (*(*(*stmt).error_info).m)
                                                        .set_client_error
                                                        .expect("non-null function pointer")(
                                                        (*stmt).error_info,
                                                        2008 as ::core::ffi::c_uint,
                                                        b"HY000\0" as *const u8
                                                            as *const ::core::ffi::c_char,
                                                        mysqlnd_out_of_memory,
                                                    );
                                                } else {
                                                    (*(*(*stmt).error_info).m)
                                                        .reset
                                                        .expect("non-null function pointer")(
                                                        (*stmt).error_info,
                                                    );
                                                };
                                                current_block = 12012965996921560869;
                                                break;
                                            }
                                        }
                                        the_var = (*copies_param).offset(i as isize) as *mut zval;
                                    }
                                    if !try_convert_to_string(the_var as *mut zval) {
                                        current_block = 12012965996921560869;
                                        break;
                                    }
                                    *data_size =
                                        (*data_size).wrapping_add((*(*the_var).value.str_0).len);
                                }
                            }
                        }
                    }
                }
                3 => {
                    current_block = 15925075030174552612;
                    match current_block {
                        11122158168256653641 => {
                            *data_size = (*data_size).wrapping_add(8 as size_t);
                            if zval_get_type(the_var) as ::core::ffi::c_int != IS_DOUBLE {
                                if php_zend_type_core::ptr_is_absent((*copies_param).is_null())
                                    || zval_get_type((*copies_param).offset(i as isize) as *mut zval)
                                        as ::core::ffi::c_int
                                        == IS_UNDEF
                                {
                                    if PASS as ::core::ffi::c_int as ::core::ffi::c_uint
                                        != mysqlnd_stmt_copy_it(
                                            copies_param,
                                            the_var,
                                            (*stmt).param_count,
                                            i,
                                        )
                                            as ::core::ffi::c_uint
                                    {
                                        if 2008 as ::core::ffi::c_int != 0 {
                                            (*(*(*stmt).error_info).m)
                                                .set_client_error
                                                .expect("non-null function pointer")(
                                                (*stmt).error_info,
                                                2008 as ::core::ffi::c_uint,
                                                b"HY000\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                mysqlnd_out_of_memory,
                                            );
                                        } else {
                                            (*(*(*stmt).error_info).m)
                                                .reset
                                                .expect("non-null function pointer")(
                                                (*stmt).error_info,
                                            );
                                        };
                                        current_block = 12012965996921560869;
                                        break;
                                    } else {
                                        current_block = 12237857397564741460;
                                    }
                                } else {
                                    current_block = 12237857397564741460;
                                }
                            } else {
                                current_block = 12237857397564741460;
                            }
                        }
                        7441235341530175160 => {
                            is_longlong = 4 as ::core::ffi::c_ushort;
                            current_block = 15925075030174552612;
                        }
                        9824693891555012828 => {
                            if (*(*stmt).param_bind.offset(i as isize)).flags as ::core::ffi::c_uint & MYSQLND_PARAM_BIND_BLOB_USED as ::core::ffi::c_int
                                    as ::core::ffi::c_uint
                                == 0
                            {
                                *data_size = (*data_size).wrapping_add(1);
                            }
                            current_block = 12237857397564741460;
                        }
                        _ => {}
                    }
                    match current_block {
                        12237857397564741460 => {}
                        _ => {
                            match current_block {
                                15925075030174552612 => {
                                    let mut tmp_data: *mut zval = if php_zend_type_core::ptr_is_present((*copies_param).is_null())
                                        && !(zval_get_type(
                                            (*copies_param).offset(i as isize) as *mut zval
                                        )
                                            as ::core::ffi::c_int
                                            == IS_UNDEF)
                                    {
                                        (*copies_param).offset(i as isize) as *mut zval
                                    } else {
                                        the_var
                                    };
                                    if zval_get_type(tmp_data) as ::core::ffi::c_int == IS_STRING {
                                        current_block = 15168350208012686244;
                                    } else {
                                        convert_to_long(tmp_data as *mut zval);
                                        *data_size = (*data_size).wrapping_add(
                                            (4 as ::core::ffi::c_int
                                                + is_longlong as ::core::ffi::c_int)
                                                as size_t,
                                        );
                                        current_block = 12237857397564741460;
                                    }
                                }
                                _ => {}
                            }
                            match current_block {
                                12237857397564741460 => {}
                                _ => {
                                    *data_size = (*data_size).wrapping_add(8 as size_t);
                                    if zval_get_type(the_var) as ::core::ffi::c_int != IS_STRING {
                                        if php_zend_type_core::ptr_is_absent((*copies_param).is_null())
                                            || zval_get_type(
                                                (*copies_param).offset(i as isize) as *mut zval
                                            )
                                                as ::core::ffi::c_int
                                                == IS_UNDEF
                                        {
                                            if PASS as ::core::ffi::c_int as ::core::ffi::c_uint
                                                != mysqlnd_stmt_copy_it(
                                                    copies_param,
                                                    the_var,
                                                    (*stmt).param_count,
                                                    i,
                                                )
                                                    as ::core::ffi::c_uint
                                            {
                                                if 2008 as ::core::ffi::c_int != 0 {
                                                    (*(*(*stmt).error_info).m)
                                                        .set_client_error
                                                        .expect("non-null function pointer")(
                                                        (*stmt).error_info,
                                                        2008 as ::core::ffi::c_uint,
                                                        b"HY000\0" as *const u8
                                                            as *const ::core::ffi::c_char,
                                                        mysqlnd_out_of_memory,
                                                    );
                                                } else {
                                                    (*(*(*stmt).error_info).m)
                                                        .reset
                                                        .expect("non-null function pointer")(
                                                        (*stmt).error_info,
                                                    );
                                                };
                                                current_block = 12012965996921560869;
                                                break;
                                            }
                                        }
                                        the_var = (*copies_param).offset(i as isize) as *mut zval;
                                    }
                                    if !try_convert_to_string(the_var as *mut zval) {
                                        current_block = 12012965996921560869;
                                        break;
                                    }
                                    *data_size =
                                        (*data_size).wrapping_add((*(*the_var).value.str_0).len);
                                }
                            }
                        }
                    }
                }
                251 => {
                    current_block = 9824693891555012828;
                    match current_block {
                        11122158168256653641 => {
                            *data_size = (*data_size).wrapping_add(8 as size_t);
                            if zval_get_type(the_var) as ::core::ffi::c_int != IS_DOUBLE {
                                if php_zend_type_core::ptr_is_absent((*copies_param).is_null())
                                    || zval_get_type((*copies_param).offset(i as isize) as *mut zval)
                                        as ::core::ffi::c_int
                                        == IS_UNDEF
                                {
                                    if PASS as ::core::ffi::c_int as ::core::ffi::c_uint
                                        != mysqlnd_stmt_copy_it(
                                            copies_param,
                                            the_var,
                                            (*stmt).param_count,
                                            i,
                                        )
                                            as ::core::ffi::c_uint
                                    {
                                        if 2008 as ::core::ffi::c_int != 0 {
                                            (*(*(*stmt).error_info).m)
                                                .set_client_error
                                                .expect("non-null function pointer")(
                                                (*stmt).error_info,
                                                2008 as ::core::ffi::c_uint,
                                                b"HY000\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                mysqlnd_out_of_memory,
                                            );
                                        } else {
                                            (*(*(*stmt).error_info).m)
                                                .reset
                                                .expect("non-null function pointer")(
                                                (*stmt).error_info,
                                            );
                                        };
                                        current_block = 12012965996921560869;
                                        break;
                                    } else {
                                        current_block = 12237857397564741460;
                                    }
                                } else {
                                    current_block = 12237857397564741460;
                                }
                            } else {
                                current_block = 12237857397564741460;
                            }
                        }
                        7441235341530175160 => {
                            is_longlong = 4 as ::core::ffi::c_ushort;
                            current_block = 15925075030174552612;
                        }
                        9824693891555012828 => {
                            if (*(*stmt).param_bind.offset(i as isize)).flags as ::core::ffi::c_uint & MYSQLND_PARAM_BIND_BLOB_USED as ::core::ffi::c_int
                                    as ::core::ffi::c_uint
                                == 0
                            {
                                *data_size = (*data_size).wrapping_add(1);
                            }
                            current_block = 12237857397564741460;
                        }
                        _ => {}
                    }
                    match current_block {
                        12237857397564741460 => {}
                        _ => {
                            match current_block {
                                15925075030174552612 => {
                                    let mut tmp_data: *mut zval = if php_zend_type_core::ptr_is_present((*copies_param).is_null())
                                        && !(zval_get_type(
                                            (*copies_param).offset(i as isize) as *mut zval
                                        )
                                            as ::core::ffi::c_int
                                            == IS_UNDEF)
                                    {
                                        (*copies_param).offset(i as isize) as *mut zval
                                    } else {
                                        the_var
                                    };
                                    if zval_get_type(tmp_data) as ::core::ffi::c_int == IS_STRING {
                                        current_block = 15168350208012686244;
                                    } else {
                                        convert_to_long(tmp_data as *mut zval);
                                        *data_size = (*data_size).wrapping_add(
                                            (4 as ::core::ffi::c_int
                                                + is_longlong as ::core::ffi::c_int)
                                                as size_t,
                                        );
                                        current_block = 12237857397564741460;
                                    }
                                }
                                _ => {}
                            }
                            match current_block {
                                12237857397564741460 => {}
                                _ => {
                                    *data_size = (*data_size).wrapping_add(8 as size_t);
                                    if zval_get_type(the_var) as ::core::ffi::c_int != IS_STRING {
                                        if php_zend_type_core::ptr_is_absent((*copies_param).is_null())
                                            || zval_get_type(
                                                (*copies_param).offset(i as isize) as *mut zval
                                            )
                                                as ::core::ffi::c_int
                                                == IS_UNDEF
                                        {
                                            if PASS as ::core::ffi::c_int as ::core::ffi::c_uint
                                                != mysqlnd_stmt_copy_it(
                                                    copies_param,
                                                    the_var,
                                                    (*stmt).param_count,
                                                    i,
                                                )
                                                    as ::core::ffi::c_uint
                                            {
                                                if 2008 as ::core::ffi::c_int != 0 {
                                                    (*(*(*stmt).error_info).m)
                                                        .set_client_error
                                                        .expect("non-null function pointer")(
                                                        (*stmt).error_info,
                                                        2008 as ::core::ffi::c_uint,
                                                        b"HY000\0" as *const u8
                                                            as *const ::core::ffi::c_char,
                                                        mysqlnd_out_of_memory,
                                                    );
                                                } else {
                                                    (*(*(*stmt).error_info).m)
                                                        .reset
                                                        .expect("non-null function pointer")(
                                                        (*stmt).error_info,
                                                    );
                                                };
                                                current_block = 12012965996921560869;
                                                break;
                                            }
                                        }
                                        the_var = (*copies_param).offset(i as isize) as *mut zval;
                                    }
                                    if !try_convert_to_string(the_var as *mut zval) {
                                        current_block = 12012965996921560869;
                                        break;
                                    }
                                    *data_size =
                                        (*data_size).wrapping_add((*(*the_var).value.str_0).len);
                                }
                            }
                        }
                    }
                }
                253 => {
                    current_block = 15168350208012686244;
                    match current_block {
                        11122158168256653641 => {
                            *data_size = (*data_size).wrapping_add(8 as size_t);
                            if zval_get_type(the_var) as ::core::ffi::c_int != IS_DOUBLE {
                                if php_zend_type_core::ptr_is_absent((*copies_param).is_null())
                                    || zval_get_type((*copies_param).offset(i as isize) as *mut zval)
                                        as ::core::ffi::c_int
                                        == IS_UNDEF
                                {
                                    if PASS as ::core::ffi::c_int as ::core::ffi::c_uint
                                        != mysqlnd_stmt_copy_it(
                                            copies_param,
                                            the_var,
                                            (*stmt).param_count,
                                            i,
                                        )
                                            as ::core::ffi::c_uint
                                    {
                                        if 2008 as ::core::ffi::c_int != 0 {
                                            (*(*(*stmt).error_info).m)
                                                .set_client_error
                                                .expect("non-null function pointer")(
                                                (*stmt).error_info,
                                                2008 as ::core::ffi::c_uint,
                                                b"HY000\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                mysqlnd_out_of_memory,
                                            );
                                        } else {
                                            (*(*(*stmt).error_info).m)
                                                .reset
                                                .expect("non-null function pointer")(
                                                (*stmt).error_info,
                                            );
                                        };
                                        current_block = 12012965996921560869;
                                        break;
                                    } else {
                                        current_block = 12237857397564741460;
                                    }
                                } else {
                                    current_block = 12237857397564741460;
                                }
                            } else {
                                current_block = 12237857397564741460;
                            }
                        }
                        7441235341530175160 => {
                            is_longlong = 4 as ::core::ffi::c_ushort;
                            current_block = 15925075030174552612;
                        }
                        9824693891555012828 => {
                            if (*(*stmt).param_bind.offset(i as isize)).flags as ::core::ffi::c_uint & MYSQLND_PARAM_BIND_BLOB_USED as ::core::ffi::c_int
                                    as ::core::ffi::c_uint
                                == 0
                            {
                                *data_size = (*data_size).wrapping_add(1);
                            }
                            current_block = 12237857397564741460;
                        }
                        _ => {}
                    }
                    match current_block {
                        12237857397564741460 => {}
                        _ => {
                            match current_block {
                                15925075030174552612 => {
                                    let mut tmp_data: *mut zval = if php_zend_type_core::ptr_is_present((*copies_param).is_null())
                                        && !(zval_get_type(
                                            (*copies_param).offset(i as isize) as *mut zval
                                        )
                                            as ::core::ffi::c_int
                                            == IS_UNDEF)
                                    {
                                        (*copies_param).offset(i as isize) as *mut zval
                                    } else {
                                        the_var
                                    };
                                    if zval_get_type(tmp_data) as ::core::ffi::c_int == IS_STRING {
                                        current_block = 15168350208012686244;
                                    } else {
                                        convert_to_long(tmp_data as *mut zval);
                                        *data_size = (*data_size).wrapping_add(
                                            (4 as ::core::ffi::c_int
                                                + is_longlong as ::core::ffi::c_int)
                                                as size_t,
                                        );
                                        current_block = 12237857397564741460;
                                    }
                                }
                                _ => {}
                            }
                            match current_block {
                                12237857397564741460 => {}
                                _ => {
                                    *data_size = (*data_size).wrapping_add(8 as size_t);
                                    if zval_get_type(the_var) as ::core::ffi::c_int != IS_STRING {
                                        if php_zend_type_core::ptr_is_absent((*copies_param).is_null())
                                            || zval_get_type(
                                                (*copies_param).offset(i as isize) as *mut zval
                                            )
                                                as ::core::ffi::c_int
                                                == IS_UNDEF
                                        {
                                            if PASS as ::core::ffi::c_int as ::core::ffi::c_uint
                                                != mysqlnd_stmt_copy_it(
                                                    copies_param,
                                                    the_var,
                                                    (*stmt).param_count,
                                                    i,
                                                )
                                                    as ::core::ffi::c_uint
                                            {
                                                if 2008 as ::core::ffi::c_int != 0 {
                                                    (*(*(*stmt).error_info).m)
                                                        .set_client_error
                                                        .expect("non-null function pointer")(
                                                        (*stmt).error_info,
                                                        2008 as ::core::ffi::c_uint,
                                                        b"HY000\0" as *const u8
                                                            as *const ::core::ffi::c_char,
                                                        mysqlnd_out_of_memory,
                                                    );
                                                } else {
                                                    (*(*(*stmt).error_info).m)
                                                        .reset
                                                        .expect("non-null function pointer")(
                                                        (*stmt).error_info,
                                                    );
                                                };
                                                current_block = 12012965996921560869;
                                                break;
                                            }
                                        }
                                        the_var = (*copies_param).offset(i as isize) as *mut zval;
                                    }
                                    if !try_convert_to_string(the_var as *mut zval) {
                                        current_block = 12012965996921560869;
                                        break;
                                    }
                                    *data_size =
                                        (*data_size).wrapping_add((*(*the_var).value.str_0).len);
                                }
                            }
                        }
                    }
                }
                _ => {}
            }
        }
        i = i.wrapping_add(1);
    }
    match current_block {
        12012965996921560869 => return FAIL,
        _ => return PASS,
    };
}
unsafe extern "C" fn mysqlnd_stmt_execute_store_param_values(
    mut stmt: *mut MYSQLND_STMT_DATA,
    mut copies: *mut zval,
    mut buf: *mut zend_uchar,
    mut p: *mut *mut zend_uchar,
    mut null_byte_offset: size_t,
) {
    let mut current_block: u64;
    let mut i: ::core::ffi::c_uint = 0;
    i = 0 as ::core::ffi::c_uint;
    while i < (*stmt).param_count {
        let mut data: *mut zval = ::core::ptr::null_mut::<zval>();
        let mut parameter: *mut zval = &raw mut (*(*stmt).param_bind.offset(i as isize)).zv;
        if (zval_get_type(parameter) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            parameter = &raw mut (*(*parameter).value.ref_0).val as *mut zval;
        }
        data = if php_zend_type_core::ptr_is_present(copies.is_null())
            && !(zval_get_type(copies.offset(i as isize) as *mut zval) as ::core::ffi::c_int
                == IS_UNDEF)
        {
            copies.offset(i as isize) as *mut zval
        } else {
            parameter
        };
        if !(zval_get_type(parameter) as ::core::ffi::c_int == IS_UNDEF)
            && zval_get_type(data) as ::core::ffi::c_int == IS_NULL
        {
            let ref mut fresh0 = *buf
                .offset(null_byte_offset as isize)
                .offset(i.wrapping_div(8 as ::core::ffi::c_uint) as isize);
            *fresh0 = (*fresh0 as ::core::ffi::c_int
                | ((1 as ::core::ffi::c_int) << (i & 7 as ::core::ffi::c_uint)) as zend_uchar
                    as ::core::ffi::c_int) as zend_uchar;
        } else {
            match (*(*stmt).param_bind.offset(i as isize)).type_0 as ::core::ffi::c_int {
                5 => {
                    convert_to_double(data as *mut zval);
                    memcpy(
                        *p as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
                        &raw mut (*data).value.dval as *mut ::core::ffi::c_char
                            as *const ::core::ffi::c_void,
                        ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                    );
                    *p = (*p).offset(8 as ::core::ffi::c_int as isize);
                    current_block = 11174649648027449784;
                }
                8 => {
                    if zval_get_type(data) as ::core::ffi::c_int == IS_STRING {
                        current_block = 16276925610330471282;
                    } else {
                        let mut def_temp: uint32_t = (*data).value.lval as uint32_t;
                        let mut def_temp2: uint32_t =
                            if ::core::mem::size_of::<zend_long>() as usize == 4 as usize {
                                0 as uint32_t
                            } else {
                                ((*data).value.lval >> 32 as ::core::ffi::c_int) as uint32_t
                            };
                        *(*p as *mut ::core::ffi::c_char) = def_temp as ::core::ffi::c_char;
                        *(*p as *mut ::core::ffi::c_char)
                            .offset(1 as ::core::ffi::c_int as isize) =
                            (def_temp >> 8 as ::core::ffi::c_int) as ::core::ffi::c_char;
                        *(*p as *mut ::core::ffi::c_char)
                            .offset(2 as ::core::ffi::c_int as isize) =
                            (def_temp >> 16 as ::core::ffi::c_int) as ::core::ffi::c_char;
                        *(*p as *mut ::core::ffi::c_char)
                            .offset(3 as ::core::ffi::c_int as isize) =
                            (def_temp >> 24 as ::core::ffi::c_int) as ::core::ffi::c_char;
                        *((*p).offset(4 as ::core::ffi::c_int as isize)
                            as *mut ::core::ffi::c_char) = def_temp2 as ::core::ffi::c_char;
                        *((*p).offset(4 as ::core::ffi::c_int as isize)
                            as *mut ::core::ffi::c_char)
                            .offset(1 as ::core::ffi::c_int as isize) =
                            (def_temp2 >> 8 as ::core::ffi::c_int) as ::core::ffi::c_char;
                        *((*p).offset(4 as ::core::ffi::c_int as isize)
                            as *mut ::core::ffi::c_char)
                            .offset(2 as ::core::ffi::c_int as isize) =
                            (def_temp2 >> 16 as ::core::ffi::c_int) as ::core::ffi::c_char;
                        *((*p).offset(4 as ::core::ffi::c_int as isize)
                            as *mut ::core::ffi::c_char)
                            .offset(3 as ::core::ffi::c_int as isize) =
                            (def_temp2 >> 24 as ::core::ffi::c_int) as ::core::ffi::c_char;
                        *p = (*p).offset(8 as ::core::ffi::c_int as isize);
                        current_block = 11174649648027449784;
                    }
                }
                3 => {
                    if zval_get_type(data) as ::core::ffi::c_int == IS_STRING {
                        current_block = 16276925610330471282;
                    } else {
                        *(*p as *mut ::core::ffi::c_char) =
                            (*data).value.lval as ::core::ffi::c_char;
                        *(*p as *mut ::core::ffi::c_char)
                            .offset(1 as ::core::ffi::c_int as isize) =
                            ((*data).value.lval >> 8 as ::core::ffi::c_int) as ::core::ffi::c_char;
                        *(*p as *mut ::core::ffi::c_char)
                            .offset(2 as ::core::ffi::c_int as isize) =
                            ((*data).value.lval >> 16 as ::core::ffi::c_int) as ::core::ffi::c_char;
                        *(*p as *mut ::core::ffi::c_char)
                            .offset(3 as ::core::ffi::c_int as isize) =
                            ((*data).value.lval >> 24 as ::core::ffi::c_int) as ::core::ffi::c_char;
                        *p = (*p).offset(4 as ::core::ffi::c_int as isize);
                        current_block = 11174649648027449784;
                    }
                }
                1 => {
                    if zval_get_type(data) as ::core::ffi::c_int == IS_STRING {
                        current_block = 16276925610330471282;
                    } else {
                        *(*p as *mut int8_t) = (*data).value.lval as int8_t;
                        *p = (*p).offset(1);
                        current_block = 11174649648027449784;
                    }
                }
                251 => {
                    if (*(*stmt).param_bind.offset(i as isize)).flags as ::core::ffi::c_uint
                        & MYSQLND_PARAM_BIND_BLOB_USED as ::core::ffi::c_int as ::core::ffi::c_uint
                        != 0
                    {
                        let ref mut fresh1 = (*(*stmt).param_bind.offset(i as isize)).flags;
                        *fresh1 =
                            ::core::mem::transmute::<::core::ffi::c_uint, enum_param_bind_flags>(
                                *fresh1 as ::core::ffi::c_uint
                                    & !(MYSQLND_PARAM_BIND_BLOB_USED as ::core::ffi::c_int)
                                        as ::core::ffi::c_uint,
                            );
                    } else {
                        *p = php_mysqlnd_net_store_length(*p, 0 as uint64_t);
                    }
                    current_block = 11174649648027449784;
                }
                253 => {
                    current_block = 16276925610330471282;
                }
                _ => {
                    let ref mut fresh2 = *buf
                        .offset(null_byte_offset as isize)
                        .offset(i.wrapping_div(8 as ::core::ffi::c_uint) as isize);
                    *fresh2 = (*fresh2 as ::core::ffi::c_int
                        | ((1 as ::core::ffi::c_int) << (i & 7 as ::core::ffi::c_uint))
                            as zend_uchar as ::core::ffi::c_int)
                        as zend_uchar;
                    current_block = 11174649648027449784;
                }
            }
            match current_block {
                11174649648027449784 => {}
                _ => {
                    let len: size_t = (*(*data).value.str_0).len;
                    *p = php_mysqlnd_net_store_length(*p, len as uint64_t);
                    memcpy(
                        *p as *mut ::core::ffi::c_void,
                        &raw mut (*(*data).value.str_0).val as *mut ::core::ffi::c_char
                            as *const ::core::ffi::c_void,
                        len,
                    );
                    *p = (*p).offset(len as isize);
                }
            }
        }
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn mysqlnd_stmt_execute_store_params(
    mut s: *mut MYSQLND_STMT,
    mut buf: *mut *mut zend_uchar,
    mut p: *mut *mut zend_uchar,
    mut buf_len: *mut size_t,
) -> enum_func_status {
    let mut current_block: u64;
    let mut stmt: *mut MYSQLND_STMT_DATA = (*s).data;
    let mut provided_buffer: *mut zend_uchar = *buf;
    let mut data_size: size_t = 0 as size_t;
    let mut copies: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut ret: enum_func_status = FAIL;
    let mut resend_types_next_time: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut null_byte_offset: size_t = 0;
    DBG_ENTER(b"mysqlnd_stmt_execute_store_params\0" as *const u8 as *const ::core::ffi::c_char);
    let mut null_count: ::core::ffi::c_uint = (*stmt)
        .param_count
        .wrapping_add(7 as ::core::ffi::c_uint)
        .wrapping_div(8 as ::core::ffi::c_uint);
    if FAIL as ::core::ffi::c_int as ::core::ffi::c_uint
        == mysqlnd_stmt_execute_check_n_enlarge_buffer(
            buf,
            p,
            buf_len,
            provided_buffer,
            null_count as size_t,
        ) as ::core::ffi::c_uint
    {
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
    } else {
        null_byte_offset = (*p).offset_from(*buf) as ::core::ffi::c_long as size_t;
        memset(
            *p as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            null_count as size_t,
        );
        *p = (*p).offset(null_count as isize);
        if !(FAIL as ::core::ffi::c_int as ::core::ffi::c_uint
            == mysqlnd_stmt_execute_prepare_param_types(
                stmt,
                &raw mut copies,
                &raw mut resend_types_next_time,
            ) as ::core::ffi::c_uint)
        {
            *(*p as *mut int8_t) = (*stmt).send_types_to_server as int8_t;
            *p = (*p).offset(1);
            if php_zend_type_core::value_is_nonzero((*stmt).send_types_to_server) {
                if FAIL as ::core::ffi::c_int as ::core::ffi::c_uint
                    == mysqlnd_stmt_execute_check_n_enlarge_buffer(
                        buf,
                        p,
                        buf_len,
                        provided_buffer,
                        (*stmt).param_count.wrapping_mul(2 as ::core::ffi::c_uint) as size_t,
                    ) as ::core::ffi::c_uint
                {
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
                            .expect("non-null function pointer")(
                            (*stmt).error_info
                        );
                    };
                    current_block = 6420841401501277549;
                } else {
                    mysqlnd_stmt_execute_store_types(stmt, copies, p);
                    current_block = 7149356873433890176;
                }
            } else {
                current_block = 7149356873433890176;
            }
            match current_block {
                6420841401501277549 => {}
                _ => {
                    (*stmt).send_types_to_server = resend_types_next_time as ::core::ffi::c_uchar;
                    if !(FAIL as ::core::ffi::c_int as ::core::ffi::c_uint
                        == mysqlnd_stmt_execute_calculate_param_values_size(
                            stmt,
                            &raw mut copies,
                            &raw mut data_size,
                        ) as ::core::ffi::c_uint)
                    {
                        if FAIL as ::core::ffi::c_int as ::core::ffi::c_uint
                            == mysqlnd_stmt_execute_check_n_enlarge_buffer(
                                buf,
                                p,
                                buf_len,
                                provided_buffer,
                                data_size,
                            ) as ::core::ffi::c_uint
                        {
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
                                    .expect("non-null function pointer")(
                                    (*stmt).error_info
                                );
                            };
                        } else {
                            mysqlnd_stmt_execute_store_param_values(
                                stmt,
                                copies,
                                *buf,
                                p,
                                null_byte_offset,
                            );
                            ret = PASS;
                        }
                    }
                }
            }
        }
    }
    mysqlnd_stmt_free_copies(stmt, copies);
    DBG_INF_FMT(
        b"ret=%s\0" as *const u8 as *const ::core::ffi::c_char,
        if ret as ::core::ffi::c_uint == PASS as ::core::ffi::c_int as ::core::ffi::c_uint {
            b"PASS\0" as *const u8 as *const ::core::ffi::c_char
        } else {
            b"FAIL\0" as *const u8 as *const ::core::ffi::c_char
        },
    );
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn mysqlnd_stmt_execute_generate_request(
    s: *mut MYSQLND_STMT,
    mut request: *mut *mut zend_uchar,
    mut request_len: *mut size_t,
    mut free_buffer: *mut bool,
) -> enum_func_status {
    let mut stmt: *mut MYSQLND_STMT_DATA = (*s).data;
    let mut p: *mut zend_uchar = (*stmt).execute_cmd_buffer.buffer;
    let mut cmd_buffer: *mut zend_uchar = (*stmt).execute_cmd_buffer.buffer;
    let mut cmd_buffer_length: size_t = (*stmt).execute_cmd_buffer.length;
    let mut ret: enum_func_status = PASS;
    DBG_ENTER(
        b"mysqlnd_stmt_execute_generate_request\0" as *const u8 as *const ::core::ffi::c_char,
    );
    *(p as *mut ::core::ffi::c_char) = (*stmt).stmt_id as ::core::ffi::c_char;
    *(p as *mut ::core::ffi::c_char).offset(1 as ::core::ffi::c_int as isize) =
        ((*stmt).stmt_id >> 8 as ::core::ffi::c_int) as ::core::ffi::c_char;
    *(p as *mut ::core::ffi::c_char).offset(2 as ::core::ffi::c_int as isize) =
        ((*stmt).stmt_id >> 16 as ::core::ffi::c_int) as ::core::ffi::c_char;
    *(p as *mut ::core::ffi::c_char).offset(3 as ::core::ffi::c_int as isize) =
        ((*stmt).stmt_id >> 24 as ::core::ffi::c_int) as ::core::ffi::c_char;
    p = p.offset(4 as ::core::ffi::c_int as isize);
    *(p as *mut int8_t) = (*stmt).flags as zend_uchar as int8_t;
    p = p.offset(1);
    *(p as *mut ::core::ffi::c_char) = 0 as ::core::ffi::c_int as ::core::ffi::c_char;
    *(p as *mut ::core::ffi::c_char).offset(1 as ::core::ffi::c_int as isize) =
        (0 as ::core::ffi::c_int >> 8 as ::core::ffi::c_int) as ::core::ffi::c_char;
    *(p as *mut ::core::ffi::c_char).offset(2 as ::core::ffi::c_int as isize) =
        (0 as ::core::ffi::c_int >> 16 as ::core::ffi::c_int) as ::core::ffi::c_char;
    *(p as *mut ::core::ffi::c_char).offset(3 as ::core::ffi::c_int as isize) =
        (0 as ::core::ffi::c_int >> 24 as ::core::ffi::c_int) as ::core::ffi::c_char;
    *(p as *mut int8_t) = 1 as int8_t;
    p = p.offset(4 as ::core::ffi::c_int as isize);
    if (*stmt).param_count != 0 as ::core::ffi::c_uint {
        ret = mysqlnd_stmt_execute_store_params(
            s,
            &raw mut cmd_buffer,
            &raw mut p,
            &raw mut cmd_buffer_length,
        );
    }
    *free_buffer = cmd_buffer != (*stmt).execute_cmd_buffer.buffer;
    *request_len = p.offset_from(cmd_buffer) as ::core::ffi::c_long as size_t;
    *request = cmd_buffer;
    DBG_INF_FMT(
        b"ret=%s\0" as *const u8 as *const ::core::ffi::c_char,
        if ret as ::core::ffi::c_uint == PASS as ::core::ffi::c_int as ::core::ffi::c_uint {
            b"PASS\0" as *const u8 as *const ::core::ffi::c_char
        } else {
            b"FAIL\0" as *const u8 as *const ::core::ffi::c_char
        },
    );
    return ret;
}
pub const MAX_CHAR_BUF_LEN: ::core::ffi::c_int = 255 as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn mysql_float_to_double(
    mut fp4: ::core::ffi::c_float,
    mut decimals: ::core::ffi::c_int,
) -> ::core::ffi::c_double {
    let mut num_buf: [::core::ffi::c_char; 255] = [0; 255];
    if decimals < 0 as ::core::ffi::c_int {
        zend_gcvt(
            fp4 as ::core::ffi::c_double,
            FLT_DIG,
            '.' as i32 as ::core::ffi::c_char,
            'e' as i32 as ::core::ffi::c_char,
            &raw mut num_buf as *mut ::core::ffi::c_char,
        );
    } else {
        ap_php_snprintf(
            &raw mut num_buf as *mut ::core::ffi::c_char,
            MAX_CHAR_BUF_LEN as size_t,
            b"%.*F\0" as *const u8 as *const ::core::ffi::c_char,
            decimals,
            fp4 as ::core::ffi::c_double,
        );
    }
    return zend_strtod(
        &raw mut num_buf as *mut ::core::ffi::c_char,
        ::core::ptr::null_mut::<*const ::core::ffi::c_char>(),
    );
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_long;
pub const __FLT_DIG__: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const FLT_DIG: ::core::ffi::c_int = __FLT_DIG__;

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
