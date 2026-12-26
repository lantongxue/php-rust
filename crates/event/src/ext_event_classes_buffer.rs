#[repr(C)]
pub struct _zend_unserialize_data {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _zend_serialize_data {
    _private: [u8; 0],
}
#[repr(C)]
pub struct evbuffer {
    _private: [u8; 0],
}
extern "C" {
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn zend_parse_parameters(
        num_args: uint32_t,
        type_spec: *const ::core::ffi::c_char,
        ...
    ) -> zend_result;
    fn zend_wrong_parameters_none_error();
    fn zend_argument_value_error(
        arg_num: uint32_t,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn rc_dtor_func(p: *mut zend_refcounted);
    fn _convert_to_string(op: *mut zval);
    fn php_error_docref(
        docref: *const ::core::ffi::c_char,
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn evbuffer_new() -> *mut evbuffer;
    fn evbuffer_enable_locking(
        buf: *mut evbuffer,
        lock: *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn evbuffer_lock(buf: *mut evbuffer);
    fn evbuffer_unlock(buf: *mut evbuffer);
    fn evbuffer_get_length(buf: *const evbuffer) -> size_t;
    fn evbuffer_expand(buf: *mut evbuffer, datlen: size_t) -> ::core::ffi::c_int;
    fn evbuffer_add(
        buf: *mut evbuffer,
        data: *const ::core::ffi::c_void,
        datlen: size_t,
    ) -> ::core::ffi::c_int;
    fn evbuffer_remove(
        buf: *mut evbuffer,
        data: *mut ::core::ffi::c_void,
        datlen: size_t,
    ) -> ::core::ffi::c_int;
    fn evbuffer_copyout(
        buf: *mut evbuffer,
        data_out: *mut ::core::ffi::c_void,
        datlen: size_t,
    ) -> ssize_t;
    fn evbuffer_remove_buffer(
        src: *mut evbuffer,
        dst: *mut evbuffer,
        datlen: size_t,
    ) -> ::core::ffi::c_int;
    fn evbuffer_readln(
        buffer: *mut evbuffer,
        n_read_out: *mut size_t,
        eol_style: evbuffer_eol_style,
    ) -> *mut ::core::ffi::c_char;
    fn evbuffer_add_buffer(
        outbuf: *mut evbuffer,
        inbuf: *mut evbuffer,
    ) -> ::core::ffi::c_int;
    fn evbuffer_drain(buf: *mut evbuffer, len: size_t) -> ::core::ffi::c_int;
    fn evbuffer_write(
        buffer: *mut evbuffer,
        fd: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn evbuffer_write_atmost(
        buffer: *mut evbuffer,
        fd: ::core::ffi::c_int,
        howmuch: ssize_t,
    ) -> ::core::ffi::c_int;
    fn evbuffer_read(
        buffer: *mut evbuffer,
        fd: ::core::ffi::c_int,
        howmuch: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn evbuffer_search(
        buffer: *mut evbuffer,
        what: *const ::core::ffi::c_char,
        len: size_t,
        start: *const evbuffer_ptr,
    ) -> evbuffer_ptr;
    fn evbuffer_search_range(
        buffer: *mut evbuffer,
        what: *const ::core::ffi::c_char,
        len: size_t,
        start: *const evbuffer_ptr,
        end: *const evbuffer_ptr,
    ) -> evbuffer_ptr;
    fn evbuffer_ptr_set(
        buffer: *mut evbuffer,
        ptr: *mut evbuffer_ptr,
        position: size_t,
        how: evbuffer_ptr_how,
    ) -> ::core::ffi::c_int;
    fn evbuffer_search_eol(
        buffer: *mut evbuffer,
        start: *mut evbuffer_ptr,
        eol_len_out: *mut size_t,
        eol_style: evbuffer_eol_style,
    ) -> evbuffer_ptr;
    fn evbuffer_peek(
        buffer: *mut evbuffer,
        len: ssize_t,
        start_at: *mut evbuffer_ptr,
        vec_out: *mut iovec,
        n_vec: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn evbuffer_pullup(buf: *mut evbuffer, size: ssize_t) -> *mut ::core::ffi::c_uchar;
    fn evbuffer_prepend(
        buf: *mut evbuffer,
        data: *const ::core::ffi::c_void,
        size: size_t,
    ) -> ::core::ffi::c_int;
    fn evbuffer_prepend_buffer(
        dst: *mut evbuffer,
        src: *mut evbuffer,
    ) -> ::core::ffi::c_int;
    fn evbuffer_freeze(
        buf: *mut evbuffer,
        at_front: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn evbuffer_unfreeze(
        buf: *mut evbuffer,
        at_front: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn php_event_zval_to_fd(pfd: *mut zval) -> php_socket_t;
    static mut php_event_buffer_ce: *mut zend_class_entry;
}
pub type size_t = usize;
pub type __uint8_t = u8;
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __uint64_t = u64;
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
pub struct iovec {
    pub iov_base: *mut ::core::ffi::c_void,
    pub iov_len: size_t,
}
pub type zend_bool = bool;
pub type php_socket_t = ::core::ffi::c_int;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct evbuffer_ptr {
    pub pos: ssize_t,
    pub internal_: C2RustUnnamed_15,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_15 {
    pub chain: *mut ::core::ffi::c_void,
    pub pos_in_chain: size_t,
}
pub type evbuffer_eol_style = ::core::ffi::c_uint;
pub const EVBUFFER_EOL_NUL: evbuffer_eol_style = 4;
pub const EVBUFFER_EOL_LF: evbuffer_eol_style = 3;
pub const EVBUFFER_EOL_CRLF_STRICT: evbuffer_eol_style = 2;
pub const EVBUFFER_EOL_CRLF: evbuffer_eol_style = 1;
pub const EVBUFFER_EOL_ANY: evbuffer_eol_style = 0;
pub type evbuffer_ptr_how = ::core::ffi::c_uint;
pub const EVBUFFER_PTR_ADD: evbuffer_ptr_how = 1;
pub const EVBUFFER_PTR_SET: evbuffer_ptr_how = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_event_buffer_t {
    pub internal: zend_bool,
    pub buf: *mut evbuffer,
    pub prop_handler: *mut HashTable,
    pub zo: zend_object,
}
pub type php_event_buffer_t = _php_event_buffer_t;
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_FALSE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const IS_TRUE: ::core::ffi::c_int = 3;
pub const IS_LONG: ::core::ffi::c_int = 4;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_OBJECT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_get_type(mut pz: *const zval) -> uint8_t {
    return (*pz).u1.v.type_0;
}
pub const Z_TYPE_FLAGS_SHIFT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const GC_FLAGS_SHIFT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const GC_NOT_COLLECTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 4 as ::core::ffi::c_int;
pub const GC_PERSISTENT: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 7 as ::core::ffi::c_int;
pub const GC_STRING: ::core::ffi::c_int = IS_STRING
    | GC_NOT_COLLECTABLE << GC_FLAGS_SHIFT;
pub const IS_TYPE_REFCOUNTED: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_int;
pub const IS_STRING_EX: ::core::ffi::c_int = IS_STRING
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT;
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
unsafe extern "C" fn zend_gc_delref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_sub(1);
    return (*p).refcount;
}
#[inline(always)]
unsafe extern "C" fn zval_delref_p(mut pz: *mut zval) -> uint32_t {
    return zend_gc_delref(&raw mut (*(*pz).value.counted).gc);
}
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
    if (if 0 != 0 { fallible as ::core::ffi::c_int } else { 1 as ::core::ffi::c_int })
        != 0 && ret.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0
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
unsafe extern "C" fn zval_ptr_dtor_nogc(mut zval_ptr: *mut zval) {
    if (*zval_ptr).u1.v.type_flags as ::core::ffi::c_int != 0 as ::core::ffi::c_int
        && zval_delref_p(zval_ptr) == 0
    {
        rc_dtor_func((*zval_ptr).value.counted);
    }
}
#[inline(always)]
unsafe extern "C" fn php_event_buffer_fetch_object(
    mut obj: *mut zend_object,
) -> *mut php_event_buffer_t {
    return if !obj.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        (obj as *mut ::core::ffi::c_char).offset(-(24 as ::core::ffi::c_ulong as isize))
            as *mut php_event_buffer_t
    } else {
        ::core::ptr::null_mut::<php_event_buffer_t>()
    };
}
unsafe extern "C" fn _get_pos(
    mut out_ptr: *mut evbuffer_ptr,
    pos: zend_long,
    mut buf: *mut evbuffer,
) -> ::core::ffi::c_int {
    if pos < 0 as zend_long {
        return FAILURE as ::core::ffi::c_int;
    }
    if evbuffer_ptr_set(buf, out_ptr, pos as size_t, EVBUFFER_PTR_SET)
        == -(1 as ::core::ffi::c_int)
    {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Failed to set position to %ld\0" as *const u8
                as *const ::core::ffi::c_char,
            pos,
        );
        return FAILURE as ::core::ffi::c_int;
    }
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn zim_EventBuffer___construct(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut b: *mut php_event_buffer_t = ::core::ptr::null_mut::<php_event_buffer_t>();
    if (if ((*execute_data).This.u2.num_args == 0 as uint32_t) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    b = if !if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
        == 8 as ::core::ffi::c_int
    {
        &raw mut (*execute_data).This
    } else {
        ::core::ptr::null_mut::<zval>()
    }
        .is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        php_event_buffer_fetch_object(
            (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
                == 8 as ::core::ffi::c_int
            {
                &raw mut (*execute_data).This
            } else {
                ::core::ptr::null_mut::<zval>()
            })
                .value
                .obj as *mut zend_object,
        )
    } else {
        ::core::ptr::null_mut::<php_event_buffer_t>()
    };
    (*b).buf = evbuffer_new();
}
#[no_mangle]
pub unsafe extern "C" fn zim_EventBuffer_freeze(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut zbuf: *mut zval = if zval_get_type(&raw mut (*execute_data).This)
        as ::core::ffi::c_int == IS_OBJECT
    {
        &raw mut (*execute_data).This
    } else {
        ::core::ptr::null_mut::<zval>()
    };
    let mut b: *mut php_event_buffer_t = ::core::ptr::null_mut::<php_event_buffer_t>();
    let mut at_front: zend_bool = false;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"b\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut at_front,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    b = if !zbuf.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_event_buffer_fetch_object((*zbuf).value.obj as *mut zend_object)
    } else {
        ::core::ptr::null_mut::<php_event_buffer_t>()
    };
    if evbuffer_freeze((*b).buf, at_front as ::core::ffi::c_int) != 0 {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_EventBuffer_unfreeze(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut zbuf: *mut zval = if zval_get_type(&raw mut (*execute_data).This)
        as ::core::ffi::c_int == IS_OBJECT
    {
        &raw mut (*execute_data).This
    } else {
        ::core::ptr::null_mut::<zval>()
    };
    let mut b: *mut php_event_buffer_t = ::core::ptr::null_mut::<php_event_buffer_t>();
    let mut at_front: zend_bool = false;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"b\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut at_front,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    b = if !zbuf.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_event_buffer_fetch_object((*zbuf).value.obj as *mut zend_object)
    } else {
        ::core::ptr::null_mut::<php_event_buffer_t>()
    };
    if evbuffer_unfreeze((*b).buf, at_front as ::core::ffi::c_int) != 0 {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_EventBuffer_lock(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut zbuf: *mut zval = if zval_get_type(&raw mut (*execute_data).This)
        as ::core::ffi::c_int == IS_OBJECT
    {
        &raw mut (*execute_data).This
    } else {
        ::core::ptr::null_mut::<zval>()
    };
    let mut b: *mut php_event_buffer_t = ::core::ptr::null_mut::<php_event_buffer_t>();
    if (if ((*execute_data).This.u2.num_args == 0 as uint32_t) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    b = if !zbuf.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_event_buffer_fetch_object((*zbuf).value.obj as *mut zend_object)
    } else {
        ::core::ptr::null_mut::<php_event_buffer_t>()
    };
    evbuffer_lock((*b).buf);
}
#[no_mangle]
pub unsafe extern "C" fn zim_EventBuffer_unlock(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut zbuf: *mut zval = if zval_get_type(&raw mut (*execute_data).This)
        as ::core::ffi::c_int == IS_OBJECT
    {
        &raw mut (*execute_data).This
    } else {
        ::core::ptr::null_mut::<zval>()
    };
    let mut b: *mut php_event_buffer_t = ::core::ptr::null_mut::<php_event_buffer_t>();
    if (if ((*execute_data).This.u2.num_args == 0 as uint32_t) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    b = if !zbuf.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_event_buffer_fetch_object((*zbuf).value.obj as *mut zend_object)
    } else {
        ::core::ptr::null_mut::<php_event_buffer_t>()
    };
    evbuffer_unlock((*b).buf);
}
#[no_mangle]
pub unsafe extern "C" fn zim_EventBuffer_enableLocking(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut zbuf: *mut zval = if zval_get_type(&raw mut (*execute_data).This)
        as ::core::ffi::c_int == IS_OBJECT
    {
        &raw mut (*execute_data).This
    } else {
        ::core::ptr::null_mut::<zval>()
    };
    let mut b: *mut php_event_buffer_t = ::core::ptr::null_mut::<php_event_buffer_t>();
    if (if ((*execute_data).This.u2.num_args == 0 as uint32_t) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    b = if !zbuf.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_event_buffer_fetch_object((*zbuf).value.obj as *mut zend_object)
    } else {
        ::core::ptr::null_mut::<php_event_buffer_t>()
    };
    evbuffer_enable_locking((*b).buf, NULL);
}
#[no_mangle]
pub unsafe extern "C" fn zim_EventBuffer_add(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut b: *mut php_event_buffer_t = ::core::ptr::null_mut::<php_event_buffer_t>();
    let mut data: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut data_length: size_t = 0;
    let mut zbuf: *mut zval = if zval_get_type(&raw mut (*execute_data).This)
        as ::core::ffi::c_int == IS_OBJECT
    {
        &raw mut (*execute_data).This
    } else {
        ::core::ptr::null_mut::<zval>()
    };
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"s\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut data,
        &raw mut data_length,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    b = if !zbuf.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_event_buffer_fetch_object((*zbuf).value.obj as *mut zend_object)
    } else {
        ::core::ptr::null_mut::<php_event_buffer_t>()
    };
    if evbuffer_add((*b).buf, data as *mut ::core::ffi::c_void, data_length) != 0 {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_EventBuffer_read(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut b: *mut php_event_buffer_t = ::core::ptr::null_mut::<php_event_buffer_t>();
    let mut zbuf: *mut zval = if zval_get_type(&raw mut (*execute_data).This)
        as ::core::ffi::c_int == IS_OBJECT
    {
        &raw mut (*execute_data).This
    } else {
        ::core::ptr::null_mut::<zval>()
    };
    let mut max_bytes: zend_long = 0;
    let mut ret: zend_long = 0;
    let mut data: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut max_bytes,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if max_bytes < 0 as zend_long {
        zend_argument_value_error(
            1 as uint32_t,
            b"must be greater than or equal to 0\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    b = if !zbuf.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_event_buffer_fetch_object((*zbuf).value.obj as *mut zend_object)
    } else {
        ::core::ptr::null_mut::<php_event_buffer_t>()
    };
    max_bytes = (if (max_bytes as size_t) < evbuffer_get_length((*b).buf) {
        max_bytes as size_t
    } else {
        evbuffer_get_length((*b).buf)
    }) as zend_long;
    data = (if 0 != 0 {
        if max_bytes + 1 as zend_long <= 8 as zend_long {
            _emalloc_8()
        } else if max_bytes + 1 as zend_long <= 16 as zend_long {
            _emalloc_16()
        } else if max_bytes + 1 as zend_long <= 24 as zend_long {
            _emalloc_24()
        } else if max_bytes + 1 as zend_long <= 32 as zend_long {
            _emalloc_32()
        } else if max_bytes + 1 as zend_long <= 40 as zend_long {
            _emalloc_40()
        } else if max_bytes + 1 as zend_long <= 48 as zend_long {
            _emalloc_48()
        } else if max_bytes + 1 as zend_long <= 56 as zend_long {
            _emalloc_56()
        } else if max_bytes + 1 as zend_long <= 64 as zend_long {
            _emalloc_64()
        } else if max_bytes + 1 as zend_long <= 80 as zend_long {
            _emalloc_80()
        } else if max_bytes + 1 as zend_long <= 96 as zend_long {
            _emalloc_96()
        } else if max_bytes + 1 as zend_long <= 112 as zend_long {
            _emalloc_112()
        } else if max_bytes + 1 as zend_long <= 128 as zend_long {
            _emalloc_128()
        } else if max_bytes + 1 as zend_long <= 160 as zend_long {
            _emalloc_160()
        } else if max_bytes + 1 as zend_long <= 192 as zend_long {
            _emalloc_192()
        } else if max_bytes + 1 as zend_long <= 224 as zend_long {
            _emalloc_224()
        } else if max_bytes + 1 as zend_long <= 256 as zend_long {
            _emalloc_256()
        } else if max_bytes + 1 as zend_long <= 320 as zend_long {
            _emalloc_320()
        } else if max_bytes + 1 as zend_long <= 384 as zend_long {
            _emalloc_384()
        } else if max_bytes + 1 as zend_long <= 448 as zend_long {
            _emalloc_448()
        } else if max_bytes + 1 as zend_long <= 512 as zend_long {
            _emalloc_512()
        } else if max_bytes + 1 as zend_long <= 640 as zend_long {
            _emalloc_640()
        } else if max_bytes + 1 as zend_long <= 768 as zend_long {
            _emalloc_768()
        } else if max_bytes + 1 as zend_long <= 896 as zend_long {
            _emalloc_896()
        } else if max_bytes + 1 as zend_long <= 1024 as zend_long {
            _emalloc_1024()
        } else if max_bytes + 1 as zend_long <= 1280 as zend_long {
            _emalloc_1280()
        } else if max_bytes + 1 as zend_long <= 1536 as zend_long {
            _emalloc_1536()
        } else if max_bytes + 1 as zend_long <= 1792 as zend_long {
            _emalloc_1792()
        } else if max_bytes + 1 as zend_long <= 2048 as zend_long {
            _emalloc_2048()
        } else if max_bytes + 1 as zend_long <= 2560 as zend_long {
            _emalloc_2560()
        } else if max_bytes + 1 as zend_long <= 3072 as zend_long {
            _emalloc_3072()
        } else if (max_bytes + 1 as zend_long) as size_t <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large((max_bytes + 1 as zend_long) as size_t)
        } else {
            _emalloc_huge((max_bytes + 1 as zend_long) as size_t)
        }
    } else {
        _emalloc((max_bytes + 1 as zend_long) as size_t)
    }) as *mut ::core::ffi::c_char;
    ret = evbuffer_remove(
        (*b).buf,
        data as *mut ::core::ffi::c_void,
        max_bytes as size_t,
    ) as zend_long;
    if ret > 0 as zend_long {
        let mut __z: *mut zval = return_value;
        let mut __s: *mut zend_string = zend_string_init(
            data,
            ret as size_t,
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    } else {
        (*return_value).u1.type_info = IS_NULL as uint32_t;
    }
    _efree(data as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn zim_EventBuffer_addBuffer(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut b_dst: *mut php_event_buffer_t = ::core::ptr::null_mut::<
        php_event_buffer_t,
    >();
    let mut b_src: *mut php_event_buffer_t = ::core::ptr::null_mut::<
        php_event_buffer_t,
    >();
    let mut zbuf_dst: *mut zval = if zval_get_type(&raw mut (*execute_data).This)
        as ::core::ffi::c_int == IS_OBJECT
    {
        &raw mut (*execute_data).This
    } else {
        ::core::ptr::null_mut::<zval>()
    };
    let mut zbuf_src: *mut zval = ::core::ptr::null_mut::<zval>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"O\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut zbuf_src,
        php_event_buffer_ce,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    b_dst = if !zbuf_dst.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_event_buffer_fetch_object((*zbuf_dst).value.obj as *mut zend_object)
    } else {
        ::core::ptr::null_mut::<php_event_buffer_t>()
    };
    b_src = if !zbuf_src.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_event_buffer_fetch_object((*zbuf_src).value.obj as *mut zend_object)
    } else {
        ::core::ptr::null_mut::<php_event_buffer_t>()
    };
    if evbuffer_add_buffer((*b_dst).buf, (*b_src).buf) != 0 {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_EventBuffer_appendFrom(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut b_dst: *mut php_event_buffer_t = ::core::ptr::null_mut::<
        php_event_buffer_t,
    >();
    let mut b_src: *mut php_event_buffer_t = ::core::ptr::null_mut::<
        php_event_buffer_t,
    >();
    let mut zbuf_dst: *mut zval = if zval_get_type(&raw mut (*execute_data).This)
        as ::core::ffi::c_int == IS_OBJECT
    {
        &raw mut (*execute_data).This
    } else {
        ::core::ptr::null_mut::<zval>()
    };
    let mut zbuf_src: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut len: zend_long = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"Ol\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut zbuf_src,
        php_event_buffer_ce,
        &raw mut len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    b_dst = if !zbuf_dst.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_event_buffer_fetch_object((*zbuf_dst).value.obj as *mut zend_object)
    } else {
        ::core::ptr::null_mut::<php_event_buffer_t>()
    };
    b_src = if !zbuf_src.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_event_buffer_fetch_object((*zbuf_src).value.obj as *mut zend_object)
    } else {
        ::core::ptr::null_mut::<php_event_buffer_t>()
    };
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = evbuffer_remove_buffer((*b_src).buf, (*b_dst).buf, len as size_t)
        as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_EventBuffer_expand(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut b: *mut php_event_buffer_t = ::core::ptr::null_mut::<php_event_buffer_t>();
    let mut zbuf: *mut zval = if zval_get_type(&raw mut (*execute_data).This)
        as ::core::ffi::c_int == IS_OBJECT
    {
        &raw mut (*execute_data).This
    } else {
        ::core::ptr::null_mut::<zval>()
    };
    let mut len: zend_long = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    b = if !zbuf.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_event_buffer_fetch_object((*zbuf).value.obj as *mut zend_object)
    } else {
        ::core::ptr::null_mut::<php_event_buffer_t>()
    };
    if evbuffer_expand((*b).buf, len as size_t) != 0 {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_EventBuffer_prepend(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut b: *mut php_event_buffer_t = ::core::ptr::null_mut::<php_event_buffer_t>();
    let mut data: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut data_length: size_t = 0;
    let mut zbuf: *mut zval = if zval_get_type(&raw mut (*execute_data).This)
        as ::core::ffi::c_int == IS_OBJECT
    {
        &raw mut (*execute_data).This
    } else {
        ::core::ptr::null_mut::<zval>()
    };
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"s\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut data,
        &raw mut data_length,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    b = if !zbuf.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_event_buffer_fetch_object((*zbuf).value.obj as *mut zend_object)
    } else {
        ::core::ptr::null_mut::<php_event_buffer_t>()
    };
    if evbuffer_prepend((*b).buf, data as *mut ::core::ffi::c_void, data_length) != 0 {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_EventBuffer_prependBuffer(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut b_dst: *mut php_event_buffer_t = ::core::ptr::null_mut::<
        php_event_buffer_t,
    >();
    let mut b_src: *mut php_event_buffer_t = ::core::ptr::null_mut::<
        php_event_buffer_t,
    >();
    let mut zbuf_dst: *mut zval = if zval_get_type(&raw mut (*execute_data).This)
        as ::core::ffi::c_int == IS_OBJECT
    {
        &raw mut (*execute_data).This
    } else {
        ::core::ptr::null_mut::<zval>()
    };
    let mut zbuf_src: *mut zval = ::core::ptr::null_mut::<zval>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"O\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut zbuf_src,
        php_event_buffer_ce,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    b_dst = if !zbuf_dst.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_event_buffer_fetch_object((*zbuf_dst).value.obj as *mut zend_object)
    } else {
        ::core::ptr::null_mut::<php_event_buffer_t>()
    };
    b_src = if !zbuf_src.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_event_buffer_fetch_object((*zbuf_src).value.obj as *mut zend_object)
    } else {
        ::core::ptr::null_mut::<php_event_buffer_t>()
    };
    if evbuffer_prepend_buffer((*b_dst).buf, (*b_src).buf) != 0 {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_EventBuffer_drain(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut zbuf: *mut zval = if zval_get_type(&raw mut (*execute_data).This)
        as ::core::ffi::c_int == IS_OBJECT
    {
        &raw mut (*execute_data).This
    } else {
        ::core::ptr::null_mut::<zval>()
    };
    let mut b: *mut php_event_buffer_t = ::core::ptr::null_mut::<php_event_buffer_t>();
    let mut len: zend_long = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    b = if !zbuf.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_event_buffer_fetch_object((*zbuf).value.obj as *mut zend_object)
    } else {
        ::core::ptr::null_mut::<php_event_buffer_t>()
    };
    if evbuffer_drain((*b).buf, len as size_t) != 0 {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_EventBuffer_copyout(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut b: *mut php_event_buffer_t = ::core::ptr::null_mut::<php_event_buffer_t>();
    let mut max_bytes: zend_long = 0;
    let mut ret: zend_long = 0;
    let mut data: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut zdata: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut zbuf: *mut zval = if zval_get_type(&raw mut (*execute_data).This)
        as ::core::ffi::c_int == IS_OBJECT
    {
        &raw mut (*execute_data).This
    } else {
        ::core::ptr::null_mut::<zval>()
    };
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"zl\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut zdata,
        &raw mut max_bytes,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if max_bytes < 0 as zend_long {
        zend_argument_value_error(
            2 as uint32_t,
            b"must be greater than or equal to 0\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    b = if !zbuf.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_event_buffer_fetch_object((*zbuf).value.obj as *mut zend_object)
    } else {
        ::core::ptr::null_mut::<php_event_buffer_t>()
    };
    max_bytes = (if (max_bytes as size_t) < evbuffer_get_length((*b).buf) {
        max_bytes as size_t
    } else {
        evbuffer_get_length((*b).buf)
    }) as zend_long;
    data = (if 0 != 0 {
        if max_bytes + 1 as zend_long <= 8 as zend_long {
            _emalloc_8()
        } else if max_bytes + 1 as zend_long <= 16 as zend_long {
            _emalloc_16()
        } else if max_bytes + 1 as zend_long <= 24 as zend_long {
            _emalloc_24()
        } else if max_bytes + 1 as zend_long <= 32 as zend_long {
            _emalloc_32()
        } else if max_bytes + 1 as zend_long <= 40 as zend_long {
            _emalloc_40()
        } else if max_bytes + 1 as zend_long <= 48 as zend_long {
            _emalloc_48()
        } else if max_bytes + 1 as zend_long <= 56 as zend_long {
            _emalloc_56()
        } else if max_bytes + 1 as zend_long <= 64 as zend_long {
            _emalloc_64()
        } else if max_bytes + 1 as zend_long <= 80 as zend_long {
            _emalloc_80()
        } else if max_bytes + 1 as zend_long <= 96 as zend_long {
            _emalloc_96()
        } else if max_bytes + 1 as zend_long <= 112 as zend_long {
            _emalloc_112()
        } else if max_bytes + 1 as zend_long <= 128 as zend_long {
            _emalloc_128()
        } else if max_bytes + 1 as zend_long <= 160 as zend_long {
            _emalloc_160()
        } else if max_bytes + 1 as zend_long <= 192 as zend_long {
            _emalloc_192()
        } else if max_bytes + 1 as zend_long <= 224 as zend_long {
            _emalloc_224()
        } else if max_bytes + 1 as zend_long <= 256 as zend_long {
            _emalloc_256()
        } else if max_bytes + 1 as zend_long <= 320 as zend_long {
            _emalloc_320()
        } else if max_bytes + 1 as zend_long <= 384 as zend_long {
            _emalloc_384()
        } else if max_bytes + 1 as zend_long <= 448 as zend_long {
            _emalloc_448()
        } else if max_bytes + 1 as zend_long <= 512 as zend_long {
            _emalloc_512()
        } else if max_bytes + 1 as zend_long <= 640 as zend_long {
            _emalloc_640()
        } else if max_bytes + 1 as zend_long <= 768 as zend_long {
            _emalloc_768()
        } else if max_bytes + 1 as zend_long <= 896 as zend_long {
            _emalloc_896()
        } else if max_bytes + 1 as zend_long <= 1024 as zend_long {
            _emalloc_1024()
        } else if max_bytes + 1 as zend_long <= 1280 as zend_long {
            _emalloc_1280()
        } else if max_bytes + 1 as zend_long <= 1536 as zend_long {
            _emalloc_1536()
        } else if max_bytes + 1 as zend_long <= 1792 as zend_long {
            _emalloc_1792()
        } else if max_bytes + 1 as zend_long <= 2048 as zend_long {
            _emalloc_2048()
        } else if max_bytes + 1 as zend_long <= 2560 as zend_long {
            _emalloc_2560()
        } else if max_bytes + 1 as zend_long <= 3072 as zend_long {
            _emalloc_3072()
        } else if (max_bytes + 1 as zend_long) as size_t <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large((max_bytes + 1 as zend_long) as size_t)
        } else {
            _emalloc_huge((max_bytes + 1 as zend_long) as size_t)
        }
    } else {
        _emalloc((max_bytes + 1 as zend_long) as size_t)
    }) as *mut ::core::ffi::c_char;
    ret = evbuffer_copyout(
        (*b).buf,
        data as *mut ::core::ffi::c_void,
        max_bytes as size_t,
    ) as zend_long;
    zdata = &raw mut (*(*zdata).value.ref_0).val as *mut zval;
    if ret > 0 as zend_long {
        if zval_get_type(zdata) as ::core::ffi::c_int != IS_STRING {
            _convert_to_string(zdata as *mut zval);
        }
        zval_ptr_dtor_nogc(zdata as *mut zval);
        let mut __z: *mut zval = zdata;
        let mut __s: *mut zend_string = zend_string_init(
            data,
            ret as size_t,
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    }
    _efree(data as *mut ::core::ffi::c_void);
    let mut __z_0: *mut zval = return_value;
    (*__z_0).value.lval = ret;
    (*__z_0).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_EventBuffer_readLine(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut zbuf: *mut zval = if zval_get_type(&raw mut (*execute_data).This)
        as ::core::ffi::c_int == IS_OBJECT
    {
        &raw mut (*execute_data).This
    } else {
        ::core::ptr::null_mut::<zval>()
    };
    let mut b: *mut php_event_buffer_t = ::core::ptr::null_mut::<php_event_buffer_t>();
    let mut eol_style: zend_long = 0;
    let mut res: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut len: size_t = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut eol_style,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    b = if !zbuf.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_event_buffer_fetch_object((*zbuf).value.obj as *mut zend_object)
    } else {
        ::core::ptr::null_mut::<php_event_buffer_t>()
    };
    res = evbuffer_readln((*b).buf, &raw mut len, eol_style as evbuffer_eol_style);
    if res.is_null() {
        (*return_value).u1.type_info = IS_NULL as uint32_t;
        return;
    }
    let mut __z: *mut zval = return_value;
    let mut __s: *mut zend_string = zend_string_init(
        res,
        len,
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    free(res as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn zim_EventBuffer_search(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut zbuf: *mut zval = if zval_get_type(&raw mut (*execute_data).This)
        as ::core::ffi::c_int == IS_OBJECT
    {
        &raw mut (*execute_data).This
    } else {
        ::core::ptr::null_mut::<zval>()
    };
    let mut start_pos: zend_long = -(1 as ::core::ffi::c_int) as zend_long;
    let mut end_pos: zend_long = -(1 as ::core::ffi::c_int) as zend_long;
    let mut what: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut what_len: size_t = 0;
    let mut b: *mut php_event_buffer_t = ::core::ptr::null_mut::<php_event_buffer_t>();
    let mut ptr_start: evbuffer_ptr = evbuffer_ptr {
        pos: 0,
        internal_: C2RustUnnamed_15 {
            chain: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            pos_in_chain: 0,
        },
    };
    let mut ptr_end: evbuffer_ptr = evbuffer_ptr {
        pos: 0,
        internal_: C2RustUnnamed_15 {
            chain: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            pos_in_chain: 0,
        },
    };
    let mut ptr_res: evbuffer_ptr = evbuffer_ptr {
        pos: 0,
        internal_: C2RustUnnamed_15 {
            chain: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            pos_in_chain: 0,
        },
    };
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"s|ll\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut what,
        &raw mut what_len,
        &raw mut start_pos,
        &raw mut end_pos,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    b = if !zbuf.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_event_buffer_fetch_object((*zbuf).value.obj as *mut zend_object)
    } else {
        ::core::ptr::null_mut::<php_event_buffer_t>()
    };
    if start_pos != -(1 as ::core::ffi::c_int) as zend_long
        && _get_pos(&raw mut ptr_start, start_pos, (*b).buf)
            == FAILURE as ::core::ffi::c_int
    {
        start_pos = -(1 as ::core::ffi::c_int) as zend_long;
    }
    if end_pos != -(1 as ::core::ffi::c_int) as zend_long
        && (end_pos as size_t > evbuffer_get_length((*b).buf)
            || _get_pos(&raw mut ptr_end, end_pos, (*b).buf)
                == FAILURE as ::core::ffi::c_int)
    {
        end_pos = -(1 as ::core::ffi::c_int) as zend_long;
    }
    if end_pos != -(1 as ::core::ffi::c_int) as zend_long {
        ptr_res = evbuffer_search_range(
            (*b).buf,
            what,
            what_len,
            if start_pos != -(1 as ::core::ffi::c_int) as zend_long {
                &raw mut ptr_start
            } else {
                ::core::ptr::null_mut::<evbuffer_ptr>()
            },
            &raw mut ptr_end,
        );
    } else {
        ptr_res = evbuffer_search(
            (*b).buf,
            what,
            what_len,
            if start_pos != -(1 as ::core::ffi::c_int) as zend_long {
                &raw mut ptr_start
            } else {
                ::core::ptr::null_mut::<evbuffer_ptr>()
            },
        );
    }
    if ptr_res.pos == -(1 as ::core::ffi::c_int) as ssize_t {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = ptr_res.pos as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_EventBuffer_searchEol(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut zbuf: *mut zval = if zval_get_type(&raw mut (*execute_data).This)
        as ::core::ffi::c_int == IS_OBJECT
    {
        &raw mut (*execute_data).This
    } else {
        ::core::ptr::null_mut::<zval>()
    };
    let mut start_pos: zend_long = -(1 as ::core::ffi::c_int) as zend_long;
    let mut eol_style: zend_long = EVBUFFER_EOL_ANY as ::core::ffi::c_int as zend_long;
    let mut b: *mut php_event_buffer_t = ::core::ptr::null_mut::<php_event_buffer_t>();
    let mut ptr_start: evbuffer_ptr = evbuffer_ptr {
        pos: 0,
        internal_: C2RustUnnamed_15 {
            chain: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            pos_in_chain: 0,
        },
    };
    let mut ptr_res: evbuffer_ptr = evbuffer_ptr {
        pos: 0,
        internal_: C2RustUnnamed_15 {
            chain: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            pos_in_chain: 0,
        },
    };
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"|ll\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut start_pos,
        &raw mut eol_style,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    b = if !zbuf.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_event_buffer_fetch_object((*zbuf).value.obj as *mut zend_object)
    } else {
        ::core::ptr::null_mut::<php_event_buffer_t>()
    };
    if start_pos != -(1 as ::core::ffi::c_int) as zend_long
        && _get_pos(&raw mut ptr_start, start_pos, (*b).buf)
            == FAILURE as ::core::ffi::c_int
    {
        start_pos = -(1 as ::core::ffi::c_int) as zend_long;
    }
    ptr_res = evbuffer_search_eol(
        (*b).buf,
        if start_pos != -(1 as ::core::ffi::c_int) as zend_long {
            &raw mut ptr_start
        } else {
            ::core::ptr::null_mut::<evbuffer_ptr>()
        },
        ::core::ptr::null_mut::<size_t>(),
        eol_style as evbuffer_eol_style,
    );
    if ptr_res.pos == -(1 as ::core::ffi::c_int) as ssize_t {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = ptr_res.pos as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_EventBuffer_pullup(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut zbuf: *mut zval = if zval_get_type(&raw mut (*execute_data).This)
        as ::core::ffi::c_int == IS_OBJECT
    {
        &raw mut (*execute_data).This
    } else {
        ::core::ptr::null_mut::<zval>()
    };
    let mut b: *mut php_event_buffer_t = ::core::ptr::null_mut::<php_event_buffer_t>();
    let mut size: zend_long = 0;
    let mut mem: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<
        ::core::ffi::c_uchar,
    >();
    let mut length: size_t = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut size,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    b = if !zbuf.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_event_buffer_fetch_object((*zbuf).value.obj as *mut zend_object)
    } else {
        ::core::ptr::null_mut::<php_event_buffer_t>()
    };
    mem = evbuffer_pullup((*b).buf, size as ssize_t);
    if mem.is_null() {
        (*return_value).u1.type_info = IS_NULL as uint32_t;
        return;
    }
    length = if size < 0 as zend_long {
        evbuffer_get_length((*b).buf)
    } else {
        size as size_t
    };
    let mut __z: *mut zval = return_value;
    let mut __s: *mut zend_string = zend_string_init(
        mem as *const ::core::ffi::c_char,
        length,
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_EventBuffer_write(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut zbuf: *mut zval = if zval_get_type(&raw mut (*execute_data).This)
        as ::core::ffi::c_int == IS_OBJECT
    {
        &raw mut (*execute_data).This
    } else {
        ::core::ptr::null_mut::<zval>()
    };
    let mut b: *mut php_event_buffer_t = ::core::ptr::null_mut::<php_event_buffer_t>();
    let mut pzfd: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut fd: ::core::ffi::c_int = 0;
    let mut res: zend_long = 0;
    let mut howmuch: zend_long = -(1 as ::core::ffi::c_int) as zend_long;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"z|l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut pzfd,
        &raw mut howmuch,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    fd = php_event_zval_to_fd(pzfd) as ::core::ffi::c_int;
    if fd == -(1 as ::core::ffi::c_int) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    b = if !zbuf.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_event_buffer_fetch_object((*zbuf).value.obj as *mut zend_object)
    } else {
        ::core::ptr::null_mut::<php_event_buffer_t>()
    };
    if howmuch < 0 as zend_long {
        res = evbuffer_write((*b).buf, fd) as zend_long;
    } else {
        res = evbuffer_write_atmost((*b).buf, fd, howmuch as ssize_t) as zend_long;
    }
    if res == -(1 as ::core::ffi::c_int) as zend_long {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = res;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_EventBuffer_readFrom(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut zbuf: *mut zval = if zval_get_type(&raw mut (*execute_data).This)
        as ::core::ffi::c_int == IS_OBJECT
    {
        &raw mut (*execute_data).This
    } else {
        ::core::ptr::null_mut::<zval>()
    };
    let mut b: *mut php_event_buffer_t = ::core::ptr::null_mut::<php_event_buffer_t>();
    let mut pzfd: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut fd: ::core::ffi::c_int = 0;
    let mut res: zend_long = 0;
    let mut howmuch: zend_long = -(1 as ::core::ffi::c_int) as zend_long;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"z|l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut pzfd,
        &raw mut howmuch,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    fd = php_event_zval_to_fd(pzfd) as ::core::ffi::c_int;
    if fd == -(1 as ::core::ffi::c_int) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    b = if !zbuf.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_event_buffer_fetch_object((*zbuf).value.obj as *mut zend_object)
    } else {
        ::core::ptr::null_mut::<php_event_buffer_t>()
    };
    res = evbuffer_read((*b).buf, fd, howmuch as ::core::ffi::c_int) as zend_long;
    if res == -(1 as ::core::ffi::c_int) as zend_long {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = res;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_EventBuffer_substr(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut ptr: evbuffer_ptr = evbuffer_ptr {
        pos: 0,
        internal_: C2RustUnnamed_15 {
            chain: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            pos_in_chain: 0,
        },
    };
    let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut zbuf: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut b: *mut php_event_buffer_t = ::core::ptr::null_mut::<php_event_buffer_t>();
    let mut n_chunks: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut pv: *mut iovec = ::core::ptr::null_mut::<iovec>();
    let mut n_start: zend_long = 0;
    let mut n_length: zend_long = -(1 as ::core::ffi::c_int) as zend_long;
    let mut n_read: zend_long = 0 as zend_long;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"l|l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut n_start,
        &raw mut n_length,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    zbuf = if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
        == IS_OBJECT
    {
        &raw mut (*execute_data).This
    } else {
        ::core::ptr::null_mut::<zval>()
    };
    b = if !zbuf.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        php_event_buffer_fetch_object((*zbuf).value.obj as *mut zend_object)
    } else {
        ::core::ptr::null_mut::<php_event_buffer_t>()
    };
    if _get_pos(&raw mut ptr, n_start, (*b).buf) == FAILURE as ::core::ffi::c_int {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    n_chunks = evbuffer_peek(
        (*b).buf,
        n_length as ssize_t,
        &raw mut ptr,
        ::core::ptr::null_mut::<iovec>(),
        0 as ::core::ffi::c_int,
    );
    pv = (if 0 != 0 {
        if (::core::mem::size_of::<iovec>() as usize).wrapping_mul(n_chunks as usize)
            <= 8 as usize
        {
            _emalloc_8()
        } else if (::core::mem::size_of::<iovec>() as usize)
            .wrapping_mul(n_chunks as usize) <= 16 as usize
        {
            _emalloc_16()
        } else if (::core::mem::size_of::<iovec>() as usize)
            .wrapping_mul(n_chunks as usize) <= 24 as usize
        {
            _emalloc_24()
        } else if (::core::mem::size_of::<iovec>() as usize)
            .wrapping_mul(n_chunks as usize) <= 32 as usize
        {
            _emalloc_32()
        } else if (::core::mem::size_of::<iovec>() as usize)
            .wrapping_mul(n_chunks as usize) <= 40 as usize
        {
            _emalloc_40()
        } else if (::core::mem::size_of::<iovec>() as usize)
            .wrapping_mul(n_chunks as usize) <= 48 as usize
        {
            _emalloc_48()
        } else if (::core::mem::size_of::<iovec>() as usize)
            .wrapping_mul(n_chunks as usize) <= 56 as usize
        {
            _emalloc_56()
        } else if (::core::mem::size_of::<iovec>() as usize)
            .wrapping_mul(n_chunks as usize) <= 64 as usize
        {
            _emalloc_64()
        } else if (::core::mem::size_of::<iovec>() as usize)
            .wrapping_mul(n_chunks as usize) <= 80 as usize
        {
            _emalloc_80()
        } else if (::core::mem::size_of::<iovec>() as usize)
            .wrapping_mul(n_chunks as usize) <= 96 as usize
        {
            _emalloc_96()
        } else if (::core::mem::size_of::<iovec>() as usize)
            .wrapping_mul(n_chunks as usize) <= 112 as usize
        {
            _emalloc_112()
        } else if (::core::mem::size_of::<iovec>() as usize)
            .wrapping_mul(n_chunks as usize) <= 128 as usize
        {
            _emalloc_128()
        } else if (::core::mem::size_of::<iovec>() as usize)
            .wrapping_mul(n_chunks as usize) <= 160 as usize
        {
            _emalloc_160()
        } else if (::core::mem::size_of::<iovec>() as usize)
            .wrapping_mul(n_chunks as usize) <= 192 as usize
        {
            _emalloc_192()
        } else if (::core::mem::size_of::<iovec>() as usize)
            .wrapping_mul(n_chunks as usize) <= 224 as usize
        {
            _emalloc_224()
        } else if (::core::mem::size_of::<iovec>() as usize)
            .wrapping_mul(n_chunks as usize) <= 256 as usize
        {
            _emalloc_256()
        } else if (::core::mem::size_of::<iovec>() as usize)
            .wrapping_mul(n_chunks as usize) <= 320 as usize
        {
            _emalloc_320()
        } else if (::core::mem::size_of::<iovec>() as usize)
            .wrapping_mul(n_chunks as usize) <= 384 as usize
        {
            _emalloc_384()
        } else if (::core::mem::size_of::<iovec>() as usize)
            .wrapping_mul(n_chunks as usize) <= 448 as usize
        {
            _emalloc_448()
        } else if (::core::mem::size_of::<iovec>() as usize)
            .wrapping_mul(n_chunks as usize) <= 512 as usize
        {
            _emalloc_512()
        } else if (::core::mem::size_of::<iovec>() as usize)
            .wrapping_mul(n_chunks as usize) <= 640 as usize
        {
            _emalloc_640()
        } else if (::core::mem::size_of::<iovec>() as usize)
            .wrapping_mul(n_chunks as usize) <= 768 as usize
        {
            _emalloc_768()
        } else if (::core::mem::size_of::<iovec>() as usize)
            .wrapping_mul(n_chunks as usize) <= 896 as usize
        {
            _emalloc_896()
        } else if (::core::mem::size_of::<iovec>() as usize)
            .wrapping_mul(n_chunks as usize) <= 1024 as usize
        {
            _emalloc_1024()
        } else if (::core::mem::size_of::<iovec>() as usize)
            .wrapping_mul(n_chunks as usize) <= 1280 as usize
        {
            _emalloc_1280()
        } else if (::core::mem::size_of::<iovec>() as usize)
            .wrapping_mul(n_chunks as usize) <= 1536 as usize
        {
            _emalloc_1536()
        } else if (::core::mem::size_of::<iovec>() as usize)
            .wrapping_mul(n_chunks as usize) <= 1792 as usize
        {
            _emalloc_1792()
        } else if (::core::mem::size_of::<iovec>() as usize)
            .wrapping_mul(n_chunks as usize) <= 2048 as usize
        {
            _emalloc_2048()
        } else if (::core::mem::size_of::<iovec>() as usize)
            .wrapping_mul(n_chunks as usize) <= 2560 as usize
        {
            _emalloc_2560()
        } else if (::core::mem::size_of::<iovec>() as usize)
            .wrapping_mul(n_chunks as usize) <= 3072 as usize
        {
            _emalloc_3072()
        } else if (::core::mem::size_of::<iovec>() as usize)
            .wrapping_mul(n_chunks as usize) <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(
                (::core::mem::size_of::<iovec>() as size_t)
                    .wrapping_mul(n_chunks as size_t),
            )
        } else {
            _emalloc_huge(
                (::core::mem::size_of::<iovec>() as size_t)
                    .wrapping_mul(n_chunks as size_t),
            )
        }
    } else {
        _emalloc(
            (::core::mem::size_of::<iovec>() as size_t).wrapping_mul(n_chunks as size_t),
        )
    }) as *mut iovec;
    n_chunks = evbuffer_peek((*b).buf, n_length as ssize_t, &raw mut ptr, pv, n_chunks);
    i = 0 as ::core::ffi::c_int;
    while i < n_chunks {
        let mut len: size_t = (*pv.offset(i as isize)).iov_len;
        if (n_read as size_t).wrapping_add(len) > n_length as size_t {
            len = (n_length - n_read) as size_t;
        }
        n_read = (n_read as size_t).wrapping_add(len) as zend_long as zend_long;
        i += 1;
    }
    str = zend_string_alloc(n_read as size_t, 0 as ::core::ffi::c_int != 0)
        as *mut zend_string;
    n_read = 0 as zend_long;
    i = 0 as ::core::ffi::c_int;
    while i < n_chunks {
        let mut len_0: size_t = (*pv.offset(i as isize)).iov_len;
        if (n_read as size_t).wrapping_add(len_0) > n_length as size_t {
            len_0 = (n_length - n_read) as size_t;
        }
        memcpy(
            (&raw mut (*str).val as *mut ::core::ffi::c_char).offset(n_read as isize)
                as *mut ::core::ffi::c_void,
            (*pv.offset(i as isize)).iov_base,
            len_0,
        );
        n_read = (n_read as size_t).wrapping_add(len_0) as zend_long as zend_long;
        i += 1;
    }
    _efree(pv as *mut ::core::ffi::c_void);
    *(&raw mut (*str).val as *mut ::core::ffi::c_char).offset(n_read as isize) = '\0'
        as i32 as ::core::ffi::c_char;
    let mut __z: *mut zval = return_value;
    let mut __s: *mut zend_string = str;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_long;
pub const ZEND_MM_CHUNK_SIZE: size_t = (2 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int = 4 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t = ZEND_MM_CHUNK_SIZE
    .wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
