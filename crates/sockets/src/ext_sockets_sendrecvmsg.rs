#[repr(C)]
pub struct _zend_unserialize_data {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _zend_serialize_data {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _ser_context {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _res_context {
    _private: [u8; 0],
}
extern "C" {
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn zend_value_error(format: *const ::core::ffi::c_char, ...);
    fn zend_parse_parameters(
        num_args: uint32_t,
        type_spec: *const ::core::ffi::c_char,
        ...
    ) -> zend_result;
    fn zend_argument_error(
        error_ce: *mut zend_class_entry,
        arg_num: uint32_t,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn zend_argument_value_error(
        arg_num: uint32_t,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _ecalloc(nmemb: size_t, size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _zend_hash_init(
        ht: *mut HashTable,
        nSize: uint32_t,
        pDestructor: dtor_func_t,
        persistent: bool,
    );
    fn zend_hash_destroy(ht: *mut HashTable);
    fn zend_hash_str_update(
        ht: *mut HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_str_find(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
    ) -> *mut zval;
    fn zval_ptr_dtor(zval_ptr: *mut zval);
    fn __errno_location() -> *mut ::core::ffi::c_int;
    fn php_error_docref(
        docref: *const ::core::ffi::c_char,
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn sendmsg(
        __fd: ::core::ffi::c_int,
        __message: *const msghdr,
        __flags: ::core::ffi::c_int,
    ) -> ssize_t;
    fn recvmsg(
        __fd: ::core::ffi::c_int,
        __message: *mut msghdr,
        __flags: ::core::ffi::c_int,
    ) -> ssize_t;
    fn getsockopt(
        __fd: ::core::ffi::c_int,
        __level: ::core::ffi::c_int,
        __optname: ::core::ffi::c_int,
        __optval: *mut ::core::ffi::c_void,
        __optlen: *mut socklen_t,
    ) -> ::core::ffi::c_int;
    fn setsockopt(
        __fd: ::core::ffi::c_int,
        __level: ::core::ffi::c_int,
        __optname: ::core::ffi::c_int,
        __optval: *const ::core::ffi::c_void,
        __optlen: socklen_t,
    ) -> ::core::ffi::c_int;
    static mut socket_ce: *mut zend_class_entry;
    static mut sockets_globals: zend_sockets_globals;
    fn sockets_strerror(error: ::core::ffi::c_int) -> *mut ::core::ffi::c_char;
    static empty_key_value_list: [key_value; 0];
    fn err_msg_dispose(err: *mut err_s);
    fn allocations_dispose(allocations: *mut *mut zend_llist);
    fn from_zval_write_int(
        arr_value: *const zval,
        field: *mut ::core::ffi::c_char,
        ctx: *mut ser_context,
    );
    fn to_zval_read_int(
        data: *const ::core::ffi::c_char,
        zv: *mut zval,
        ctx: *mut res_context,
    );
    fn from_zval_write_in6_pktinfo(
        container: *const zval,
        in6_pktinfo_c: *mut ::core::ffi::c_char,
        ctx: *mut ser_context,
    );
    fn to_zval_read_in6_pktinfo(
        data: *const ::core::ffi::c_char,
        zv: *mut zval,
        ctx: *mut res_context,
    );
    fn from_zval_write_ucred(
        container: *const zval,
        ucred_c: *mut ::core::ffi::c_char,
        ctx: *mut ser_context,
    );
    fn to_zval_read_ucred(
        data: *const ::core::ffi::c_char,
        zv: *mut zval,
        ctx: *mut res_context,
    );
    fn calculate_scm_rights_space(arr: *const zval, ctx: *mut ser_context) -> size_t;
    fn from_zval_write_fd_array(
        arr: *const zval,
        int_arr: *mut ::core::ffi::c_char,
        ctx: *mut ser_context,
    );
    fn to_zval_read_fd_array(
        data: *const ::core::ffi::c_char,
        zv: *mut zval,
        ctx: *mut res_context,
    );
    fn from_zval_write_msghdr_send(
        container: *const zval,
        msghdr_c: *mut ::core::ffi::c_char,
        ctx: *mut ser_context,
    );
    fn from_zval_write_msghdr_recv(
        container: *const zval,
        msghdr_c: *mut ::core::ffi::c_char,
        ctx: *mut ser_context,
    );
    fn to_zval_read_msghdr(
        msghdr_c: *const ::core::ffi::c_char,
        zv: *mut zval,
        ctx: *mut res_context,
    );
    fn from_zval_run_conversions(
        container: *const zval,
        sock: *mut php_socket,
        writer: Option<from_zval_write_field>,
        struct_size: size_t,
        top_name: *const ::core::ffi::c_char,
        allocations: *mut *mut zend_llist,
        err: *mut err_s,
    ) -> *mut ::core::ffi::c_void;
    fn to_zval_run_conversions(
        structure: *const ::core::ffi::c_char,
        reader: Option<to_zval_read_field>,
        top_name: *const ::core::ffi::c_char,
        key_value_pairs: *const key_value,
        err: *mut err_s,
        zv: *mut zval,
    ) -> *mut zval;
}
pub type size_t = usize;
pub type __uint8_t = u8;
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __uint64_t = u64;
pub type __uid_t = ::core::ffi::c_uint;
pub type __gid_t = ::core::ffi::c_uint;
pub type __pid_t = ::core::ffi::c_int;
pub type __socklen_t = ::core::ffi::c_uint;
pub type gid_t = __gid_t;
pub type uid_t = __uid_t;
pub type pid_t = __pid_t;
pub type ssize_t = isize;
pub type int64_t = __int64_t;
pub type uint8_t = __uint8_t;
pub type uint16_t = __uint16_t;
pub type uint32_t = __uint32_t;
pub type uint64_t = __uint64_t;
pub type uintptr_t = usize;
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
pub type socklen_t = __socklen_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct iovec {
    pub iov_base: *mut ::core::ffi::c_void,
    pub iov_len: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct msghdr {
    pub msg_name: *mut ::core::ffi::c_void,
    pub msg_namelen: socklen_t,
    pub msg_iov: *mut iovec,
    pub msg_iovlen: size_t,
    pub msg_control: *mut ::core::ffi::c_void,
    pub msg_controllen: size_t,
    pub msg_flags: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct cmsghdr {
    pub cmsg_len: size_t,
    pub cmsg_level: ::core::ffi::c_int,
    pub cmsg_type: ::core::ffi::c_int,
    pub __cmsg_data: [::core::ffi::c_uchar; 0],
}
pub type C2RustUnnamed_15 = ::core::ffi::c_uint;
pub const SCM_PIDFD: C2RustUnnamed_15 = 4;
pub const SCM_SECURITY: C2RustUnnamed_15 = 3;
pub const SCM_CREDENTIALS: C2RustUnnamed_15 = 2;
pub const SCM_RIGHTS: C2RustUnnamed_15 = 1;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ucred {
    pub pid: pid_t,
    pub uid: uid_t,
    pub gid: gid_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct in6_addr {
    pub __in6_u: C2RustUnnamed_16,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_16 {
    pub __u6_addr8: [uint8_t; 16],
    pub __u6_addr16: [uint16_t; 8],
    pub __u6_addr32: [uint32_t; 4],
}
pub type PHP_SOCKET = ::core::ffi::c_int;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct php_socket {
    pub bsd_socket: PHP_SOCKET,
    pub type_0: ::core::ffi::c_int,
    pub error: ::core::ffi::c_int,
    pub blocking: ::core::ffi::c_int,
    pub zstream: zval,
    pub std: zend_object,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_sockets_globals {
    pub last_error: ::core::ffi::c_int,
    pub strerror_buf: *mut ::core::ffi::c_char,
}
pub type zend_sockets_globals = _zend_sockets_globals;
pub type C2RustUnnamed_17 = ::core::ffi::c_uint;
pub const IPPROTO_MAX: C2RustUnnamed_17 = 263;
pub const IPPROTO_MPTCP: C2RustUnnamed_17 = 262;
pub const IPPROTO_RAW: C2RustUnnamed_17 = 255;
pub const IPPROTO_ETHERNET: C2RustUnnamed_17 = 143;
pub const IPPROTO_MPLS: C2RustUnnamed_17 = 137;
pub const IPPROTO_UDPLITE: C2RustUnnamed_17 = 136;
pub const IPPROTO_SCTP: C2RustUnnamed_17 = 132;
pub const IPPROTO_L2TP: C2RustUnnamed_17 = 115;
pub const IPPROTO_COMP: C2RustUnnamed_17 = 108;
pub const IPPROTO_PIM: C2RustUnnamed_17 = 103;
pub const IPPROTO_ENCAP: C2RustUnnamed_17 = 98;
pub const IPPROTO_BEETPH: C2RustUnnamed_17 = 94;
pub const IPPROTO_MTP: C2RustUnnamed_17 = 92;
pub const IPPROTO_AH: C2RustUnnamed_17 = 51;
pub const IPPROTO_ESP: C2RustUnnamed_17 = 50;
pub const IPPROTO_GRE: C2RustUnnamed_17 = 47;
pub const IPPROTO_RSVP: C2RustUnnamed_17 = 46;
pub const IPPROTO_IPV6: C2RustUnnamed_17 = 41;
pub const IPPROTO_DCCP: C2RustUnnamed_17 = 33;
pub const IPPROTO_TP: C2RustUnnamed_17 = 29;
pub const IPPROTO_IDP: C2RustUnnamed_17 = 22;
pub const IPPROTO_UDP: C2RustUnnamed_17 = 17;
pub const IPPROTO_PUP: C2RustUnnamed_17 = 12;
pub const IPPROTO_EGP: C2RustUnnamed_17 = 8;
pub const IPPROTO_TCP: C2RustUnnamed_17 = 6;
pub const IPPROTO_IPIP: C2RustUnnamed_17 = 4;
pub const IPPROTO_IGMP: C2RustUnnamed_17 = 2;
pub const IPPROTO_ICMP: C2RustUnnamed_17 = 1;
pub const IPPROTO_IP: C2RustUnnamed_17 = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct in6_pktinfo {
    pub ipi6_addr: in6_addr,
    pub ipi6_ifindex: ::core::ffi::c_uint,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct err_s {
    pub has_error: ::core::ffi::c_int,
    pub msg: *mut ::core::ffi::c_char,
    pub level: ::core::ffi::c_int,
    pub should_free: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct key_value {
    pub key: *const ::core::ffi::c_char,
    pub key_size: ::core::ffi::c_uint,
    pub value: *mut ::core::ffi::c_void,
}
pub type ser_context = _ser_context;
pub type res_context = _res_context;
pub type from_zval_write_field = unsafe extern "C" fn(
    *const zval,
    *mut ::core::ffi::c_char,
    *mut ser_context,
) -> ();
pub type to_zval_read_field = unsafe extern "C" fn(
    *const ::core::ffi::c_char,
    *mut zval,
    *mut res_context,
) -> ();
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_18 {
    pub initialized: ::core::ffi::c_int,
    pub ht: HashTable,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct anc_reg_key {
    pub cmsg_level: ::core::ffi::c_int,
    pub cmsg_type: ::core::ffi::c_int,
}
pub type calculate_req_space = unsafe extern "C" fn(
    *const zval,
    *mut ser_context,
) -> size_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ancillary_reg_entry {
    pub size: socklen_t,
    pub var_el_size: socklen_t,
    pub calc_space: Option<calculate_req_space>,
    pub from_array: Option<from_zval_write_field>,
    pub to_array: Option<to_zval_read_field>,
}
pub const INT64_MAX: i64 = i64::MAX;
pub const ZEND_LONG_MAX: zend_long = zend_long::MAX;
pub const IS_FALSE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const IS_LONG: ::core::ffi::c_int = 4;
pub const IS_PTR: ::core::ffi::c_int = 13 as ::core::ffi::c_int;
pub const GC_FLAGS_MASK: ::core::ffi::c_int = 0x3f0 as ::core::ffi::c_int;
pub const GC_FLAGS_SHIFT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_gc_flags(mut gc_type_info: uint32_t) -> uint32_t {
    return gc_type_info >> GC_FLAGS_SHIFT
        & (GC_FLAGS_MASK >> GC_FLAGS_SHIFT) as uint32_t;
}
#[inline(always)]
unsafe extern "C" fn zend_hash_str_update_ptr(
    mut ht: *mut HashTable,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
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
    zv = zend_hash_str_update(ht, str, len, &raw mut tmp);
    return (*zv).value.ptr;
}
#[inline(always)]
unsafe extern "C" fn zend_hash_str_update_mem(
    mut ht: *mut HashTable,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut pData: *mut ::core::ffi::c_void,
    mut size: size_t,
) -> *mut ::core::ffi::c_void {
    let mut p: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
    p = if zval_gc_flags((*ht).gc.u.type_info)
        & ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int) as uint32_t != 0
    {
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
    };
    memcpy(p, pData, size);
    return zend_hash_str_update_ptr(ht, str, len, p);
}
#[inline(always)]
unsafe extern "C" fn zend_hash_str_find_ptr(
    mut ht: *const HashTable,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
) -> *mut ::core::ffi::c_void {
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    zv = zend_hash_str_find(ht, str, len);
    if php_zend_type_core::ptr_is_present(zv.is_null()) { return (*zv).value.ptr } else { return NULL };
}
#[inline]
unsafe extern "C" fn socket_from_obj(mut obj: *mut zend_object) -> *mut php_socket {
    return (obj as *mut ::core::ffi::c_char)
        .offset(-(32 as ::core::ffi::c_ulong as isize)) as *mut php_socket;
}
pub const KEY_RECVMSG_RET: [::core::ffi::c_char; 12] = unsafe {
    ::core::mem::transmute::<[u8; 12], [::core::ffi::c_char; 12]>(*b"recvmsg_ret\0")
};
static mut ancillary_registry: C2RustUnnamed_18 = C2RustUnnamed_18 {
    initialized: 0,
    ht: _zend_array {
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
};
unsafe extern "C" fn ancillary_registery_free_elem(mut el: *mut zval) {
    if 1 as ::core::ffi::c_int != 0 {
        free((*el).value.ptr);
    } else {
        _efree((*el).value.ptr);
    };
}
unsafe extern "C" fn init_ancillary_registry() {
    let mut entry: ancillary_reg_entry = ancillary_reg_entry {
        size: 0,
        var_el_size: 0,
        calc_space: None,
        from_array: None,
        to_array: None,
    };
    let mut key: anc_reg_key = anc_reg_key {
        cmsg_level: 0,
        cmsg_type: 0,
    };
    ancillary_registry.initialized = 1 as ::core::ffi::c_int;
    _zend_hash_init(
        &raw mut ancillary_registry.ht,
        32 as uint32_t,
        Some(ancillary_registery_free_elem as unsafe extern "C" fn(*mut zval) -> ()),
        1 as ::core::ffi::c_int != 0,
    );
    entry.size = ::core::mem::size_of::<in6_pktinfo>() as socklen_t;
    entry.var_el_size = 0 as socklen_t;
    entry.calc_space = None;
    entry.from_array = Some(
        from_zval_write_in6_pktinfo
            as unsafe extern "C" fn(
                *const zval,
                *mut ::core::ffi::c_char,
                *mut ser_context,
            ) -> (),
    ) as Option<from_zval_write_field>;
    entry.to_array = Some(
        to_zval_read_in6_pktinfo
            as unsafe extern "C" fn(
                *const ::core::ffi::c_char,
                *mut zval,
                *mut res_context,
            ) -> (),
    ) as Option<to_zval_read_field>;
    key.cmsg_level = IPPROTO_IPV6 as ::core::ffi::c_int;
    key.cmsg_type = 50 as ::core::ffi::c_int;
    zend_hash_str_update_mem(
        &raw mut ancillary_registry.ht,
        &raw mut key as *mut ::core::ffi::c_char,
        ::core::mem::size_of::<anc_reg_key>() as size_t,
        &raw mut entry as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<ancillary_reg_entry>() as size_t,
    );
    entry.size = ::core::mem::size_of::<::core::ffi::c_int>() as socklen_t;
    entry.var_el_size = 0 as socklen_t;
    entry.calc_space = None;
    entry.from_array = Some(
        from_zval_write_int
            as unsafe extern "C" fn(
                *const zval,
                *mut ::core::ffi::c_char,
                *mut ser_context,
            ) -> (),
    ) as Option<from_zval_write_field>;
    entry.to_array = Some(
        to_zval_read_int
            as unsafe extern "C" fn(
                *const ::core::ffi::c_char,
                *mut zval,
                *mut res_context,
            ) -> (),
    ) as Option<to_zval_read_field>;
    key.cmsg_level = IPPROTO_IPV6 as ::core::ffi::c_int;
    key.cmsg_type = 52 as ::core::ffi::c_int;
    zend_hash_str_update_mem(
        &raw mut ancillary_registry.ht,
        &raw mut key as *mut ::core::ffi::c_char,
        ::core::mem::size_of::<anc_reg_key>() as size_t,
        &raw mut entry as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<ancillary_reg_entry>() as size_t,
    );
    entry.size = ::core::mem::size_of::<::core::ffi::c_int>() as socklen_t;
    entry.var_el_size = 0 as socklen_t;
    entry.calc_space = None;
    entry.from_array = Some(
        from_zval_write_int
            as unsafe extern "C" fn(
                *const zval,
                *mut ::core::ffi::c_char,
                *mut ser_context,
            ) -> (),
    ) as Option<from_zval_write_field>;
    entry.to_array = Some(
        to_zval_read_int
            as unsafe extern "C" fn(
                *const ::core::ffi::c_char,
                *mut zval,
                *mut res_context,
            ) -> (),
    ) as Option<to_zval_read_field>;
    key.cmsg_level = IPPROTO_IPV6 as ::core::ffi::c_int;
    key.cmsg_type = 67 as ::core::ffi::c_int;
    zend_hash_str_update_mem(
        &raw mut ancillary_registry.ht,
        &raw mut key as *mut ::core::ffi::c_char,
        ::core::mem::size_of::<anc_reg_key>() as size_t,
        &raw mut entry as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<ancillary_reg_entry>() as size_t,
    );
    entry.size = ::core::mem::size_of::<ucred>() as socklen_t;
    entry.var_el_size = 0 as socklen_t;
    entry.calc_space = None;
    entry.from_array = Some(
        from_zval_write_ucred
            as unsafe extern "C" fn(
                *const zval,
                *mut ::core::ffi::c_char,
                *mut ser_context,
            ) -> (),
    ) as Option<from_zval_write_field>;
    entry.to_array = Some(
        to_zval_read_ucred
            as unsafe extern "C" fn(
                *const ::core::ffi::c_char,
                *mut zval,
                *mut res_context,
            ) -> (),
    ) as Option<to_zval_read_field>;
    key.cmsg_level = 1 as ::core::ffi::c_int;
    key.cmsg_type = SCM_CREDENTIALS as ::core::ffi::c_int;
    zend_hash_str_update_mem(
        &raw mut ancillary_registry.ht,
        &raw mut key as *mut ::core::ffi::c_char,
        ::core::mem::size_of::<anc_reg_key>() as size_t,
        &raw mut entry as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<ancillary_reg_entry>() as size_t,
    );
    entry.size = 0 as socklen_t;
    entry.var_el_size = ::core::mem::size_of::<::core::ffi::c_int>() as socklen_t;
    entry.calc_space = Some(
        calculate_scm_rights_space
            as unsafe extern "C" fn(*const zval, *mut ser_context) -> size_t,
    ) as Option<calculate_req_space>;
    entry.from_array = Some(
        from_zval_write_fd_array
            as unsafe extern "C" fn(
                *const zval,
                *mut ::core::ffi::c_char,
                *mut ser_context,
            ) -> (),
    ) as Option<from_zval_write_field>;
    entry.to_array = Some(
        to_zval_read_fd_array
            as unsafe extern "C" fn(
                *const ::core::ffi::c_char,
                *mut zval,
                *mut res_context,
            ) -> (),
    ) as Option<to_zval_read_field>;
    key.cmsg_level = 1 as ::core::ffi::c_int;
    key.cmsg_type = SCM_RIGHTS as ::core::ffi::c_int;
    zend_hash_str_update_mem(
        &raw mut ancillary_registry.ht,
        &raw mut key as *mut ::core::ffi::c_char,
        ::core::mem::size_of::<anc_reg_key>() as size_t,
        &raw mut entry as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<ancillary_reg_entry>() as size_t,
    );
}
unsafe extern "C" fn destroy_ancillary_registry() {
    if php_zend_type_core::value_is_nonzero(ancillary_registry.initialized) {
        zend_hash_destroy(&raw mut ancillary_registry.ht);
        ancillary_registry.initialized = 0 as ::core::ffi::c_int;
    }
}
#[no_mangle]
pub unsafe extern "C" fn get_ancillary_reg_entry(
    mut cmsg_level: ::core::ffi::c_int,
    mut msg_type: ::core::ffi::c_int,
) -> *mut ancillary_reg_entry {
    let mut key: anc_reg_key = anc_reg_key {
        cmsg_level: cmsg_level,
        cmsg_type: msg_type,
    };
    let mut entry: *mut ancillary_reg_entry = ::core::ptr::null_mut::<
        ancillary_reg_entry,
    >();
    if php_zend_type_core::value_is_zero(ancillary_registry.initialized) {
        init_ancillary_registry();
    }
    entry = zend_hash_str_find_ptr(
        &raw mut ancillary_registry.ht,
        &raw mut key as *mut ::core::ffi::c_char,
        ::core::mem::size_of::<anc_reg_key>() as size_t,
    ) as *mut ancillary_reg_entry;
    if php_zend_type_core::ptr_is_present(entry.is_null()) {
        return entry
    } else {
        return ::core::ptr::null_mut::<ancillary_reg_entry>()
    };
}
#[no_mangle]
pub unsafe extern "C" fn zif_socket_sendmsg(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut zsocket: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut zmsg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut flags: zend_long = 0 as zend_long;
    let mut php_sock: *mut php_socket = ::core::ptr::null_mut::<php_socket>();
    let mut msghdr: *mut msghdr = ::core::ptr::null_mut::<msghdr>();
    let mut allocations: *mut zend_llist = ::core::ptr::null_mut::<zend_llist>();
    let mut err: err_s = err_s {
        has_error: 0 as ::core::ffi::c_int,
        msg: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        level: 0,
        should_free: 0,
    };
    let mut res: ssize_t = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"Oa|l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut zsocket,
        socket_ce,
        &raw mut zmsg,
        &raw mut flags,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if flags < INT_MIN as zend_long || flags > INT_MAX as zend_long {
        zend_argument_value_error(
            3 as uint32_t,
            b"must be between %d and %d\0" as *const u8 as *const ::core::ffi::c_char,
            INT_MIN,
            INT_MAX,
        );
        return;
    }
    php_sock = socket_from_obj((*zsocket).value.obj as *mut zend_object);
    if (*php_sock).bsd_socket < 0 as ::core::ffi::c_int {
        zend_argument_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            1 as uint32_t,
            b"has already been closed\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    msghdr = from_zval_run_conversions(
        zmsg,
        php_sock,
        Some(
            from_zval_write_msghdr_send
                as unsafe extern "C" fn(
                    *const zval,
                    *mut ::core::ffi::c_char,
                    *mut ser_context,
                ) -> (),
        ),
        ::core::mem::size_of::<msghdr>() as size_t,
        b"msghdr\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut allocations,
        &raw mut err,
    ) as *mut msghdr;
    if php_zend_type_core::value_is_nonzero(err.has_error) {
        err_msg_dispose(&raw mut err);
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    res = sendmsg(
        (*php_sock).bsd_socket as ::core::ffi::c_int,
        msghdr,
        flags as ::core::ffi::c_int,
    );
    if res != -(1 as ::core::ffi::c_int) as ssize_t {
        let mut __z: *mut zval = return_value;
        (*__z).value.lval = res as zend_long;
        (*__z).u1.type_info = IS_LONG as uint32_t;
    } else {
        let mut _err: ::core::ffi::c_int = *__errno_location();
        (*php_sock).error = _err;
        sockets_globals.last_error = _err;
        if _err != EAGAIN && _err != EWOULDBLOCK && _err != EINPROGRESS {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"%s [%d]: %s\0" as *const u8 as *const ::core::ffi::c_char,
                b"Error in sendmsg\0" as *const u8 as *const ::core::ffi::c_char,
                _err,
                sockets_strerror(_err),
            );
        }
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
    }
    allocations_dispose(&raw mut allocations);
}
#[no_mangle]
pub unsafe extern "C" fn zif_socket_recvmsg(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut zsocket: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut zmsg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut flags: zend_long = 0 as zend_long;
    let mut php_sock: *mut php_socket = ::core::ptr::null_mut::<php_socket>();
    let mut res: ssize_t = 0;
    let mut msghdr: *mut msghdr = ::core::ptr::null_mut::<msghdr>();
    let mut allocations: *mut zend_llist = ::core::ptr::null_mut::<zend_llist>();
    let mut err: err_s = err_s {
        has_error: 0 as ::core::ffi::c_int,
        msg: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        level: 0,
        should_free: 0,
    };
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"Oa|l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut zsocket,
        socket_ce,
        &raw mut zmsg,
        &raw mut flags,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if flags < INT_MIN as zend_long || flags > INT_MAX as zend_long {
        zend_argument_value_error(
            3 as uint32_t,
            b"must be between %d and %d\0" as *const u8 as *const ::core::ffi::c_char,
            INT_MIN,
            INT_MAX,
        );
        return;
    }
    php_sock = socket_from_obj((*zsocket).value.obj as *mut zend_object);
    if (*php_sock).bsd_socket < 0 as ::core::ffi::c_int {
        zend_argument_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            1 as uint32_t,
            b"has already been closed\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    msghdr = from_zval_run_conversions(
        zmsg,
        php_sock,
        Some(
            from_zval_write_msghdr_recv
                as unsafe extern "C" fn(
                    *const zval,
                    *mut ::core::ffi::c_char,
                    *mut ser_context,
                ) -> (),
        ),
        ::core::mem::size_of::<msghdr>() as size_t,
        b"msghdr\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut allocations,
        &raw mut err,
    ) as *mut msghdr;
    if php_zend_type_core::value_is_nonzero(err.has_error) {
        err_msg_dispose(&raw mut err);
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    res = recvmsg(
        (*php_sock).bsd_socket as ::core::ffi::c_int,
        msghdr,
        flags as ::core::ffi::c_int,
    );
    if res != -(1 as ::core::ffi::c_int) as ssize_t {
        let mut zres: *mut zval = ::core::ptr::null_mut::<zval>();
        let mut tmp: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        let mut kv: [key_value; 2] = [
            key_value {
                key: KEY_RECVMSG_RET.as_ptr(),
                key_size: ::core::mem::size_of::<[::core::ffi::c_char; 12]>()
                    as ::core::ffi::c_uint,
                value: &raw mut res as *mut ::core::ffi::c_void,
            },
            key_value {
                key: ::core::ptr::null::<::core::ffi::c_char>(),
                key_size: 0,
                value: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            },
        ];
        zres = to_zval_run_conversions(
            msghdr as *mut ::core::ffi::c_char,
            Some(
                to_zval_read_msghdr
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_char,
                        *mut zval,
                        *mut res_context,
                    ) -> (),
            ),
            b"msghdr\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut kv as *mut key_value,
            &raw mut err,
            &raw mut tmp,
        );
        msghdr = ::core::ptr::null_mut::<msghdr>();
        zval_ptr_dtor(zmsg as *mut zval);
        if php_zend_type_core::value_is_zero(err.has_error) {
            let mut _z1: *mut zval = zmsg;
            let mut _z2: *const zval = zres;
            let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
            let mut _t: uint32_t = (*_z2).u1.type_info;
            (*_z1).value.counted = _gc;
            (*_z1).u1.type_info = _t;
        } else {
            err_msg_dispose(&raw mut err);
            (*zmsg).u1.type_info = IS_FALSE as uint32_t;
        }
        let mut __z: *mut zval = return_value;
        (*__z).value.lval = res as zend_long;
        (*__z).u1.type_info = IS_LONG as uint32_t;
    } else {
        sockets_globals.last_error = *__errno_location();
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Error in recvmsg [%d]: %s\0" as *const u8 as *const ::core::ffi::c_char,
            *__errno_location(),
            sockets_strerror(*__errno_location()),
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
    }
    allocations_dispose(&raw mut allocations);
}
#[no_mangle]
pub unsafe extern "C" fn zif_socket_cmsg_space(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut level: zend_long = 0;
    let mut type_0: zend_long = 0;
    let mut n: zend_long = 0 as zend_long;
    let mut entry: *mut ancillary_reg_entry = ::core::ptr::null_mut::<
        ancillary_reg_entry,
    >();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"ll|l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut level,
        &raw mut type_0,
        &raw mut n,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if level < INT_MIN as zend_long || level > INT_MAX as zend_long {
        zend_argument_value_error(
            1 as uint32_t,
            b"must be between %d and %d\0" as *const u8 as *const ::core::ffi::c_char,
            INT_MIN,
            INT_MAX,
        );
        return;
    }
    if type_0 < INT_MIN as zend_long || type_0 > INT_MAX as zend_long {
        zend_argument_value_error(
            2 as uint32_t,
            b"must be between %d and %d\0" as *const u8 as *const ::core::ffi::c_char,
            INT_MIN,
            INT_MAX,
        );
        return;
    }
    if n < INT_MIN as zend_long || n > INT_MAX as zend_long {
        zend_argument_value_error(
            3 as uint32_t,
            b"must be between %d and %d\0" as *const u8 as *const ::core::ffi::c_char,
            INT_MIN,
            INT_MAX,
        );
        return;
    }
    if php_zend_type_core::value_is_negative(n) {
        zend_argument_value_error(
            3 as uint32_t,
            b"must be greater than or equal to 0\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    entry = get_ancillary_reg_entry(
        level as ::core::ffi::c_int,
        type_0 as ::core::ffi::c_int,
    );
    if php_zend_type_core::ptr_is_absent(entry.is_null()) {
        zend_value_error(
            b"Pair level %ld and/or type %ld is not supported\0" as *const u8
                as *const ::core::ffi::c_char,
            level,
            type_0,
        );
        return;
    }
    if php_zend_type_core::value_is_positive((*entry).var_el_size) {
        let mut _rem_size: size_t = (ZEND_LONG_MAX
            - (*entry).size as zend_long) as size_t;
        let mut n_max: size_t = _rem_size.wrapping_div((*entry).var_el_size as size_t);
        let mut size: size_t = ((*entry).size as zend_long
            + n * (*entry).var_el_size as zend_long) as size_t;
        let mut total_size: size_t = (size
            .wrapping_add(::core::mem::size_of::<size_t>() as size_t)
            .wrapping_sub(1 as size_t)
            & !(::core::mem::size_of::<size_t>() as usize).wrapping_sub(1 as usize))
            .wrapping_add(
                (::core::mem::size_of::<cmsghdr>() as size_t)
                    .wrapping_add(::core::mem::size_of::<size_t>() as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(::core::mem::size_of::<size_t>() as usize)
                        .wrapping_sub(1 as usize),
            );
        if n as size_t > n_max || total_size > ZEND_LONG_MAX as size_t
            || total_size < size
        {
            zend_argument_value_error(
                3 as uint32_t,
                b"is too large\0" as *const u8 as *const ::core::ffi::c_char,
            );
            return;
        }
    }
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = ((((*entry).size as zend_long
        + n * (*entry).var_el_size as zend_long) as usize)
        .wrapping_add(::core::mem::size_of::<size_t>() as usize)
        .wrapping_sub(1 as usize)
        & !(::core::mem::size_of::<size_t>() as usize).wrapping_sub(1 as usize))
        .wrapping_add(
            (::core::mem::size_of::<cmsghdr>() as usize)
                .wrapping_add(::core::mem::size_of::<size_t>() as usize)
                .wrapping_sub(1 as usize)
                & !(::core::mem::size_of::<size_t>() as usize).wrapping_sub(1 as usize),
        ) as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn php_do_setsockopt_ipv6_rfc3542(
    mut php_sock: *mut php_socket,
    mut level: ::core::ffi::c_int,
    mut optname: ::core::ffi::c_int,
    mut arg4: *mut zval,
) -> ::core::ffi::c_int {
    let mut err: err_s = err_s {
        has_error: 0 as ::core::ffi::c_int,
        msg: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        level: 0,
        should_free: 0,
    };
    let mut allocations: *mut zend_llist = ::core::ptr::null_mut::<zend_llist>();
    let mut opt_ptr: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
        ::core::ffi::c_void,
    >();
    let mut optlen: socklen_t = 0;
    let mut retval: ::core::ffi::c_int = 0;
    match optname {
        IPV6_PKTINFO => {
            opt_ptr = from_zval_run_conversions(
                arg4,
                php_sock,
                Some(
                    from_zval_write_in6_pktinfo
                        as unsafe extern "C" fn(
                            *const zval,
                            *mut ::core::ffi::c_char,
                            *mut ser_context,
                        ) -> (),
                ),
                ::core::mem::size_of::<in6_pktinfo>() as size_t,
                b"in6_pktinfo\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut allocations,
                &raw mut err,
            );
            if php_zend_type_core::value_is_nonzero(err.has_error) {
                err_msg_dispose(&raw mut err);
                return FAILURE as ::core::ffi::c_int;
            }
            optlen = ::core::mem::size_of::<in6_pktinfo>() as socklen_t;
            retval = setsockopt(
                (*php_sock).bsd_socket as ::core::ffi::c_int,
                level,
                optname,
                opt_ptr,
                optlen,
            );
            if retval != 0 as ::core::ffi::c_int {
                let mut _err: ::core::ffi::c_int = *__errno_location();
                (*php_sock).error = _err;
                sockets_globals.last_error = _err;
                if _err != EAGAIN && _err != EWOULDBLOCK && _err != EINPROGRESS {
                    php_error_docref(
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        E_WARNING,
                        b"%s [%d]: %s\0" as *const u8 as *const ::core::ffi::c_char,
                        b"Unable to set socket option\0" as *const u8
                            as *const ::core::ffi::c_char,
                        _err,
                        sockets_strerror(_err),
                    );
                }
            }
            allocations_dispose(&raw mut allocations);
            return if retval != 0 as ::core::ffi::c_int {
                FAILURE as ::core::ffi::c_int
            } else {
                SUCCESS as ::core::ffi::c_int
            };
        }
        _ => return 1 as ::core::ffi::c_int,
    };
}
#[no_mangle]
pub unsafe extern "C" fn php_do_getsockopt_ipv6_rfc3542(
    mut php_sock: *mut php_socket,
    mut level: ::core::ffi::c_int,
    mut optname: ::core::ffi::c_int,
    mut result: *mut zval,
) -> ::core::ffi::c_int {
    let mut err: err_s = err_s {
        has_error: 0 as ::core::ffi::c_int,
        msg: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        level: 0,
        should_free: 0,
    };
    let mut buffer: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
        ::core::ffi::c_void,
    >();
    let mut size: socklen_t = 0;
    let mut res: ::core::ffi::c_int = 0;
    let mut reader: Option<to_zval_read_field> = None;
    match optname {
        IPV6_PKTINFO => {
            size = ::core::mem::size_of::<in6_pktinfo>() as socklen_t;
            reader = Some(
                to_zval_read_in6_pktinfo
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_char,
                        *mut zval,
                        *mut res_context,
                    ) -> (),
            ) as Option<to_zval_read_field>;
        }
        _ => return 1 as ::core::ffi::c_int,
    }
    buffer = _ecalloc(1 as size_t, size as size_t);
    res = getsockopt(
        (*php_sock).bsd_socket as ::core::ffi::c_int,
        level,
        optname,
        buffer,
        &raw mut size,
    );
    if res != 0 as ::core::ffi::c_int {
        let mut _err: ::core::ffi::c_int = *__errno_location();
        (*php_sock).error = _err;
        sockets_globals.last_error = _err;
        if _err != EAGAIN && _err != EWOULDBLOCK && _err != EINPROGRESS {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"%s [%d]: %s\0" as *const u8 as *const ::core::ffi::c_char,
                b"unable to get socket option\0" as *const u8
                    as *const ::core::ffi::c_char,
                _err,
                sockets_strerror(_err),
            );
        }
    } else {
        let mut tmp: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        let mut zv: *mut zval = to_zval_run_conversions(
            buffer as *const ::core::ffi::c_char,
            reader,
            b"in6_pktinfo\0" as *const u8 as *const ::core::ffi::c_char,
            &raw const empty_key_value_list as *const key_value,
            &raw mut err,
            &raw mut tmp,
        );
        if php_zend_type_core::value_is_nonzero(err.has_error) {
            err_msg_dispose(&raw mut err);
            res = -(1 as ::core::ffi::c_int);
        } else {
            let mut _z1: *mut zval = result;
            let mut _z2: *const zval = zv;
            let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
            let mut _t: uint32_t = (*_z2).u1.type_info;
            (*_z1).value.counted = _gc;
            (*_z1).u1.type_info = _t;
        }
    }
    _efree(buffer);
    return if res == 0 as ::core::ffi::c_int {
        SUCCESS as ::core::ffi::c_int
    } else {
        FAILURE as ::core::ffi::c_int
    };
}
#[no_mangle]
pub unsafe extern "C" fn php_socket_sendrecvmsg_init(
    mut type_0: ::core::ffi::c_int,
    mut module_number: ::core::ffi::c_int,
) {}
#[no_mangle]
pub unsafe extern "C" fn php_socket_sendrecvmsg_shutdown(
    mut type_0: ::core::ffi::c_int,
    mut module_number: ::core::ffi::c_int,
) {
    destroy_ancillary_registry();
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const INT_MAX: ::core::ffi::c_int = __INT_MAX__;
pub const INT_MIN: ::core::ffi::c_int = -__INT_MAX__ - 1 as ::core::ffi::c_int;
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_long;
pub const ZEND_MM_CHUNK_SIZE: size_t = (2 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int = 4 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t = ZEND_MM_CHUNK_SIZE
    .wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
pub const IPV6_PKTINFO: ::core::ffi::c_int = 50;
pub const EWOULDBLOCK: ::core::ffi::c_int = EAGAIN;
pub const EINPROGRESS: ::core::ffi::c_int = 115 as ::core::ffi::c_int;
pub const __INT_MAX__: ::core::ffi::c_int = 2147483647 as ::core::ffi::c_int;
pub const EAGAIN: ::core::ffi::c_int = 11 as ::core::ffi::c_int;
