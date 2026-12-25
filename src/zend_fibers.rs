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

extern "C" {
    fn abort() -> !;
    fn memset(
        __s: *mut ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn strerror(__errnum: ::core::ffi::c_int) -> *mut ::core::ffi::c_char;
    static std_object_handlers: zend_object_handlers;
    fn _zend_bailout(filename: *const ::core::ffi::c_char, lineno: uint32_t) -> !;
    fn zend_get_page_size() -> size_t;
    fn zend_throw_error(
        exception_ce: *mut zend_class_entry,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn zend_ini_long(
        name: *const ::core::ffi::c_char,
        name_length: size_t,
        orig: ::core::ffi::c_int,
    ) -> zend_long;
    fn zend_ini_string_ex(
        name: *const ::core::ffi::c_char,
        name_length: size_t,
        orig: ::core::ffi::c_int,
        exists: *mut bool,
    ) -> *mut ::core::ffi::c_char;
    fn zend_register_internal_class_with_flags(
        class_entry: *mut zend_class_entry,
        parent_ce: *mut zend_class_entry,
        flags: uint32_t,
    ) -> *mut zend_class_entry;
    fn zend_release_fcall_info_cache(fcc: *mut zend_fcall_info_cache);
    fn zend_fcall_info_init(
        callable: *mut zval,
        check_flags: uint32_t,
        fci: *mut zend_fcall_info,
        fcc: *mut zend_fcall_info_cache,
        callable_name: *mut *mut zend_string,
        error: *mut *mut ::core::ffi::c_char,
    ) -> zend_result;
    fn zend_call_function(
        fci: *mut zend_fcall_info,
        fci_cache: *mut zend_fcall_info_cache,
    ) -> zend_result;
    fn zend_wrong_parameters_none_error();
    fn zend_wrong_parameters_count_error(min_num_args: uint32_t, max_num_args: uint32_t);
    fn zend_wrong_parameter_error(
        error_code: ::core::ffi::c_int,
        num: uint32_t,
        name: *mut ::core::ffi::c_char,
        expected_type: zend_expected_type,
        arg: *mut zval,
    );
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _ecalloc(nmemb: size_t, size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    static mut zend_string_init_interned: zend_string_init_interned_func_t;
    fn zend_array_dup(source: *const HashTable) -> *mut HashTable;
    fn zval_ptr_dtor(zval_ptr: *mut zval);
    fn gc_possible_root(ref_0: *mut zend_refcounted);
    fn zend_get_gc_buffer_create() -> *mut zend_get_gc_buffer;
    fn zend_get_gc_buffer_grow(gc_buffer: *mut zend_get_gc_buffer);
    fn __errno_location() -> *mut ::core::ffi::c_int;
    fn instanceof_function_slow(
        instance_ce: *const zend_class_entry,
        ce: *const zend_class_entry,
    ) -> bool;
    fn __sigsetjmp(__env: *mut __jmp_buf_tag, __savemask: ::core::ffi::c_int)
        -> ::core::ffi::c_int;
    static mut executor_globals: zend_executor_globals;
    fn zend_vm_stack_destroy();
    fn zend_unfinished_execution_gc_ex(
        execute_data: *mut zend_execute_data,
        call: *mut zend_execute_data,
        gc_buffer: *mut zend_get_gc_buffer,
        suspended_by_yield: bool,
    ) -> *mut HashTable;
    fn zend_objects_store_del(object: *mut zend_object);
    fn make_fcontext(
        sp: *mut ::core::ffi::c_void,
        size: size_t,
        fn_0: Option<unsafe extern "C" fn(boost_context_data) -> ()>,
    ) -> *mut ::core::ffi::c_void;
    fn jump_fcontext(
        to: *mut ::core::ffi::c_void,
        transfer: *mut zend_fiber_transfer,
    ) -> boost_context_data;
    fn zend_object_std_init(object: *mut zend_object, ce: *mut zend_class_entry);
    fn zend_object_std_dtor(object: *mut zend_object);
    static mut zend_ce_throwable: *mut zend_class_entry;
    static mut zend_ce_error: *mut zend_class_entry;
    fn zend_exception_set_previous(exception: *mut zend_object, add_previous: *mut zend_object);
    fn zend_throw_exception_internal(exception: *mut zend_object);
    fn zend_throw_exception_ex(
        exception_ce: *mut zend_class_entry,
        code: zend_long,
        format: *const ::core::ffi::c_char,
        ...
    ) -> *mut zend_object;
    fn zend_clear_exception();
    fn zend_exception_error(
        exception: *mut zend_object,
        severity: ::core::ffi::c_int,
    ) -> zend_result;
    fn zend_create_graceful_exit() -> *mut zend_object;
    fn zend_is_graceful_exit(ex: *const zend_object) -> bool;
    fn zend_observer_fiber_init_notify(initializing: *mut zend_fiber_context);
    fn zend_observer_fiber_switch_notify(
        from: *mut zend_fiber_context,
        to: *mut zend_fiber_context,
    );
    fn zend_observer_fiber_destroy_notify(destroying: *mut zend_fiber_context);
    fn mmap(
        __addr: *mut ::core::ffi::c_void,
        __len: size_t,
        __prot: ::core::ffi::c_int,
        __flags: ::core::ffi::c_int,
        __fd: ::core::ffi::c_int,
        __offset: __off_t,
    ) -> *mut ::core::ffi::c_void;
    fn munmap(__addr: *mut ::core::ffi::c_void, __len: size_t) -> ::core::ffi::c_int;
    fn mprotect(
        __addr: *mut ::core::ffi::c_void,
        __len: size_t,
        __prot: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn madvise(
        __addr: *mut ::core::ffi::c_void,
        __len: size_t,
        __advice: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn prctl(__option: ::core::ffi::c_int, ...) -> ::core::ffi::c_int;
    fn zend_generator_frame_gc(
        gc_buffer: *mut zend_get_gc_buffer,
        generator: *mut zend_generator,
    ) -> *mut HashTable;
}
pub type size_t = usize;
pub type __int8_t = i8;
pub type __uint8_t = u8;
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __uint64_t = u64;
pub type __off_t = ::core::ffi::c_long;
pub type int8_t = __int8_t;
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
pub struct zend_get_gc_buffer {
    pub cur: *mut zval,
    pub end: *mut zval,
    pub start: *mut zval,
}
pub type zend_string_init_interned_func_t =
    Option<unsafe extern "C" fn(*const ::core::ffi::c_char, size_t, bool) -> *mut zend_string>;
pub type zend_error_handling_t = ::core::ffi::c_uint;
pub const EH_THROW: zend_error_handling_t = 1;
pub const EH_NORMAL: zend_error_handling_t = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_lazy_objects_store {
    pub infos: HashTable,
}
pub type zend_lazy_objects_store = _zend_lazy_objects_store;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_fcall_info {
    pub size: size_t,
    pub function_name: zval,
    pub retval: *mut zval,
    pub params: *mut zval,
    pub object: *mut zend_object,
    pub param_count: uint32_t,
    pub named_params: *mut HashTable,
}
pub type zend_fcall_info = _zend_fcall_info;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_fcall_info_cache {
    pub function_handler: *mut zend_function,
    pub calling_scope: *mut zend_class_entry,
    pub called_scope: *mut zend_class_entry,
    pub object: *mut zend_object,
    pub closure: *mut zend_object,
}
pub type zend_fcall_info_cache = _zend_fcall_info_cache;
pub type zend_strtod_bigint = _zend_strtod_bigint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_strtod_state {
    pub freelist: [*mut zend_strtod_bigint; 8],
    pub p5s: *mut zend_strtod_bigint,
    pub result: *mut ::core::ffi::c_char,
}
pub type zend_strtod_state = _zend_strtod_state;
pub type __jmp_buf = [::core::ffi::c_long; 8];
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __jmp_buf_tag {
    pub __jmpbuf: __jmp_buf,
    pub __mask_was_saved: ::core::ffi::c_int,
    pub __saved_mask: __sigset_t,
}
pub type sigjmp_buf = [__jmp_buf_tag; 1];
pub type zend_stack = _zend_stack;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_stack {
    pub size: ::core::ffi::c_int,
    pub top: ::core::ffi::c_int,
    pub max: ::core::ffi::c_int,
    pub elements: *mut ::core::ffi::c_void,
}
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_fiber {
    pub std: zend_object,
    pub flags: uint8_t,
    pub context: zend_fiber_context,
    pub caller: *mut zend_fiber_context,
    pub previous: *mut zend_fiber_context,
    pub fci: zend_fcall_info,
    pub fci_cache: zend_fcall_info_cache,
    pub execute_data: *mut zend_execute_data,
    pub stack_bottom: *mut zend_execute_data,
    pub vm_stack: zend_vm_stack,
    pub result: zval,
}
pub type zend_vm_stack = *mut _zend_vm_stack;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_vm_stack {
    pub top: *mut zval,
    pub end: *mut zval,
    pub prev: zend_vm_stack,
}
pub type zend_fiber_context = _zend_fiber_context;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_fiber_context {
    pub handle: *mut ::core::ffi::c_void,
    pub kind: *mut ::core::ffi::c_void,
    pub function: zend_fiber_coroutine,
    pub cleanup: zend_fiber_clean,
    pub stack: *mut zend_fiber_stack,
    pub status: zend_fiber_status,
    pub top_observed_frame: *mut zend_execute_data,
    pub reserved: [*mut ::core::ffi::c_void; 6],
}
pub type zend_fiber_status = ::core::ffi::c_uint;
pub const ZEND_FIBER_STATUS_DEAD: zend_fiber_status = 3;
pub const ZEND_FIBER_STATUS_SUSPENDED: zend_fiber_status = 2;
pub const ZEND_FIBER_STATUS_RUNNING: zend_fiber_status = 1;
pub const ZEND_FIBER_STATUS_INIT: zend_fiber_status = 0;
pub type zend_fiber_stack = _zend_fiber_stack;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_fiber_stack {
    pub pointer: *mut ::core::ffi::c_void,
    pub size: size_t,
}
pub type zend_fiber_clean = Option<unsafe extern "C" fn(*mut zend_fiber_context) -> ()>;
pub type zend_fiber_coroutine = Option<unsafe extern "C" fn(*mut zend_fiber_transfer) -> ()>;
pub type zend_fiber_transfer = _zend_fiber_transfer;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_fiber_transfer {
    pub context: *mut zend_fiber_context,
    pub value: zval,
    pub flags: uint8_t,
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
pub type zend_executor_globals = _zend_executor_globals;
pub type zend_function_entry = _zend_function_entry;
pub type _zend_expected_type = ::core::ffi::c_uint;
pub const Z_EXPECTED_LAST: _zend_expected_type = 34;
pub const Z_EXPECTED_OBJECT_OR_STRING_OR_NULL: _zend_expected_type = 33;
pub const Z_EXPECTED_OBJECT_OR_STRING: _zend_expected_type = 32;
pub const Z_EXPECTED_OBJECT_OR_CLASS_NAME_OR_NULL: _zend_expected_type = 31;
pub const Z_EXPECTED_OBJECT_OR_CLASS_NAME: _zend_expected_type = 30;
pub const Z_EXPECTED_STRING_OR_LONG_OR_NULL: _zend_expected_type = 29;
pub const Z_EXPECTED_STRING_OR_LONG: _zend_expected_type = 28;
pub const Z_EXPECTED_ARRAY_OR_STRING_OR_NULL: _zend_expected_type = 27;
pub const Z_EXPECTED_ARRAY_OR_STRING: _zend_expected_type = 26;
pub const Z_EXPECTED_NUMBER_OR_STRING_OR_NULL: _zend_expected_type = 25;
pub const Z_EXPECTED_NUMBER_OR_STRING: _zend_expected_type = 24;
pub const Z_EXPECTED_NUMBER_OR_NULL: _zend_expected_type = 23;
pub const Z_EXPECTED_NUMBER: _zend_expected_type = 22;
pub const Z_EXPECTED_DOUBLE_OR_NULL: _zend_expected_type = 21;
pub const Z_EXPECTED_DOUBLE: _zend_expected_type = 20;
pub const Z_EXPECTED_OBJECT_OR_NULL: _zend_expected_type = 19;
pub const Z_EXPECTED_OBJECT: _zend_expected_type = 18;
pub const Z_EXPECTED_PATH_OR_NULL: _zend_expected_type = 17;
pub const Z_EXPECTED_PATH: _zend_expected_type = 16;
pub const Z_EXPECTED_RESOURCE_OR_NULL: _zend_expected_type = 15;
pub const Z_EXPECTED_RESOURCE: _zend_expected_type = 14;
pub const Z_EXPECTED_FUNC_OR_NULL: _zend_expected_type = 13;
pub const Z_EXPECTED_FUNC: _zend_expected_type = 12;
pub const Z_EXPECTED_ITERABLE_OR_NULL: _zend_expected_type = 11;
pub const Z_EXPECTED_ITERABLE: _zend_expected_type = 10;
pub const Z_EXPECTED_ARRAY_OR_LONG_OR_NULL: _zend_expected_type = 9;
pub const Z_EXPECTED_ARRAY_OR_LONG: _zend_expected_type = 8;
pub const Z_EXPECTED_ARRAY_OR_NULL: _zend_expected_type = 7;
pub const Z_EXPECTED_ARRAY: _zend_expected_type = 6;
pub const Z_EXPECTED_STRING_OR_NULL: _zend_expected_type = 5;
pub const Z_EXPECTED_STRING: _zend_expected_type = 4;
pub const Z_EXPECTED_BOOL_OR_NULL: _zend_expected_type = 3;
pub const Z_EXPECTED_BOOL: _zend_expected_type = 2;
pub const Z_EXPECTED_LONG_OR_NULL: _zend_expected_type = 1;
pub const Z_EXPECTED_LONG: _zend_expected_type = 0;
pub type zend_expected_type = _zend_expected_type;
pub type C2RustUnnamed_15 = ::core::ffi::c_uint;
pub const ZEND_FIBER_FLAG_DESTROYED: C2RustUnnamed_15 = 4;
pub const ZEND_FIBER_FLAG_BAILOUT: C2RustUnnamed_15 = 2;
pub const ZEND_FIBER_FLAG_THREW: C2RustUnnamed_15 = 1;
pub type C2RustUnnamed_16 = ::core::ffi::c_uint;
pub const ZEND_FIBER_TRANSFER_FLAG_BAILOUT: C2RustUnnamed_16 = 2;
pub const ZEND_FIBER_TRANSFER_FLAG_ERROR: C2RustUnnamed_16 = 1;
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
pub struct _zend_generator_node {
    pub parent: *mut zend_generator,
    pub children: uint32_t,
    pub child: C2RustUnnamed_18,
    pub ptr: C2RustUnnamed_17,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_17 {
    pub leaf: *mut zend_generator,
    pub root: *mut zend_generator,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_18 {
    pub ht: *mut HashTable,
    pub single: *mut zend_generator,
}
pub type zend_fiber_vm_state = _zend_fiber_vm_state;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_fiber_vm_state {
    pub vm_stack: zend_vm_stack,
    pub vm_stack_top: *mut zval,
    pub vm_stack_end: *mut zval,
    pub vm_stack_page_size: size_t,
    pub current_execute_data: *mut zend_execute_data,
    pub error_reporting: ::core::ffi::c_int,
    pub jit_trace_num: uint32_t,
    pub bailout: *mut sigjmp_buf,
    pub active_fiber: *mut zend_fiber,
    pub stack_base: *mut ::core::ffi::c_void,
    pub stack_limit: *mut ::core::ffi::c_void,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct boost_context_data {
    pub handle: *mut ::core::ffi::c_void,
    pub transfer: *mut zend_fiber_transfer,
}
pub const _ZEND_TYPE_NULLABLE_BIT: ::core::ffi::c_uint = 0x2 as ::core::ffi::c_uint;
pub const IS_UNDEF: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_FALSE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const IS_TRUE: ::core::ffi::c_int = 3;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const IS_OBJECT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_get_type(mut pz: *const zval) -> uint8_t {
    return (*pz).u1.v.type_0;
}
pub const Z_TYPE_FLAGS_MASK: ::core::ffi::c_int = 0xff00 as ::core::ffi::c_int;
pub const Z_TYPE_FLAGS_SHIFT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const GC_IMMUTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
pub const IS_TYPE_REFCOUNTED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const IS_TYPE_COLLECTABLE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const IS_ARRAY_EX: ::core::ffi::c_int =
    IS_ARRAY | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT | IS_TYPE_COLLECTABLE << Z_TYPE_FLAGS_SHIFT;
pub const IS_OBJECT_EX: ::core::ffi::c_int = IS_OBJECT
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT
    | IS_TYPE_COLLECTABLE << Z_TYPE_FLAGS_SHIFT;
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
unsafe extern "C" fn zend_gc_try_delref(mut p: *mut zend_refcounted_h) {
    if crate::zend_type_core::flags_are_clear((*p).u.type_info, GC_IMMUTABLE as uint32_t) {
        (*p).refcount = (*p).refcount.wrapping_sub(1);
    }
}
#[inline(always)]
unsafe extern "C" fn zend_gc_delref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_sub(1);
    return (*p).refcount;
}
#[inline(always)]
unsafe extern "C" fn zval_addref_p(mut pz: *mut zval) -> uint32_t {
    return zend_gc_addref(&raw mut (*(*pz).value.counted).gc);
}
pub const ZEND_ACC_FINAL: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int;
pub const ZEND_ACC_NO_DYNAMIC_PROPERTIES: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 13 as ::core::ffi::c_int;
pub const ZEND_ACC_NOT_SERIALIZABLE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 29 as ::core::ffi::c_int;
pub const ZEND_CALL_GENERATOR: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 24 as ::core::ffi::c_int;
pub const ZEND_CALL_HAS_EXTRA_NAMED_PARAMS: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 27 as ::core::ffi::c_int;
pub const ZEND_CALL_FRAME_SLOT: ::core::ffi::c_int = (::core::mem::size_of::<zend_execute_data>()
    as ::core::ffi::c_ulong)
    .wrapping_add(::core::mem::size_of::<zval>() as ::core::ffi::c_ulong)
    .wrapping_sub(1 as ::core::ffi::c_ulong)
    .wrapping_div(::core::mem::size_of::<zval>() as ::core::ffi::c_ulong)
    as ::core::ffi::c_int;
pub const ZEND_INTERNAL_FUNCTION: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_HANDLE_EXCEPTION: ::core::ffi::c_int = 149 as ::core::ffi::c_int;
pub const ZEND_PARSE_PARAMS_QUIET: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const empty_fcall_info_cache: zend_fcall_info_cache = _zend_fcall_info_cache {
    function_handler: ::core::ptr::null_mut::<zend_function>(),
    calling_scope: ::core::ptr::null_mut::<zend_class_entry>(),
    called_scope: ::core::ptr::null_mut::<zend_class_entry>(),
    object: ::core::ptr::null_mut::<zend_object>(),
    closure: ::core::ptr::null_mut::<zend_object>(),
};
pub const ZPP_ERROR_OK: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZPP_ERROR_FAILURE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZPP_ERROR_WRONG_CALLBACK: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const ZPP_ERROR_WRONG_CLASS: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const ZPP_ERROR_WRONG_CLASS_OR_NULL: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const ZPP_ERROR_WRONG_ARG: ::core::ffi::c_int = 9 as ::core::ffi::c_int;
pub const ZPP_ERROR_WRONG_CALLBACK_OR_NULL: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_object(
    mut arg: *mut zval,
    mut dest: *mut *mut zval,
    mut ce: *mut zend_class_entry,
    mut check_null: bool,
) -> bool {
    if (zval_get_type(arg) as ::core::ffi::c_int == 8 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
        && (crate::zend_type_core::ptr_is_absent(ce.is_null())
            || (instanceof_function((*(*arg).value.obj).ce, ce) as ::core::ffi::c_int
                != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                as ::core::ffi::c_long
                != 0)
    {
        *dest = arg;
    } else if crate::zend_type_core::value_is_nonzero(check_null as ::core::ffi::c_int)
        && (crate::zend_type_core::value_is_one(zval_get_type(arg) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
    {
        *dest = ::core::ptr::null_mut::<zval>();
    } else {
        return 0 as ::core::ffi::c_int != 0;
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_func(
    mut arg: *mut zval,
    mut dest_fci: *mut zend_fcall_info,
    mut dest_fcc: *mut zend_fcall_info_cache,
    mut check_null: bool,
    mut error: *mut *mut ::core::ffi::c_char,
    mut free_trampoline: bool,
) -> bool {
    if crate::zend_type_core::value_is_nonzero(check_null as ::core::ffi::c_int)
        && (crate::zend_type_core::value_is_one(zval_get_type(arg) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
    {
        (*dest_fci).size = 0 as size_t;
        (*dest_fcc).function_handler = ::core::ptr::null_mut::<zend_function>();
        *error = ::core::ptr::null_mut::<::core::ffi::c_char>();
    } else if (zend_fcall_info_init(
        arg,
        0 as uint32_t,
        dest_fci,
        dest_fcc,
        ::core::ptr::null_mut::<*mut zend_string>(),
        error,
    ) as ::core::ffi::c_int
        != SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        return 0 as ::core::ffi::c_int != 0;
    }
    if free_trampoline {
        zend_release_fcall_info_cache(dest_fcc);
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_zval_deref(
    mut arg: *mut zval,
    mut dest: *mut *mut zval,
    mut check_null: bool,
) {
    *dest = if crate::zend_type_core::value_is_nonzero(check_null as ::core::ffi::c_int)
        && (crate::zend_type_core::value_is_one(zval_get_type(arg) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
    {
        ::core::ptr::null_mut::<zval>()
    } else {
        arg
    };
}
pub const HASH_FLAG_PACKED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_get_gc_buffer_add_zval(
    mut gc_buffer: *mut zend_get_gc_buffer,
    mut zv: *mut zval,
) {
    if crate::zend_type_core::value_is_nonzero((*zv).u1.v.type_flags as ::core::ffi::c_int) {
        if ((*gc_buffer).cur == (*gc_buffer).end) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            zend_get_gc_buffer_grow(gc_buffer);
        }
        let mut _z1: *mut zval = (*gc_buffer).cur;
        let mut _z2: *const zval = zv;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
        (*gc_buffer).cur = (*gc_buffer).cur.offset(1);
    }
}
#[inline(always)]
unsafe extern "C" fn zend_get_gc_buffer_add_obj(
    mut gc_buffer: *mut zend_get_gc_buffer,
    mut obj: *mut zend_object,
) {
    if ((*gc_buffer).cur == (*gc_buffer).end) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_get_gc_buffer_grow(gc_buffer);
    }
    let mut __z: *mut zval = (*gc_buffer).cur;
    (*__z).value.obj = obj;
    (*__z).u1.type_info = IS_OBJECT_EX as uint32_t;
    (*gc_buffer).cur = (*gc_buffer).cur.offset(1);
}
#[inline(always)]
unsafe extern "C" fn zend_get_gc_buffer_use(
    mut gc_buffer: *mut zend_get_gc_buffer,
    mut table: *mut *mut zval,
    mut n: *mut ::core::ffi::c_int,
) {
    *table = (*gc_buffer).start;
    *n = (*gc_buffer).cur.offset_from((*gc_buffer).start) as ::core::ffi::c_long
        as ::core::ffi::c_int;
}
#[inline(always)]
unsafe extern "C" fn instanceof_function(
    mut instance_ce: *const zend_class_entry,
    mut ce: *const zend_class_entry,
) -> bool {
    return instance_ce == ce
        || crate::zend_type_core::value_is_nonzero(instanceof_function_slow(instance_ce, ce) as ::core::ffi::c_int);
}
pub const ZEND_VM_STACK_HEADER_SLOTS: usize = (::core::mem::size_of::<_zend_vm_stack>() as usize)
    .wrapping_add(::core::mem::size_of::<zval>() as usize)
    .wrapping_sub(1 as usize)
    .wrapping_div(::core::mem::size_of::<zval>() as usize);
#[inline(always)]
unsafe extern "C" fn zend_vm_stack_new_page(
    mut size: size_t,
    mut prev: zend_vm_stack,
) -> zend_vm_stack {
    let mut page: zend_vm_stack = (if 0 != 0 {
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
    }) as zend_vm_stack;
    (*page).top = (page as *mut zval).offset(ZEND_VM_STACK_HEADER_SLOTS as isize);
    (*page).end = (page as *mut ::core::ffi::c_char).offset(size as isize) as *mut zval;
    (*page).prev = prev;
    return page;
}
#[inline(always)]
unsafe extern "C" fn zend_object_release(mut obj: *mut zend_object) {
    if zend_gc_delref(&raw mut (*obj).gc) == 0 as uint32_t {
        zend_objects_store_del(obj);
    } else if ((*(obj as *mut zend_refcounted)).gc.u.type_info
        & (0xfffffc00 as uint32_t
            | (((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int)
                as uint32_t)
        == 0 as uint32_t) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        gc_possible_root(obj as *mut zend_refcounted);
    }
}
pub const ZEND_FIBER_GUARD_PAGES: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_FIBER_VM_STACK_SIZE: usize =
    (1024 as usize).wrapping_mul(::core::mem::size_of::<zval>() as usize);
#[inline(always)]
unsafe extern "C" fn zend_fiber_from_context(
    mut context: *mut zend_fiber_context,
) -> *mut zend_fiber {
    return (context as *mut ::core::ffi::c_char).offset(-(64 as ::core::ffi::c_ulong as isize))
        as *mut zend_fiber;
}
#[inline(always)]
unsafe extern "C" fn zend_fiber_capture_vm_state(mut state: *mut zend_fiber_vm_state) {
    (*state).vm_stack = executor_globals.vm_stack;
    (*state).vm_stack_top = executor_globals.vm_stack_top as *mut zval;
    (*state).vm_stack_end = executor_globals.vm_stack_end as *mut zval;
    (*state).vm_stack_page_size = executor_globals.vm_stack_page_size;
    (*state).current_execute_data = executor_globals.current_execute_data as *mut zend_execute_data;
    (*state).error_reporting = executor_globals.error_reporting;
    (*state).jit_trace_num = executor_globals.jit_trace_num;
    (*state).bailout = executor_globals.bailout;
    (*state).active_fiber = executor_globals.active_fiber;
    (*state).stack_base = executor_globals.stack_base;
    (*state).stack_limit = executor_globals.stack_limit;
}
#[inline(always)]
unsafe extern "C" fn zend_fiber_restore_vm_state(mut state: *mut zend_fiber_vm_state) {
    executor_globals.vm_stack = (*state).vm_stack;
    executor_globals.vm_stack_top = (*state).vm_stack_top as *mut zval;
    executor_globals.vm_stack_end = (*state).vm_stack_end as *mut zval;
    executor_globals.vm_stack_page_size = (*state).vm_stack_page_size;
    executor_globals.current_execute_data =
        (*state).current_execute_data as *mut _zend_execute_data;
    executor_globals.error_reporting = (*state).error_reporting;
    executor_globals.jit_trace_num = (*state).jit_trace_num;
    executor_globals.bailout = (*state).bailout;
    executor_globals.active_fiber = (*state).active_fiber;
    executor_globals.stack_base = (*state).stack_base;
    executor_globals.stack_limit = (*state).stack_limit;
}
#[no_mangle]
pub static mut zend_ce_fiber: *mut zend_class_entry =
    ::core::ptr::null::<zend_class_entry>() as *mut zend_class_entry;
static mut zend_ce_fiber_error: *mut zend_class_entry =
    ::core::ptr::null::<zend_class_entry>() as *mut zend_class_entry;
static mut zend_fiber_handlers: zend_object_handlers = _zend_object_handlers {
    offset: 0,
    free_obj: None,
    dtor_obj: None,
    clone_obj: None,
    clone_obj_with: None,
    read_property: None,
    write_property: None,
    read_dimension: None,
    write_dimension: None,
    get_property_ptr_ptr: None,
    has_property: None,
    unset_property: None,
    has_dimension: None,
    unset_dimension: None,
    get_properties: None,
    get_method: None,
    get_constructor: None,
    get_class_name: None,
    cast_object: None,
    count_elements: None,
    get_debug_info: None,
    get_closure: None,
    get_gc: None,
    do_operation: None,
    compare: None,
    get_properties_for: None,
};
static mut zend_fiber_function: zend_function = _zend_function {
    type_0: ZEND_INTERNAL_FUNCTION as uint8_t,
};
static mut zend_fiber_switch_blocking: uint32_t = 0 as uint32_t;
pub const ZEND_FIBER_DEFAULT_PAGE_SIZE: ::core::ffi::c_int = 4096 as ::core::ffi::c_int;
unsafe extern "C" fn zend_fiber_get_page_size() -> size_t {
    static mut page_size: size_t = 0 as size_t;
    if crate::zend_type_core::value_is_zero(page_size) {
        page_size = zend_get_page_size();
        if crate::zend_type_core::value_is_zero(page_size) || page_size & page_size.wrapping_sub(1 as size_t) != 0 {
            page_size = ZEND_FIBER_DEFAULT_PAGE_SIZE as size_t;
        }
    }
    return page_size;
}
unsafe extern "C" fn zend_fiber_stack_allocate(mut size: size_t) -> *mut zend_fiber_stack {
    let mut pointer: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
    let page_size: size_t = zend_fiber_get_page_size() as size_t;
    let minimum_stack_size: size_t =
        page_size.wrapping_add((ZEND_FIBER_GUARD_PAGES as size_t).wrapping_mul(page_size));
    if size < minimum_stack_size {
        zend_throw_exception_ex(
            ::core::ptr::null_mut::<zend_class_entry>(),
            0 as zend_long,
            b"Fiber stack size is too small, it needs to be at least %zu bytes\0" as *const u8
                as *const ::core::ffi::c_char,
            minimum_stack_size,
        );
        return ::core::ptr::null_mut::<zend_fiber_stack>();
    }
    let stack_size: size_t = size
        .wrapping_add(page_size)
        .wrapping_sub(1 as size_t)
        .wrapping_div(page_size)
        .wrapping_mul(page_size);
    let alloc_size: size_t =
        stack_size.wrapping_add((ZEND_FIBER_GUARD_PAGES as size_t).wrapping_mul(page_size));
    pointer = mmap(
        NULL,
        alloc_size,
        PROT_READ | PROT_WRITE,
        MAP_PRIVATE | MAP_ANONYMOUS | MAP_STACK,
        -(1 as ::core::ffi::c_int),
        0 as __off_t,
    );
    if pointer == MAP_FAILED {
        zend_throw_exception_ex(
            ::core::ptr::null_mut::<zend_class_entry>(),
            0 as zend_long,
            b"Fiber stack allocate failed: mmap failed: %s (%d)\0" as *const u8
                as *const ::core::ffi::c_char,
            strerror(*__errno_location()),
            *__errno_location(),
        );
        return ::core::ptr::null_mut::<zend_fiber_stack>();
    }
    madvise(pointer, alloc_size, MADV_NOHUGEPAGE);
    zend_mmap_set_name(
        pointer,
        alloc_size,
        b"zend_fiber_stack\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if mprotect(
        pointer,
        (ZEND_FIBER_GUARD_PAGES as size_t).wrapping_mul(page_size),
        PROT_NONE,
    ) < 0 as ::core::ffi::c_int
    {
        zend_throw_exception_ex(
            ::core::ptr::null_mut::<zend_class_entry>(),
            0 as zend_long,
            b"Fiber stack protect failed: mprotect failed: %s (%d)\0" as *const u8
                as *const ::core::ffi::c_char,
            strerror(*__errno_location()),
            *__errno_location(),
        );
        munmap(pointer, alloc_size);
        return ::core::ptr::null_mut::<zend_fiber_stack>();
    }
    let mut stack: *mut zend_fiber_stack = (if 0 != 0 {
        if ::core::mem::size_of::<zend_fiber_stack>() as usize <= 8 as usize {
            _emalloc_8()
        } else if ::core::mem::size_of::<zend_fiber_stack>() as usize <= 16 as usize {
            _emalloc_16()
        } else if ::core::mem::size_of::<zend_fiber_stack>() as usize <= 24 as usize {
            _emalloc_24()
        } else if ::core::mem::size_of::<zend_fiber_stack>() as usize <= 32 as usize {
            _emalloc_32()
        } else if ::core::mem::size_of::<zend_fiber_stack>() as usize <= 40 as usize {
            _emalloc_40()
        } else if ::core::mem::size_of::<zend_fiber_stack>() as usize <= 48 as usize {
            _emalloc_48()
        } else if ::core::mem::size_of::<zend_fiber_stack>() as usize <= 56 as usize {
            _emalloc_56()
        } else if ::core::mem::size_of::<zend_fiber_stack>() as usize <= 64 as usize {
            _emalloc_64()
        } else if ::core::mem::size_of::<zend_fiber_stack>() as usize <= 80 as usize {
            _emalloc_80()
        } else if ::core::mem::size_of::<zend_fiber_stack>() as usize <= 96 as usize {
            _emalloc_96()
        } else if ::core::mem::size_of::<zend_fiber_stack>() as usize <= 112 as usize {
            _emalloc_112()
        } else if ::core::mem::size_of::<zend_fiber_stack>() as usize <= 128 as usize {
            _emalloc_128()
        } else if ::core::mem::size_of::<zend_fiber_stack>() as usize <= 160 as usize {
            _emalloc_160()
        } else if ::core::mem::size_of::<zend_fiber_stack>() as usize <= 192 as usize {
            _emalloc_192()
        } else if ::core::mem::size_of::<zend_fiber_stack>() as usize <= 224 as usize {
            _emalloc_224()
        } else if ::core::mem::size_of::<zend_fiber_stack>() as usize <= 256 as usize {
            _emalloc_256()
        } else if ::core::mem::size_of::<zend_fiber_stack>() as usize <= 320 as usize {
            _emalloc_320()
        } else if ::core::mem::size_of::<zend_fiber_stack>() as usize <= 384 as usize {
            _emalloc_384()
        } else if ::core::mem::size_of::<zend_fiber_stack>() as usize <= 448 as usize {
            _emalloc_448()
        } else if ::core::mem::size_of::<zend_fiber_stack>() as usize <= 512 as usize {
            _emalloc_512()
        } else if ::core::mem::size_of::<zend_fiber_stack>() as usize <= 640 as usize {
            _emalloc_640()
        } else if ::core::mem::size_of::<zend_fiber_stack>() as usize <= 768 as usize {
            _emalloc_768()
        } else if ::core::mem::size_of::<zend_fiber_stack>() as usize <= 896 as usize {
            _emalloc_896()
        } else if ::core::mem::size_of::<zend_fiber_stack>() as usize <= 1024 as usize {
            _emalloc_1024()
        } else if ::core::mem::size_of::<zend_fiber_stack>() as usize <= 1280 as usize {
            _emalloc_1280()
        } else if ::core::mem::size_of::<zend_fiber_stack>() as usize <= 1536 as usize {
            _emalloc_1536()
        } else if ::core::mem::size_of::<zend_fiber_stack>() as usize <= 1792 as usize {
            _emalloc_1792()
        } else if ::core::mem::size_of::<zend_fiber_stack>() as usize <= 2048 as usize {
            _emalloc_2048()
        } else if ::core::mem::size_of::<zend_fiber_stack>() as usize <= 2560 as usize {
            _emalloc_2560()
        } else if ::core::mem::size_of::<zend_fiber_stack>() as usize <= 3072 as usize {
            _emalloc_3072()
        } else if ::core::mem::size_of::<zend_fiber_stack>() as usize <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large(::core::mem::size_of::<zend_fiber_stack>() as size_t)
        } else {
            _emalloc_huge(::core::mem::size_of::<zend_fiber_stack>() as size_t)
        }
    } else {
        _emalloc(::core::mem::size_of::<zend_fiber_stack>() as size_t)
    }) as *mut zend_fiber_stack;
    (*stack).pointer = (pointer as uintptr_t)
        .wrapping_add((ZEND_FIBER_GUARD_PAGES as uintptr_t).wrapping_mul(page_size as uintptr_t))
        as *mut ::core::ffi::c_void;
    (*stack).size = stack_size;
    return stack;
}
unsafe extern "C" fn zend_fiber_stack_free(mut stack: *mut zend_fiber_stack) {
    let page_size: size_t = zend_fiber_get_page_size() as size_t;
    let mut pointer: *mut ::core::ffi::c_void = ((*stack).pointer as uintptr_t)
        .wrapping_sub((ZEND_FIBER_GUARD_PAGES as uintptr_t).wrapping_mul(page_size as uintptr_t))
        as *mut ::core::ffi::c_void;
    munmap(
        pointer,
        (*stack)
            .size
            .wrapping_add((ZEND_FIBER_GUARD_PAGES as size_t).wrapping_mul(page_size)),
    );
    _efree(stack as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn zend_fiber_stack_limit(
    mut stack: *mut zend_fiber_stack,
) -> *mut ::core::ffi::c_void {
    let mut reserve: zend_ulong = executor_globals.reserved_stack_size;
    return ((*stack).pointer as *mut int8_t).offset(reserve as isize) as *mut ::core::ffi::c_void;
}
#[no_mangle]
pub unsafe extern "C" fn zend_fiber_stack_base(
    mut stack: *mut zend_fiber_stack,
) -> *mut ::core::ffi::c_void {
    return ((*stack).pointer as uintptr_t).wrapping_add((*stack).size as uintptr_t)
        as *mut ::core::ffi::c_void;
}
unsafe extern "C" fn zend_fiber_trampoline(mut data: boost_context_data) -> ! {
    let mut transfer: zend_fiber_transfer = *data.transfer;
    let mut from: *mut zend_fiber_context = transfer.context;
    (*from).handle = data.handle;
    if (*from).status as ::core::ffi::c_uint
        == ZEND_FIBER_STATUS_DEAD as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        zend_fiber_destroy_context(from);
    }
    let mut context: *mut zend_fiber_context = executor_globals.current_fiber_context;
    (*context).function.expect("non-null function pointer")(&raw mut transfer);
    (*context).status = ZEND_FIBER_STATUS_DEAD;
    zend_fiber_switch_context(&raw mut transfer);
    abort();
}
#[no_mangle]
pub unsafe extern "C" fn zend_fiber_switch_block() {
    zend_fiber_switch_blocking = zend_fiber_switch_blocking.wrapping_add(1);
}
#[no_mangle]
pub unsafe extern "C" fn zend_fiber_switch_unblock() {
    zend_fiber_switch_blocking = zend_fiber_switch_blocking.wrapping_sub(1);
}
#[no_mangle]
pub unsafe extern "C" fn zend_fiber_switch_blocked() -> bool {
    return crate::zend_type_core::value_is_nonzero(zend_fiber_switch_blocking);
}
#[no_mangle]
pub unsafe extern "C" fn zend_fiber_init_context(
    mut context: *mut zend_fiber_context,
    mut kind: *mut ::core::ffi::c_void,
    mut coroutine: zend_fiber_coroutine,
    mut stack_size: size_t,
) -> zend_result {
    (*context).stack = zend_fiber_stack_allocate(stack_size);
    if crate::zend_type_core::ptr_is_absent((*context).stack.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return FAILURE;
    }
    let mut stack: *mut ::core::ffi::c_void = ((*(*context).stack).pointer as uintptr_t)
        .wrapping_add((*(*context).stack).size as uintptr_t)
        as *mut ::core::ffi::c_void;
    (*context).handle = make_fcontext(
        stack,
        (*(*context).stack).size,
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(boost_context_data) -> !>,
            Option<unsafe extern "C" fn(boost_context_data) -> ()>,
        >(Some(
            zend_fiber_trampoline as unsafe extern "C" fn(boost_context_data) -> !,
        )),
    );
    (*context).kind = kind;
    (*context).function = coroutine;
    (*context).status = ZEND_FIBER_STATUS_INIT;
    zend_observer_fiber_init_notify(context);
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn zend_fiber_destroy_context(mut context: *mut zend_fiber_context) {
    zend_observer_fiber_destroy_notify(context);
    if (*context).cleanup.is_some() {
        (*context).cleanup.expect("non-null function pointer")(context);
    }
    zend_fiber_stack_free((*context).stack);
}
#[no_mangle]
pub unsafe extern "C" fn zend_fiber_switch_context(mut transfer: *mut zend_fiber_transfer) {
    let mut from: *mut zend_fiber_context = executor_globals.current_fiber_context;
    let mut to: *mut zend_fiber_context = (*transfer).context;
    let mut state: zend_fiber_vm_state = _zend_fiber_vm_state {
        vm_stack: ::core::ptr::null_mut::<_zend_vm_stack>(),
        vm_stack_top: ::core::ptr::null_mut::<zval>(),
        vm_stack_end: ::core::ptr::null_mut::<zval>(),
        vm_stack_page_size: 0,
        current_execute_data: ::core::ptr::null_mut::<zend_execute_data>(),
        error_reporting: 0,
        jit_trace_num: 0,
        bailout: ::core::ptr::null_mut::<sigjmp_buf>(),
        active_fiber: ::core::ptr::null_mut::<zend_fiber>(),
        stack_base: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        stack_limit: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    };
    zend_observer_fiber_switch_notify(from, to);
    zend_fiber_capture_vm_state(&raw mut state);
    (*to).status = ZEND_FIBER_STATUS_RUNNING;
    if ((*from).status as ::core::ffi::c_uint
        == ZEND_FIBER_STATUS_RUNNING as ::core::ffi::c_int as ::core::ffi::c_uint)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        (*from).status = ZEND_FIBER_STATUS_SUSPENDED;
    }
    (*transfer).context = from;
    executor_globals.current_fiber_context = to;
    let mut data: boost_context_data = jump_fcontext((*to).handle, transfer);
    *transfer = *data.transfer;
    to = (*transfer).context;
    (*to).handle = data.handle;
    executor_globals.current_fiber_context = from;
    zend_fiber_restore_vm_state(&raw mut state);
    if (*to).status as ::core::ffi::c_uint
        == ZEND_FIBER_STATUS_DEAD as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        zend_fiber_destroy_context(to);
    }
}
unsafe extern "C" fn zend_fiber_cleanup(mut context: *mut zend_fiber_context) {
    let mut fiber: *mut zend_fiber = zend_fiber_from_context(context);
    let mut current_stack: zend_vm_stack = executor_globals.vm_stack;
    executor_globals.vm_stack = (*fiber).vm_stack;
    zend_vm_stack_destroy();
    executor_globals.vm_stack = current_stack;
    (*fiber).execute_data = ::core::ptr::null_mut::<zend_execute_data>();
    (*fiber).stack_bottom = ::core::ptr::null_mut::<zend_execute_data>();
    (*fiber).caller = ::core::ptr::null_mut::<zend_fiber_context>();
}
unsafe extern "C" fn zend_fiber_addref_callable(mut fiber: *mut zend_fiber) {
    let mut _pz: *mut zval = &raw mut (*fiber).fci.function_name;
    if crate::zend_type_core::value_is_nonzero((*_pz).u1.v.type_flags as ::core::ffi::c_int) {
        zval_addref_p(_pz as *mut zval);
    }
    if crate::zend_type_core::ptr_is_present((*fiber).fci.object.is_null()) {
        zend_gc_addref(&raw mut (*(*fiber).fci.object).gc);
    }
}
unsafe extern "C" fn zend_fiber_get_gc_callable(
    mut fiber: *mut zend_fiber,
    mut buf: *mut zend_get_gc_buffer,
) {
    zend_get_gc_buffer_add_zval(buf, &raw mut (*fiber).fci.function_name);
    if crate::zend_type_core::ptr_is_present((*fiber).fci.object.is_null()) {
        zend_get_gc_buffer_add_obj(buf, (*fiber).fci.object as *mut zend_object);
    }
}
unsafe extern "C" fn zend_fiber_release_callable(mut fiber: *mut zend_fiber) {
    zval_ptr_dtor(&raw mut (*fiber).fci.function_name);
    (*fiber).fci.function_name.u1.type_info = IS_UNDEF as uint32_t;
    (*fiber).fci_cache = empty_fcall_info_cache;
    if crate::zend_type_core::ptr_is_present((*fiber).fci.object.is_null()) {
        let mut object: *mut zend_object = (*fiber).fci.object;
        (*fiber).fci.object = ::core::ptr::null_mut::<zend_object>();
        zend_object_release(object);
    }
}
unsafe extern "C" fn zend_fiber_execute(mut transfer: *mut zend_fiber_transfer) {
    let mut fiber: *mut zend_fiber = executor_globals.active_fiber;
    let mut error_reporting: zend_long = zend_ini_long(
        b"error_reporting\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"error_reporting\0" as *const u8 as *const ::core::ffi::c_char),
        0 as ::core::ffi::c_int,
    );
    if crate::zend_type_core::value_is_zero(error_reporting)
        && zend_ini_string_ex(
            b"error_reporting\0" as *const u8 as *const ::core::ffi::c_char,
            strlen(b"error_reporting\0" as *const u8 as *const ::core::ffi::c_char),
            0 as ::core::ffi::c_int,
            ::core::ptr::null_mut::<bool>(),
        )
        .is_null()
    {
        error_reporting = E_ALL as zend_long;
    }
    executor_globals.vm_stack = ::core::ptr::null_mut::<_zend_vm_stack>();
    executor_globals.bailout = ::core::ptr::null_mut::<sigjmp_buf>();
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
        let mut stack: zend_vm_stack = zend_vm_stack_new_page(
            ZEND_FIBER_VM_STACK_SIZE,
            ::core::ptr::null_mut::<_zend_vm_stack>(),
        );
        executor_globals.vm_stack = stack;
        executor_globals.vm_stack_top = (*stack).top.offset(ZEND_CALL_FRAME_SLOT as isize);
        executor_globals.vm_stack_end = (*stack).end;
        executor_globals.vm_stack_page_size = ZEND_FIBER_VM_STACK_SIZE as size_t;
        (*fiber).execute_data = (*stack).top as *mut zend_execute_data;
        (*fiber).stack_bottom = (*fiber).execute_data;
        memset(
            (*fiber).execute_data as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<zend_execute_data>() as size_t,
        );
        (*(*fiber).execute_data).func = &raw mut zend_fiber_function;
        (*(*fiber).stack_bottom).prev_execute_data =
            executor_globals.current_execute_data as *mut zend_execute_data;
        executor_globals.current_execute_data = (*fiber).execute_data as *mut _zend_execute_data;
        executor_globals.jit_trace_num = 0 as uint32_t;
        executor_globals.error_reporting = error_reporting as ::core::ffi::c_int;
        executor_globals.stack_base = zend_fiber_stack_base((*fiber).context.stack);
        executor_globals.stack_limit = zend_fiber_stack_limit((*fiber).context.stack);
        (*fiber).fci.retval = &raw mut (*fiber).result as *mut zval;
        zend_call_function(&raw mut (*fiber).fci, &raw mut (*fiber).fci_cache);
        zend_fiber_release_callable(fiber);
        if crate::zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
            if crate::zend_type_core::flags_are_clear((*fiber).flags as ::core::ffi::c_int, ZEND_FIBER_FLAG_DESTROYED as ::core::ffi::c_int)
                || !zend_is_graceful_exit(executor_globals.exception)
            {
                (*fiber).flags = ((*fiber).flags as ::core::ffi::c_int
                    | ZEND_FIBER_FLAG_THREW as ::core::ffi::c_int)
                    as uint8_t;
                (*transfer).flags = ZEND_FIBER_TRANSFER_FLAG_ERROR as ::core::ffi::c_int as uint8_t;
                let mut __z: *mut zval = &raw mut (*transfer).value;
                let mut __o: *mut zend_object = executor_globals.exception;
                zend_gc_addref(&raw mut (*__o).gc);
                (*__z).value.obj = __o as *mut zend_object;
                (*__z).u1.type_info = IS_OBJECT_EX as uint32_t;
            }
            zend_clear_exception();
        }
    } else {
        executor_globals.bailout = __orig_bailout;
        (*fiber).flags = ((*fiber).flags as ::core::ffi::c_int
            | ZEND_FIBER_FLAG_BAILOUT as ::core::ffi::c_int) as uint8_t;
        (*transfer).flags = ZEND_FIBER_TRANSFER_FLAG_BAILOUT as ::core::ffi::c_int as uint8_t;
    }
    executor_globals.bailout = __orig_bailout;
    (*fiber).context.cleanup =
        Some(zend_fiber_cleanup as unsafe extern "C" fn(*mut zend_fiber_context) -> ())
            as zend_fiber_clean;
    (*fiber).vm_stack = executor_globals.vm_stack;
    (*transfer).context = (*fiber).caller;
}
#[inline(always)]
unsafe extern "C" fn zend_fiber_delegate_transfer_result(
    mut transfer: *mut zend_fiber_transfer,
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    if crate::zend_type_core::flags_any_set((*transfer).flags as ::core::ffi::c_int, ZEND_FIBER_TRANSFER_FLAG_ERROR as ::core::ffi::c_int)
    {
        zend_throw_exception_internal((*transfer).value.value.obj as *mut zend_object);
        return;
    }
    if crate::zend_type_core::ptr_is_present(return_value.is_null()) {
        let mut _z1: *mut zval = return_value;
        let mut _z2: *const zval = &raw mut (*transfer).value;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
        return;
    } else {
        zval_ptr_dtor(&raw mut (*transfer).value);
    };
}
#[inline(always)]
unsafe extern "C" fn zend_fiber_switch_to(
    mut context: *mut zend_fiber_context,
    mut value: *mut zval,
    mut exception: bool,
) -> zend_fiber_transfer {
    let mut transfer: zend_fiber_transfer = _zend_fiber_transfer {
        context: context,
        value: _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        },
        flags: (if crate::zend_type_core::value_is_nonzero(exception as ::core::ffi::c_int) {
            ZEND_FIBER_TRANSFER_FLAG_ERROR as ::core::ffi::c_int
        } else {
            0 as ::core::ffi::c_int
        }) as uint8_t,
    };
    if crate::zend_type_core::ptr_is_present(value.is_null()) {
        let mut _z1: *mut zval = &raw mut transfer.value;
        let mut _z2: *const zval = value;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
        if crate::zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
            zend_gc_addref(&raw mut (*_gc).gc);
        }
    } else {
        transfer.value.u1.type_info = IS_NULL as uint32_t;
    }
    zend_fiber_switch_context(&raw mut transfer);
    if (crate::zend_type_core::flags_any_set(transfer.flags as ::core::ffi::c_int, ZEND_FIBER_TRANSFER_FLAG_BAILOUT as ::core::ffi::c_int)) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        executor_globals.active_fiber = ::core::ptr::null_mut::<zend_fiber>();
        _zend_bailout(
            b"/home/hatch/workspace/php-src/Zend/zend_fibers.c\0" as *const u8
                as *const ::core::ffi::c_char,
            704 as uint32_t,
        );
    }
    return transfer;
}
#[inline(always)]
unsafe extern "C" fn zend_fiber_resume_internal(
    mut fiber: *mut zend_fiber,
    mut value: *mut zval,
    mut exception: bool,
) -> zend_fiber_transfer {
    let mut previous: *mut zend_fiber = executor_globals.active_fiber;
    if crate::zend_type_core::ptr_is_present(previous.is_null()) {
        (*previous).execute_data = executor_globals.current_execute_data as *mut zend_execute_data;
    }
    (*fiber).caller = executor_globals.current_fiber_context;
    executor_globals.active_fiber = fiber;
    let mut transfer: zend_fiber_transfer =
        zend_fiber_switch_to((*fiber).previous, value, exception);
    executor_globals.active_fiber = previous;
    return transfer;
}
#[inline(always)]
unsafe extern "C" fn zend_fiber_suspend_internal(
    mut fiber: *mut zend_fiber,
    mut value: *mut zval,
) -> zend_fiber_transfer {
    let mut caller: *mut zend_fiber_context = (*fiber).caller;
    (*fiber).previous = executor_globals.current_fiber_context;
    (*fiber).caller = ::core::ptr::null_mut::<zend_fiber_context>();
    (*fiber).execute_data = executor_globals.current_execute_data as *mut zend_execute_data;
    return zend_fiber_switch_to(caller, value, false_0 != 0);
}
#[no_mangle]
pub unsafe extern "C" fn zend_fiber_start(
    mut fiber: *mut zend_fiber,
    mut return_value: *mut zval,
) -> zend_result {
    if zend_fiber_init_context(
        &raw mut (*fiber).context,
        zend_ce_fiber as *mut ::core::ffi::c_void,
        Some(zend_fiber_execute as unsafe extern "C" fn(*mut zend_fiber_transfer) -> ()),
        executor_globals.fiber_stack_size,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return FAILURE;
    }
    (*fiber).previous = &raw mut (*fiber).context;
    let mut transfer: zend_fiber_transfer =
        zend_fiber_resume_internal(fiber, ::core::ptr::null_mut::<zval>(), false_0 != 0);
    zend_fiber_delegate_transfer_result(
        &raw mut transfer,
        executor_globals.current_execute_data as *mut zend_execute_data,
        return_value,
    );
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn zend_fiber_resume(
    mut fiber: *mut zend_fiber,
    mut value: *mut zval,
    mut return_value: *mut zval,
) {
    (*(*fiber).stack_bottom).prev_execute_data =
        executor_globals.current_execute_data as *mut zend_execute_data;
    let mut transfer: zend_fiber_transfer = zend_fiber_resume_internal(fiber, value, false_0 != 0);
    zend_fiber_delegate_transfer_result(
        &raw mut transfer,
        executor_globals.current_execute_data as *mut zend_execute_data,
        return_value,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zend_fiber_resume_exception(
    mut fiber: *mut zend_fiber,
    mut exception: *mut zval,
    mut return_value: *mut zval,
) {
    (*(*fiber).stack_bottom).prev_execute_data =
        executor_globals.current_execute_data as *mut zend_execute_data;
    let mut transfer: zend_fiber_transfer =
        zend_fiber_resume_internal(fiber, exception, true_0 != 0);
    zend_fiber_delegate_transfer_result(
        &raw mut transfer,
        executor_globals.current_execute_data as *mut zend_execute_data,
        return_value,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zend_fiber_suspend(
    mut fiber: *mut zend_fiber,
    mut value: *mut zval,
    mut return_value: *mut zval,
) {
    (*(*fiber).stack_bottom).prev_execute_data = ::core::ptr::null_mut::<zend_execute_data>();
    let mut transfer: zend_fiber_transfer = zend_fiber_suspend_internal(fiber, value);
    zend_fiber_delegate_transfer_result(
        &raw mut transfer,
        executor_globals.current_execute_data as *mut zend_execute_data,
        return_value,
    );
}
unsafe extern "C" fn zend_fiber_object_create(mut ce: *mut zend_class_entry) -> *mut zend_object {
    let mut fiber: *mut zend_fiber = (if 0 != 0 {
        if ::core::mem::size_of::<zend_fiber>() as usize <= 8 as usize {
            _emalloc_8()
        } else if ::core::mem::size_of::<zend_fiber>() as usize <= 16 as usize {
            _emalloc_16()
        } else if ::core::mem::size_of::<zend_fiber>() as usize <= 24 as usize {
            _emalloc_24()
        } else if ::core::mem::size_of::<zend_fiber>() as usize <= 32 as usize {
            _emalloc_32()
        } else if ::core::mem::size_of::<zend_fiber>() as usize <= 40 as usize {
            _emalloc_40()
        } else if ::core::mem::size_of::<zend_fiber>() as usize <= 48 as usize {
            _emalloc_48()
        } else if ::core::mem::size_of::<zend_fiber>() as usize <= 56 as usize {
            _emalloc_56()
        } else if ::core::mem::size_of::<zend_fiber>() as usize <= 64 as usize {
            _emalloc_64()
        } else if ::core::mem::size_of::<zend_fiber>() as usize <= 80 as usize {
            _emalloc_80()
        } else if ::core::mem::size_of::<zend_fiber>() as usize <= 96 as usize {
            _emalloc_96()
        } else if ::core::mem::size_of::<zend_fiber>() as usize <= 112 as usize {
            _emalloc_112()
        } else if ::core::mem::size_of::<zend_fiber>() as usize <= 128 as usize {
            _emalloc_128()
        } else if ::core::mem::size_of::<zend_fiber>() as usize <= 160 as usize {
            _emalloc_160()
        } else if ::core::mem::size_of::<zend_fiber>() as usize <= 192 as usize {
            _emalloc_192()
        } else if ::core::mem::size_of::<zend_fiber>() as usize <= 224 as usize {
            _emalloc_224()
        } else if ::core::mem::size_of::<zend_fiber>() as usize <= 256 as usize {
            _emalloc_256()
        } else if ::core::mem::size_of::<zend_fiber>() as usize <= 320 as usize {
            _emalloc_320()
        } else if ::core::mem::size_of::<zend_fiber>() as usize <= 384 as usize {
            _emalloc_384()
        } else if ::core::mem::size_of::<zend_fiber>() as usize <= 448 as usize {
            _emalloc_448()
        } else if ::core::mem::size_of::<zend_fiber>() as usize <= 512 as usize {
            _emalloc_512()
        } else if ::core::mem::size_of::<zend_fiber>() as usize <= 640 as usize {
            _emalloc_640()
        } else if ::core::mem::size_of::<zend_fiber>() as usize <= 768 as usize {
            _emalloc_768()
        } else if ::core::mem::size_of::<zend_fiber>() as usize <= 896 as usize {
            _emalloc_896()
        } else if ::core::mem::size_of::<zend_fiber>() as usize <= 1024 as usize {
            _emalloc_1024()
        } else if ::core::mem::size_of::<zend_fiber>() as usize <= 1280 as usize {
            _emalloc_1280()
        } else if ::core::mem::size_of::<zend_fiber>() as usize <= 1536 as usize {
            _emalloc_1536()
        } else if ::core::mem::size_of::<zend_fiber>() as usize <= 1792 as usize {
            _emalloc_1792()
        } else if ::core::mem::size_of::<zend_fiber>() as usize <= 2048 as usize {
            _emalloc_2048()
        } else if ::core::mem::size_of::<zend_fiber>() as usize <= 2560 as usize {
            _emalloc_2560()
        } else if ::core::mem::size_of::<zend_fiber>() as usize <= 3072 as usize {
            _emalloc_3072()
        } else if ::core::mem::size_of::<zend_fiber>() as usize <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large(::core::mem::size_of::<zend_fiber>() as size_t)
        } else {
            _emalloc_huge(::core::mem::size_of::<zend_fiber>() as size_t)
        }
    } else {
        _emalloc(::core::mem::size_of::<zend_fiber>() as size_t)
    }) as *mut zend_fiber;
    memset(
        fiber as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<zend_fiber>() as size_t,
    );
    zend_object_std_init(&raw mut (*fiber).std, ce);
    return &raw mut (*fiber).std;
}
unsafe extern "C" fn zend_fiber_object_destroy(mut object: *mut zend_object) {
    let mut fiber: *mut zend_fiber = object as *mut zend_fiber;
    if (*fiber).context.status as ::core::ffi::c_uint
        != ZEND_FIBER_STATUS_SUSPENDED as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return;
    }
    let mut exception: *mut zend_object = executor_globals.exception;
    let mut opline_before_exception: *const zend_op =
        executor_globals.opline_before_exception as *const zend_op;
    executor_globals.exception = ::core::ptr::null_mut::<zend_object>();
    let mut graceful_exit: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z: *mut zval = &raw mut graceful_exit;
    (*__z).value.obj = zend_create_graceful_exit() as *mut zend_object;
    (*__z).u1.type_info = IS_OBJECT_EX as uint32_t;
    (*fiber).flags = ((*fiber).flags as ::core::ffi::c_int
        | ZEND_FIBER_FLAG_DESTROYED as ::core::ffi::c_int) as uint8_t;
    let mut transfer: zend_fiber_transfer =
        zend_fiber_resume_internal(fiber, &raw mut graceful_exit, true_0 != 0);
    executor_globals.opline_before_exception = opline_before_exception as *const zend_op;
    zval_ptr_dtor(&raw mut graceful_exit);
    if crate::zend_type_core::flags_any_set(transfer.flags as ::core::ffi::c_int, ZEND_FIBER_TRANSFER_FLAG_ERROR as ::core::ffi::c_int)
    {
        executor_globals.exception = transfer.value.value.obj as *mut zend_object;
        if crate::zend_type_core::ptr_is_absent(exception.is_null())
            && crate::zend_type_core::ptr_is_present(executor_globals.current_execute_data.is_null())
            && crate::zend_type_core::ptr_is_present((*executor_globals.current_execute_data).func.is_null())
            && (*(*executor_globals.current_execute_data).func)
                .common
                .type_0 as ::core::ffi::c_int
                != ZEND_INTERNAL_FUNCTION
        {
            zend_rethrow_exception(executor_globals.current_execute_data as *mut zend_execute_data);
        }
        zend_exception_set_previous(executor_globals.exception, exception);
        if crate::zend_type_core::ptr_is_absent(executor_globals.current_execute_data.is_null()) {
            zend_exception_error(executor_globals.exception, E_ERROR);
        }
    } else {
        zval_ptr_dtor(&raw mut transfer.value);
        executor_globals.exception = exception;
    };
}
unsafe extern "C" fn zend_fiber_object_free(mut object: *mut zend_object) {
    let mut fiber: *mut zend_fiber = object as *mut zend_fiber;
    zend_fiber_release_callable(fiber);
    zval_ptr_dtor(&raw mut (*fiber).result);
    zend_object_std_dtor(&raw mut (*fiber).std);
}
unsafe extern "C" fn zend_fiber_object_gc(
    mut object: *mut zend_object,
    mut table: *mut *mut zval,
    mut num: *mut ::core::ffi::c_int,
) -> *mut HashTable {
    let mut fiber: *mut zend_fiber = object as *mut zend_fiber;
    let mut buf: *mut zend_get_gc_buffer = zend_get_gc_buffer_create();
    zend_fiber_get_gc_callable(fiber, buf);
    zend_get_gc_buffer_add_zval(buf, &raw mut (*fiber).result);
    if (*fiber).context.status as ::core::ffi::c_uint
        != ZEND_FIBER_STATUS_SUSPENDED as ::core::ffi::c_int as ::core::ffi::c_uint
        || crate::zend_type_core::ptr_is_present((*fiber).caller.is_null())
    {
        zend_get_gc_buffer_use(buf, table as *mut *mut zval, num);
        return ::core::ptr::null_mut::<HashTable>();
    }
    let mut lastSymTable: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut ex: *mut zend_execute_data = (*fiber).execute_data;
    let mut current_block_23: u64;
    while crate::zend_type_core::ptr_is_present(ex.is_null()) {
        let mut symTable: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
        if crate::zend_type_core::flags_any_set((*ex).This.u1.type_info, ZEND_CALL_GENERATOR as uint32_t) {
            let mut generator: *mut zend_generator = (*ex).return_value as *mut zend_generator;
            if crate::zend_type_core::flags_are_clear((*generator).flags as ::core::ffi::c_int, ZEND_GENERATOR_CURRENTLY_RUNNING as ::core::ffi::c_int)
            {
                current_block_23 = 11875828834189669668;
            } else {
                symTable = zend_generator_frame_gc(buf, generator);
                current_block_23 = 5399440093318478209;
            }
        } else {
            symTable = zend_unfinished_execution_gc_ex(
                ex as *mut zend_execute_data,
                if crate::zend_type_core::ptr_is_present((*ex).func.is_null())
                    && (*(*ex).func).type_0 as ::core::ffi::c_int != ZEND_INTERNAL_FUNCTION
                {
                    (*ex).call
                } else {
                    ::core::ptr::null_mut::<zend_execute_data>()
                },
                buf,
                false_0 != 0,
            );
            current_block_23 = 5399440093318478209;
        }
        match current_block_23 {
            5399440093318478209 => {
                if crate::zend_type_core::ptr_is_present(symTable.is_null()) {
                    if crate::zend_type_core::ptr_is_present(lastSymTable.is_null()) {
                        let mut val: *mut zval = ::core::ptr::null_mut::<zval>();
                        let mut __ht: *const HashTable = lastSymTable;
                        let mut _count: uint32_t = (*__ht).nNumUsed;
                        let mut _size: size_t = (::core::mem::size_of::<zval>() as size_t)
                            .wrapping_add(
                                ((!(*__ht).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t)
                                    .wrapping_mul(
                                        (::core::mem::size_of::<Bucket>() as size_t)
                                            .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                                            .wrapping_div(HASH_FLAG_PACKED as size_t),
                                    ),
                            );
                        let mut _z: *mut zval = (*__ht).c2rust_unnamed.arPacked as *mut zval;
                        while crate::zend_type_core::value_is_positive(_count) {
                            if !((zval_get_type(_z) as ::core::ffi::c_int
                                == 0 as ::core::ffi::c_int)
                                as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0)
                            {
                                val = _z;
                                if (zval_get_type(val) as ::core::ffi::c_int
                                    == 12 as ::core::ffi::c_int)
                                    as ::core::ffi::c_int
                                    as ::core::ffi::c_long
                                    != 0
                                {
                                    val = (*val).value.zv as *mut zval;
                                }
                                zend_get_gc_buffer_add_zval(buf, val as *mut zval);
                            }
                            _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize)
                                as *mut zval;
                            _count = _count.wrapping_sub(1);
                        }
                    }
                    lastSymTable = symTable;
                }
            }
            _ => {}
        }
        ex = (*ex).prev_execute_data as *mut zend_execute_data;
    }
    zend_get_gc_buffer_use(buf, table as *mut *mut zval, num);
    return lastSymTable;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Fiber___construct(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut fci: zend_fcall_info = _zend_fcall_info {
        size: 0,
        function_name: _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        },
        retval: ::core::ptr::null_mut::<zval>(),
        params: ::core::ptr::null_mut::<zval>(),
        object: ::core::ptr::null_mut::<zend_object>(),
        param_count: 0,
        named_params: ::core::ptr::null_mut::<HashTable>(),
    };
    let mut fcc: zend_fcall_info_cache = _zend_fcall_info_cache {
        function_handler: ::core::ptr::null_mut::<zend_function>(),
        calling_scope: ::core::ptr::null_mut::<zend_class_entry>(),
        called_scope: ::core::ptr::null_mut::<zend_class_entry>(),
        object: ::core::ptr::null_mut::<zend_object>(),
        closure: ::core::ptr::null_mut::<zend_object>(),
    };
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_45: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if crate::zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_45 = 16738040538446813684;
            } else {
                current_block_45 = 13797916685926291137;
            }
        } else {
            current_block_45 = 13797916685926291137;
        }
        match current_block_45 {
            16738040538446813684 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_func(
                    _arg as *mut zval,
                    &raw mut fci,
                    &raw mut fcc,
                    0 as ::core::ffi::c_int != 0,
                    &raw mut _error,
                    1 as ::core::ffi::c_int != 0,
                ) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    if crate::zend_type_core::ptr_is_absent(_error.is_null()) {
                        _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                            Z_EXPECTED_FUNC_OR_NULL as ::core::ffi::c_int
                        } else {
                            Z_EXPECTED_FUNC as ::core::ffi::c_int
                        }) as zend_expected_type;
                        _error_code = ZPP_ERROR_WRONG_ARG;
                    } else {
                        _error_code = if 0 as ::core::ffi::c_int != 0 {
                            ZPP_ERROR_WRONG_CALLBACK_OR_NULL
                        } else {
                            ZPP_ERROR_WRONG_CALLBACK
                        };
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if crate::zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg as *mut zval);
        }
        return;
    }
    let mut fiber: *mut zend_fiber = (*execute_data).This.value.obj as *mut zend_fiber;
    if ((*fiber).context.status as ::core::ffi::c_uint
        != ZEND_FIBER_STATUS_INIT as ::core::ffi::c_int as ::core::ffi::c_uint
        || zval_get_type(&raw mut (*fiber).fci.function_name) as ::core::ffi::c_int
            != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        zend_throw_error(
            zend_ce_fiber_error as *mut zend_class_entry,
            b"Cannot call constructor twice\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*fiber).fci = fci;
    (*fiber).fci_cache = fcc;
    zend_fiber_addref_callable(fiber);
}
#[no_mangle]
pub unsafe extern "C" fn zim_Fiber_start(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut fiber: *mut zend_fiber = (*execute_data).This.value.obj as *mut zend_fiber;
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 0 as uint32_t;
    let mut _max_num_args: uint32_t = -(1 as ::core::ffi::c_int) as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if crate::zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        let mut _num_varargs: uint32_t = _num_args.wrapping_sub(_i);
        if (crate::zend_type_core::value_is_positive(_num_varargs)) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            (*fiber).fci.params = _real_arg.offset(1 as ::core::ffi::c_int as isize) as *mut zval;
            (*fiber).fci.param_count = _num_varargs;
        } else {
            (*fiber).fci.params = ::core::ptr::null_mut::<zval>();
            (*fiber).fci.param_count = 0 as uint32_t;
        }
        if crate::zend_type_core::flags_any_set((*execute_data).This.u1.type_info, ZEND_CALL_HAS_EXTRA_NAMED_PARAMS as uint32_t) {
            (*fiber).fci.named_params = (*execute_data).extra_named_params as *mut HashTable;
        } else {
            (*fiber).fci.named_params = ::core::ptr::null_mut::<HashTable>();
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if crate::zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg as *mut zval);
        }
        return;
    }
    if zend_fiber_switch_blocked() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_throw_error(
            zend_ce_fiber_error as *mut zend_class_entry,
            b"Cannot switch fibers in current execution context\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if (*fiber).context.status as ::core::ffi::c_uint
        != ZEND_FIBER_STATUS_INIT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        zend_throw_error(
            zend_ce_fiber_error as *mut zend_class_entry,
            b"Cannot start a fiber that has already been started\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if zend_fiber_init_context(
        &raw mut (*fiber).context,
        zend_ce_fiber as *mut ::core::ffi::c_void,
        Some(zend_fiber_execute as unsafe extern "C" fn(*mut zend_fiber_transfer) -> ()),
        executor_globals.fiber_stack_size,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    (*fiber).previous = &raw mut (*fiber).context;
    let mut transfer: zend_fiber_transfer =
        zend_fiber_resume_internal(fiber, ::core::ptr::null_mut::<zval>(), false_0 != 0);
    zend_fiber_delegate_transfer_result(&raw mut transfer, execute_data, return_value);
}
#[no_mangle]
pub unsafe extern "C" fn zim_Fiber_suspend(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut value: *mut zval = ::core::ptr::null_mut::<zval>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 0 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_42: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if crate::zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _optional = 1 as ::core::ffi::c_int != 0;
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_42 = 1356832168064818221;
            } else {
                current_block_42 = 4808432441040389987;
            }
        } else {
            current_block_42 = 4808432441040389987;
        }
        match current_block_42 {
            1356832168064818221 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                zend_parse_arg_zval_deref(
                    _arg as *mut zval,
                    &raw mut value,
                    0 as ::core::ffi::c_int != 0,
                );
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if crate::zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg as *mut zval);
        }
        return;
    }
    let mut fiber: *mut zend_fiber = executor_globals.active_fiber;
    if crate::zend_type_core::ptr_is_absent(fiber.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_throw_error(
            zend_ce_fiber_error as *mut zend_class_entry,
            b"Cannot suspend outside of a fiber\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if (crate::zend_type_core::flags_any_set((*fiber).flags as ::core::ffi::c_int, ZEND_FIBER_FLAG_DESTROYED as ::core::ffi::c_int))
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        zend_throw_error(
            zend_ce_fiber_error as *mut zend_class_entry,
            b"Cannot suspend in a force-closed fiber\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if zend_fiber_switch_blocked() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_throw_error(
            zend_ce_fiber_error as *mut zend_class_entry,
            b"Cannot switch fibers in current execution context\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    (*(*fiber).stack_bottom).prev_execute_data = ::core::ptr::null_mut::<zend_execute_data>();
    let mut transfer: zend_fiber_transfer = zend_fiber_suspend_internal(fiber, value);
    zend_fiber_delegate_transfer_result(&raw mut transfer, execute_data, return_value);
}
#[no_mangle]
pub unsafe extern "C" fn zim_Fiber_resume(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut fiber: *mut zend_fiber = ::core::ptr::null_mut::<zend_fiber>();
    let mut value: *mut zval = ::core::ptr::null_mut::<zval>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 0 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_42: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if crate::zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _optional = 1 as ::core::ffi::c_int != 0;
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_42 = 15004371738079956865;
            } else {
                current_block_42 = 11584701595673473500;
            }
        } else {
            current_block_42 = 11584701595673473500;
        }
        match current_block_42 {
            15004371738079956865 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                zend_parse_arg_zval_deref(
                    _arg as *mut zval,
                    &raw mut value,
                    0 as ::core::ffi::c_int != 0,
                );
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if crate::zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg as *mut zval);
        }
        return;
    }
    if zend_fiber_switch_blocked() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_throw_error(
            zend_ce_fiber_error as *mut zend_class_entry,
            b"Cannot switch fibers in current execution context\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    fiber = (*execute_data).This.value.obj as *mut zend_fiber;
    if ((*fiber).context.status as ::core::ffi::c_uint
        != ZEND_FIBER_STATUS_SUSPENDED as ::core::ffi::c_int as ::core::ffi::c_uint
        || crate::zend_type_core::ptr_is_present((*fiber).caller.is_null())) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        zend_throw_error(
            zend_ce_fiber_error as *mut zend_class_entry,
            b"Cannot resume a fiber that is not suspended\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    (*(*fiber).stack_bottom).prev_execute_data =
        executor_globals.current_execute_data as *mut zend_execute_data;
    let mut transfer: zend_fiber_transfer = zend_fiber_resume_internal(fiber, value, false_0 != 0);
    zend_fiber_delegate_transfer_result(&raw mut transfer, execute_data, return_value);
}
#[no_mangle]
pub unsafe extern "C" fn zim_Fiber_throw(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut fiber: *mut zend_fiber = ::core::ptr::null_mut::<zend_fiber>();
    let mut exception: *mut zval = ::core::ptr::null_mut::<zval>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_43: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if crate::zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_43 = 16738040538446813684;
            } else {
                current_block_43 = 13797916685926291137;
            }
        } else {
            current_block_43 = 13797916685926291137;
        }
        match current_block_43 {
            16738040538446813684 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_object(
                    _arg as *mut zval,
                    &raw mut exception,
                    zend_ce_throwable,
                    0 as ::core::ffi::c_int != 0,
                ) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    if crate::zend_type_core::ptr_is_present(zend_ce_throwable.is_null()) {
                        _error =
                            &raw mut (*(*zend_ce_throwable).name).val as *mut ::core::ffi::c_char;
                        _error_code = if 0 as ::core::ffi::c_int != 0 {
                            ZPP_ERROR_WRONG_CLASS_OR_NULL
                        } else {
                            ZPP_ERROR_WRONG_CLASS
                        };
                    } else {
                        _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                            Z_EXPECTED_OBJECT_OR_NULL as ::core::ffi::c_int
                        } else {
                            Z_EXPECTED_OBJECT as ::core::ffi::c_int
                        }) as zend_expected_type;
                        _error_code = ZPP_ERROR_WRONG_ARG;
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if crate::zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg as *mut zval);
        }
        return;
    }
    if zend_fiber_switch_blocked() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_throw_error(
            zend_ce_fiber_error as *mut zend_class_entry,
            b"Cannot switch fibers in current execution context\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    fiber = (*execute_data).This.value.obj as *mut zend_fiber;
    if ((*fiber).context.status as ::core::ffi::c_uint
        != ZEND_FIBER_STATUS_SUSPENDED as ::core::ffi::c_int as ::core::ffi::c_uint
        || crate::zend_type_core::ptr_is_present((*fiber).caller.is_null())) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        zend_throw_error(
            zend_ce_fiber_error as *mut zend_class_entry,
            b"Cannot resume a fiber that is not suspended\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    (*(*fiber).stack_bottom).prev_execute_data =
        executor_globals.current_execute_data as *mut zend_execute_data;
    let mut transfer: zend_fiber_transfer =
        zend_fiber_resume_internal(fiber, exception, true_0 != 0);
    zend_fiber_delegate_transfer_result(&raw mut transfer, execute_data, return_value);
}
#[no_mangle]
pub unsafe extern "C" fn zim_Fiber_isStarted(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut fiber: *mut zend_fiber = ::core::ptr::null_mut::<zend_fiber>();
    if (crate::zend_type_core::value_is_nonzero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        zend_wrong_parameters_none_error();
        return;
    }
    fiber = (*execute_data).This.value.obj as *mut zend_fiber;
    (*return_value).u1.type_info = (if (*fiber).context.status as ::core::ffi::c_uint
        != ZEND_FIBER_STATUS_INIT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        IS_TRUE
    } else {
        IS_FALSE
    }) as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Fiber_isSuspended(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut fiber: *mut zend_fiber = ::core::ptr::null_mut::<zend_fiber>();
    if (crate::zend_type_core::value_is_nonzero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        zend_wrong_parameters_none_error();
        return;
    }
    fiber = (*execute_data).This.value.obj as *mut zend_fiber;
    (*return_value).u1.type_info = (if (*fiber).context.status as ::core::ffi::c_uint
        == ZEND_FIBER_STATUS_SUSPENDED as ::core::ffi::c_int as ::core::ffi::c_uint
        && crate::zend_type_core::ptr_is_absent((*fiber).caller.is_null())
    {
        IS_TRUE
    } else {
        IS_FALSE
    }) as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Fiber_isRunning(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut fiber: *mut zend_fiber = ::core::ptr::null_mut::<zend_fiber>();
    if (crate::zend_type_core::value_is_nonzero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        zend_wrong_parameters_none_error();
        return;
    }
    fiber = (*execute_data).This.value.obj as *mut zend_fiber;
    (*return_value).u1.type_info = (if (*fiber).context.status as ::core::ffi::c_uint
        == ZEND_FIBER_STATUS_RUNNING as ::core::ffi::c_int as ::core::ffi::c_uint
        || crate::zend_type_core::ptr_is_present((*fiber).caller.is_null())
    {
        IS_TRUE
    } else {
        IS_FALSE
    }) as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Fiber_isTerminated(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut fiber: *mut zend_fiber = ::core::ptr::null_mut::<zend_fiber>();
    if (crate::zend_type_core::value_is_nonzero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        zend_wrong_parameters_none_error();
        return;
    }
    fiber = (*execute_data).This.value.obj as *mut zend_fiber;
    (*return_value).u1.type_info = (if (*fiber).context.status as ::core::ffi::c_uint
        == ZEND_FIBER_STATUS_DEAD as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        IS_TRUE
    } else {
        IS_FALSE
    }) as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Fiber_getReturn(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut fiber: *mut zend_fiber = ::core::ptr::null_mut::<zend_fiber>();
    let mut message: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    if (crate::zend_type_core::value_is_nonzero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        zend_wrong_parameters_none_error();
        return;
    }
    fiber = (*execute_data).This.value.obj as *mut zend_fiber;
    if (*fiber).context.status as ::core::ffi::c_uint
        == ZEND_FIBER_STATUS_DEAD as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if crate::zend_type_core::flags_any_set((*fiber).flags as ::core::ffi::c_int, ZEND_FIBER_FLAG_THREW as ::core::ffi::c_int) {
            message = b"The fiber threw an exception\0" as *const u8 as *const ::core::ffi::c_char;
        } else if crate::zend_type_core::flags_any_set((*fiber).flags as ::core::ffi::c_int, ZEND_FIBER_FLAG_BAILOUT as ::core::ffi::c_int)
        {
            message =
                b"The fiber exited with a fatal error\0" as *const u8 as *const ::core::ffi::c_char;
        } else {
            let mut _z3: *mut zval = &raw mut (*fiber).result;
            if crate::zend_type_core::flags_any_set((*_z3).u1.type_info, Z_TYPE_FLAGS_MASK as uint32_t) {
                if ((*_z3).u1.type_info & 0xff as uint32_t == 10 as uint32_t) as ::core::ffi::c_int
                    as ::core::ffi::c_long
                    != 0
                {
                    _z3 = &raw mut (*(*_z3).value.ref_0).val as *mut zval;
                    if crate::zend_type_core::flags_any_set((*_z3).u1.type_info, Z_TYPE_FLAGS_MASK as uint32_t) {
                        zval_addref_p(_z3 as *mut zval);
                    }
                } else {
                    zval_addref_p(_z3 as *mut zval);
                }
            }
            let mut _z1: *mut zval = return_value;
            let mut _z2: *const zval = _z3;
            let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
            let mut _t: uint32_t = (*_z2).u1.type_info;
            (*_z1).value.counted = _gc;
            (*_z1).u1.type_info = _t;
            return;
        }
    } else if (*fiber).context.status as ::core::ffi::c_uint
        == ZEND_FIBER_STATUS_INIT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        message = b"The fiber has not been started\0" as *const u8 as *const ::core::ffi::c_char;
    } else {
        message = b"The fiber has not returned\0" as *const u8 as *const ::core::ffi::c_char;
    }
    zend_throw_error(
        zend_ce_fiber_error as *mut zend_class_entry,
        b"Cannot get fiber return value: %s\0" as *const u8 as *const ::core::ffi::c_char,
        message,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zim_Fiber_getCurrent(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    if (crate::zend_type_core::value_is_nonzero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        zend_wrong_parameters_none_error();
        return;
    }
    let mut fiber: *mut zend_fiber = executor_globals.active_fiber;
    if crate::zend_type_core::ptr_is_absent(fiber.is_null()) {
        (*return_value).u1.type_info = IS_NULL as uint32_t;
        return;
    }
    let mut __z: *mut zval = return_value;
    let mut __o: *mut zend_object = &raw mut (*fiber).std;
    zend_gc_addref(&raw mut (*__o).gc);
    (*__z).value.obj = __o as *mut zend_object;
    (*__z).u1.type_info = IS_OBJECT_EX as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_FiberError___construct(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    zend_throw_error(
        ::core::ptr::null_mut::<zend_class_entry>(),
        b"The \"%s\" class is reserved for internal use and cannot be manually instantiated\0"
            as *const u8 as *const ::core::ffi::c_char,
        &raw mut (*(*(*(*execute_data).This.value.obj).ce).name).val as *mut ::core::ffi::c_char,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zend_register_fiber_ce() {
    zend_ce_fiber = register_class_Fiber();
    (*zend_ce_fiber).c2rust_unnamed_0.create_object = Some(
        zend_fiber_object_create as unsafe extern "C" fn(*mut zend_class_entry) -> *mut zend_object,
    )
        as Option<unsafe extern "C" fn(*mut zend_class_entry) -> *mut zend_object>;
    (*zend_ce_fiber).default_object_handlers = &raw mut zend_fiber_handlers;
    zend_fiber_handlers = std_object_handlers;
    zend_fiber_handlers.dtor_obj =
        Some(zend_fiber_object_destroy as unsafe extern "C" fn(*mut zend_object) -> ())
            as zend_object_dtor_obj_t;
    zend_fiber_handlers.free_obj =
        Some(zend_fiber_object_free as unsafe extern "C" fn(*mut zend_object) -> ())
            as zend_object_free_obj_t;
    zend_fiber_handlers.get_gc = Some(
        zend_fiber_object_gc
            as unsafe extern "C" fn(
                *mut zend_object,
                *mut *mut zval,
                *mut ::core::ffi::c_int,
            ) -> *mut HashTable,
    ) as zend_object_get_gc_t;
    zend_fiber_handlers.clone_obj = None;
    zend_ce_fiber_error = register_class_FiberError(zend_ce_error);
    (*zend_ce_fiber_error).c2rust_unnamed_0.create_object =
        (*zend_ce_error).c2rust_unnamed_0.create_object;
}
#[no_mangle]
pub unsafe extern "C" fn zend_fiber_init() {
    let mut context: *mut zend_fiber_context = _ecalloc(
        1 as size_t,
        ::core::mem::size_of::<zend_fiber_context>() as size_t,
    ) as *mut zend_fiber_context;
    (*context).status = ZEND_FIBER_STATUS_RUNNING;
    executor_globals.main_fiber_context = context;
    executor_globals.current_fiber_context = context;
    executor_globals.active_fiber = ::core::ptr::null_mut::<zend_fiber>();
    zend_fiber_switch_blocking = 0 as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zend_fiber_shutdown() {
    _efree(executor_globals.main_fiber_context as *mut ::core::ffi::c_void);
    zend_fiber_switch_block();
}
#[inline(always)]
unsafe extern "C" fn zend_rethrow_exception(mut execute_data: *mut zend_execute_data) {
    if (*(*execute_data).opline).opcode as ::core::ffi::c_int != ZEND_HANDLE_EXCEPTION {
        executor_globals.opline_before_exception = (*execute_data).opline;
        (*execute_data).opline = &raw mut executor_globals.exception_op as *mut zend_op;
    }
}
pub const MAP_FAILED: *mut ::core::ffi::c_void =
    -(1 as ::core::ffi::c_int) as *mut ::core::ffi::c_void;
pub const PR_SET_VMA: ::core::ffi::c_int = 0x53564d41 as ::core::ffi::c_int;
pub const PR_SET_VMA_ANON_NAME: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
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
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
static mut ZEND_GENERATOR_CURRENTLY_RUNNING: uint8_t = 0x1 as uint8_t;
pub const E_ERROR: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long;
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_long;
pub const E_PARSE: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_long;
pub const E_NOTICE: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_long;
pub const E_CORE_ERROR: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_long;
pub const E_CORE_WARNING: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_long;
pub const E_COMPILE_ERROR: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_long;
pub const E_COMPILE_WARNING: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_long;
pub const E_USER_ERROR: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_long;
pub const E_USER_WARNING: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_long;
pub const E_USER_NOTICE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 10 as ::core::ffi::c_long;
pub const E_RECOVERABLE_ERROR: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 12 as ::core::ffi::c_long;
pub const E_DEPRECATED: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 13 as ::core::ffi::c_long;
pub const E_USER_DEPRECATED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 14 as ::core::ffi::c_long;
pub const E_ALL: ::core::ffi::c_int = E_ERROR
    | E_WARNING
    | E_PARSE
    | E_NOTICE
    | E_CORE_ERROR
    | E_CORE_WARNING
    | E_COMPILE_ERROR
    | E_COMPILE_WARNING
    | E_USER_ERROR
    | E_USER_WARNING
    | E_USER_NOTICE
    | E_RECOVERABLE_ERROR
    | E_DEPRECATED
    | E_USER_DEPRECATED;
pub const ZEND_MM_CHUNK_SIZE: size_t =
    (2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int =
    4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t =
    ZEND_MM_CHUNK_SIZE.wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
pub const MAP_STACK: ::core::ffi::c_int = 0x20000 as ::core::ffi::c_int;
pub const PROT_READ: ::core::ffi::c_int = 0x1 as ::core::ffi::c_int;
pub const PROT_WRITE: ::core::ffi::c_int = 0x2 as ::core::ffi::c_int;
pub const PROT_NONE: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const MAP_PRIVATE: ::core::ffi::c_int = 0x2 as ::core::ffi::c_int;
pub const MAP_ANONYMOUS: ::core::ffi::c_int = 0x20 as ::core::ffi::c_int;
pub const MADV_NOHUGEPAGE: ::core::ffi::c_int = 15 as ::core::ffi::c_int;
static mut arginfo_class_Fiber___construct: [zend_internal_arg_info; 2] =
    [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            type_mask: 0,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }; 2];
static mut arginfo_class_Fiber_start: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_class_Fiber_resume: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_class_Fiber_throw: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_class_Fiber_isStarted: [zend_internal_arg_info; 1] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 1];
static mut arginfo_class_Fiber_getReturn: [zend_internal_arg_info; 1] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 1];
static mut arginfo_class_Fiber_getCurrent: [zend_internal_arg_info; 1] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 1];
static mut arginfo_class_FiberError___construct: [zend_internal_arg_info; 1] =
    [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            type_mask: 0,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }; 1];
static mut class_Fiber_methods: [zend_function_entry; 12] = [_zend_function_entry {
    fname: ::core::ptr::null::<::core::ffi::c_char>(),
    handler: None,
    arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
    num_args: 0,
    flags: 0,
    frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
    doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
}; 12];
static mut class_FiberError_methods: [zend_function_entry; 2] = [_zend_function_entry {
    fname: ::core::ptr::null::<::core::ffi::c_char>(),
    handler: None,
    arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
    num_args: 0,
    flags: 0,
    frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
    doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
unsafe extern "C" fn register_class_Fiber() -> *mut zend_class_entry {
    let mut ce: zend_class_entry = _zend_class_entry {
        type_0: 0,
        name: ::core::ptr::null_mut::<zend_string>(),
        c2rust_unnamed: C2RustUnnamed_13 {
            parent: ::core::ptr::null_mut::<zend_class_entry>(),
        },
        refcount: 0,
        ce_flags: 0,
        default_properties_count: 0,
        default_static_members_count: 0,
        default_properties_table: ::core::ptr::null_mut::<zval>(),
        default_static_members_table: ::core::ptr::null_mut::<zval>(),
        static_members_table__ptr: ::core::ptr::null_mut::<zval>(),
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
        properties_info: _zend_array {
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
        constants_table: _zend_array {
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
        mutable_data__ptr: ::core::ptr::null_mut::<zend_class_mutable_data>(),
        inheritance_cache: ::core::ptr::null_mut::<zend_inheritance_cache_entry>(),
        properties_info_table: ::core::ptr::null_mut::<*mut _zend_property_info>(),
        constructor: ::core::ptr::null_mut::<zend_function>(),
        destructor: ::core::ptr::null_mut::<zend_function>(),
        clone: ::core::ptr::null_mut::<zend_function>(),
        __get: ::core::ptr::null_mut::<zend_function>(),
        __set: ::core::ptr::null_mut::<zend_function>(),
        __unset: ::core::ptr::null_mut::<zend_function>(),
        __isset: ::core::ptr::null_mut::<zend_function>(),
        __call: ::core::ptr::null_mut::<zend_function>(),
        __callstatic: ::core::ptr::null_mut::<zend_function>(),
        __tostring: ::core::ptr::null_mut::<zend_function>(),
        __debugInfo: ::core::ptr::null_mut::<zend_function>(),
        __serialize: ::core::ptr::null_mut::<zend_function>(),
        __unserialize: ::core::ptr::null_mut::<zend_function>(),
        default_object_handlers: ::core::ptr::null::<zend_object_handlers>(),
        iterator_funcs_ptr: ::core::ptr::null_mut::<zend_class_iterator_funcs>(),
        arrayaccess_funcs_ptr: ::core::ptr::null_mut::<zend_class_arrayaccess_funcs>(),
        c2rust_unnamed_0: C2RustUnnamed_12 {
            create_object: None,
        },
        get_iterator: None,
        get_static_method: None,
        serialize: None,
        unserialize: None,
        num_interfaces: 0,
        num_traits: 0,
        num_hooked_props: 0,
        num_hooked_prop_variance_checks: 0,
        c2rust_unnamed_1: C2RustUnnamed_11 {
            interfaces: ::core::ptr::null_mut::<*mut zend_class_entry>(),
        },
        trait_names: ::core::ptr::null_mut::<zend_class_name>(),
        trait_aliases: ::core::ptr::null_mut::<*mut zend_trait_alias>(),
        trait_precedences: ::core::ptr::null_mut::<*mut zend_trait_precedence>(),
        attributes: ::core::ptr::null_mut::<HashTable>(),
        enum_backing_type: 0,
        backed_enum_table: ::core::ptr::null_mut::<HashTable>(),
        doc_comment: ::core::ptr::null_mut::<zend_string>(),
        info: C2RustUnnamed_8 {
            user: C2RustUnnamed_10 {
                filename: ::core::ptr::null_mut::<zend_string>(),
                line_start: 0,
                line_end: 0,
            },
        },
    };
    let mut class_entry: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
    memset(
        &raw mut ce as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<zend_class_entry>() as size_t,
    );
    ce.name = zend_string_init_interned.expect("non-null function pointer")(
        b"Fiber\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"Fiber\0" as *const u8 as *const ::core::ffi::c_char),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    ce.default_object_handlers = &raw const std_object_handlers;
    ce.info.internal.builtin_functions =
        &raw const class_Fiber_methods as *const zend_function_entry as *const _zend_function_entry;
    class_entry = zend_register_internal_class_with_flags(
        &raw mut ce,
        ::core::ptr::null_mut::<zend_class_entry>(),
        (ZEND_ACC_FINAL | ZEND_ACC_NO_DYNAMIC_PROPERTIES | ZEND_ACC_NOT_SERIALIZABLE) as uint32_t,
    );
    return class_entry;
}
unsafe extern "C" fn register_class_FiberError(
    mut class_entry_Error: *mut zend_class_entry,
) -> *mut zend_class_entry {
    let mut ce: zend_class_entry = _zend_class_entry {
        type_0: 0,
        name: ::core::ptr::null_mut::<zend_string>(),
        c2rust_unnamed: C2RustUnnamed_13 {
            parent: ::core::ptr::null_mut::<zend_class_entry>(),
        },
        refcount: 0,
        ce_flags: 0,
        default_properties_count: 0,
        default_static_members_count: 0,
        default_properties_table: ::core::ptr::null_mut::<zval>(),
        default_static_members_table: ::core::ptr::null_mut::<zval>(),
        static_members_table__ptr: ::core::ptr::null_mut::<zval>(),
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
        properties_info: _zend_array {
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
        constants_table: _zend_array {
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
        mutable_data__ptr: ::core::ptr::null_mut::<zend_class_mutable_data>(),
        inheritance_cache: ::core::ptr::null_mut::<zend_inheritance_cache_entry>(),
        properties_info_table: ::core::ptr::null_mut::<*mut _zend_property_info>(),
        constructor: ::core::ptr::null_mut::<zend_function>(),
        destructor: ::core::ptr::null_mut::<zend_function>(),
        clone: ::core::ptr::null_mut::<zend_function>(),
        __get: ::core::ptr::null_mut::<zend_function>(),
        __set: ::core::ptr::null_mut::<zend_function>(),
        __unset: ::core::ptr::null_mut::<zend_function>(),
        __isset: ::core::ptr::null_mut::<zend_function>(),
        __call: ::core::ptr::null_mut::<zend_function>(),
        __callstatic: ::core::ptr::null_mut::<zend_function>(),
        __tostring: ::core::ptr::null_mut::<zend_function>(),
        __debugInfo: ::core::ptr::null_mut::<zend_function>(),
        __serialize: ::core::ptr::null_mut::<zend_function>(),
        __unserialize: ::core::ptr::null_mut::<zend_function>(),
        default_object_handlers: ::core::ptr::null::<zend_object_handlers>(),
        iterator_funcs_ptr: ::core::ptr::null_mut::<zend_class_iterator_funcs>(),
        arrayaccess_funcs_ptr: ::core::ptr::null_mut::<zend_class_arrayaccess_funcs>(),
        c2rust_unnamed_0: C2RustUnnamed_12 {
            create_object: None,
        },
        get_iterator: None,
        get_static_method: None,
        serialize: None,
        unserialize: None,
        num_interfaces: 0,
        num_traits: 0,
        num_hooked_props: 0,
        num_hooked_prop_variance_checks: 0,
        c2rust_unnamed_1: C2RustUnnamed_11 {
            interfaces: ::core::ptr::null_mut::<*mut zend_class_entry>(),
        },
        trait_names: ::core::ptr::null_mut::<zend_class_name>(),
        trait_aliases: ::core::ptr::null_mut::<*mut zend_trait_alias>(),
        trait_precedences: ::core::ptr::null_mut::<*mut zend_trait_precedence>(),
        attributes: ::core::ptr::null_mut::<HashTable>(),
        enum_backing_type: 0,
        backed_enum_table: ::core::ptr::null_mut::<HashTable>(),
        doc_comment: ::core::ptr::null_mut::<zend_string>(),
        info: C2RustUnnamed_8 {
            user: C2RustUnnamed_10 {
                filename: ::core::ptr::null_mut::<zend_string>(),
                line_start: 0,
                line_end: 0,
            },
        },
    };
    let mut class_entry: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
    memset(
        &raw mut ce as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<zend_class_entry>() as size_t,
    );
    ce.name = zend_string_init_interned.expect("non-null function pointer")(
        b"FiberError\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"FiberError\0" as *const u8 as *const ::core::ffi::c_char),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    ce.default_object_handlers = &raw const std_object_handlers;
    ce.info.internal.builtin_functions = &raw const class_FiberError_methods
        as *const zend_function_entry
        as *const _zend_function_entry;
    class_entry = zend_register_internal_class_with_flags(
        &raw mut ce,
        class_entry_Error,
        ZEND_ACC_FINAL as uint32_t,
    );
    return class_entry;
}
unsafe extern "C" fn run_static_initializers() {
    class_FiberError_methods = [
        _zend_function_entry {
            fname: b"__construct\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_FiberError___construct
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_FiberError___construct
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: ::core::ptr::null::<::core::ffi::c_char>(),
            handler: None,
            arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
            num_args: 0 as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_class_FiberError___construct = [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: NULL,
            type_mask: ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                | (if 0 as ::core::ffi::c_int != 0 {
                    (1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                } else {
                    0 as ::core::ffi::c_int
                })
                | (if 0 as ::core::ffi::c_int != 0 {
                    (1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                } else {
                    0 as ::core::ffi::c_int
                })) as uint32_t,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }];
    class_Fiber_methods = [
        _zend_function_entry {
            fname: b"__construct\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Fiber___construct
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_Fiber___construct as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"start\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Fiber_start as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_Fiber_start as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"resume\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Fiber_resume as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_Fiber_resume as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"throw\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Fiber_throw as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_Fiber_throw as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"isStarted\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Fiber_isStarted
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_Fiber_isStarted as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"isSuspended\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Fiber_isSuspended
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_Fiber_isStarted as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"isRunning\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Fiber_isRunning
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_Fiber_isStarted as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"isTerminated\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Fiber_isTerminated
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_Fiber_isStarted as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"getReturn\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Fiber_getReturn
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_Fiber_getReturn as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"getCurrent\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Fiber_getCurrent
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_Fiber_getCurrent as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
                as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"suspend\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Fiber_suspend as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_Fiber_resume as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
                as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: ::core::ptr::null::<::core::ffi::c_char>(),
            handler: None,
            arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
            num_args: 0 as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_class_Fiber_resume = [
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: zend_type {
                ptr: NULL,
                type_mask: (if 16 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 16 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 16 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 16 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                }) | (if 0 as ::core::ffi::c_int != 0 {
                    0x2 as uint32_t
                } else {
                    0 as uint32_t
                }) | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"value\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL,
                type_mask: (if 16 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 16 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 16 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 16 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                }) | (if 0 as ::core::ffi::c_int != 0 {
                    0x2 as uint32_t
                } else {
                    0 as uint32_t
                }) | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: b"null\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_class_Fiber_getCurrent = [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: b"Fiber\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_void,
            type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                | (if 1 as ::core::ffi::c_int != 0 {
                    _ZEND_TYPE_NULLABLE_BIT as uint32_t
                } else {
                    0 as uint32_t
                })
                | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }];
    arginfo_class_Fiber_getReturn = [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: NULL,
            type_mask: (if 16 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                    as uint32_t
            } else {
                (if 16 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                    (1 as uint32_t) << 21 as ::core::ffi::c_int
                } else {
                    (if 16 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                        (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                    } else {
                        (1 as ::core::ffi::c_int) << 16 as ::core::ffi::c_int
                    }) as uint32_t
                })
            }) | (if 0 as ::core::ffi::c_int != 0 {
                0x2 as uint32_t
            } else {
                0 as uint32_t
            }) | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                | (if 0 as ::core::ffi::c_int != 0 {
                    (1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                } else {
                    0 as ::core::ffi::c_int
                })
                | (if 0 as ::core::ffi::c_int != 0 {
                    (1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                } else {
                    0 as ::core::ffi::c_int
                })) as uint32_t,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }];
    arginfo_class_Fiber_isStarted = [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: NULL,
            type_mask: (if 18 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                    as uint32_t
            } else {
                (if 18 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                    (1 as uint32_t) << 21 as ::core::ffi::c_int
                } else {
                    (if 18 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                        (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                    } else {
                        (1 as ::core::ffi::c_int) << 18 as ::core::ffi::c_int
                    }) as uint32_t
                })
            }) | (if 0 as ::core::ffi::c_int != 0 {
                0x2 as uint32_t
            } else {
                0 as uint32_t
            }) | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                | (if 0 as ::core::ffi::c_int != 0 {
                    (1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                } else {
                    0 as ::core::ffi::c_int
                })
                | (if 0 as ::core::ffi::c_int != 0 {
                    (1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                } else {
                    0 as ::core::ffi::c_int
                })) as uint32_t,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }];
    arginfo_class_Fiber_throw = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL,
                type_mask: (if 16 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 16 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 16 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 16 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                }) | (if 0 as ::core::ffi::c_int != 0 {
                    0x2 as uint32_t
                } else {
                    0 as uint32_t
                }) | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"exception\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"Throwable\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        _ZEND_TYPE_NULLABLE_BIT as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_class_Fiber_start = [
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: zend_type {
                ptr: NULL,
                type_mask: (if 16 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 16 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 16 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 16 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                }) | (if 0 as ::core::ffi::c_int != 0 {
                    0x2 as uint32_t
                } else {
                    0 as uint32_t
                }) | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"args\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL,
                type_mask: (if 16 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 16 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 16 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 16 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                }) | (if 0 as ::core::ffi::c_int != 0 {
                    0x2 as uint32_t
                } else {
                    0 as uint32_t
                }) | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                    | (if 1 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_class_Fiber___construct = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL,
                type_mask: ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"callback\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL,
                type_mask: (if 12 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 12 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 12 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 12 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                }) | (if 0 as ::core::ffi::c_int != 0 {
                    0x2 as uint32_t
                } else {
                    0 as uint32_t
                }) | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
}
#[used]
#[cfg_attr(target_os = "linux", link_section = ".init_array")]
#[cfg_attr(target_os = "windows", link_section = ".CRT$XIB")]
#[cfg_attr(target_os = "macos", link_section = "__DATA,__mod_init_func")]
static INIT_ARRAY: [unsafe extern "C" fn(); 1] = [run_static_initializers];
