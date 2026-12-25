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
pub struct _zend_encoding {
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
pub struct _zend_fiber_stack {
    _private: [u8; 0],
}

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
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    static std_object_handlers: zend_object_handlers;
    fn zend_throw_error(
        exception_ce: *mut zend_class_entry,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn zend_register_internal_class_with_flags(
        class_entry: *mut zend_class_entry,
        parent_ce: *mut zend_class_entry,
        flags: uint32_t,
    ) -> *mut zend_class_entry;
    fn zend_class_implements(
        class_entry: *mut zend_class_entry,
        num_interfaces: ::core::ffi::c_int,
        ...
    );
    fn zend_wrong_parameters_none_error();
    fn zend_wrong_parameters_count_error(min_num_args: uint32_t, max_num_args: uint32_t);
    fn zend_wrong_parameter_error(
        error_code: ::core::ffi::c_int,
        num: uint32_t,
        name: *mut ::core::ffi::c_char,
        expected_type: zend_expected_type,
        arg: *mut zval,
    );
    fn zend_iterator_init(iter: *mut zend_object_iterator);
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    static mut zend_string_init_interned: zend_string_init_interned_func_t;
    fn zend_string_concat3(
        str1: *const ::core::ffi::c_char,
        str1_len: size_t,
        str2: *const ::core::ffi::c_char,
        str2_len: size_t,
        str3: *const ::core::ffi::c_char,
        str3_len: size_t,
    ) -> *mut zend_string;
    static mut zend_known_strings: *mut *mut zend_string;
    fn _zend_hash_init(
        ht: *mut HashTable,
        nSize: uint32_t,
        pDestructor: dtor_func_t,
        persistent: bool,
    );
    fn zend_hash_destroy(ht: *mut HashTable);
    fn zend_hash_update(ht: *mut HashTable, key: *mut zend_string, pData: *mut zval) -> *mut zval;
    fn zend_hash_index_add_new(ht: *mut HashTable, h: zend_ulong, pData: *mut zval) -> *mut zval;
    fn zend_hash_index_del(ht: *mut HashTable, h: zend_ulong) -> zend_result;
    fn _zend_new_array_0() -> *mut HashTable;
    fn _zend_new_array(size: uint32_t) -> *mut HashTable;
    fn zend_array_dup(source: *const HashTable) -> *mut HashTable;
    fn rc_dtor_func(p: *mut zend_refcounted);
    fn zval_ptr_dtor(zval_ptr: *mut zval);
    fn gc_possible_root(ref_0: *mut zend_refcounted);
    fn zend_get_gc_buffer_create() -> *mut zend_get_gc_buffer;
    fn zend_get_gc_buffer_grow(gc_buffer: *mut zend_get_gc_buffer);
    fn instanceof_function_slow(
        instance_ce: *const zend_class_entry,
        ce: *const zend_class_entry,
    ) -> bool;
    static mut compiler_globals: _zend_compiler_globals;
    static mut executor_globals: zend_executor_globals;
    static mut zend_execute_ex: Option<unsafe extern "C" fn(*mut zend_execute_data) -> ()>;
    fn zend_vm_stack_extend(size: size_t) -> *mut ::core::ffi::c_void;
    fn zend_free_extra_named_params(extra_named_params: *mut zend_array);
    fn zend_clean_and_cache_symbol_table(symbol_table: *mut zend_array);
    fn zend_free_compiled_variables(execute_data: *mut zend_execute_data);
    fn zend_cleanup_unfinished_execution(
        execute_data: *mut zend_execute_data,
        op_num: uint32_t,
        catch_op_num: uint32_t,
    );
    fn zend_unfinished_execution_gc_ex(
        execute_data: *mut zend_execute_data,
        call: *mut zend_execute_data,
        gc_buffer: *mut zend_get_gc_buffer,
        suspended_by_yield: bool,
    ) -> *mut HashTable;
    fn zend_objects_store_del(object: *mut zend_object);
    fn zend_object_std_init(object: *mut zend_object, ce: *mut zend_class_entry);
    fn zend_object_std_dtor(object: *mut zend_object);
    static mut zend_ce_iterator: *mut zend_class_entry;
    static mut zend_ce_throwable: *mut zend_class_entry;
    static mut zend_ce_exception: *mut zend_class_entry;
    fn zend_exception_set_previous(exception: *mut zend_object, add_previous: *mut zend_object);
    fn zend_throw_exception_internal(exception: *mut zend_object);
    fn zend_throw_exception(
        exception_ce: *mut zend_class_entry,
        message: *const ::core::ffi::c_char,
        code: zend_long,
    ) -> *mut zend_object;
    fn zend_throw_exception_object(exception: *mut zval);
    static mut zend_observer_fcall_op_array_extension: ::core::ffi::c_int;
    fn zend_observer_generator_resume(execute_data: *mut zend_execute_data);
    fn zend_observer_fcall_end_prechecked(
        execute_data: *mut zend_execute_data,
        return_value: *mut zval,
    );
}
pub type size_t = usize;
pub type __uint8_t = u8;
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __uint64_t = u64;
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
pub type zend_string_init_interned_func_t =
    Option<unsafe extern "C" fn(*const ::core::ffi::c_char, size_t, bool) -> *mut zend_string>;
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
pub const ZEND_STR_UNKNOWN_CAPITALIZED: _zend_known_string_id = 10;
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
pub type zend_ini_entry = _zend_ini_entry;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_generator_node {
    pub parent: *mut zend_generator,
    pub children: uint32_t,
    pub child: C2RustUnnamed_16,
    pub ptr: C2RustUnnamed_15,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_15 {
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
pub union C2RustUnnamed_16 {
    pub ht: *mut HashTable,
    pub single: *mut zend_generator,
}
pub const _ZEND_TYPE_NULLABLE_BIT: ::core::ffi::c_uint = 0x2 as ::core::ffi::c_uint;
pub const IS_UNDEF: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_FALSE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const IS_TRUE: ::core::ffi::c_int = 3;
pub const IS_LONG: ::core::ffi::c_int = 4;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const IS_OBJECT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const IS_PTR: ::core::ffi::c_int = 13 as ::core::ffi::c_int;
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
pub const GC_IMMUTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
pub const IS_TYPE_REFCOUNTED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const IS_TYPE_COLLECTABLE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const IS_INTERNED_STRING_EX: ::core::ffi::c_int = IS_STRING;
pub const IS_STRING_EX: ::core::ffi::c_int = IS_STRING | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT;
pub const IS_ARRAY_EX: ::core::ffi::c_int =
    IS_ARRAY | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT | IS_TYPE_COLLECTABLE << Z_TYPE_FLAGS_SHIFT;
pub const IS_OBJECT_EX: ::core::ffi::c_int = IS_OBJECT
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT
    | IS_TYPE_COLLECTABLE << Z_TYPE_FLAGS_SHIFT;
pub const IS_STR_INTERNED: ::core::ffi::c_int = GC_IMMUTABLE;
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
pub const ZEND_ACC_RETURN_REFERENCE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 12 as ::core::ffi::c_int;
pub const ZEND_ACC_CLOSURE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int;
pub const ZEND_CALL_ALLOCATED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 18 as ::core::ffi::c_int;
pub const ZEND_CALL_HAS_SYMBOL_TABLE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 20 as ::core::ffi::c_int;
pub const ZEND_CALL_RELEASE_THIS: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int;
pub const ZEND_CALL_HAS_EXTRA_NAMED_PARAMS: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 27 as ::core::ffi::c_int;
pub const ZEND_CALL_FRAME_SLOT: ::core::ffi::c_int =
    (::core::mem::size_of::<zend_execute_data>() as usize)
        .wrapping_add(::core::mem::size_of::<zval>() as usize)
        .wrapping_sub(1 as usize)
        .wrapping_div(::core::mem::size_of::<zval>() as usize) as ::core::ffi::c_int;
pub const IS_TMP_VAR: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const IS_VAR: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
pub const ZEND_INTERNAL_FUNCTION: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_HANDLE_EXCEPTION: ::core::ffi::c_int = 149 as ::core::ffi::c_int;
pub const ZEND_YIELD_FROM: ::core::ffi::c_int = 166 as ::core::ffi::c_int;
pub const ZEND_PARSE_PARAMS_QUIET: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const ZPP_ERROR_OK: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZPP_ERROR_FAILURE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZPP_ERROR_WRONG_CLASS: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const ZPP_ERROR_WRONG_CLASS_OR_NULL: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const ZPP_ERROR_WRONG_ARG: ::core::ffi::c_int = 9 as ::core::ffi::c_int;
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
unsafe extern "C" fn zend_hash_index_add_new_ptr(
    mut ht: *mut HashTable,
    mut h: zend_ulong,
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
    zv = zend_hash_index_add_new(ht, h, &raw mut tmp);
    return if crate::zend_type_core::ptr_is_present(zv.is_null()) { (*zv).value.ptr } else { NULL };
}
#[inline(always)]
unsafe extern "C" fn i_zval_ptr_dtor(mut zval_ptr: *mut zval) {
    if crate::zend_type_core::value_is_nonzero((*zval_ptr).u1.v.type_flags as ::core::ffi::c_int) {
        let mut ref_0: *mut zend_refcounted = (*zval_ptr).value.counted;
        if zend_gc_delref(&raw mut (*ref_0).gc) == 0 {
            rc_dtor_func(ref_0);
        } else {
            gc_check_possible_root(ref_0);
        }
    }
}
#[inline(always)]
unsafe extern "C" fn gc_check_possible_root(mut ref_0: *mut zend_refcounted) {
    if ((*ref_0).gc.u.type_info
        == (10 as ::core::ffi::c_int
            | ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int)
            as uint32_t) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        let mut zv: *mut zval = &raw mut (*(ref_0 as *mut zend_reference)).val;
        if !(crate::zend_type_core::flags_any_set((*zv).u1.v.type_flags as ::core::ffi::c_int, IS_TYPE_COLLECTABLE))
        {
            return;
        }
        ref_0 = (*zv).value.counted;
    }
    if ((*ref_0).gc.u.type_info
        & (0xfffffc00 as uint32_t
            | (((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int)
                as uint32_t)
        == 0 as uint32_t) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        gc_possible_root(ref_0);
    }
}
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
#[inline(always)]
unsafe extern "C" fn zend_vm_init_call_frame(
    mut call: *mut zend_execute_data,
    mut call_info: uint32_t,
    mut func: *mut zend_function,
    mut num_args: uint32_t,
    mut object_or_called_scope: *mut ::core::ffi::c_void,
) {
    (*call).func = func;
    (*call).This.value.ptr = object_or_called_scope;
    (*call).This.u1.type_info = call_info;
    (*call).This.u2.num_args = num_args;
}
#[inline(always)]
unsafe extern "C" fn zend_vm_stack_push_call_frame_ex(
    mut used_stack: uint32_t,
    mut call_info: uint32_t,
    mut func: *mut zend_function,
    mut num_args: uint32_t,
    mut object_or_called_scope: *mut ::core::ffi::c_void,
) -> *mut zend_execute_data {
    let mut call: *mut zend_execute_data = executor_globals.vm_stack_top as *mut zend_execute_data;
    if (used_stack as size_t
        > (executor_globals.vm_stack_end as *mut ::core::ffi::c_char)
            .offset_from(call as *mut ::core::ffi::c_char) as ::core::ffi::c_long
            as size_t) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        call = zend_vm_stack_extend(used_stack as size_t) as *mut zend_execute_data;
        zend_vm_init_call_frame(
            call,
            call_info | ZEND_CALL_ALLOCATED as uint32_t,
            func,
            num_args,
            object_or_called_scope,
        );
        return call;
    } else {
        executor_globals.vm_stack_top =
            (call as *mut ::core::ffi::c_char).offset(used_stack as isize) as *mut zval;
        zend_vm_init_call_frame(call, call_info, func, num_args, object_or_called_scope);
        return call;
    };
}
#[inline(always)]
unsafe extern "C" fn zend_vm_calc_used_stack(
    mut num_args: uint32_t,
    mut func: *mut zend_function,
) -> uint32_t {
    let mut used_stack: uint32_t = (ZEND_CALL_FRAME_SLOT as uint32_t)
        .wrapping_add(num_args)
        .wrapping_add((*func).common.T);
    if (crate::zend_type_core::value_is_not_one((*func).type_0 as ::core::ffi::c_int)) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        used_stack = used_stack.wrapping_add(((*func).op_array.last_var as uint32_t).wrapping_sub(
            (if (*func).op_array.num_args < num_args {
                (*func).op_array.num_args
            } else {
                num_args
            }),
        ));
    }
    return (used_stack as usize).wrapping_mul(::core::mem::size_of::<zval>() as usize) as uint32_t;
}
#[inline(always)]
unsafe extern "C" fn zend_vm_stack_push_call_frame(
    mut call_info: uint32_t,
    mut func: *mut zend_function,
    mut num_args: uint32_t,
    mut object_or_called_scope: *mut ::core::ffi::c_void,
) -> *mut zend_execute_data {
    let mut used_stack: uint32_t = zend_vm_calc_used_stack(num_args, func);
    return zend_vm_stack_push_call_frame_ex(
        used_stack,
        call_info,
        func,
        num_args,
        object_or_called_scope,
    );
}
#[inline(always)]
unsafe extern "C" fn zend_vm_stack_free_extra_args_ex(
    mut call_info: uint32_t,
    mut call: *mut zend_execute_data,
) {
    if (call_info & ((1 as ::core::ffi::c_int) << 19 as ::core::ffi::c_int) as uint32_t != 0)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        let mut count: uint32_t = (*call)
            .This
            .u2
            .num_args
            .wrapping_sub((*(*call).func).op_array.num_args);
        let mut p: *mut zval = (call as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT
                + ((*(*call).func).op_array.last_var as uint32_t)
                    .wrapping_add((*(*call).func).op_array.T)
                    as ::core::ffi::c_int) as isize,
        );
        loop {
            i_zval_ptr_dtor(p as *mut zval);
            p = p.offset(1);
            count = count.wrapping_sub(1);
            if !(crate::zend_type_core::value_is_nonzero(count)) {
                break;
            }
        }
    }
}
#[inline(always)]
unsafe extern "C" fn zend_vm_stack_free_extra_args(mut call: *mut zend_execute_data) {
    zend_vm_stack_free_extra_args_ex((*call).This.u1.type_info, call);
}
#[inline(always)]
unsafe extern "C" fn zend_vm_stack_free_call_frame_ex(
    mut call_info: uint32_t,
    mut call: *mut zend_execute_data,
) {
    if (call_info & ((1 as ::core::ffi::c_int) << 18 as ::core::ffi::c_int) as uint32_t != 0)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        let mut p: zend_vm_stack = executor_globals.vm_stack;
        let mut prev: zend_vm_stack = (*p).prev;
        executor_globals.vm_stack_top = (*prev).top;
        executor_globals.vm_stack_end = (*prev).end;
        executor_globals.vm_stack = prev;
        _efree(p as *mut ::core::ffi::c_void);
    } else {
        executor_globals.vm_stack_top = call as *mut zval;
    };
}
#[inline(always)]
unsafe extern "C" fn zend_vm_stack_free_call_frame(mut call: *mut zend_execute_data) {
    zend_vm_stack_free_call_frame_ex((*call).This.u1.type_info, call);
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
#[inline(always)]
unsafe extern "C" fn zend_rethrow_exception(mut execute_data: *mut zend_execute_data) {
    if (*(*execute_data).opline).opcode as ::core::ffi::c_int != ZEND_HANDLE_EXCEPTION {
        executor_globals.opline_before_exception = (*execute_data).opline;
        (*execute_data).opline = &raw mut executor_globals.exception_op as *mut zend_op;
    }
}
#[no_mangle]
pub static mut zend_ce_generator: *mut zend_class_entry =
    ::core::ptr::null::<zend_class_entry>() as *mut zend_class_entry;
#[no_mangle]
pub static mut zend_ce_ClosedGeneratorException: *mut zend_class_entry =
    ::core::ptr::null::<zend_class_entry>() as *mut zend_class_entry;
static mut zend_generator_handlers: zend_object_handlers = _zend_object_handlers {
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
#[no_mangle]
pub unsafe extern "C" fn zend_generator_restore_call_stack(mut generator: *mut zend_generator) {
    let mut call: *mut zend_execute_data = ::core::ptr::null_mut::<zend_execute_data>();
    let mut new_call: *mut zend_execute_data = ::core::ptr::null_mut::<zend_execute_data>();
    let mut prev_call: *mut zend_execute_data = ::core::ptr::null_mut::<zend_execute_data>();
    call = (*generator).frozen_call_stack;
    loop {
        new_call = zend_vm_stack_push_call_frame(
            (*call).This.u1.type_info & !ZEND_CALL_ALLOCATED as uint32_t,
            (*call).func,
            (*call).This.u2.num_args,
            (*call).This.value.ptr,
        );
        memcpy(
            (new_call as *mut zval).offset(ZEND_CALL_FRAME_SLOT as isize)
                as *mut ::core::ffi::c_void,
            (call as *mut zval).offset(ZEND_CALL_FRAME_SLOT as isize) as *const ::core::ffi::c_void,
            ((*call).This.u2.num_args as size_t)
                .wrapping_mul(::core::mem::size_of::<zval>() as size_t),
        );
        (*new_call).extra_named_params = (*call).extra_named_params;
        (*new_call).prev_execute_data = prev_call;
        prev_call = new_call;
        call = (*call).prev_execute_data;
        if crate::zend_type_core::ptr_is_absent(call.is_null()) {
            break;
        }
    }
    (*(*generator).execute_data).call = prev_call;
    _efree((*generator).frozen_call_stack as *mut ::core::ffi::c_void);
    (*generator).frozen_call_stack = ::core::ptr::null_mut::<zend_execute_data>();
}
#[no_mangle]
pub unsafe extern "C" fn zend_generator_freeze_call_stack(
    mut execute_data: *mut zend_execute_data,
) -> *mut zend_execute_data {
    let mut used_stack: size_t = 0;
    let mut call: *mut zend_execute_data = ::core::ptr::null_mut::<zend_execute_data>();
    let mut new_call: *mut zend_execute_data = ::core::ptr::null_mut::<zend_execute_data>();
    let mut prev_call: *mut zend_execute_data = ::core::ptr::null_mut::<zend_execute_data>();
    let mut stack: *mut zval = ::core::ptr::null_mut::<zval>();
    used_stack = 0 as size_t;
    call = (*execute_data).call;
    loop {
        used_stack = used_stack.wrapping_add(
            (ZEND_CALL_FRAME_SLOT as uint32_t).wrapping_add((*call).This.u2.num_args) as size_t,
        );
        call = (*call).prev_execute_data;
        if crate::zend_type_core::ptr_is_absent(call.is_null()) {
            break;
        }
    }
    stack = (if 0 != 0 {
        if used_stack.wrapping_mul(::core::mem::size_of::<zval>() as size_t) <= 8 as size_t {
            _emalloc_8()
        } else if used_stack.wrapping_mul(::core::mem::size_of::<zval>() as size_t) <= 16 as size_t
        {
            _emalloc_16()
        } else if used_stack.wrapping_mul(::core::mem::size_of::<zval>() as size_t) <= 24 as size_t
        {
            _emalloc_24()
        } else if used_stack.wrapping_mul(::core::mem::size_of::<zval>() as size_t) <= 32 as size_t
        {
            _emalloc_32()
        } else if used_stack.wrapping_mul(::core::mem::size_of::<zval>() as size_t) <= 40 as size_t
        {
            _emalloc_40()
        } else if used_stack.wrapping_mul(::core::mem::size_of::<zval>() as size_t) <= 48 as size_t
        {
            _emalloc_48()
        } else if used_stack.wrapping_mul(::core::mem::size_of::<zval>() as size_t) <= 56 as size_t
        {
            _emalloc_56()
        } else if used_stack.wrapping_mul(::core::mem::size_of::<zval>() as size_t) <= 64 as size_t
        {
            _emalloc_64()
        } else if used_stack.wrapping_mul(::core::mem::size_of::<zval>() as size_t) <= 80 as size_t
        {
            _emalloc_80()
        } else if used_stack.wrapping_mul(::core::mem::size_of::<zval>() as size_t) <= 96 as size_t
        {
            _emalloc_96()
        } else if used_stack.wrapping_mul(::core::mem::size_of::<zval>() as size_t) <= 112 as size_t
        {
            _emalloc_112()
        } else if used_stack.wrapping_mul(::core::mem::size_of::<zval>() as size_t) <= 128 as size_t
        {
            _emalloc_128()
        } else if used_stack.wrapping_mul(::core::mem::size_of::<zval>() as size_t) <= 160 as size_t
        {
            _emalloc_160()
        } else if used_stack.wrapping_mul(::core::mem::size_of::<zval>() as size_t) <= 192 as size_t
        {
            _emalloc_192()
        } else if used_stack.wrapping_mul(::core::mem::size_of::<zval>() as size_t) <= 224 as size_t
        {
            _emalloc_224()
        } else if used_stack.wrapping_mul(::core::mem::size_of::<zval>() as size_t) <= 256 as size_t
        {
            _emalloc_256()
        } else if used_stack.wrapping_mul(::core::mem::size_of::<zval>() as size_t) <= 320 as size_t
        {
            _emalloc_320()
        } else if used_stack.wrapping_mul(::core::mem::size_of::<zval>() as size_t) <= 384 as size_t
        {
            _emalloc_384()
        } else if used_stack.wrapping_mul(::core::mem::size_of::<zval>() as size_t) <= 448 as size_t
        {
            _emalloc_448()
        } else if used_stack.wrapping_mul(::core::mem::size_of::<zval>() as size_t) <= 512 as size_t
        {
            _emalloc_512()
        } else if used_stack.wrapping_mul(::core::mem::size_of::<zval>() as size_t) <= 640 as size_t
        {
            _emalloc_640()
        } else if used_stack.wrapping_mul(::core::mem::size_of::<zval>() as size_t) <= 768 as size_t
        {
            _emalloc_768()
        } else if used_stack.wrapping_mul(::core::mem::size_of::<zval>() as size_t) <= 896 as size_t
        {
            _emalloc_896()
        } else if used_stack.wrapping_mul(::core::mem::size_of::<zval>() as size_t)
            <= 1024 as size_t
        {
            _emalloc_1024()
        } else if used_stack.wrapping_mul(::core::mem::size_of::<zval>() as size_t)
            <= 1280 as size_t
        {
            _emalloc_1280()
        } else if used_stack.wrapping_mul(::core::mem::size_of::<zval>() as size_t)
            <= 1536 as size_t
        {
            _emalloc_1536()
        } else if used_stack.wrapping_mul(::core::mem::size_of::<zval>() as size_t)
            <= 1792 as size_t
        {
            _emalloc_1792()
        } else if used_stack.wrapping_mul(::core::mem::size_of::<zval>() as size_t)
            <= 2048 as size_t
        {
            _emalloc_2048()
        } else if used_stack.wrapping_mul(::core::mem::size_of::<zval>() as size_t)
            <= 2560 as size_t
        {
            _emalloc_2560()
        } else if used_stack.wrapping_mul(::core::mem::size_of::<zval>() as size_t)
            <= 3072 as size_t
        {
            _emalloc_3072()
        } else if used_stack.wrapping_mul(::core::mem::size_of::<zval>() as size_t)
            <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(used_stack.wrapping_mul(::core::mem::size_of::<zval>() as size_t))
        } else {
            _emalloc_huge(used_stack.wrapping_mul(::core::mem::size_of::<zval>() as size_t))
        }
    } else {
        _emalloc(used_stack.wrapping_mul(::core::mem::size_of::<zval>() as size_t))
    }) as *mut zval;
    call = (*execute_data).call;
    loop {
        let mut frame_size: size_t =
            (ZEND_CALL_FRAME_SLOT as uint32_t).wrapping_add((*call).This.u2.num_args) as size_t;
        new_call = stack
            .offset(used_stack as isize)
            .offset(-(frame_size as isize)) as *mut zend_execute_data;
        memcpy(
            new_call as *mut ::core::ffi::c_void,
            call as *const ::core::ffi::c_void,
            frame_size.wrapping_mul(::core::mem::size_of::<zval>() as size_t),
        );
        used_stack = used_stack.wrapping_sub(frame_size);
        (*new_call).prev_execute_data = prev_call;
        prev_call = new_call;
        new_call = (*call).prev_execute_data;
        zend_vm_stack_free_call_frame(call);
        call = new_call;
        if crate::zend_type_core::ptr_is_absent(call.is_null()) {
            break;
        }
    }
    (*execute_data).call = ::core::ptr::null_mut::<zend_execute_data>();
    return prev_call;
}
unsafe extern "C" fn zend_generator_revert_call_stack(
    mut call: *mut zend_execute_data,
) -> *mut zend_execute_data {
    let mut prev: *mut zend_execute_data = ::core::ptr::null_mut::<zend_execute_data>();
    loop {
        let mut next: *mut zend_execute_data = (*call).prev_execute_data;
        (*call).prev_execute_data = prev;
        prev = call;
        call = next;
        if crate::zend_type_core::ptr_is_absent(call.is_null()) {
            break;
        }
    }
    return prev;
}
unsafe extern "C" fn zend_generator_cleanup_unfinished_execution(
    mut generator: *mut zend_generator,
    mut execute_data: *mut zend_execute_data,
    mut catch_op_num: uint32_t,
) {
    let mut op_array: *mut zend_op_array = &raw mut (*(*execute_data).func).op_array;
    if (*execute_data).opline != (*op_array).opcodes as *const zend_op {
        let mut op_num: uint32_t = (*execute_data).opline.offset_from((*op_array).opcodes)
            as ::core::ffi::c_long as uint32_t;
        if crate::zend_type_core::ptr_is_present((*generator).frozen_call_stack.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            let mut save_ex: *mut zend_execute_data = (*generator).execute_data;
            (*generator).execute_data = execute_data;
            zend_generator_restore_call_stack(generator);
            (*generator).execute_data = save_ex;
        }
        zend_cleanup_unfinished_execution(execute_data, op_num, catch_op_num);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_generator_close(
    mut generator: *mut zend_generator,
    mut finished_execution: bool,
) {
    if crate::zend_type_core::ptr_is_present((*generator).execute_data.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        let mut execute_data: *mut zend_execute_data = (*generator).execute_data;
        (*generator).execute_data = ::core::ptr::null_mut::<zend_execute_data>();
        if crate::zend_type_core::flags_any_set((*execute_data).This.u1.type_info, ZEND_CALL_HAS_SYMBOL_TABLE as uint32_t) {
            zend_clean_and_cache_symbol_table((*execute_data).symbol_table);
        }
        zend_free_compiled_variables(execute_data);
        if crate::zend_type_core::flags_any_set((*execute_data).This.u1.type_info, ZEND_CALL_HAS_EXTRA_NAMED_PARAMS as uint32_t) {
            zend_free_extra_named_params((*execute_data).extra_named_params);
        }
        if crate::zend_type_core::flags_any_set((*execute_data).This.u1.type_info, ZEND_CALL_RELEASE_THIS as uint32_t) {
            zend_object_release((*execute_data).This.value.obj as *mut zend_object);
        }
        if compiler_globals.unclean_shutdown as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            (*generator).execute_data = ::core::ptr::null_mut::<zend_execute_data>();
            return;
        }
        zend_vm_stack_free_extra_args(execute_data);
        if !finished_execution as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            zend_generator_cleanup_unfinished_execution(generator, execute_data, 0 as uint32_t);
        }
        _efree(execute_data as *mut ::core::ffi::c_void);
    }
}
unsafe extern "C" fn zend_generator_remove_child(
    mut node: *mut zend_generator_node,
    mut child: *mut zend_generator,
) {
    if crate::zend_type_core::value_is_one((*node).children) {
        (*node).child.single = ::core::ptr::null_mut::<zend_generator>();
    } else {
        let mut ht: *mut HashTable = (*node).child.ht;
        zend_hash_index_del(ht, child as zend_ulong);
        if (*node).children == 2 as uint32_t {
            let mut other_child: *mut zend_generator = ::core::ptr::null_mut::<zend_generator>();
            let mut __ht: *const HashTable = ht;
            let mut _count: uint32_t = (*__ht).nNumUsed;
            let mut _size: size_t = (::core::mem::size_of::<zval>() as size_t).wrapping_add(
                ((!(*__ht).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t).wrapping_mul(
                    (::core::mem::size_of::<Bucket>() as size_t)
                        .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                        .wrapping_div(HASH_FLAG_PACKED as size_t),
                ),
            );
            let mut _z: *mut zval = (*__ht).c2rust_unnamed.arPacked as *mut zval;
            while crate::zend_type_core::value_is_positive(_count) {
                if (crate::zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize) as *mut zval;
                    _count = _count.wrapping_sub(1);
                } else {
                    other_child = (*_z).value.ptr as *mut zend_generator;
                    (*node).child.single = other_child;
                    break;
                }
            }
            zend_hash_destroy(ht);
            _efree(ht as *mut ::core::ffi::c_void);
        }
    }
    (*node).children = (*node).children.wrapping_sub(1);
}
#[inline(always)]
unsafe extern "C" fn clear_link_to_leaf(mut generator: *mut zend_generator) -> *mut zend_generator {
    let mut leaf: *mut zend_generator = (*generator).node.ptr.leaf;
    if crate::zend_type_core::ptr_is_present(leaf.is_null()) {
        (*leaf).node.ptr.root = ::core::ptr::null_mut::<zend_generator>();
        (*generator).node.ptr.leaf = ::core::ptr::null_mut::<zend_generator>();
        return leaf;
    }
    return ::core::ptr::null_mut::<zend_generator>();
}
#[inline(always)]
unsafe extern "C" fn clear_link_to_root(mut generator: *mut zend_generator) {
    if crate::zend_type_core::ptr_is_present((*generator).node.ptr.root.is_null()) {
        (*(*generator).node.ptr.root).node.ptr.leaf = ::core::ptr::null_mut::<zend_generator>();
        (*generator).node.ptr.root = ::core::ptr::null_mut::<zend_generator>();
    }
}
#[inline]
unsafe extern "C" fn check_node_running_in_fiber(mut generator: *mut zend_generator) -> bool {
    if (crate::zend_type_core::flags_any_set((*generator).flags as ::core::ffi::c_int, ZEND_GENERATOR_IN_FIBER as ::core::ffi::c_int)) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        return true_0 != 0;
    }
    if (crate::zend_type_core::value_is_zero((*generator).node.children)) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        return false_0 != 0;
    }
    if crate::zend_type_core::value_is_one((*generator).node.children) {
        return check_node_running_in_fiber((*generator).node.child.single);
    }
    let mut child: *mut zend_generator = ::core::ptr::null_mut::<zend_generator>();
    let mut __ht: *const HashTable = (*generator).node.child.ht;
    let mut _count: uint32_t = (*__ht).nNumUsed;
    let mut _size: size_t = (::core::mem::size_of::<zval>() as size_t).wrapping_add(
        ((!(*__ht).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t).wrapping_mul(
            (::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                .wrapping_div(HASH_FLAG_PACKED as size_t),
        ),
    );
    let mut _z: *mut zval = (*__ht).c2rust_unnamed.arPacked as *mut zval;
    while crate::zend_type_core::value_is_positive(_count) {
        if !((crate::zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0)
        {
            child = (*_z).value.ptr as *mut zend_generator;
            if check_node_running_in_fiber(child) {
                return true_0 != 0;
            }
        }
        _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize) as *mut zval;
        _count = _count.wrapping_sub(1);
    }
    return false_0 != 0;
}
unsafe extern "C" fn zend_generator_dtor_storage(mut object: *mut zend_object) {
    let mut generator: *mut zend_generator = object as *mut zend_generator;
    let mut current_generator: *mut zend_generator = zend_generator_get_current(generator);
    let mut ex: *mut zend_execute_data = (*generator).execute_data;
    let mut op_num: uint32_t = 0;
    let mut try_catch_offset: uint32_t = 0;
    let mut i: ::core::ffi::c_int = 0;
    if crate::zend_type_core::flags_any_set((*current_generator).flags as ::core::ffi::c_int, ZEND_GENERATOR_IN_FIBER as ::core::ffi::c_int)
    {
        if check_node_running_in_fiber(generator) {
            (*generator).flags = ((*generator).flags as ::core::ffi::c_int
                | ZEND_GENERATOR_FORCED_CLOSE as ::core::ffi::c_int)
                as uint8_t;
            return;
        }
    }
    if (zval_get_type(&raw mut (*generator).values) as ::core::ffi::c_int
        != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        zval_ptr_dtor(&raw mut (*generator).values);
        (*generator).values.u1.type_info = IS_UNDEF as uint32_t;
    }
    let mut parent: *mut zend_generator = (*generator).node.parent;
    if crate::zend_type_core::ptr_is_present(parent.is_null()) {
        zend_generator_remove_child(&raw mut (*parent).node, generator);
        clear_link_to_root(generator);
        (*generator).node.parent = ::core::ptr::null_mut::<zend_generator>();
        zend_object_release(&raw mut (*parent).std);
    } else {
        clear_link_to_leaf(generator);
    }
    if crate::zend_type_core::ptr_is_absent(ex.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || ((*(*ex).func).op_array.fn_flags
            & ((1 as ::core::ffi::c_int) << 15 as ::core::ffi::c_int) as uint32_t
            == 0) as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        || crate::zend_type_core::value_is_nonzero(compiler_globals.unclean_shutdown as ::core::ffi::c_int)
    {
        zend_generator_close(generator, 0 as ::core::ffi::c_int != 0);
        return;
    }
    op_num =
        (*ex).opline.offset_from((*(*ex).func).op_array.opcodes) as ::core::ffi::c_long as uint32_t;
    try_catch_offset = -(1 as ::core::ffi::c_int) as uint32_t;
    i = 0 as ::core::ffi::c_int;
    while i < (*(*ex).func).op_array.last_try_catch {
        let mut try_catch: *mut zend_try_catch_element =
            (*(*ex).func).op_array.try_catch_array.offset(i as isize)
                as *mut zend_try_catch_element;
        if op_num < (*try_catch).try_op {
            break;
        }
        if op_num < (*try_catch).catch_op || op_num < (*try_catch).finally_end {
            try_catch_offset = i as uint32_t;
        }
        i += 1;
    }
    while try_catch_offset != -(1 as ::core::ffi::c_int) as uint32_t {
        let mut try_catch_0: *mut zend_try_catch_element = (*(*ex).func)
            .op_array
            .try_catch_array
            .offset(try_catch_offset as isize)
            as *mut zend_try_catch_element;
        if op_num < (*try_catch_0).finally_op {
            let mut fast_call: *mut zval = (ex as *mut ::core::ffi::c_char).offset(
                (*(*(*ex).func)
                    .op_array
                    .opcodes
                    .offset((*try_catch_0).finally_end as isize))
                .op1
                .var as ::core::ffi::c_int as isize,
            ) as *mut zval;
            zend_generator_cleanup_unfinished_execution(generator, ex, (*try_catch_0).finally_op);
            let mut old_exception: *mut zend_object = ::core::ptr::null_mut::<zend_object>();
            let mut old_opline_before_exception: *const zend_op = ::core::ptr::null::<zend_op>();
            if crate::zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
                if crate::zend_type_core::ptr_is_present(executor_globals.current_execute_data.is_null())
                    && crate::zend_type_core::ptr_is_present((*executor_globals.current_execute_data).opline.is_null())
                    && (*(*executor_globals.current_execute_data).opline).opcode
                        as ::core::ffi::c_int
                        == ZEND_HANDLE_EXCEPTION
                {
                    (*executor_globals.current_execute_data).opline =
                        executor_globals.opline_before_exception;
                    old_opline_before_exception = executor_globals.opline_before_exception;
                }
                old_exception = executor_globals.exception;
                executor_globals.exception = ::core::ptr::null_mut::<zend_object>();
            }
            (*fast_call).value.obj = ::core::ptr::null_mut::<zend_object>();
            (*fast_call).u2.opline_num = -(1 as ::core::ffi::c_int) as uint32_t;
            (*ex).opline = ((*(*ex).func)
                .op_array
                .opcodes
                .offset((*try_catch_0).finally_op as isize)
                as *mut zend_op)
                .offset(-(1 as ::core::ffi::c_int as isize));
            (*generator).flags = ((*generator).flags as ::core::ffi::c_int
                | ZEND_GENERATOR_FORCED_CLOSE as ::core::ffi::c_int)
                as uint8_t;
            zend_generator_resume(generator);
            if crate::zend_type_core::ptr_is_present(old_exception.is_null()) {
                if crate::zend_type_core::ptr_is_present(old_opline_before_exception.is_null()) {
                    (*executor_globals.current_execute_data).opline =
                        &raw mut executor_globals.exception_op as *mut zend_op;
                    executor_globals.opline_before_exception = old_opline_before_exception;
                }
                if crate::zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
                    zend_exception_set_previous(executor_globals.exception, old_exception);
                } else {
                    executor_globals.exception = old_exception;
                }
            }
            break;
        } else {
            if op_num < (*try_catch_0).finally_end {
                let mut fast_call_0: *mut zval = (ex as *mut ::core::ffi::c_char).offset(
                    (*(*(*ex).func)
                        .op_array
                        .opcodes
                        .offset((*try_catch_0).finally_end as isize))
                    .op1
                    .var as ::core::ffi::c_int as isize,
                ) as *mut zval;
                if (*fast_call_0).u2.opline_num != -(1 as ::core::ffi::c_int) as uint32_t {
                    let mut retval_op: *mut zend_op = (*(*ex).func)
                        .op_array
                        .opcodes
                        .offset((*fast_call_0).u2.opline_num as isize)
                        as *mut zend_op;
                    if (*retval_op).op2_type as ::core::ffi::c_int & (IS_TMP_VAR | IS_VAR) != 0 {
                        zval_ptr_dtor(
                            (ex as *mut ::core::ffi::c_char)
                                .offset((*retval_op).op2.var as ::core::ffi::c_int as isize)
                                as *mut zval,
                        );
                    }
                }
                if crate::zend_type_core::ptr_is_present((*fast_call_0).value.obj.is_null()) {
                    zend_object_release((*fast_call_0).value.obj as *mut zend_object);
                }
            }
            try_catch_offset = try_catch_offset.wrapping_sub(1);
        }
    }
    zend_generator_close(generator, 0 as ::core::ffi::c_int != 0);
}
unsafe extern "C" fn zend_generator_free_storage(mut object: *mut zend_object) {
    let mut generator: *mut zend_generator = object as *mut zend_generator;
    zend_generator_close(generator, 0 as ::core::ffi::c_int != 0);
    if crate::zend_type_core::ptr_is_present((*generator).func.is_null())
        && crate::zend_type_core::flags_any_set((*(*generator).func).common.fn_flags, ZEND_ACC_CLOSURE as uint32_t)
    {
        zend_object_release(
            ((*generator).func as *mut ::core::ffi::c_char)
                .offset(-(::core::mem::size_of::<zend_object>() as usize as isize))
                as *mut zend_object,
        );
    }
    zval_ptr_dtor(&raw mut (*generator).value);
    zval_ptr_dtor(&raw mut (*generator).key);
    if !(zval_get_type(&raw mut (*generator).retval) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        zval_ptr_dtor(&raw mut (*generator).retval);
    }
    if ((*generator).node.children > 1 as uint32_t) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        zend_hash_destroy((*generator).node.child.ht);
        _efree((*generator).node.child.ht as *mut ::core::ffi::c_void);
    }
    zend_object_std_dtor(&raw mut (*generator).std);
}
#[no_mangle]
pub unsafe extern "C" fn zend_generator_frame_gc(
    mut gc_buffer: *mut zend_get_gc_buffer,
    mut generator: *mut zend_generator,
) -> *mut HashTable {
    let mut execute_data: *mut zend_execute_data = (*generator).execute_data;
    let mut call: *mut zend_execute_data = ::core::ptr::null_mut::<zend_execute_data>();
    zend_get_gc_buffer_add_zval(gc_buffer, &raw mut (*generator).value);
    zend_get_gc_buffer_add_zval(gc_buffer, &raw mut (*generator).key);
    zend_get_gc_buffer_add_zval(gc_buffer, &raw mut (*generator).retval);
    zend_get_gc_buffer_add_zval(gc_buffer, &raw mut (*generator).values);
    if crate::zend_type_core::ptr_is_present((*generator).frozen_call_stack.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        call = zend_generator_revert_call_stack((*generator).frozen_call_stack);
    }
    let mut ht: *mut HashTable =
        zend_unfinished_execution_gc_ex(execute_data, call, gc_buffer, true_0 != 0);
    if crate::zend_type_core::ptr_is_present((*generator).frozen_call_stack.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_generator_revert_call_stack(call);
    }
    if crate::zend_type_core::ptr_is_present((*generator).node.parent.is_null()) {
        zend_get_gc_buffer_add_obj(gc_buffer, &raw mut (*(*generator).node.parent).std);
    }
    return ht;
}
unsafe extern "C" fn zend_generator_get_gc(
    mut object: *mut zend_object,
    mut table: *mut *mut zval,
    mut n: *mut ::core::ffi::c_int,
) -> *mut HashTable {
    let mut generator: *mut zend_generator = object as *mut zend_generator;
    let mut execute_data: *mut zend_execute_data = (*generator).execute_data;
    if crate::zend_type_core::ptr_is_absent(execute_data.is_null()) {
        if ((*(*generator).func).common.fn_flags
            & ((1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int) as uint32_t
            != 0) as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            let mut gc_buffer: *mut zend_get_gc_buffer = zend_get_gc_buffer_create();
            zend_get_gc_buffer_add_zval(gc_buffer, &raw mut (*generator).value);
            zend_get_gc_buffer_add_zval(gc_buffer, &raw mut (*generator).key);
            zend_get_gc_buffer_add_zval(gc_buffer, &raw mut (*generator).retval);
            zend_get_gc_buffer_add_obj(
                gc_buffer,
                ((*generator).func as *mut ::core::ffi::c_char)
                    .offset(-(::core::mem::size_of::<zend_object>() as usize as isize))
                    as *mut zend_object,
            );
            zend_get_gc_buffer_use(gc_buffer, table as *mut *mut zval, n);
        } else {
            *table = &raw mut (*generator).value;
            *n = 3 as ::core::ffi::c_int;
        }
        return ::core::ptr::null_mut::<HashTable>();
    }
    if crate::zend_type_core::flags_any_set((*generator).flags as ::core::ffi::c_int, ZEND_GENERATOR_CURRENTLY_RUNNING as ::core::ffi::c_int)
    {
        *table = ::core::ptr::null_mut::<zval>();
        *n = 0 as ::core::ffi::c_int;
        return ::core::ptr::null_mut::<HashTable>();
    }
    let mut gc_buffer_0: *mut zend_get_gc_buffer = zend_get_gc_buffer_create();
    let mut ht: *mut HashTable = zend_generator_frame_gc(gc_buffer_0, generator);
    zend_get_gc_buffer_use(gc_buffer_0, table as *mut *mut zval, n);
    return ht;
}
unsafe extern "C" fn zend_generator_create(
    mut class_type: *mut zend_class_entry,
) -> *mut zend_object {
    let mut generator: *mut zend_generator = (if 0 != 0 {
        if ::core::mem::size_of::<zend_generator>() as usize <= 8 as usize {
            _emalloc_8()
        } else if ::core::mem::size_of::<zend_generator>() as usize <= 16 as usize {
            _emalloc_16()
        } else if ::core::mem::size_of::<zend_generator>() as usize <= 24 as usize {
            _emalloc_24()
        } else if ::core::mem::size_of::<zend_generator>() as usize <= 32 as usize {
            _emalloc_32()
        } else if ::core::mem::size_of::<zend_generator>() as usize <= 40 as usize {
            _emalloc_40()
        } else if ::core::mem::size_of::<zend_generator>() as usize <= 48 as usize {
            _emalloc_48()
        } else if ::core::mem::size_of::<zend_generator>() as usize <= 56 as usize {
            _emalloc_56()
        } else if ::core::mem::size_of::<zend_generator>() as usize <= 64 as usize {
            _emalloc_64()
        } else if ::core::mem::size_of::<zend_generator>() as usize <= 80 as usize {
            _emalloc_80()
        } else if ::core::mem::size_of::<zend_generator>() as usize <= 96 as usize {
            _emalloc_96()
        } else if ::core::mem::size_of::<zend_generator>() as usize <= 112 as usize {
            _emalloc_112()
        } else if ::core::mem::size_of::<zend_generator>() as usize <= 128 as usize {
            _emalloc_128()
        } else if ::core::mem::size_of::<zend_generator>() as usize <= 160 as usize {
            _emalloc_160()
        } else if ::core::mem::size_of::<zend_generator>() as usize <= 192 as usize {
            _emalloc_192()
        } else if ::core::mem::size_of::<zend_generator>() as usize <= 224 as usize {
            _emalloc_224()
        } else if ::core::mem::size_of::<zend_generator>() as usize <= 256 as usize {
            _emalloc_256()
        } else if ::core::mem::size_of::<zend_generator>() as usize <= 320 as usize {
            _emalloc_320()
        } else if ::core::mem::size_of::<zend_generator>() as usize <= 384 as usize {
            _emalloc_384()
        } else if ::core::mem::size_of::<zend_generator>() as usize <= 448 as usize {
            _emalloc_448()
        } else if ::core::mem::size_of::<zend_generator>() as usize <= 512 as usize {
            _emalloc_512()
        } else if ::core::mem::size_of::<zend_generator>() as usize <= 640 as usize {
            _emalloc_640()
        } else if ::core::mem::size_of::<zend_generator>() as usize <= 768 as usize {
            _emalloc_768()
        } else if ::core::mem::size_of::<zend_generator>() as usize <= 896 as usize {
            _emalloc_896()
        } else if ::core::mem::size_of::<zend_generator>() as usize <= 1024 as usize {
            _emalloc_1024()
        } else if ::core::mem::size_of::<zend_generator>() as usize <= 1280 as usize {
            _emalloc_1280()
        } else if ::core::mem::size_of::<zend_generator>() as usize <= 1536 as usize {
            _emalloc_1536()
        } else if ::core::mem::size_of::<zend_generator>() as usize <= 1792 as usize {
            _emalloc_1792()
        } else if ::core::mem::size_of::<zend_generator>() as usize <= 2048 as usize {
            _emalloc_2048()
        } else if ::core::mem::size_of::<zend_generator>() as usize <= 2560 as usize {
            _emalloc_2560()
        } else if ::core::mem::size_of::<zend_generator>() as usize <= 3072 as usize {
            _emalloc_3072()
        } else if ::core::mem::size_of::<zend_generator>() as usize <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large(::core::mem::size_of::<zend_generator>() as size_t)
        } else {
            _emalloc_huge(::core::mem::size_of::<zend_generator>() as size_t)
        }
    } else {
        _emalloc(::core::mem::size_of::<zend_generator>() as size_t)
    }) as *mut zend_generator;
    memset(
        generator as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<zend_generator>() as size_t,
    );
    (*generator).largest_used_integer_key = -(1 as ::core::ffi::c_int) as zend_long;
    (*generator).retval.u1.type_info = IS_UNDEF as uint32_t;
    (*generator).values.u1.type_info = IS_UNDEF as uint32_t;
    (*generator).node.parent = ::core::ptr::null_mut::<zend_generator>();
    (*generator).node.children = 0 as uint32_t;
    (*generator).node.ptr.root = ::core::ptr::null_mut::<zend_generator>();
    zend_object_std_init(&raw mut (*generator).std, class_type);
    return generator as *mut zend_object;
}
unsafe extern "C" fn zend_generator_get_constructor(
    mut object: *mut zend_object,
) -> *mut zend_function {
    zend_throw_error(
        ::core::ptr::null_mut::<zend_class_entry>(),
        b"The \"Generator\" class is reserved for internal use and cannot be manually instantiated\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    return ::core::ptr::null_mut::<zend_function>();
}
#[no_mangle]
pub unsafe extern "C" fn zend_generator_check_placeholder_frame(
    mut ptr: *mut zend_execute_data,
) -> *mut zend_execute_data {
    if crate::zend_type_core::ptr_is_absent((*ptr).func.is_null())
        && zval_get_type(&raw mut (*ptr).This) as ::core::ffi::c_int == IS_OBJECT
    {
        if (*(*ptr).This.value.obj).ce == zend_ce_generator {
            let mut generator: *mut zend_generator = (*ptr).This.value.obj as *mut zend_generator;
            let mut prev: *mut zend_execute_data = (*ptr).prev_execute_data;
            while !(*(*generator).node.parent).node.parent.is_null() {
                (*(*generator).execute_data).prev_execute_data = prev;
                prev = (*generator).execute_data;
                generator = (*generator).node.parent;
            }
            (*(*generator).execute_data).prev_execute_data = prev;
            ptr = (*generator).execute_data;
        }
    }
    return ptr;
}
unsafe extern "C" fn zend_generator_throw_exception(
    mut generator: *mut zend_generator,
    mut exception: *mut zval,
) -> zend_result {
    if crate::zend_type_core::flags_any_set((*generator).flags as ::core::ffi::c_int, ZEND_GENERATOR_CURRENTLY_RUNNING as ::core::ffi::c_int)
    {
        zval_ptr_dtor(exception as *mut zval);
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Cannot resume an already running generator\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return FAILURE;
    }
    let mut original_execute_data: *mut zend_execute_data =
        executor_globals.current_execute_data as *mut zend_execute_data;
    executor_globals.current_execute_data = (*generator).execute_data as *mut _zend_execute_data;
    (*(*generator).execute_data).prev_execute_data = original_execute_data;
    if crate::zend_type_core::ptr_is_present(exception.is_null()) {
        zend_throw_exception_object(exception);
    } else {
        zend_rethrow_exception(executor_globals.current_execute_data as *mut zend_execute_data);
    }
    if (zval_get_type(&raw mut (*generator).values) as ::core::ffi::c_int
        != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        zval_ptr_dtor(&raw mut (*generator).values);
        (*generator).values.u1.type_info = IS_UNDEF as uint32_t;
    }
    executor_globals.current_execute_data = original_execute_data as *mut _zend_execute_data;
    return SUCCESS;
}
unsafe extern "C" fn zend_generator_add_child(
    mut generator: *mut zend_generator,
    mut child: *mut zend_generator,
) {
    let mut node: *mut zend_generator_node = &raw mut (*generator).node;
    if crate::zend_type_core::value_is_zero((*node).children) {
        (*node).child.single = child;
    } else {
        if crate::zend_type_core::value_is_one((*node).children) {
            let mut ht: *mut HashTable = (if 0 != 0 {
                if ::core::mem::size_of::<HashTable>() as usize <= 8 as usize {
                    _emalloc_8()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 16 as usize {
                    _emalloc_16()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 24 as usize {
                    _emalloc_24()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 32 as usize {
                    _emalloc_32()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 40 as usize {
                    _emalloc_40()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 48 as usize {
                    _emalloc_48()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 56 as usize {
                    _emalloc_56()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 64 as usize {
                    _emalloc_64()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 80 as usize {
                    _emalloc_80()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 96 as usize {
                    _emalloc_96()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 112 as usize {
                    _emalloc_112()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 128 as usize {
                    _emalloc_128()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 160 as usize {
                    _emalloc_160()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 192 as usize {
                    _emalloc_192()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 224 as usize {
                    _emalloc_224()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 256 as usize {
                    _emalloc_256()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 320 as usize {
                    _emalloc_320()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 384 as usize {
                    _emalloc_384()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 448 as usize {
                    _emalloc_448()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 512 as usize {
                    _emalloc_512()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 640 as usize {
                    _emalloc_640()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 768 as usize {
                    _emalloc_768()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 896 as usize {
                    _emalloc_896()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 1024 as usize {
                    _emalloc_1024()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 1280 as usize {
                    _emalloc_1280()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 1536 as usize {
                    _emalloc_1536()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 1792 as usize {
                    _emalloc_1792()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 2048 as usize {
                    _emalloc_2048()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 2560 as usize {
                    _emalloc_2560()
                } else if ::core::mem::size_of::<HashTable>() as usize <= 3072 as usize {
                    _emalloc_3072()
                } else if ::core::mem::size_of::<HashTable>() as usize <= ZEND_MM_MAX_LARGE_SIZE {
                    _emalloc_large(::core::mem::size_of::<HashTable>() as size_t)
                } else {
                    _emalloc_huge(::core::mem::size_of::<HashTable>() as size_t)
                }
            } else {
                _emalloc(::core::mem::size_of::<HashTable>() as size_t)
            }) as *mut HashTable;
            _zend_hash_init(ht, 0 as uint32_t, None, 0 as ::core::ffi::c_int != 0);
            zend_hash_index_add_new_ptr(
                ht,
                (*node).child.single as zend_ulong,
                (*node).child.single as *mut ::core::ffi::c_void,
            );
            (*node).child.ht = ht;
        }
        zend_hash_index_add_new_ptr(
            (*node).child.ht,
            child as zend_ulong,
            child as *mut ::core::ffi::c_void,
        );
    }
    (*node).children = (*node).children.wrapping_add(1);
}
#[no_mangle]
pub unsafe extern "C" fn zend_generator_yield_from(
    mut generator: *mut zend_generator,
    mut from: *mut zend_generator,
) {
    let mut leaf: *mut zend_generator = clear_link_to_leaf(generator);
    if crate::zend_type_core::ptr_is_present(leaf.is_null()) && crate::zend_type_core::ptr_is_absent((*from).node.parent.is_null()) && crate::zend_type_core::ptr_is_absent((*from).node.ptr.leaf.is_null()) {
        (*from).node.ptr.leaf = leaf;
        (*leaf).node.ptr.root = from;
    }
    (*generator).node.parent = from;
    zend_generator_add_child(from, generator);
    (*generator).flags = ((*generator).flags as ::core::ffi::c_int
        | ZEND_GENERATOR_DO_INIT as ::core::ffi::c_int) as uint8_t;
}
#[no_mangle]
pub unsafe extern "C" fn zend_generator_update_root(
    mut generator: *mut zend_generator,
) -> *mut zend_generator {
    let mut root: *mut zend_generator = (*generator).node.parent;
    while crate::zend_type_core::ptr_is_present((*root).node.parent.is_null()) {
        root = (*root).node.parent;
    }
    clear_link_to_leaf(root);
    (*root).node.ptr.leaf = generator;
    (*generator).node.ptr.root = root;
    return root;
}
unsafe extern "C" fn get_new_root(
    mut generator: *mut zend_generator,
    mut root: *mut zend_generator,
) -> *mut zend_generator {
    while crate::zend_type_core::ptr_is_absent((*root).execute_data.is_null()) && crate::zend_type_core::value_is_one((*root).node.children) {
        root = (*root).node.child.single;
    }
    if crate::zend_type_core::ptr_is_present((*root).execute_data.is_null()) {
        return root;
    }
    while !(*(*generator).node.parent).execute_data.is_null() {
        generator = (*generator).node.parent;
    }
    return generator;
}
#[no_mangle]
pub unsafe extern "C" fn zend_generator_update_current(
    mut generator: *mut zend_generator,
) -> *mut zend_generator {
    let mut old_root: *mut zend_generator = (*generator).node.ptr.root;
    let mut new_root: *mut zend_generator = get_new_root(generator, old_root);
    (*generator).node.ptr.root = new_root;
    (*new_root).node.ptr.leaf = generator;
    (*old_root).node.ptr.leaf = ::core::ptr::null_mut::<zend_generator>();
    let mut new_root_parent: *mut zend_generator = (*new_root).node.parent;
    zend_generator_remove_child(&raw mut (*new_root_parent).node, new_root);
    if crate::zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        && (zval_gc_flags((*generator).std.gc.u.type_info)
            & ((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int) as uint32_t
            == 0 as uint32_t) as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
    {
        let mut yield_from: *mut zend_op = (*(*new_root).execute_data).opline as *mut zend_op;
        if (*yield_from).opcode as ::core::ffi::c_int == ZEND_YIELD_FROM {
            if zval_get_type(&raw mut (*new_root_parent).retval) as ::core::ffi::c_int == IS_UNDEF {
                let mut original_execute_data: *mut zend_execute_data =
                    executor_globals.current_execute_data as *mut zend_execute_data;
                executor_globals.current_execute_data =
                    (*new_root).execute_data as *mut _zend_execute_data;
                if new_root == generator {
                    (*(*new_root).execute_data).prev_execute_data = original_execute_data;
                } else {
                    (*(*new_root).execute_data).prev_execute_data =
                        &raw mut (*generator).execute_fake;
                    (*generator).execute_fake.prev_execute_data = original_execute_data;
                }
                zend_throw_exception(
                    zend_ce_ClosedGeneratorException,
                    b"Generator yielded from aborted, no return value available\0" as *const u8
                        as *const ::core::ffi::c_char,
                    0 as zend_long,
                );
                executor_globals.current_execute_data =
                    original_execute_data as *mut _zend_execute_data;
                if crate::zend_type_core::flags_are_clear((*old_root).flags as ::core::ffi::c_int, ZEND_GENERATOR_CURRENTLY_RUNNING as ::core::ffi::c_int)
                {
                    (*new_root).node.parent = ::core::ptr::null_mut::<zend_generator>();
                    zend_object_release(&raw mut (*new_root_parent).std);
                    zend_generator_resume(generator);
                    return zend_generator_get_current(generator);
                }
            } else {
                zval_ptr_dtor(&raw mut (*new_root).value);
                let mut _z1: *mut zval = &raw mut (*new_root).value;
                let mut _z2: *const zval = &raw mut (*new_root_parent).value;
                let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
                let mut _t: uint32_t = (*_z2).u1.type_info;
                (*_z1).value.counted = _gc;
                (*_z1).u1.type_info = _t;
                if crate::zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
                    zend_gc_addref(&raw mut (*_gc).gc);
                }
                let mut _z1_0: *mut zval = ((*new_root).execute_data as *mut ::core::ffi::c_char)
                    .offset((*yield_from).result.var as ::core::ffi::c_int as isize)
                    as *mut zval;
                let mut _z2_0: *const zval = &raw mut (*new_root_parent).retval;
                let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
                let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
                (*_z1_0).value.counted = _gc_0;
                (*_z1_0).u1.type_info = _t_0;
                if crate::zend_type_core::flags_any_set(_t_0, Z_TYPE_FLAGS_MASK as uint32_t) {
                    zend_gc_addref(&raw mut (*_gc_0).gc);
                }
            }
        }
    }
    (*new_root).node.parent = ::core::ptr::null_mut::<zend_generator>();
    zend_object_release(&raw mut (*new_root_parent).std);
    return new_root;
}
unsafe extern "C" fn zend_generator_get_next_delegated_value(
    mut generator: *mut zend_generator,
) -> zend_result {
    let mut current_block: u64;
    let mut value: *mut zval = ::core::ptr::null_mut::<zval>();
    if zval_get_type(&raw mut (*generator).values) as ::core::ffi::c_int == IS_ARRAY {
        let mut ht: *mut HashTable = (*generator).values.value.arr as *mut HashTable;
        let mut pos: HashPosition = (*generator).values.u2.fe_pos as HashPosition;
        if crate::zend_type_core::flags_any_set((*ht).u.flags, HASH_FLAG_PACKED as uint32_t) {
            loop {
                if (pos >= (*ht).nNumUsed) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                    current_block = 5192072679463278599;
                    break;
                }
                value =
                    (*ht).c2rust_unnamed.arPacked.offset(pos as isize) as *mut zval as *mut zval;
                pos = pos.wrapping_add(1);
                if !(zval_get_type(value) as ::core::ffi::c_int == IS_UNDEF) {
                    current_block = 4906268039856690917;
                    break;
                }
            }
            match current_block {
                5192072679463278599 => {}
                _ => {
                    zval_ptr_dtor(&raw mut (*generator).value);
                    let mut _z1: *mut zval = &raw mut (*generator).value;
                    let mut _z2: *const zval = value;
                    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
                    let mut _t: uint32_t = (*_z2).u1.type_info;
                    (*_z1).value.counted = _gc;
                    (*_z1).u1.type_info = _t;
                    if crate::zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
                        zend_gc_addref(&raw mut (*_gc).gc);
                    }
                    zval_ptr_dtor(&raw mut (*generator).key);
                    let mut __z: *mut zval = &raw mut (*generator).key;
                    (*__z).value.lval = pos.wrapping_sub(1 as HashPosition) as zend_long;
                    (*__z).u1.type_info = IS_LONG as uint32_t;
                    current_block = 7420279277351916581;
                }
            }
        } else {
            let mut p: *mut Bucket = ::core::ptr::null_mut::<Bucket>();
            loop {
                if (pos >= (*ht).nNumUsed) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                    current_block = 5192072679463278599;
                    break;
                }
                p = (*ht).c2rust_unnamed.arData.offset(pos as isize) as *mut Bucket;
                value = &raw mut (*p).val as *mut zval;
                pos = pos.wrapping_add(1);
                if !(zval_get_type(value) as ::core::ffi::c_int == IS_UNDEF) {
                    current_block = 7056779235015430508;
                    break;
                }
            }
            match current_block {
                5192072679463278599 => {}
                _ => {
                    zval_ptr_dtor(&raw mut (*generator).value);
                    let mut _z1_0: *mut zval = &raw mut (*generator).value;
                    let mut _z2_0: *const zval = value;
                    let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
                    let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
                    (*_z1_0).value.counted = _gc_0;
                    (*_z1_0).u1.type_info = _t_0;
                    if crate::zend_type_core::flags_any_set(_t_0, Z_TYPE_FLAGS_MASK as uint32_t) {
                        zend_gc_addref(&raw mut (*_gc_0).gc);
                    }
                    zval_ptr_dtor(&raw mut (*generator).key);
                    if crate::zend_type_core::ptr_is_present((*p).key.is_null()) {
                        let mut __z_0: *mut zval = &raw mut (*generator).key;
                        let mut __s: *mut zend_string = (*p).key as *mut zend_string;
                        (*__z_0).value.str_0 = __s as *mut zend_string;
                        if crate::zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
                            (*__z_0).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
                        } else {
                            zend_gc_addref(&raw mut (*__s).gc);
                            (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
                        }
                    } else {
                        let mut __z_1: *mut zval = &raw mut (*generator).key;
                        (*__z_1).value.lval = (*p).h as zend_long;
                        (*__z_1).u1.type_info = IS_LONG as uint32_t;
                    }
                    current_block = 7420279277351916581;
                }
            }
        }
        match current_block {
            5192072679463278599 => {}
            _ => {
                (*generator).values.u2.fe_pos = pos as uint32_t;
                current_block = 6002151390280567665;
            }
        }
    } else {
        let mut iter: *mut zend_object_iterator =
            (*generator).values.value.obj as *mut zend_object_iterator;
        let fresh0 = (*iter).index;
        (*iter).index = (*iter).index.wrapping_add(1);
        if crate::zend_type_core::value_is_positive(fresh0) {
            (*(*iter).funcs)
                .move_forward
                .expect("non-null function pointer")(iter as *mut zend_object_iterator);
            if crate::zend_type_core::ptr_is_present(executor_globals.exception.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                current_block = 5192072679463278599;
            } else {
                current_block = 6072622540298447352;
            }
        } else {
            current_block = 6072622540298447352;
        }
        match current_block {
            5192072679463278599 => {}
            _ => {
                if (*(*iter).funcs).valid.expect("non-null function pointer")(
                    iter as *mut zend_object_iterator,
                ) as ::core::ffi::c_int
                    == FAILURE as ::core::ffi::c_int
                {
                    current_block = 5192072679463278599;
                } else {
                    value = (*(*iter).funcs)
                        .get_current_data
                        .expect("non-null function pointer")(
                        iter as *mut zend_object_iterator
                    ) as *mut zval;
                    if crate::zend_type_core::ptr_is_present(executor_globals.exception.is_null()) as ::core::ffi::c_int
                        as ::core::ffi::c_long
                        != 0
                        || crate::zend_type_core::ptr_is_absent(value.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                    {
                        current_block = 5192072679463278599;
                    } else {
                        zval_ptr_dtor(&raw mut (*generator).value);
                        let mut _z1_1: *mut zval = &raw mut (*generator).value;
                        let mut _z2_1: *const zval = value;
                        let mut _gc_1: *mut zend_refcounted = (*_z2_1).value.counted;
                        let mut _t_1: uint32_t = (*_z2_1).u1.type_info;
                        (*_z1_1).value.counted = _gc_1;
                        (*_z1_1).u1.type_info = _t_1;
                        if crate::zend_type_core::flags_any_set(_t_1, Z_TYPE_FLAGS_MASK as uint32_t) {
                            zend_gc_addref(&raw mut (*_gc_1).gc);
                        }
                        zval_ptr_dtor(&raw mut (*generator).key);
                        if (*(*iter).funcs).get_current_key.is_some() {
                            (*(*iter).funcs)
                                .get_current_key
                                .expect("non-null function pointer")(
                                iter as *mut zend_object_iterator,
                                &raw mut (*generator).key,
                            );
                            if crate::zend_type_core::ptr_is_present(executor_globals.exception.is_null()) as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                (*generator).key.u1.type_info = IS_UNDEF as uint32_t;
                                current_block = 5192072679463278599;
                            } else {
                                current_block = 6002151390280567665;
                            }
                        } else {
                            let mut __z_2: *mut zval = &raw mut (*generator).key;
                            (*__z_2).value.lval = (*iter).index as zend_long;
                            (*__z_2).u1.type_info = IS_LONG as uint32_t;
                            current_block = 6002151390280567665;
                        }
                    }
                }
            }
        }
    }
    match current_block {
        6002151390280567665 => return SUCCESS,
        _ => {
            zval_ptr_dtor(&raw mut (*generator).values);
            (*generator).values.u1.type_info = IS_UNDEF as uint32_t;
            return FAILURE;
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn zend_generator_resume(mut orig_generator: *mut zend_generator) {
    let mut original_execute_data: *mut zend_execute_data =
        ::core::ptr::null_mut::<zend_execute_data>();
    let mut original_jit_trace_num: uint32_t = 0;
    let mut generator: *mut zend_generator = zend_generator_get_current(orig_generator);
    if crate::zend_type_core::ptr_is_absent((*generator).execute_data.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return;
    }
    let mut delegator: *mut zend_generator = orig_generator;
    loop {
        if crate::zend_type_core::flags_any_set((*generator).flags as ::core::ffi::c_int, ZEND_GENERATOR_CURRENTLY_RUNNING as ::core::ffi::c_int)
        {
            zend_throw_error(
                ::core::ptr::null_mut::<zend_class_entry>(),
                b"Cannot resume an already running generator\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return;
        }
        if (crate::zend_type_core::flags_any_set((*delegator).flags as ::core::ffi::c_int, ZEND_GENERATOR_DO_INIT as ::core::ffi::c_int)) as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            (*delegator).flags = ((*delegator).flags as ::core::ffi::c_int
                & !(ZEND_GENERATOR_DO_INIT as ::core::ffi::c_int))
                as uint8_t;
            if !(zval_get_type(&raw mut (*generator).value) as ::core::ffi::c_int
                == 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                as ::core::ffi::c_long
                != 0
            {
                return;
            }
        }
        if crate::zend_type_core::ptr_is_present(executor_globals.active_fiber.is_null()) {
            (*orig_generator).flags = ((*orig_generator).flags as ::core::ffi::c_int
                | ZEND_GENERATOR_IN_FIBER as ::core::ffi::c_int)
                as uint8_t;
            (*generator).flags = ((*generator).flags as ::core::ffi::c_int
                | ZEND_GENERATOR_IN_FIBER as ::core::ffi::c_int)
                as uint8_t;
        }
        (*orig_generator).flags = ((*orig_generator).flags as ::core::ffi::c_int
            & !(ZEND_GENERATOR_AT_FIRST_YIELD as ::core::ffi::c_int))
            as uint8_t;
        original_execute_data = executor_globals.current_execute_data as *mut zend_execute_data;
        original_jit_trace_num = executor_globals.jit_trace_num;
        executor_globals.current_execute_data =
            (*generator).execute_data as *mut _zend_execute_data;
        executor_globals.jit_trace_num = 0 as uint32_t;
        if generator == orig_generator {
            (*(*generator).execute_data).prev_execute_data = original_execute_data;
        } else {
            (*(*generator).execute_data).prev_execute_data =
                &raw mut (*orig_generator).execute_fake;
            (*orig_generator).execute_fake.prev_execute_data = original_execute_data;
        }
        (*generator).flags = ((*generator).flags as ::core::ffi::c_int
            | ZEND_GENERATOR_CURRENTLY_RUNNING as ::core::ffi::c_int)
            as uint8_t;
        if !(zval_get_type(&raw mut (*generator).values) as ::core::ffi::c_int
            == 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            if (zend_generator_get_next_delegated_value(generator) as ::core::ffi::c_int
                == SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
                as ::core::ffi::c_long
                != 0
            {
                executor_globals.current_execute_data =
                    original_execute_data as *mut _zend_execute_data;
                executor_globals.jit_trace_num = original_jit_trace_num;
                (*orig_generator).flags = ((*orig_generator).flags as ::core::ffi::c_int
                    & !(ZEND_GENERATOR_IN_FIBER as ::core::ffi::c_int))
                    as uint8_t;
                (*generator).flags = ((*generator).flags as ::core::ffi::c_int
                    & !(ZEND_GENERATOR_CURRENTLY_RUNNING as ::core::ffi::c_int
                        | ZEND_GENERATOR_IN_FIBER as ::core::ffi::c_int))
                    as uint8_t;
                return;
            }
        }
        if crate::zend_type_core::ptr_is_present((*generator).frozen_call_stack.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            zend_generator_restore_call_stack(generator);
        }
        (*(*generator).execute_data).opline = (*(*generator).execute_data).opline.offset(1);
        if !(zend_observer_fcall_op_array_extension != -(1 as ::core::ffi::c_int)) {
            zend_execute_ex.expect("non-null function pointer")((*generator).execute_data);
        } else {
            zend_observer_generator_resume((*generator).execute_data);
            zend_execute_ex.expect("non-null function pointer")((*generator).execute_data);
            if crate::zend_type_core::ptr_is_present((*generator).execute_data.is_null()) {
                zend_observer_fcall_end((*generator).execute_data, &raw mut (*generator).value);
            }
        }
        (*generator).flags = ((*generator).flags as ::core::ffi::c_int
            & !(ZEND_GENERATOR_CURRENTLY_RUNNING as ::core::ffi::c_int
                | ZEND_GENERATOR_IN_FIBER as ::core::ffi::c_int))
            as uint8_t;
        (*generator).frozen_call_stack = ::core::ptr::null_mut::<zend_execute_data>();
        if crate::zend_type_core::ptr_is_present((*generator).execute_data.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
            && !(*(*generator).execute_data).call.is_null() as ::core::ffi::c_int
                as ::core::ffi::c_long
                != 0
        {
            (*generator).frozen_call_stack =
                zend_generator_freeze_call_stack((*generator).execute_data);
        }
        executor_globals.current_execute_data = original_execute_data as *mut _zend_execute_data;
        executor_globals.jit_trace_num = original_jit_trace_num;
        if crate::zend_type_core::ptr_is_present(executor_globals.exception.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            if generator == orig_generator {
                zend_generator_close(generator, 0 as ::core::ffi::c_int != 0);
                if crate::zend_type_core::ptr_is_absent(executor_globals.current_execute_data.is_null()) {
                    zend_throw_exception_internal(::core::ptr::null_mut::<zend_object>());
                } else if crate::zend_type_core::ptr_is_present((*executor_globals.current_execute_data).func.is_null())
                    && (*(*executor_globals.current_execute_data).func)
                        .common
                        .type_0 as ::core::ffi::c_int
                        != ZEND_INTERNAL_FUNCTION
                {
                    zend_rethrow_exception(
                        executor_globals.current_execute_data as *mut zend_execute_data,
                    );
                }
            } else {
                generator = zend_generator_get_current(orig_generator);
                zend_generator_throw_exception(generator, ::core::ptr::null_mut::<zval>());
                delegator = orig_generator;
                continue;
            }
        }
        if (crate::zend_type_core::ptr_is_present((*generator).execute_data.is_null())
            && (*(*(*generator).execute_data).opline).opcode as ::core::ffi::c_int
                == 166 as ::core::ffi::c_int) as ::core::ffi::c_int
            as ::core::ffi::c_long
            != 0
        {
            delegator = generator;
            generator = zend_generator_get_current(orig_generator);
        } else {
            if !((generator != orig_generator
                && !(zval_get_type(&raw mut (*generator).retval) as ::core::ffi::c_int
                    == 0 as ::core::ffi::c_int)) as ::core::ffi::c_int
                as ::core::ffi::c_long
                != 0)
            {
                break;
            }
            delegator = orig_generator;
            generator = zend_generator_get_current(orig_generator);
        }
    }
    (*orig_generator).flags = ((*orig_generator).flags as ::core::ffi::c_int
        & !(ZEND_GENERATOR_IN_FIBER as ::core::ffi::c_int))
        as uint8_t;
}
#[inline]
unsafe extern "C" fn zend_generator_ensure_initialized(mut generator: *mut zend_generator) {
    if (crate::zend_type_core::value_is_zero(zval_get_type(&raw mut (*generator).value) as ::core::ffi::c_int))
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
        && crate::zend_type_core::ptr_is_present((*generator).execute_data.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        && crate::zend_type_core::ptr_is_absent((*generator).node.parent.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        zend_generator_resume(generator);
        (*generator).flags = ((*generator).flags as ::core::ffi::c_int
            | ZEND_GENERATOR_AT_FIRST_YIELD as ::core::ffi::c_int)
            as uint8_t;
    }
}
#[inline]
unsafe extern "C" fn zend_generator_rewind(mut generator: *mut zend_generator) {
    zend_generator_ensure_initialized(generator);
    if crate::zend_type_core::flags_are_clear((*generator).flags as ::core::ffi::c_int, ZEND_GENERATOR_AT_FIRST_YIELD as ::core::ffi::c_int)
    {
        zend_throw_exception(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Cannot rewind a generator that was already run\0" as *const u8
                as *const ::core::ffi::c_char,
            0 as zend_long,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn zim_Generator_rewind(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut generator: *mut zend_generator = ::core::ptr::null_mut::<zend_generator>();
    if (crate::zend_type_core::value_is_nonzero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        zend_wrong_parameters_none_error();
        return;
    }
    generator = (*execute_data).This.value.obj as *mut zend_generator;
    zend_generator_rewind(generator);
}
#[no_mangle]
pub unsafe extern "C" fn zim_Generator_valid(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut generator: *mut zend_generator = ::core::ptr::null_mut::<zend_generator>();
    if (crate::zend_type_core::value_is_nonzero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        zend_wrong_parameters_none_error();
        return;
    }
    generator = (*execute_data).This.value.obj as *mut zend_generator;
    zend_generator_ensure_initialized(generator);
    zend_generator_get_current(generator);
    (*return_value).u1.type_info = (if crate::zend_type_core::ptr_is_present((*generator).execute_data.is_null()) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        IS_TRUE
    } else {
        IS_FALSE
    }) as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Generator_current(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut generator: *mut zend_generator = ::core::ptr::null_mut::<zend_generator>();
    let mut root: *mut zend_generator = ::core::ptr::null_mut::<zend_generator>();
    if (crate::zend_type_core::value_is_nonzero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        zend_wrong_parameters_none_error();
        return;
    }
    generator = (*execute_data).This.value.obj as *mut zend_generator;
    zend_generator_ensure_initialized(generator);
    root = zend_generator_get_current(generator);
    if (crate::zend_type_core::ptr_is_present((*generator).execute_data.is_null())
        && crate::zend_type_core::value_is_nonzero(zval_get_type(&raw mut (*root).value) as ::core::ffi::c_int))
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        let mut _z3: *mut zval = &raw mut (*root).value;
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
}
#[no_mangle]
pub unsafe extern "C" fn zim_Generator_key(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut generator: *mut zend_generator = ::core::ptr::null_mut::<zend_generator>();
    let mut root: *mut zend_generator = ::core::ptr::null_mut::<zend_generator>();
    if (crate::zend_type_core::value_is_nonzero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        zend_wrong_parameters_none_error();
        return;
    }
    generator = (*execute_data).This.value.obj as *mut zend_generator;
    zend_generator_ensure_initialized(generator);
    root = zend_generator_get_current(generator);
    if (crate::zend_type_core::ptr_is_present((*generator).execute_data.is_null())
        && crate::zend_type_core::value_is_nonzero(zval_get_type(&raw mut (*root).key) as ::core::ffi::c_int))
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        let mut _z3: *mut zval = &raw mut (*root).key;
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
}
#[no_mangle]
pub unsafe extern "C" fn zim_Generator_next(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut generator: *mut zend_generator = ::core::ptr::null_mut::<zend_generator>();
    if (crate::zend_type_core::value_is_nonzero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        zend_wrong_parameters_none_error();
        return;
    }
    generator = (*execute_data).This.value.obj as *mut zend_generator;
    zend_generator_ensure_initialized(generator);
    zend_generator_resume(generator);
}
#[no_mangle]
pub unsafe extern "C" fn zim_Generator_send(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut value: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut generator: *mut zend_generator = ::core::ptr::null_mut::<zend_generator>();
    let mut root: *mut zend_generator = ::core::ptr::null_mut::<zend_generator>();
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
    let mut current_block_40: u64;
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
                current_block_40 = 790185930182612747;
            } else {
                current_block_40 = 13797916685926291137;
            }
        } else {
            current_block_40 = 13797916685926291137;
        }
        match current_block_40 {
            790185930182612747 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                zend_parse_arg_zval_deref(_arg, &raw mut value, 0 as ::core::ffi::c_int != 0);
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if crate::zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    generator = (*execute_data).This.value.obj as *mut zend_generator;
    zend_generator_ensure_initialized(generator);
    if crate::zend_type_core::ptr_is_absent((*generator).execute_data.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return;
    }
    root = zend_generator_get_current(generator);
    if crate::zend_type_core::ptr_is_present((*root).send_target.is_null())
        && crate::zend_type_core::flags_are_clear((*root).flags as ::core::ffi::c_int, ZEND_GENERATOR_CURRENTLY_RUNNING as ::core::ffi::c_int)
    {
        let mut _z1: *mut zval = (*root).send_target;
        let mut _z2: *const zval = value;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
        if crate::zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
            zend_gc_addref(&raw mut (*_gc).gc);
        }
    }
    zend_generator_resume(generator);
    root = zend_generator_get_current(generator);
    if crate::zend_type_core::ptr_is_present((*generator).execute_data.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        let mut _z3: *mut zval = &raw mut (*root).value;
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
        let mut _z1_0: *mut zval = return_value;
        let mut _z2_0: *const zval = _z3;
        let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
        let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
        (*_z1_0).value.counted = _gc_0;
        (*_z1_0).u1.type_info = _t_0;
        return;
    }
}
#[no_mangle]
pub unsafe extern "C" fn zim_Generator_throw(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut exception: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut generator: *mut zend_generator = ::core::ptr::null_mut::<zend_generator>();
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
    let mut current_block_44: u64;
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
                current_block_44 = 13619784596304402172;
            } else {
                current_block_44 = 13797916685926291137;
            }
        } else {
            current_block_44 = 13797916685926291137;
        }
        match current_block_44 {
            13619784596304402172 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_object(
                    _arg,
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
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    let mut _pz: *mut zval = exception;
    if crate::zend_type_core::value_is_nonzero((*_pz).u1.v.type_flags as ::core::ffi::c_int) {
        zval_addref_p(_pz as *mut zval);
    }
    generator = (*execute_data).This.value.obj as *mut zend_generator;
    zend_generator_ensure_initialized(generator);
    if crate::zend_type_core::ptr_is_present((*generator).execute_data.is_null()) {
        let mut root: *mut zend_generator = zend_generator_get_current(generator);
        if zend_generator_throw_exception(root, exception) as ::core::ffi::c_int
            == FAILURE as ::core::ffi::c_int
        {
            return;
        }
        zend_generator_resume(generator);
        root = zend_generator_get_current(generator);
        if crate::zend_type_core::ptr_is_present((*generator).execute_data.is_null()) {
            let mut _z3: *mut zval = &raw mut (*root).value;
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
    } else {
        zend_throw_exception_object(exception);
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_Generator_getReturn(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut generator: *mut zend_generator = ::core::ptr::null_mut::<zend_generator>();
    if (crate::zend_type_core::value_is_nonzero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        zend_wrong_parameters_none_error();
        return;
    }
    generator = (*execute_data).This.value.obj as *mut zend_generator;
    zend_generator_ensure_initialized(generator);
    if crate::zend_type_core::ptr_is_present(executor_globals.exception.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return;
    }
    if zval_get_type(&raw mut (*generator).retval) as ::core::ffi::c_int == IS_UNDEF {
        zend_throw_exception(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Cannot get return value of a generator that hasn't returned\0" as *const u8
                as *const ::core::ffi::c_char,
            0 as zend_long,
        );
        return;
    }
    let mut _z1: *mut zval = return_value;
    let mut _z2: *const zval = &raw mut (*generator).retval;
    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
    let mut _t: uint32_t = (*_z2).u1.type_info;
    (*_z1).value.counted = _gc;
    (*_z1).u1.type_info = _t;
    if crate::zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
        zend_gc_addref(&raw mut (*_gc).gc);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zim_Generator___debugInfo(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut generator: *mut zend_generator = ::core::ptr::null_mut::<zend_generator>();
    if (crate::zend_type_core::value_is_nonzero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        zend_wrong_parameters_none_error();
        return;
    }
    generator = (*execute_data).This.value.obj as *mut zend_generator;
    let mut __arr: *mut zend_array = if 0 != 0 {
        if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array(0 as uint32_t) as *mut zend_array
    };
    let mut __z: *mut zval = return_value;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    let mut func: *mut zend_function = (*generator).func;
    let mut val: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    if crate::zend_type_core::ptr_is_present((*func).common.scope.is_null()) {
        let mut class_name: *mut zend_string = (*(*func).common.scope).name;
        let mut func_name: *mut zend_string = (*func).common.function_name;
        let mut combined: *mut zend_string = zend_string_concat3(
            &raw mut (*class_name).val as *mut ::core::ffi::c_char,
            (*class_name).len,
            b"::\0" as *const u8 as *const ::core::ffi::c_char,
            strlen(b"::\0" as *const u8 as *const ::core::ffi::c_char),
            &raw mut (*func_name).val as *mut ::core::ffi::c_char,
            (*func_name).len,
        ) as *mut zend_string;
        let mut __z_0: *mut zval = &raw mut val;
        let mut __s: *mut zend_string = combined;
        (*__z_0).value.str_0 = __s as *mut zend_string;
        (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
    } else {
        let mut __z_1: *mut zval = &raw mut val;
        let mut __s_0: *mut zend_string = (*func).common.function_name;
        (*__z_1).value.str_0 = __s_0 as *mut zend_string;
        if crate::zend_type_core::flags_any_set(zval_gc_flags((*__s_0).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
            (*__z_1).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
        } else {
            zend_gc_addref(&raw mut (*__s_0).gc);
            (*__z_1).u1.type_info = IS_STRING_EX as uint32_t;
        }
    }
    zend_hash_update(
        (*return_value).value.arr as *mut HashTable,
        *zend_known_strings.offset(ZEND_STR_FUNCTION as ::core::ffi::c_int as isize),
        &raw mut val,
    );
}
unsafe extern "C" fn zend_generator_iterator_dtor(mut iterator: *mut zend_object_iterator) {
    zval_ptr_dtor(&raw mut (*iterator).data);
}
unsafe extern "C" fn zend_generator_iterator_valid(
    mut iterator: *mut zend_object_iterator,
) -> zend_result {
    let mut generator: *mut zend_generator = (*iterator).data.value.obj as *mut zend_generator;
    zend_generator_ensure_initialized(generator);
    zend_generator_get_current(generator);
    return (if crate::zend_type_core::ptr_is_present((*generator).execute_data.is_null()) {
        SUCCESS as ::core::ffi::c_int
    } else {
        FAILURE as ::core::ffi::c_int
    }) as zend_result;
}
unsafe extern "C" fn zend_generator_iterator_get_data(
    mut iterator: *mut zend_object_iterator,
) -> *mut zval {
    let mut generator: *mut zend_generator = (*iterator).data.value.obj as *mut zend_generator;
    let mut root: *mut zend_generator = ::core::ptr::null_mut::<zend_generator>();
    zend_generator_ensure_initialized(generator);
    root = zend_generator_get_current(generator);
    return &raw mut (*root).value;
}
unsafe extern "C" fn zend_generator_iterator_get_key(
    mut iterator: *mut zend_object_iterator,
    mut key: *mut zval,
) {
    let mut generator: *mut zend_generator = (*iterator).data.value.obj as *mut zend_generator;
    let mut root: *mut zend_generator = ::core::ptr::null_mut::<zend_generator>();
    zend_generator_ensure_initialized(generator);
    root = zend_generator_get_current(generator);
    if (crate::zend_type_core::value_is_nonzero(zval_get_type(&raw mut (*root).key) as ::core::ffi::c_int))
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        let mut zv: *mut zval = &raw mut (*root).key;
        let mut _z3: *mut zval = zv;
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
        let mut _z1: *mut zval = key;
        let mut _z2: *const zval = _z3;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
    } else {
        (*key).u1.type_info = IS_NULL as uint32_t;
    };
}
unsafe extern "C" fn zend_generator_iterator_move_forward(mut iterator: *mut zend_object_iterator) {
    let mut generator: *mut zend_generator = (*iterator).data.value.obj as *mut zend_generator;
    zend_generator_ensure_initialized(generator);
    zend_generator_resume(generator);
}
unsafe extern "C" fn zend_generator_iterator_rewind(mut iterator: *mut zend_object_iterator) {
    let mut generator: *mut zend_generator = (*iterator).data.value.obj as *mut zend_generator;
    zend_generator_rewind(generator);
}
unsafe extern "C" fn zend_generator_iterator_get_gc(
    mut iterator: *mut zend_object_iterator,
    mut table: *mut *mut zval,
    mut n: *mut ::core::ffi::c_int,
) -> *mut HashTable {
    *table = &raw mut (*iterator).data as *mut zval;
    *n = 1 as ::core::ffi::c_int;
    return ::core::ptr::null_mut::<HashTable>();
}
static mut zend_generator_iterator_functions: zend_object_iterator_funcs = unsafe {
    _zend_object_iterator_funcs {
        dtor: Some(
            zend_generator_iterator_dtor as unsafe extern "C" fn(*mut zend_object_iterator) -> (),
        ),
        valid: Some(
            zend_generator_iterator_valid
                as unsafe extern "C" fn(*mut zend_object_iterator) -> zend_result,
        ),
        get_current_data: Some(
            zend_generator_iterator_get_data
                as unsafe extern "C" fn(*mut zend_object_iterator) -> *mut zval,
        ),
        get_current_key: Some(
            zend_generator_iterator_get_key
                as unsafe extern "C" fn(*mut zend_object_iterator, *mut zval) -> (),
        ),
        move_forward: Some(
            zend_generator_iterator_move_forward
                as unsafe extern "C" fn(*mut zend_object_iterator) -> (),
        ),
        rewind: Some(
            zend_generator_iterator_rewind as unsafe extern "C" fn(*mut zend_object_iterator) -> (),
        ),
        invalidate_current: None,
        get_gc: Some(
            zend_generator_iterator_get_gc
                as unsafe extern "C" fn(
                    *mut zend_object_iterator,
                    *mut *mut zval,
                    *mut ::core::ffi::c_int,
                ) -> *mut HashTable,
        ),
    }
};
unsafe extern "C" fn zend_generator_get_iterator(
    mut ce: *mut zend_class_entry,
    mut object: *mut zval,
    mut by_ref: ::core::ffi::c_int,
) -> *mut zend_object_iterator {
    let mut iterator: *mut zend_object_iterator = ::core::ptr::null_mut::<zend_object_iterator>();
    let mut generator: *mut zend_generator = (*object).value.obj as *mut zend_generator;
    if crate::zend_type_core::ptr_is_absent((*generator).execute_data.is_null()) {
        zend_throw_exception(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Cannot traverse an already closed generator\0" as *const u8
                as *const ::core::ffi::c_char,
            0 as zend_long,
        );
        return ::core::ptr::null_mut::<zend_object_iterator>();
    }
    if (crate::zend_type_core::value_is_nonzero(by_ref)) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        && crate::zend_type_core::flags_are_clear((*(*(*generator).execute_data).func).op_array.fn_flags, ZEND_ACC_RETURN_REFERENCE as uint32_t)
    {
        zend_throw_exception(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"You can only iterate a generator by-reference if it declared that it yields by-reference\0"
                as *const u8 as *const ::core::ffi::c_char,
            0 as zend_long,
        );
        return ::core::ptr::null_mut::<zend_object_iterator>();
    }
    iterator = (if 0 != 0 {
        if ::core::mem::size_of::<zend_object_iterator>() as usize <= 8 as usize {
            _emalloc_8()
        } else if ::core::mem::size_of::<zend_object_iterator>() as usize <= 16 as usize {
            _emalloc_16()
        } else if ::core::mem::size_of::<zend_object_iterator>() as usize <= 24 as usize {
            _emalloc_24()
        } else if ::core::mem::size_of::<zend_object_iterator>() as usize <= 32 as usize {
            _emalloc_32()
        } else if ::core::mem::size_of::<zend_object_iterator>() as usize <= 40 as usize {
            _emalloc_40()
        } else if ::core::mem::size_of::<zend_object_iterator>() as usize <= 48 as usize {
            _emalloc_48()
        } else if ::core::mem::size_of::<zend_object_iterator>() as usize <= 56 as usize {
            _emalloc_56()
        } else if ::core::mem::size_of::<zend_object_iterator>() as usize <= 64 as usize {
            _emalloc_64()
        } else if ::core::mem::size_of::<zend_object_iterator>() as usize <= 80 as usize {
            _emalloc_80()
        } else if ::core::mem::size_of::<zend_object_iterator>() as usize <= 96 as usize {
            _emalloc_96()
        } else if ::core::mem::size_of::<zend_object_iterator>() as usize <= 112 as usize {
            _emalloc_112()
        } else if ::core::mem::size_of::<zend_object_iterator>() as usize <= 128 as usize {
            _emalloc_128()
        } else if ::core::mem::size_of::<zend_object_iterator>() as usize <= 160 as usize {
            _emalloc_160()
        } else if ::core::mem::size_of::<zend_object_iterator>() as usize <= 192 as usize {
            _emalloc_192()
        } else if ::core::mem::size_of::<zend_object_iterator>() as usize <= 224 as usize {
            _emalloc_224()
        } else if ::core::mem::size_of::<zend_object_iterator>() as usize <= 256 as usize {
            _emalloc_256()
        } else if ::core::mem::size_of::<zend_object_iterator>() as usize <= 320 as usize {
            _emalloc_320()
        } else if ::core::mem::size_of::<zend_object_iterator>() as usize <= 384 as usize {
            _emalloc_384()
        } else if ::core::mem::size_of::<zend_object_iterator>() as usize <= 448 as usize {
            _emalloc_448()
        } else if ::core::mem::size_of::<zend_object_iterator>() as usize <= 512 as usize {
            _emalloc_512()
        } else if ::core::mem::size_of::<zend_object_iterator>() as usize <= 640 as usize {
            _emalloc_640()
        } else if ::core::mem::size_of::<zend_object_iterator>() as usize <= 768 as usize {
            _emalloc_768()
        } else if ::core::mem::size_of::<zend_object_iterator>() as usize <= 896 as usize {
            _emalloc_896()
        } else if ::core::mem::size_of::<zend_object_iterator>() as usize <= 1024 as usize {
            _emalloc_1024()
        } else if ::core::mem::size_of::<zend_object_iterator>() as usize <= 1280 as usize {
            _emalloc_1280()
        } else if ::core::mem::size_of::<zend_object_iterator>() as usize <= 1536 as usize {
            _emalloc_1536()
        } else if ::core::mem::size_of::<zend_object_iterator>() as usize <= 1792 as usize {
            _emalloc_1792()
        } else if ::core::mem::size_of::<zend_object_iterator>() as usize <= 2048 as usize {
            _emalloc_2048()
        } else if ::core::mem::size_of::<zend_object_iterator>() as usize <= 2560 as usize {
            _emalloc_2560()
        } else if ::core::mem::size_of::<zend_object_iterator>() as usize <= 3072 as usize {
            _emalloc_3072()
        } else if ::core::mem::size_of::<zend_object_iterator>() as usize <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(::core::mem::size_of::<zend_object_iterator>() as size_t)
        } else {
            _emalloc_huge(::core::mem::size_of::<zend_object_iterator>() as size_t)
        }
    } else {
        _emalloc(::core::mem::size_of::<zend_object_iterator>() as size_t)
    }) as *mut zend_object_iterator;
    zend_iterator_init(iterator as *mut zend_object_iterator);
    (*iterator).funcs = &raw const zend_generator_iterator_functions;
    let mut __z: *mut zval = &raw mut (*iterator).data;
    let mut __o: *mut zend_object = (*object).value.obj as *mut zend_object;
    zend_gc_addref(&raw mut (*__o).gc);
    (*__z).value.obj = __o as *mut zend_object;
    (*__z).u1.type_info = IS_OBJECT_EX as uint32_t;
    return iterator;
}
#[no_mangle]
pub unsafe extern "C" fn zend_register_generator_ce() {
    zend_ce_generator = register_class_Generator(zend_ce_iterator);
    (*zend_ce_generator).c2rust_unnamed_0.create_object = Some(
        zend_generator_create as unsafe extern "C" fn(*mut zend_class_entry) -> *mut zend_object,
    )
        as Option<unsafe extern "C" fn(*mut zend_class_entry) -> *mut zend_object>;
    (*zend_ce_generator).get_iterator = Some(
        zend_generator_get_iterator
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
    (*zend_ce_generator).default_object_handlers = &raw mut zend_generator_handlers;
    memcpy(
        &raw mut zend_generator_handlers as *mut ::core::ffi::c_void,
        &raw const std_object_handlers as *const ::core::ffi::c_void,
        ::core::mem::size_of::<zend_object_handlers>() as size_t,
    );
    zend_generator_handlers.free_obj =
        Some(zend_generator_free_storage as unsafe extern "C" fn(*mut zend_object) -> ())
            as zend_object_free_obj_t;
    zend_generator_handlers.dtor_obj =
        Some(zend_generator_dtor_storage as unsafe extern "C" fn(*mut zend_object) -> ())
            as zend_object_dtor_obj_t;
    zend_generator_handlers.get_gc = Some(
        zend_generator_get_gc
            as unsafe extern "C" fn(
                *mut zend_object,
                *mut *mut zval,
                *mut ::core::ffi::c_int,
            ) -> *mut HashTable,
    ) as zend_object_get_gc_t;
    zend_generator_handlers.clone_obj = None;
    zend_generator_handlers.get_constructor = Some(
        zend_generator_get_constructor
            as unsafe extern "C" fn(*mut zend_object) -> *mut zend_function,
    ) as zend_object_get_constructor_t;
    zend_ce_ClosedGeneratorException = register_class_ClosedGeneratorException(zend_ce_exception);
}
static mut ZEND_GENERATOR_CURRENTLY_RUNNING: uint8_t = 0x1 as uint8_t;
static mut ZEND_GENERATOR_FORCED_CLOSE: uint8_t = 0x2 as uint8_t;
static mut ZEND_GENERATOR_AT_FIRST_YIELD: uint8_t = 0x4 as uint8_t;
static mut ZEND_GENERATOR_DO_INIT: uint8_t = 0x8 as uint8_t;
static mut ZEND_GENERATOR_IN_FIBER: uint8_t = 0x10 as uint8_t;
#[inline(always)]
unsafe extern "C" fn zend_generator_get_current(
    mut generator: *mut zend_generator,
) -> *mut zend_generator {
    if crate::zend_type_core::ptr_is_absent((*generator).node.parent.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return generator;
    }
    let mut root: *mut zend_generator = (*generator).node.ptr.root;
    if crate::zend_type_core::ptr_is_absent(root.is_null()) {
        root = zend_generator_update_root(generator);
    }
    if crate::zend_type_core::ptr_is_present((*root).execute_data.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return root;
    }
    return zend_generator_update_current(generator);
}
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_observer_fcall_end(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    if execute_data == executor_globals.current_observed_frame {
        zend_observer_fcall_end_prechecked(execute_data, return_value);
    }
}
static mut arginfo_class_Generator_rewind: [zend_internal_arg_info; 1] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 1];
static mut arginfo_class_Generator_valid: [zend_internal_arg_info; 1] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 1];
static mut arginfo_class_Generator_current: [zend_internal_arg_info; 1] =
    [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            type_mask: 0,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }; 1];
static mut arginfo_class_Generator_send: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_class_Generator_throw: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_class_Generator___debugInfo: [zend_internal_arg_info; 1] =
    [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            type_mask: 0,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }; 1];
static mut class_Generator_methods: [zend_function_entry; 10] = [_zend_function_entry {
    fname: ::core::ptr::null::<::core::ffi::c_char>(),
    handler: None,
    arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
    num_args: 0,
    flags: 0,
    frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
    doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
}; 10];
unsafe extern "C" fn register_class_Generator(
    mut class_entry_Iterator: *mut zend_class_entry,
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
        b"Generator\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"Generator\0" as *const u8 as *const ::core::ffi::c_char),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    ce.default_object_handlers = &raw const std_object_handlers;
    ce.info.internal.builtin_functions = &raw const class_Generator_methods
        as *const zend_function_entry
        as *const _zend_function_entry;
    class_entry = zend_register_internal_class_with_flags(
        &raw mut ce,
        ::core::ptr::null_mut::<zend_class_entry>(),
        (ZEND_ACC_FINAL | ZEND_ACC_NO_DYNAMIC_PROPERTIES | ZEND_ACC_NOT_SERIALIZABLE) as uint32_t,
    );
    zend_class_implements(class_entry, 1 as ::core::ffi::c_int, class_entry_Iterator);
    return class_entry;
}
unsafe extern "C" fn register_class_ClosedGeneratorException(
    mut class_entry_Exception: *mut zend_class_entry,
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
        b"ClosedGeneratorException\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"ClosedGeneratorException\0" as *const u8 as *const ::core::ffi::c_char),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    ce.default_object_handlers = &raw const std_object_handlers;
    ce.info.internal.builtin_functions = ::core::ptr::null::<_zend_function_entry>();
    class_entry =
        zend_register_internal_class_with_flags(&raw mut ce, class_entry_Exception, 0 as uint32_t);
    return class_entry;
}
pub const ZEND_MM_CHUNK_SIZE: size_t =
    (2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int =
    4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t =
    ZEND_MM_CHUNK_SIZE.wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
unsafe extern "C" fn run_static_initializers() {
    class_Generator_methods = [
        _zend_function_entry {
            fname: b"rewind\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Generator_rewind
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_Generator_rewind as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"valid\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Generator_valid
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_Generator_valid as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"current\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Generator_current
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_Generator_current as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"key\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Generator_key as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_Generator_current as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"next\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Generator_next as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_Generator_rewind as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"send\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Generator_send as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_Generator_send as *const _zend_internal_arg_info,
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
                zim_Generator_throw
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_Generator_throw as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"getReturn\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Generator_getReturn
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_Generator_current as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"__debugInfo\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Generator___debugInfo
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_Generator___debugInfo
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
    arginfo_class_Generator___debugInfo = [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: NULL,
            type_mask: (if 7 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                    as uint32_t
            } else {
                (if 7 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                    (1 as uint32_t) << 21 as ::core::ffi::c_int
                } else {
                    (if 7 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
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
                        (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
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
    arginfo_class_Generator_current = [_zend_internal_arg_info {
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
    arginfo_class_Generator_throw = [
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
    arginfo_class_Generator_send = [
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
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_class_Generator_rewind = [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: NULL,
            type_mask: (if 14 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                    as uint32_t
            } else {
                (if 14 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                    (1 as uint32_t) << 21 as ::core::ffi::c_int
                } else {
                    (if 14 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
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
                        (1 as ::core::ffi::c_int) << 14 as ::core::ffi::c_int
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
    arginfo_class_Generator_valid = [_zend_internal_arg_info {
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
}
#[used]
#[cfg_attr(target_os = "linux", link_section = ".init_array")]
#[cfg_attr(target_os = "windows", link_section = ".CRT$XIB")]
#[cfg_attr(target_os = "macos", link_section = "__DATA,__mod_init_func")]
static INIT_ARRAY: [unsafe extern "C" fn(); 1] = [run_static_initializers];
