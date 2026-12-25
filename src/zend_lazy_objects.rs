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

extern "C" {
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn zend_get_properties_no_lazy_init(zobj: *mut zend_object) -> *mut HashTable;
    fn rebuild_object_properties_internal(zobj: *mut zend_object) -> *mut HashTable;
    fn zend_throw_error(
        exception_ce: *mut zend_class_entry,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn zend_type_error(format: *const ::core::ffi::c_char, ...);
    static mut zend_standard_class_def: *mut zend_class_entry;
    fn zend_zval_value_name(arg: *const zval) -> *const ::core::ffi::c_char;
    fn zend_release_fcall_info_cache(fcc: *mut zend_fcall_info_cache);
    fn zend_update_class_constants(class_type: *mut zend_class_entry) -> zend_result;
    fn object_init_ex(arg: *mut zval, ce: *mut zend_class_entry) -> zend_result;
    fn zend_call_known_function(
        fn_0: *mut zend_function,
        object: *mut zend_object,
        called_scope: *mut zend_class_entry,
        retval_ptr: *mut zval,
        param_count: uint32_t,
        params: *mut zval,
        named_params: *mut HashTable,
    );
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn _zend_hash_init(
        ht: *mut HashTable,
        nSize: uint32_t,
        pDestructor: dtor_func_t,
        persistent: bool,
    );
    fn zend_hash_destroy(ht: *mut HashTable);
    fn zend_hash_str_add(
        ht: *mut HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_index_add_new(ht: *mut HashTable, h: zend_ulong, pData: *mut zval) -> *mut zval;
    fn zend_hash_reverse_apply(ht: *mut HashTable, apply_func: apply_func_t);
    fn zend_hash_index_del(ht: *mut HashTable, h: zend_ulong) -> zend_result;
    fn zend_hash_index_find(ht: *const HashTable, h: zend_ulong) -> *mut zval;
    fn _zend_new_array_0() -> *mut HashTable;
    fn _zend_new_array(size: uint32_t) -> *mut HashTable;
    fn zend_array_dup(source: *const HashTable) -> *mut HashTable;
    fn zend_array_destroy(ht: *mut HashTable);
    fn rc_dtor_func(p: *mut zend_refcounted);
    fn zval_ptr_dtor(zval_ptr: *mut zval);
    fn gc_possible_root(ref_0: *mut zend_refcounted);
    fn zend_get_gc_buffer_create() -> *mut zend_get_gc_buffer;
    fn zend_get_gc_buffer_grow(gc_buffer: *mut zend_get_gc_buffer);
    static mut compiler_globals: _zend_compiler_globals;
    static mut executor_globals: zend_executor_globals;
    fn zend_ref_add_type_source(
        source_list: *mut zend_property_info_source_list,
        prop: *mut zend_property_info,
    );
    fn instanceof_function_slow(
        instance_ce: *const zend_class_entry,
        ce: *const zend_class_entry,
    ) -> bool;
    fn zend_objects_store_del(object: *mut zend_object);
    fn zend_get_property_info_for_slot_slow(
        obj: *mut zend_object,
        slot: *mut zval,
    ) -> *mut zend_property_info;
    fn zend_objects_new(ce: *mut zend_class_entry) -> *mut zend_object;
    fn zend_objects_destroy_object(object: *mut zend_object);
    fn zend_objects_clone_obj(object: *mut zend_object) -> *mut zend_object;
    fn zend_object_dtor_dynamic_properties(object: *mut zend_object);
    fn zend_object_dtor_property(object: *mut zend_object, p: *mut zval);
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
pub type intptr_t = isize;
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
pub type apply_func_t = Option<unsafe extern "C" fn(*mut zval) -> ::core::ffi::c_int>;
pub type zend_error_handling_t = ::core::ffi::c_uint;
pub const EH_THROW: zend_error_handling_t = 1;
pub const EH_NORMAL: zend_error_handling_t = 0;
pub type zend_property_hook_kind = ::core::ffi::c_uint;
pub const ZEND_PROPERTY_HOOK_SET: zend_property_hook_kind = 1;
pub const ZEND_PROPERTY_HOOK_GET: zend_property_hook_kind = 0;
pub type zend_lazy_object_flags_t = uint8_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_lazy_objects_store {
    pub infos: HashTable,
}
pub type zend_lazy_objects_store = _zend_lazy_objects_store;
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
pub type zend_lazy_object_info = _zend_lazy_object_info;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_lazy_object_info {
    pub u: C2RustUnnamed_15,
    pub flags: zend_lazy_object_flags_t,
    pub lazy_properties_count: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_15 {
    pub initializer: C2RustUnnamed_16,
    pub instance: *mut zend_object,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_16 {
    pub fcc: zend_fcall_info_cache,
    pub zv: zval,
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
pub type zend_file_context = _zend_file_context;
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
pub type zend_declarables = _zend_declarables;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_declarables {
    pub ticks: zend_long,
}
pub type zend_oparray_context = _zend_oparray_context;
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
pub type zend_brk_cont_element = _zend_brk_cont_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_brk_cont_element {
    pub start: ::core::ffi::c_int,
    pub cont: ::core::ffi::c_int,
    pub brk: ::core::ffi::c_int,
    pub parent: ::core::ffi::c_int,
    pub is_switch: bool,
}
pub const _ZEND_TYPE_MASK: ::core::ffi::c_uint =
    ((1 as ::core::ffi::c_uint) << 25 as ::core::ffi::c_int).wrapping_sub(1 as ::core::ffi::c_uint);
pub const HT_MIN_SIZE: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const IS_UNDEF: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_OBJECT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const IS_REFERENCE: ::core::ffi::c_int = 10 as ::core::ffi::c_int;
pub const IS_INDIRECT: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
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
pub const IS_OBJECT_EX: ::core::ffi::c_int = IS_OBJECT
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT
    | IS_TYPE_COLLECTABLE << Z_TYPE_FLAGS_SHIFT;
pub const IS_STR_INTERNED: ::core::ffi::c_int = GC_IMMUTABLE;
pub const IS_ARRAY_IMMUTABLE: ::core::ffi::c_int = GC_IMMUTABLE;
pub const IS_OBJ_DESTRUCTOR_CALLED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int;
pub const IS_OBJ_LAZY_UNINITIALIZED: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 31 as ::core::ffi::c_int;
pub const IS_OBJ_LAZY_PROXY: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 30 as ::core::ffi::c_int;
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
unsafe extern "C" fn zend_gc_try_addref(mut p: *mut zend_refcounted_h) {
    if crate::zend_type_core::flags_are_clear((*p).u.type_info, GC_IMMUTABLE as uint32_t) {
        (*p).refcount = (*p).refcount.wrapping_add(1);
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
pub const IS_PROP_UNINIT: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const IS_PROP_REINITABLE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const IS_PROP_LAZY: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_std_get_properties_ex(mut object: *mut zend_object) -> *mut HashTable {
    if zend_lazy_object_must_init(object) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return zend_lazy_object_get_properties(object);
    }
    if crate::zend_type_core::ptr_is_absent((*object).properties.is_null()) {
        return rebuild_object_properties_internal(object);
    }
    return (*object).properties;
}
pub const ZEND_ACC_FINAL: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int;
pub const ZEND_ACC_READONLY: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int;
pub const ZEND_ACC_HAS_AST_PROPERTIES: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int;
pub const ZEND_LAZY_OBJECT_STRATEGY_PROXY: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const ZEND_LAZY_OBJECT_INITIALIZED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
pub const ZEND_LAZY_OBJECT_SKIP_DESTRUCTOR: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_object_is_lazy(mut obj: *const zend_object) -> bool {
    return (*obj).extra_flags
        & (IS_OBJ_LAZY_UNINITIALIZED as uint32_t | IS_OBJ_LAZY_PROXY as uint32_t)
        != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_object_is_lazy_proxy(mut obj: *const zend_object) -> bool {
    return crate::zend_type_core::flags_any_set((*obj).extra_flags, IS_OBJ_LAZY_PROXY as uint32_t);
}
#[inline(always)]
unsafe extern "C" fn zend_lazy_object_initialized(mut obj: *const zend_object) -> bool {
    return crate::zend_type_core::flags_are_clear((*obj).extra_flags, IS_OBJ_LAZY_UNINITIALIZED as uint32_t);
}
#[inline(always)]
unsafe extern "C" fn zend_lazy_object_must_init(mut obj: *const zend_object) -> bool {
    return zend_object_is_lazy(obj);
}
#[inline(always)]
unsafe extern "C" fn zend_class_default_properties_table(
    mut ce: *mut zend_class_entry,
) -> *mut zval {
    if crate::zend_type_core::flags_any_set((*ce).ce_flags, ZEND_ACC_HAS_AST_PROPERTIES as uint32_t)
        && crate::zend_type_core::ptr_is_present((*ce).mutable_data__ptr.is_null())
    {
        let mut mutable_data: *mut zend_class_mutable_data =
            *((compiler_globals.map_ptr_base as *mut ::core::ffi::c_char)
                .offset((*ce).mutable_data__ptr as intptr_t as isize)
                as *mut *mut ::core::ffi::c_void) as *mut zend_class_mutable_data;
        return (*mutable_data).default_properties_table as *mut zval;
    } else {
        return (*ce).default_properties_table as *mut zval;
    };
}
pub const empty_fcall_info_cache: zend_fcall_info_cache = _zend_fcall_info_cache {
    function_handler: ::core::ptr::null_mut::<zend_function>(),
    calling_scope: ::core::ptr::null_mut::<zend_class_entry>(),
    called_scope: ::core::ptr::null_mut::<zend_class_entry>(),
    object: ::core::ptr::null_mut::<zend_object>(),
    closure: ::core::ptr::null_mut::<zend_object>(),
};
#[inline(always)]
unsafe extern "C" fn zend_fcc_addref(mut fcc: *mut zend_fcall_info_cache) {
    if ((*fcc).function_handler == &raw mut executor_globals.trampoline) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        let mut copy: *mut zend_function = (if 0 != 0 {
            if ::core::mem::size_of::<zend_function>() as usize <= 8 as usize {
                _emalloc_8()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 16 as usize {
                _emalloc_16()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 24 as usize {
                _emalloc_24()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 32 as usize {
                _emalloc_32()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 40 as usize {
                _emalloc_40()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 48 as usize {
                _emalloc_48()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 56 as usize {
                _emalloc_56()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 64 as usize {
                _emalloc_64()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 80 as usize {
                _emalloc_80()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 96 as usize {
                _emalloc_96()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 112 as usize {
                _emalloc_112()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 128 as usize {
                _emalloc_128()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 160 as usize {
                _emalloc_160()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 192 as usize {
                _emalloc_192()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 224 as usize {
                _emalloc_224()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 256 as usize {
                _emalloc_256()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 320 as usize {
                _emalloc_320()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 384 as usize {
                _emalloc_384()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 448 as usize {
                _emalloc_448()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 512 as usize {
                _emalloc_512()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 640 as usize {
                _emalloc_640()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 768 as usize {
                _emalloc_768()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 896 as usize {
                _emalloc_896()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 1024 as usize {
                _emalloc_1024()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 1280 as usize {
                _emalloc_1280()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 1536 as usize {
                _emalloc_1536()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 1792 as usize {
                _emalloc_1792()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 2048 as usize {
                _emalloc_2048()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 2560 as usize {
                _emalloc_2560()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 3072 as usize {
                _emalloc_3072()
            } else if ::core::mem::size_of::<zend_function>() as usize <= ZEND_MM_MAX_LARGE_SIZE {
                _emalloc_large(::core::mem::size_of::<zend_function>() as size_t)
            } else {
                _emalloc_huge(::core::mem::size_of::<zend_function>() as size_t)
            }
        } else {
            _emalloc(::core::mem::size_of::<zend_function>() as size_t)
        }) as *mut zend_function;
        memcpy(
            copy as *mut ::core::ffi::c_void,
            (*fcc).function_handler as *const ::core::ffi::c_void,
            ::core::mem::size_of::<zend_function>() as size_t,
        );
        (*(*fcc).function_handler).common.function_name = ::core::ptr::null_mut::<zend_string>();
        (*fcc).function_handler = copy;
    }
    if crate::zend_type_core::ptr_is_present((*fcc).object.is_null()) {
        zend_gc_addref(&raw mut (*(*fcc).object).gc);
    }
    if crate::zend_type_core::ptr_is_present((*fcc).closure.is_null()) {
        zend_gc_addref(&raw mut (*(*fcc).closure).gc);
    }
}
#[inline(always)]
unsafe extern "C" fn zend_fcc_dup(
    mut dest: *mut zend_fcall_info_cache,
    mut src: *const zend_fcall_info_cache,
) {
    memcpy(
        dest as *mut ::core::ffi::c_void,
        src as *const ::core::ffi::c_void,
        ::core::mem::size_of::<zend_fcall_info_cache>() as size_t,
    );
    zend_fcc_addref(dest);
}
#[inline(always)]
unsafe extern "C" fn zend_fcc_dtor(mut fcc: *mut zend_fcall_info_cache) {
    if crate::zend_type_core::ptr_is_present((*fcc).object.is_null()) {
        zend_object_release((*fcc).object);
    }
    zend_release_fcall_info_cache(fcc);
    if crate::zend_type_core::ptr_is_present((*fcc).closure.is_null()) {
        zend_object_release((*fcc).closure);
    }
    *fcc = empty_fcall_info_cache;
}
#[inline(always)]
unsafe extern "C" fn zend_call_known_fcc(
    mut fcc: *const zend_fcall_info_cache,
    mut retval_ptr: *mut zval,
    mut param_count: uint32_t,
    mut params: *mut zval,
    mut named_params: *mut HashTable,
) {
    let mut func: *mut zend_function = (*fcc).function_handler;
    if ((*func).common.fn_flags
        & ((1 as ::core::ffi::c_int) << 18 as ::core::ffi::c_int) as uint32_t
        != 0) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        func = (if 0 != 0 {
            if ::core::mem::size_of::<zend_function>() as usize <= 8 as usize {
                _emalloc_8()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 16 as usize {
                _emalloc_16()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 24 as usize {
                _emalloc_24()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 32 as usize {
                _emalloc_32()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 40 as usize {
                _emalloc_40()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 48 as usize {
                _emalloc_48()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 56 as usize {
                _emalloc_56()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 64 as usize {
                _emalloc_64()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 80 as usize {
                _emalloc_80()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 96 as usize {
                _emalloc_96()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 112 as usize {
                _emalloc_112()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 128 as usize {
                _emalloc_128()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 160 as usize {
                _emalloc_160()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 192 as usize {
                _emalloc_192()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 224 as usize {
                _emalloc_224()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 256 as usize {
                _emalloc_256()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 320 as usize {
                _emalloc_320()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 384 as usize {
                _emalloc_384()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 448 as usize {
                _emalloc_448()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 512 as usize {
                _emalloc_512()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 640 as usize {
                _emalloc_640()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 768 as usize {
                _emalloc_768()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 896 as usize {
                _emalloc_896()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 1024 as usize {
                _emalloc_1024()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 1280 as usize {
                _emalloc_1280()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 1536 as usize {
                _emalloc_1536()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 1792 as usize {
                _emalloc_1792()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 2048 as usize {
                _emalloc_2048()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 2560 as usize {
                _emalloc_2560()
            } else if ::core::mem::size_of::<zend_function>() as usize <= 3072 as usize {
                _emalloc_3072()
            } else if ::core::mem::size_of::<zend_function>() as usize <= ZEND_MM_MAX_LARGE_SIZE {
                _emalloc_large(::core::mem::size_of::<zend_function>() as size_t)
            } else {
                _emalloc_huge(::core::mem::size_of::<zend_function>() as size_t)
            }
        } else {
            _emalloc(::core::mem::size_of::<zend_function>() as size_t)
        }) as *mut zend_function;
        memcpy(
            func as *mut ::core::ffi::c_void,
            (*fcc).function_handler as *const ::core::ffi::c_void,
            ::core::mem::size_of::<zend_function>() as size_t,
        );
        zend_string_addref((*func).op_array.function_name as *mut zend_string);
    }
    zend_call_known_function(
        func,
        (*fcc).object,
        (*fcc).called_scope,
        retval_ptr,
        param_count,
        params,
        named_params,
    );
}
#[inline(always)]
unsafe extern "C" fn zend_string_addref(mut s: *mut zend_string) -> uint32_t {
    if crate::zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        return zend_gc_addref(&raw mut (*s).gc);
    }
    return 1 as uint32_t;
}
pub const ZEND_HASH_APPLY_REMOVE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const ZEND_HASH_APPLY_STOP: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_hash_num_elements(mut ht: *const HashTable) -> uint32_t {
    return (*ht).nNumOfElements;
}
#[inline(always)]
unsafe extern "C" fn zend_array_release(mut array: *mut zend_array) {
    if crate::zend_type_core::flags_are_clear(zval_gc_flags((*array).gc.u.type_info), IS_ARRAY_IMMUTABLE as uint32_t) {
        if zend_gc_delref(&raw mut (*array).gc) == 0 as uint32_t {
            zend_array_destroy(array as *mut HashTable);
        }
    }
}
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
unsafe extern "C" fn zend_hash_index_find_ptr(
    mut ht: *const HashTable,
    mut h: zend_ulong,
) -> *mut ::core::ffi::c_void {
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    zv = zend_hash_index_find(ht, h);
    if crate::zend_type_core::ptr_is_present(zv.is_null()) {
        return (*zv).value.ptr;
    } else {
        return NULL;
    };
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
unsafe extern "C" fn zend_lazy_object_info_dtor_func(mut pElement: *mut zval) {
    let mut info: *mut zend_lazy_object_info = (*pElement).value.ptr as *mut zend_lazy_object_info;
    if crate::zend_type_core::flags_any_set((*info).flags as ::core::ffi::c_int, ZEND_LAZY_OBJECT_INITIALIZED) {
        zend_object_release((*info).u.instance);
    } else {
        zval_ptr_dtor(&raw mut (*info).u.initializer.zv);
        zend_fcc_dtor(&raw mut (*info).u.initializer.fcc);
    }
    _efree(info as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn zend_lazy_objects_init(mut store: *mut zend_lazy_objects_store) {
    _zend_hash_init(
        &raw mut (*store).infos,
        8 as uint32_t,
        Some(zend_lazy_object_info_dtor_func as unsafe extern "C" fn(*mut zval) -> ()),
        0 as ::core::ffi::c_int != 0,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zend_lazy_objects_destroy(mut store: *mut zend_lazy_objects_store) {
    zend_hash_destroy(&raw mut (*store).infos);
}
unsafe extern "C" fn zend_lazy_object_set_info(
    mut obj: *const zend_object,
    mut info: *mut zend_lazy_object_info,
) {
    let mut zv: *mut zval = zend_hash_index_add_new_ptr(
        &raw mut executor_globals.lazy_objects_store.infos,
        (*obj).handle as zend_ulong,
        info as *mut ::core::ffi::c_void,
    ) as *mut zval;
}
unsafe extern "C" fn zend_lazy_object_get_info(
    mut obj: *const zend_object,
) -> *mut zend_lazy_object_info {
    let mut info: *mut zend_lazy_object_info = zend_hash_index_find_ptr(
        &raw mut executor_globals.lazy_objects_store.infos,
        (*obj).handle as zend_ulong,
    ) as *mut zend_lazy_object_info;
    return info;
}
unsafe extern "C" fn zend_lazy_object_has_stale_info(mut obj: *const zend_object) -> bool {
    return !zend_hash_index_find_ptr(
        &raw mut executor_globals.lazy_objects_store.infos,
        (*obj).handle as zend_ulong,
    )
    .is_null();
}
#[no_mangle]
pub unsafe extern "C" fn zend_lazy_object_get_initializer_zv(
    mut obj: *mut zend_object,
) -> *mut zval {
    let mut info: *mut zend_lazy_object_info = zend_lazy_object_get_info(obj);
    return &raw mut (*info).u.initializer.zv;
}
unsafe extern "C" fn zend_lazy_object_get_initializer_fcc(
    mut obj: *mut zend_object,
) -> *mut zend_fcall_info_cache {
    let mut info: *mut zend_lazy_object_info = zend_lazy_object_get_info(obj);
    return &raw mut (*info).u.initializer.fcc;
}
#[no_mangle]
pub unsafe extern "C" fn zend_lazy_object_get_instance(
    mut obj: *mut zend_object,
) -> *mut zend_object {
    if zend_object_is_lazy_proxy(obj) {
        let mut info: *mut zend_lazy_object_info = zend_lazy_object_get_info(obj);
        return (*info).u.instance;
    }
    return obj;
}
#[no_mangle]
pub unsafe extern "C" fn zend_lazy_object_get_flags(
    mut obj: *const zend_object,
) -> zend_lazy_object_flags_t {
    return (*zend_lazy_object_get_info(obj)).flags;
}
#[no_mangle]
pub unsafe extern "C" fn zend_lazy_object_del_info(mut obj: *const zend_object) {
    let mut res: zend_result = zend_hash_index_del(
        &raw mut executor_globals.lazy_objects_store.infos,
        (*obj).handle as zend_ulong,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zend_lazy_object_decr_lazy_props(mut obj: *const zend_object) -> bool {
    let mut info: *mut zend_lazy_object_info = zend_lazy_object_get_info(obj);
    (*info).lazy_properties_count -= 1;
    return (*info).lazy_properties_count == 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn zend_class_can_be_lazy(mut ce: *const zend_class_entry) -> bool {
    if (crate::zend_type_core::value_is_one((*ce).type_0 as ::core::ffi::c_int)
        && ce != zend_standard_class_def as *const zend_class_entry) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        return false_0 != 0;
    }
    let mut parent: *mut zend_class_entry = (*ce).c2rust_unnamed.parent as *mut zend_class_entry;
    while crate::zend_type_core::ptr_is_present(parent.is_null()) {
        if (crate::zend_type_core::value_is_one((*parent).type_0 as ::core::ffi::c_int)
            && parent != zend_standard_class_def) as ::core::ffi::c_int
            as ::core::ffi::c_long
            != 0
        {
            return false_0 != 0;
        }
        parent = (*parent).c2rust_unnamed.parent as *mut zend_class_entry;
    }
    return true_0 != 0;
}
unsafe extern "C" fn zlo_hash_remove_dyn_props_func(mut pDest: *mut zval) -> ::core::ffi::c_int {
    if zval_get_type(pDest) as ::core::ffi::c_int == IS_INDIRECT {
        return ZEND_HASH_APPLY_STOP;
    }
    return ZEND_HASH_APPLY_REMOVE;
}
unsafe extern "C" fn zlo_is_iterating(mut object: *mut zend_object) -> bool {
    if crate::zend_type_core::ptr_is_present((*object).properties.is_null())
        && crate::zend_type_core::value_is_nonzero((*(*object).properties).u.v.nIteratorsCount as ::core::ffi::c_int)
    {
        return true_0 != 0;
    }
    if crate::zend_type_core::value_is_nonzero(zend_object_is_lazy_proxy(object) as ::core::ffi::c_int)
        && crate::zend_type_core::value_is_nonzero(zend_lazy_object_initialized(object) as ::core::ffi::c_int)
    {
        return zlo_is_iterating(zend_lazy_object_get_instance(object));
    }
    return false_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn zend_object_make_lazy(
    mut obj: *mut zend_object,
    mut reflection_ce: *mut zend_class_entry,
    mut initializer_zv: *mut zval,
    mut initializer_fcc: *mut zend_fcall_info_cache,
    mut flags: zend_lazy_object_flags_t,
) -> *mut zend_object {
    if (crate::zend_type_core::value_is_one((*reflection_ce).type_0 as ::core::ffi::c_int)
        && reflection_ce != zend_standard_class_def) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Cannot make instance of internal class lazy: %s is internal\0" as *const u8
                as *const ::core::ffi::c_char,
            &raw mut (*(*reflection_ce).name).val as *mut ::core::ffi::c_char,
        );
        return ::core::ptr::null_mut::<zend_object>();
    }
    let mut parent: *mut zend_class_entry =
        (*reflection_ce).c2rust_unnamed.parent as *mut zend_class_entry;
    while crate::zend_type_core::ptr_is_present(parent.is_null()) {
        if (crate::zend_type_core::value_is_one((*parent).type_0 as ::core::ffi::c_int)
            && parent != zend_standard_class_def) as ::core::ffi::c_int
            as ::core::ffi::c_long
            != 0
        {
            zend_throw_error(
                ::core::ptr::null_mut::<zend_class_entry>(),
                b"Cannot make instance of internal class lazy: %s inherits internal class %s\0"
                    as *const u8 as *const ::core::ffi::c_char,
                &raw mut (*(*reflection_ce).name).val as *mut ::core::ffi::c_char,
                &raw mut (*(*parent).name).val as *mut ::core::ffi::c_char,
            );
            return ::core::ptr::null_mut::<zend_object>();
        }
        parent = (*parent).c2rust_unnamed.parent as *mut zend_class_entry;
    }
    let mut lazy_properties_count: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    if crate::zend_type_core::ptr_is_absent(obj.is_null()) {
        if ((*reflection_ce).ce_flags
            & ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 28 as ::core::ffi::c_int) as uint32_t
            != 0) as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            let mut zobj: zval = _zval_struct {
                value: _zend_value { lval: 0 },
                u1: C2RustUnnamed_0 { type_info: 0 },
                u2: C2RustUnnamed { next: 0 },
            };
            let mut result: zend_result = object_init_ex(&raw mut zobj, reflection_ce);
            return ::core::ptr::null_mut::<zend_object>();
        }
        if (zend_update_class_constants(reflection_ce) as ::core::ffi::c_int
            != SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
            as ::core::ffi::c_long
            != 0
        {
            return ::core::ptr::null_mut::<zend_object>();
        }
        obj = zend_objects_new(reflection_ce);
        let mut i: ::core::ffi::c_int =
            (*(*obj).ce).default_properties_count - 1 as ::core::ffi::c_int;
        while i >= 0 as ::core::ffi::c_int {
            let mut p: *mut zval =
                (&raw mut (*obj).properties_table as *mut zval).offset(i as isize) as *mut zval;
            (*p).u1.type_info = IS_UNDEF as uint32_t;
            (*p).u2.extra = 0 as uint32_t;
            let mut prop_info: *mut zend_property_info =
                *(*(*obj).ce).properties_info_table.offset(i as isize) as *mut zend_property_info;
            if crate::zend_type_core::ptr_is_present(prop_info.is_null()) {
                let mut p_0: *mut zval = (&raw mut (*obj).properties_table as *mut zval).offset(
                    ((*prop_info).offset.wrapping_sub((40 as usize).wrapping_add(
                        (::core::mem::size_of::<zval>() as usize).wrapping_mul(0 as usize),
                    ) as uint32_t) as usize)
                        .wrapping_div(::core::mem::size_of::<zval>() as usize)
                        as isize,
                ) as *mut zval;
                (*p_0).u2.extra = (IS_PROP_UNINIT | IS_PROP_LAZY) as uint32_t;
                lazy_properties_count += 1;
            }
            i -= 1;
        }
    } else {
        if zlo_is_iterating(obj) {
            zend_throw_error(
                ::core::ptr::null_mut::<zend_class_entry>(),
                b"Can not reset an object during property iteration\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return ::core::ptr::null_mut::<zend_object>();
        }
        if zend_object_is_lazy(obj) {
            (*obj).extra_flags = ((*obj).extra_flags as ::core::ffi::c_uint
                & !(IS_OBJ_LAZY_UNINITIALIZED | IS_OBJ_LAZY_PROXY))
                as uint32_t;
            zend_lazy_object_del_info(obj);
        } else {
            if zend_lazy_object_has_stale_info(obj) {
                zend_throw_error(
                    ::core::ptr::null_mut::<zend_class_entry>(),
                    b"Can not reset an object while it is being initialized\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                return ::core::ptr::null_mut::<zend_object>();
            }
            if crate::zend_type_core::flags_are_clear(flags as ::core::ffi::c_int, ZEND_LAZY_OBJECT_SKIP_DESTRUCTOR)
                && crate::zend_type_core::flags_are_clear(zval_gc_flags((*obj).gc.u.type_info), IS_OBJ_DESTRUCTOR_CALLED as uint32_t)
            {
                if (*(*obj).handlers).dtor_obj
                    != Some(
                        zend_objects_destroy_object as unsafe extern "C" fn(*mut zend_object) -> (),
                    )
                    || !(*(*obj).ce).destructor.is_null()
                {
                    (*obj).gc.u.type_info |= (((1 as ::core::ffi::c_int)
                        << 8 as ::core::ffi::c_int)
                        << GC_FLAGS_SHIFT) as uint32_t;
                    zend_gc_addref(&raw mut (*obj).gc);
                    (*(*obj).handlers)
                        .dtor_obj
                        .expect("non-null function pointer")(obj);
                    zend_gc_delref(&raw mut (*obj).gc);
                    if crate::zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
                        return ::core::ptr::null_mut::<zend_object>();
                    }
                }
            }
        }
        (*obj).gc.u.type_info &=
            !(((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int) << GC_FLAGS_SHIFT) as uint32_t;
        if crate::zend_type_core::ptr_is_present((*obj).properties.is_null()) {
            if (zend_gc_refcount(&raw mut (*(*obj).properties).gc) > 1 as uint32_t)
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                if (zval_gc_flags((*(*obj).properties).gc.u.type_info)
                    & ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t
                    == 0) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    zend_gc_delref(&raw mut (*(*obj).properties).gc);
                }
                (*obj).properties = zend_array_dup((*obj).properties);
            }
            zend_hash_reverse_apply(
                (*obj).properties,
                Some(
                    zlo_hash_remove_dyn_props_func
                        as unsafe extern "C" fn(*mut zval) -> ::core::ffi::c_int,
                ),
            );
        }
        let mut current_block_79: u64;
        let mut i_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        while i_0 < (*reflection_ce).default_properties_count {
            let mut prop_info_0: *mut zend_property_info =
                *(*(*obj).ce).properties_info_table.offset(i_0 as isize) as *mut zend_property_info;
            if crate::zend_type_core::ptr_is_present(prop_info_0.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                let mut p_1: *mut zval = (&raw mut (*obj).properties_table as *mut zval).offset(
                    ((*prop_info_0)
                        .offset
                        .wrapping_sub((40 as usize).wrapping_add(
                            (::core::mem::size_of::<zval>() as usize).wrapping_mul(0 as usize),
                        ) as uint32_t) as usize)
                        .wrapping_div(::core::mem::size_of::<zval>() as usize)
                        as isize,
                ) as *mut zval;
                if zval_get_type(p_1) as ::core::ffi::c_int != IS_UNDEF {
                    if crate::zend_type_core::flags_any_set((*prop_info_0).flags, ZEND_ACC_READONLY as uint32_t)
                        && crate::zend_type_core::flags_are_clear((*p_1).u2.extra, IS_PROP_REINITABLE as uint32_t)
                        && (crate::zend_type_core::flags_any_set((*(*obj).ce).ce_flags, ZEND_ACC_FINAL as uint32_t)
                            || crate::zend_type_core::flags_any_set((*prop_info_0).flags, ZEND_ACC_FINAL as uint32_t))
                    {
                        current_block_79 = 9512719473022792396;
                    } else {
                        zend_object_dtor_property(obj, p_1);
                        (*p_1).u1.type_info = IS_UNDEF as uint32_t;
                        current_block_79 = 10067844863897285902;
                    }
                } else {
                    current_block_79 = 10067844863897285902;
                }
                match current_block_79 {
                    9512719473022792396 => {}
                    _ => {
                        (*p_1).u2.extra = (IS_PROP_UNINIT | IS_PROP_LAZY) as uint32_t;
                        lazy_properties_count += 1;
                    }
                }
            }
            i_0 += 1;
        }
    }
    if (crate::zend_type_core::value_is_zero(lazy_properties_count)) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return obj;
    }
    (*obj).extra_flags =
        ((*obj).extra_flags as ::core::ffi::c_uint | IS_OBJ_LAZY_UNINITIALIZED) as uint32_t;
    if crate::zend_type_core::flags_any_set(flags as ::core::ffi::c_int, ZEND_LAZY_OBJECT_STRATEGY_PROXY) {
        (*obj).extra_flags =
            ((*obj).extra_flags as ::core::ffi::c_uint | IS_OBJ_LAZY_PROXY) as uint32_t;
    }
    let mut info: *mut zend_lazy_object_info = (if 0 != 0 {
        if ::core::mem::size_of::<zend_lazy_object_info>() as usize <= 8 as usize {
            _emalloc_8()
        } else if ::core::mem::size_of::<zend_lazy_object_info>() as usize <= 16 as usize {
            _emalloc_16()
        } else if ::core::mem::size_of::<zend_lazy_object_info>() as usize <= 24 as usize {
            _emalloc_24()
        } else if ::core::mem::size_of::<zend_lazy_object_info>() as usize <= 32 as usize {
            _emalloc_32()
        } else if ::core::mem::size_of::<zend_lazy_object_info>() as usize <= 40 as usize {
            _emalloc_40()
        } else if ::core::mem::size_of::<zend_lazy_object_info>() as usize <= 48 as usize {
            _emalloc_48()
        } else if ::core::mem::size_of::<zend_lazy_object_info>() as usize <= 56 as usize {
            _emalloc_56()
        } else if ::core::mem::size_of::<zend_lazy_object_info>() as usize <= 64 as usize {
            _emalloc_64()
        } else if ::core::mem::size_of::<zend_lazy_object_info>() as usize <= 80 as usize {
            _emalloc_80()
        } else if ::core::mem::size_of::<zend_lazy_object_info>() as usize <= 96 as usize {
            _emalloc_96()
        } else if ::core::mem::size_of::<zend_lazy_object_info>() as usize <= 112 as usize {
            _emalloc_112()
        } else if ::core::mem::size_of::<zend_lazy_object_info>() as usize <= 128 as usize {
            _emalloc_128()
        } else if ::core::mem::size_of::<zend_lazy_object_info>() as usize <= 160 as usize {
            _emalloc_160()
        } else if ::core::mem::size_of::<zend_lazy_object_info>() as usize <= 192 as usize {
            _emalloc_192()
        } else if ::core::mem::size_of::<zend_lazy_object_info>() as usize <= 224 as usize {
            _emalloc_224()
        } else if ::core::mem::size_of::<zend_lazy_object_info>() as usize <= 256 as usize {
            _emalloc_256()
        } else if ::core::mem::size_of::<zend_lazy_object_info>() as usize <= 320 as usize {
            _emalloc_320()
        } else if ::core::mem::size_of::<zend_lazy_object_info>() as usize <= 384 as usize {
            _emalloc_384()
        } else if ::core::mem::size_of::<zend_lazy_object_info>() as usize <= 448 as usize {
            _emalloc_448()
        } else if ::core::mem::size_of::<zend_lazy_object_info>() as usize <= 512 as usize {
            _emalloc_512()
        } else if ::core::mem::size_of::<zend_lazy_object_info>() as usize <= 640 as usize {
            _emalloc_640()
        } else if ::core::mem::size_of::<zend_lazy_object_info>() as usize <= 768 as usize {
            _emalloc_768()
        } else if ::core::mem::size_of::<zend_lazy_object_info>() as usize <= 896 as usize {
            _emalloc_896()
        } else if ::core::mem::size_of::<zend_lazy_object_info>() as usize <= 1024 as usize {
            _emalloc_1024()
        } else if ::core::mem::size_of::<zend_lazy_object_info>() as usize <= 1280 as usize {
            _emalloc_1280()
        } else if ::core::mem::size_of::<zend_lazy_object_info>() as usize <= 1536 as usize {
            _emalloc_1536()
        } else if ::core::mem::size_of::<zend_lazy_object_info>() as usize <= 1792 as usize {
            _emalloc_1792()
        } else if ::core::mem::size_of::<zend_lazy_object_info>() as usize <= 2048 as usize {
            _emalloc_2048()
        } else if ::core::mem::size_of::<zend_lazy_object_info>() as usize <= 2560 as usize {
            _emalloc_2560()
        } else if ::core::mem::size_of::<zend_lazy_object_info>() as usize <= 3072 as usize {
            _emalloc_3072()
        } else if ::core::mem::size_of::<zend_lazy_object_info>() as usize <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(::core::mem::size_of::<zend_lazy_object_info>() as size_t)
        } else {
            _emalloc_huge(::core::mem::size_of::<zend_lazy_object_info>() as size_t)
        }
    } else {
        _emalloc(::core::mem::size_of::<zend_lazy_object_info>() as size_t)
    }) as *mut zend_lazy_object_info;
    zend_fcc_dup(&raw mut (*info).u.initializer.fcc, initializer_fcc);
    let mut _z1: *mut zval = &raw mut (*info).u.initializer.zv;
    let mut _z2: *const zval = initializer_zv;
    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
    let mut _t: uint32_t = (*_z2).u1.type_info;
    (*_z1).value.counted = _gc;
    (*_z1).u1.type_info = _t;
    if crate::zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
        zend_gc_addref(&raw mut (*_gc).gc);
    }
    (*info).flags = flags;
    (*info).lazy_properties_count = lazy_properties_count;
    zend_lazy_object_set_info(obj, info);
    return obj;
}
#[no_mangle]
pub unsafe extern "C" fn zend_lazy_object_mark_as_initialized(
    mut obj: *mut zend_object,
) -> *mut zend_object {
    let mut ce: *mut zend_class_entry = (*obj).ce as *mut zend_class_entry;
    let mut default_properties_table: *mut zval = zend_class_default_properties_table(ce);
    let mut properties_table: *mut zval = &raw mut (*obj).properties_table as *mut zval;
    (*obj).extra_flags = ((*obj).extra_flags as ::core::ffi::c_uint
        & !(IS_OBJ_LAZY_UNINITIALIZED | IS_OBJ_LAZY_PROXY)) as uint32_t;
    let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    while i < (*ce).default_properties_count {
        if crate::zend_type_core::flags_any_set((*properties_table.offset(i as isize)).u2.extra, IS_PROP_LAZY as uint32_t) {
            let mut _z1: *mut zval = properties_table.offset(i as isize) as *mut zval;
            let mut _z2: *const zval = default_properties_table.offset(i as isize) as *mut zval;
            let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
            let mut _t: uint32_t = (*_z2).u1.type_info;
            (*_z1).value.counted = _gc;
            (*_z1).u1.type_info = _t;
            if crate::zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
                zend_gc_addref(&raw mut (*_gc).gc);
            }
            (*properties_table.offset(i as isize)).u2.extra =
                (*default_properties_table.offset(i as isize)).u2.extra;
        }
        i += 1;
    }
    zend_lazy_object_del_info(obj);
    return obj;
}
unsafe extern "C" fn zend_lazy_object_revert_init(
    mut obj: *mut zend_object,
    mut properties_table_snapshot: *mut zval,
    mut properties_snapshot: *mut HashTable,
) {
    let mut ce: *mut zend_class_entry = (*obj).ce as *mut zend_class_entry;
    if crate::zend_type_core::value_is_nonzero((*ce).default_properties_count) {
        let mut properties_table: *mut zval = &raw mut (*obj).properties_table as *mut zval;
        let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        while i < (*ce).default_properties_count {
            let mut prop_info: *mut zend_property_info =
                *(*ce).properties_info_table.offset(i as isize) as *mut zend_property_info;
            if crate::zend_type_core::ptr_is_present(prop_info.is_null()) {
                let mut p: *mut zval = properties_table.offset(
                    ((*prop_info).offset.wrapping_sub((40 as usize).wrapping_add(
                        (::core::mem::size_of::<zval>() as usize).wrapping_mul(0 as usize),
                    ) as uint32_t) as usize)
                        .wrapping_div(::core::mem::size_of::<zval>() as usize)
                        as isize,
                ) as *mut zval;
                zend_object_dtor_property(obj, p);
                *p = *properties_table_snapshot.offset(
                    ((*prop_info).offset.wrapping_sub((40 as usize).wrapping_add(
                        (::core::mem::size_of::<zval>() as usize).wrapping_mul(0 as usize),
                    ) as uint32_t) as usize)
                        .wrapping_div(::core::mem::size_of::<zval>() as usize)
                        as isize,
                );
                if zval_get_type(p) as ::core::ffi::c_int == IS_REFERENCE
                    && (*prop_info).type_0.type_mask & _ZEND_TYPE_MASK as uint32_t != 0 as uint32_t
                {
                    zend_ref_add_type_source(&raw mut (*(*p).value.ref_0).sources, prop_info);
                }
            }
            i += 1;
        }
        _efree(properties_table_snapshot as *mut ::core::ffi::c_void);
    }
    if crate::zend_type_core::ptr_is_present(properties_snapshot.is_null()) {
        if (*obj).properties != properties_snapshot {
            if crate::zend_type_core::ptr_is_present((*obj).properties.is_null()) {
                zend_array_release((*obj).properties as *mut zend_array);
            }
            (*obj).properties = properties_snapshot;
        } else if crate::zend_type_core::ptr_is_present(properties_snapshot.is_null()) {
            zend_array_release(properties_snapshot as *mut zend_array);
        }
    } else if crate::zend_type_core::ptr_is_present((*obj).properties.is_null()) {
        if crate::zend_type_core::ptr_is_present((*obj).properties.is_null()) {
            zend_array_release((*obj).properties as *mut zend_array);
        }
        (*obj).properties = ::core::ptr::null_mut::<HashTable>();
    }
    (*obj).extra_flags =
        ((*obj).extra_flags as ::core::ffi::c_uint | IS_OBJ_LAZY_UNINITIALIZED) as uint32_t;
}
unsafe extern "C" fn zend_lazy_object_compatible(
    mut real_object: *const zend_object,
    mut lazy_object: *const zend_object,
) -> bool {
    if ((*real_object).ce == (*lazy_object).ce) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return true_0 != 0;
    }
    if !instanceof_function((*lazy_object).ce, (*real_object).ce) {
        return false_0 != 0;
    }
    if zend_hash_num_elements(&raw mut (*(*lazy_object).ce).properties_info)
        != zend_hash_num_elements(&raw mut (*(*real_object).ce).properties_info)
    {
        return false_0 != 0;
    }
    return (*(*lazy_object).ce).destructor == (*(*real_object).ce).destructor
        && (*(*lazy_object).ce).clone == (*(*real_object).ce).clone;
}
unsafe extern "C" fn zend_lazy_object_init_proxy(mut obj: *mut zend_object) -> *mut zend_object {
    zend_gc_addref(&raw mut (*obj).gc);
    let mut info: *mut zend_lazy_object_info = zend_lazy_object_get_info(obj);
    (*obj).extra_flags = ((*obj).extra_flags as ::core::ffi::c_uint
        & !(IS_OBJ_LAZY_UNINITIALIZED | IS_OBJ_LAZY_PROXY)) as uint32_t;
    let mut retval: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut argc: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut zobj: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut named_params: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut initializer: *mut zend_fcall_info_cache = &raw mut (*info).u.initializer.fcc;
    let mut instance: *mut zend_object = ::core::ptr::null_mut::<zend_object>();
    let mut __z: *mut zval = &raw mut zobj;
    (*__z).value.obj = obj as *mut zend_object;
    (*__z).u1.type_info = IS_OBJECT_EX as uint32_t;
    zend_call_known_fcc(
        initializer,
        &raw mut retval,
        argc as uint32_t,
        &raw mut zobj,
        named_params,
    );
    if crate::zend_type_core::ptr_is_present(executor_globals.exception.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        (*obj).extra_flags = ((*obj).extra_flags as ::core::ffi::c_uint
            | (IS_OBJ_LAZY_UNINITIALIZED | IS_OBJ_LAZY_PROXY))
            as uint32_t;
    } else if (zval_get_type(&raw mut retval) as ::core::ffi::c_int != 8 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        (*obj).extra_flags = ((*obj).extra_flags as ::core::ffi::c_uint
            | (IS_OBJ_LAZY_UNINITIALIZED | IS_OBJ_LAZY_PROXY))
            as uint32_t;
        zend_type_error(
            b"Lazy proxy factory must return an instance of a class compatible with %s, %s returned\0"
                as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*obj).ce).name).val as *mut ::core::ffi::c_char,
            zend_zval_value_name(&raw mut retval),
        );
        zval_ptr_dtor(&raw mut retval);
    } else if (zval_get_type(&raw mut retval) as ::core::ffi::c_int != 8 as ::core::ffi::c_int
        || !zend_lazy_object_compatible(retval.value.obj, obj)) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        (*obj).extra_flags = ((*obj).extra_flags as ::core::ffi::c_uint
            | (IS_OBJ_LAZY_UNINITIALIZED | IS_OBJ_LAZY_PROXY))
            as uint32_t;
        zend_type_error(
            b"The real instance class %s is not compatible with the proxy class %s. The proxy must be a instance of the same class as the real instance, or a sub-class with no additional properties, and no overrides of the __destructor or __clone methods.\0"
                as *const u8 as *const ::core::ffi::c_char,
            zend_zval_value_name(&raw mut retval),
            &raw mut (*(*(*obj).ce).name).val as *mut ::core::ffi::c_char,
        );
        zval_ptr_dtor(&raw mut retval);
    } else if (retval.value.obj == obj
        || crate::zend_type_core::value_is_nonzero(zend_object_is_lazy(retval.value.obj) as ::core::ffi::c_int))
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        (*obj).extra_flags = ((*obj).extra_flags as ::core::ffi::c_uint
            | (IS_OBJ_LAZY_UNINITIALIZED | IS_OBJ_LAZY_PROXY))
            as uint32_t;
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Lazy proxy factory must return a non-lazy object\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        zval_ptr_dtor(&raw mut retval);
    } else {
        zend_fcc_dtor(&raw mut (*info).u.initializer.fcc);
        zval_ptr_dtor(&raw mut (*info).u.initializer.zv);
        (*info).u.instance = retval.value.obj as *mut zend_object;
        (*info).flags = ((*info).flags as ::core::ffi::c_int | ZEND_LAZY_OBJECT_INITIALIZED)
            as zend_lazy_object_flags_t;
        (*obj).extra_flags =
            ((*obj).extra_flags as ::core::ffi::c_uint | IS_OBJ_LAZY_PROXY) as uint32_t;
        zend_object_dtor_dynamic_properties(obj);
        (*obj).properties = ::core::ptr::null_mut::<HashTable>();
        let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        while i < (*(*retval.value.obj).ce).default_properties_count {
            let mut prop_info: *mut zend_property_info = *(*(*retval.value.obj).ce)
                .properties_info_table
                .offset(i as isize)
                as *mut zend_property_info;
            if crate::zend_type_core::ptr_is_present(prop_info.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                let mut prop: *mut zval = (&raw mut (*obj).properties_table as *mut zval).offset(
                    ((*prop_info).offset.wrapping_sub((40 as usize).wrapping_add(
                        (::core::mem::size_of::<zval>() as usize).wrapping_mul(0 as usize),
                    ) as uint32_t) as usize)
                        .wrapping_div(::core::mem::size_of::<zval>() as usize)
                        as isize,
                ) as *mut zval;
                zend_object_dtor_property(obj, prop);
                (*prop).u1.type_info = IS_UNDEF as uint32_t;
                (*prop).u2.extra = (IS_PROP_UNINIT | IS_PROP_LAZY) as uint32_t;
            }
            i += 1;
        }
        instance = retval.value.obj as *mut zend_object;
    }
    if (zend_gc_delref(&raw mut (*obj).gc) == 0 as uint32_t) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Lazy object was released during initialization\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        zend_objects_store_del(obj);
        instance = ::core::ptr::null_mut::<zend_object>();
    } else {
        gc_check_possible_root(obj as *mut zend_refcounted);
    }
    return instance;
}
#[no_mangle]
pub unsafe extern "C" fn zend_lazy_object_init(mut obj: *mut zend_object) -> *mut zend_object {
    if zend_lazy_object_initialized(obj) {
        let mut info: *mut zend_lazy_object_info = zend_lazy_object_get_info(obj);
        if zend_object_is_lazy((*info).u.instance) {
            return zend_lazy_object_init((*info).u.instance);
        }
        return (*info).u.instance;
    }
    let mut ce: *mut zend_class_entry = (*obj).ce as *mut zend_class_entry;
    if zend_object_is_lazy_proxy(obj) {
        return zend_lazy_object_init_proxy(obj);
    }
    zend_gc_addref(&raw mut (*obj).gc);
    let mut initializer: *mut zend_fcall_info_cache = zend_lazy_object_get_initializer_fcc(obj);
    (*obj).extra_flags =
        ((*obj).extra_flags as ::core::ffi::c_uint & !IS_OBJ_LAZY_UNINITIALIZED) as uint32_t;
    let mut properties_snapshot: *mut HashTable = (*obj).properties;
    if crate::zend_type_core::ptr_is_present(properties_snapshot.is_null()) {
        zend_gc_try_addref(&raw mut (*properties_snapshot).gc);
    }
    let mut properties_table_snapshot: *mut zval = ::core::ptr::null_mut::<zval>();
    if crate::zend_type_core::value_is_nonzero((*ce).default_properties_count) {
        let mut default_properties_table: *mut zval = zend_class_default_properties_table(ce);
        let mut properties_table: *mut zval = &raw mut (*obj).properties_table as *mut zval;
        properties_table_snapshot = (if 0 != 0 {
            if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*ce).default_properties_count as usize)
                <= 8 as usize
            {
                _emalloc_8()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*ce).default_properties_count as usize)
                <= 16 as usize
            {
                _emalloc_16()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*ce).default_properties_count as usize)
                <= 24 as usize
            {
                _emalloc_24()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*ce).default_properties_count as usize)
                <= 32 as usize
            {
                _emalloc_32()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*ce).default_properties_count as usize)
                <= 40 as usize
            {
                _emalloc_40()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*ce).default_properties_count as usize)
                <= 48 as usize
            {
                _emalloc_48()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*ce).default_properties_count as usize)
                <= 56 as usize
            {
                _emalloc_56()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*ce).default_properties_count as usize)
                <= 64 as usize
            {
                _emalloc_64()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*ce).default_properties_count as usize)
                <= 80 as usize
            {
                _emalloc_80()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*ce).default_properties_count as usize)
                <= 96 as usize
            {
                _emalloc_96()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*ce).default_properties_count as usize)
                <= 112 as usize
            {
                _emalloc_112()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*ce).default_properties_count as usize)
                <= 128 as usize
            {
                _emalloc_128()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*ce).default_properties_count as usize)
                <= 160 as usize
            {
                _emalloc_160()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*ce).default_properties_count as usize)
                <= 192 as usize
            {
                _emalloc_192()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*ce).default_properties_count as usize)
                <= 224 as usize
            {
                _emalloc_224()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*ce).default_properties_count as usize)
                <= 256 as usize
            {
                _emalloc_256()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*ce).default_properties_count as usize)
                <= 320 as usize
            {
                _emalloc_320()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*ce).default_properties_count as usize)
                <= 384 as usize
            {
                _emalloc_384()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*ce).default_properties_count as usize)
                <= 448 as usize
            {
                _emalloc_448()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*ce).default_properties_count as usize)
                <= 512 as usize
            {
                _emalloc_512()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*ce).default_properties_count as usize)
                <= 640 as usize
            {
                _emalloc_640()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*ce).default_properties_count as usize)
                <= 768 as usize
            {
                _emalloc_768()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*ce).default_properties_count as usize)
                <= 896 as usize
            {
                _emalloc_896()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*ce).default_properties_count as usize)
                <= 1024 as usize
            {
                _emalloc_1024()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*ce).default_properties_count as usize)
                <= 1280 as usize
            {
                _emalloc_1280()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*ce).default_properties_count as usize)
                <= 1536 as usize
            {
                _emalloc_1536()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*ce).default_properties_count as usize)
                <= 1792 as usize
            {
                _emalloc_1792()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*ce).default_properties_count as usize)
                <= 2048 as usize
            {
                _emalloc_2048()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*ce).default_properties_count as usize)
                <= 2560 as usize
            {
                _emalloc_2560()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*ce).default_properties_count as usize)
                <= 3072 as usize
            {
                _emalloc_3072()
            } else if (::core::mem::size_of::<zval>() as usize)
                .wrapping_mul((*ce).default_properties_count as usize)
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(
                    (::core::mem::size_of::<zval>() as size_t)
                        .wrapping_mul((*ce).default_properties_count as size_t),
                )
            } else {
                _emalloc_huge(
                    (::core::mem::size_of::<zval>() as size_t)
                        .wrapping_mul((*ce).default_properties_count as size_t),
                )
            }
        } else {
            _emalloc(
                (::core::mem::size_of::<zval>() as size_t)
                    .wrapping_mul((*ce).default_properties_count as size_t),
            )
        }) as *mut zval;
        let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        while i < (*ce).default_properties_count {
            let mut _z1: *mut zval = properties_table_snapshot.offset(i as isize) as *mut zval;
            let mut _z2: *const zval = properties_table.offset(i as isize) as *mut zval;
            let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
            let mut _t: uint32_t = (*_z2).u1.type_info;
            (*_z1).value.counted = _gc;
            (*_z1).u1.type_info = _t;
            if crate::zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
                zend_gc_addref(&raw mut (*_gc).gc);
            }
            (*properties_table_snapshot.offset(i as isize)).u2.extra =
                (*properties_table.offset(i as isize)).u2.extra;
            if crate::zend_type_core::flags_any_set((*properties_table.offset(i as isize)).u2.extra, IS_PROP_LAZY as uint32_t) {
                let mut _z1_0: *mut zval = properties_table.offset(i as isize) as *mut zval;
                let mut _z2_0: *const zval =
                    default_properties_table.offset(i as isize) as *mut zval;
                let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
                let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
                (*_z1_0).value.counted = _gc_0;
                (*_z1_0).u1.type_info = _t_0;
                if crate::zend_type_core::flags_any_set(_t_0, Z_TYPE_FLAGS_MASK as uint32_t) {
                    zend_gc_addref(&raw mut (*_gc_0).gc);
                }
                (*properties_table.offset(i as isize)).u2.extra =
                    (*default_properties_table.offset(i as isize)).u2.extra;
            }
            i += 1;
        }
    }
    let mut retval: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut argc: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut zobj: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut named_params: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut instance: *mut zend_object = ::core::ptr::null_mut::<zend_object>();
    let mut __z: *mut zval = &raw mut zobj;
    (*__z).value.obj = obj as *mut zend_object;
    (*__z).u1.type_info = IS_OBJECT_EX as uint32_t;
    zend_call_known_fcc(
        initializer,
        &raw mut retval,
        argc as uint32_t,
        &raw mut zobj,
        named_params,
    );
    if crate::zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
        zend_lazy_object_revert_init(obj, properties_table_snapshot, properties_snapshot);
    } else if zval_get_type(&raw mut retval) as ::core::ffi::c_int != IS_NULL {
        zend_lazy_object_revert_init(obj, properties_table_snapshot, properties_snapshot);
        zval_ptr_dtor(&raw mut retval);
        zend_type_error(
            b"Lazy object initializer must return NULL or no value\0" as *const u8
                as *const ::core::ffi::c_char,
        );
    } else {
        if crate::zend_type_core::ptr_is_present(properties_table_snapshot.is_null()) {
            let mut i_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
            while i_0 < (*(*obj).ce).default_properties_count {
                let mut p: *mut zval = properties_table_snapshot.offset(i_0 as isize) as *mut zval;
                i_zval_ptr_dtor(p as *mut zval);
                i_0 += 1;
            }
            _efree(properties_table_snapshot as *mut ::core::ffi::c_void);
        }
        if crate::zend_type_core::ptr_is_present(properties_snapshot.is_null()) {
            if crate::zend_type_core::ptr_is_present(properties_snapshot.is_null()) {
                zend_array_release(properties_snapshot as *mut zend_array);
            }
        }
        zend_lazy_object_del_info(obj);
        instance = obj;
    }
    if (zend_gc_delref(&raw mut (*obj).gc) == 0 as uint32_t) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Lazy object was released during initialization\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        zend_objects_store_del(obj);
        instance = ::core::ptr::null_mut::<zend_object>();
    } else {
        gc_check_possible_root(obj as *mut zend_refcounted);
    }
    return instance;
}
#[no_mangle]
pub unsafe extern "C" fn zend_lazy_object_realize(mut obj: *mut zend_object) {
    (*obj).extra_flags = ((*obj).extra_flags as ::core::ffi::c_uint
        & !(IS_OBJ_LAZY_UNINITIALIZED | IS_OBJ_LAZY_PROXY)) as uint32_t;
    zend_lazy_object_del_info(obj);
}
#[no_mangle]
pub unsafe extern "C" fn zend_lazy_object_get_properties(
    mut object: *mut zend_object,
) -> *mut HashTable {
    let mut tmp: *mut zend_object = zend_lazy_object_init(object);
    if crate::zend_type_core::ptr_is_absent(tmp.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if crate::zend_type_core::ptr_is_present((*object).properties.is_null()) {
            return (*object).properties;
        }
        (*object).properties = if 0 != 0 {
            if 0 as ::core::ffi::c_int as uint32_t <= HT_MIN_SIZE as uint32_t {
                _zend_new_array_0()
            } else {
                _zend_new_array(0 as uint32_t)
            }
        } else {
            _zend_new_array(0 as uint32_t)
        };
        return (*object).properties;
    }
    object = tmp;
    return zend_std_get_properties_ex(object);
}
#[no_mangle]
pub unsafe extern "C" fn zend_lazy_object_clone(mut old_obj: *mut zend_object) -> *mut zend_object {
    if (!zend_lazy_object_initialized(old_obj) && zend_lazy_object_init(old_obj).is_null())
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        let mut zv: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        object_init_ex(&raw mut zv, (*old_obj).ce as *mut zend_class_entry);
        (*zv.value.obj).gc.u.type_info |=
            (((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int) << GC_FLAGS_SHIFT) as uint32_t;
        return zv.value.obj as *mut zend_object;
    }
    if !zend_object_is_lazy_proxy(old_obj) {
        return zend_objects_clone_obj(old_obj);
    }
    let mut info: *mut zend_lazy_object_info = zend_lazy_object_get_info(old_obj);
    let mut ce: *mut zend_class_entry = (*old_obj).ce as *mut zend_class_entry;
    let mut new_proxy: *mut zend_object = zend_objects_new(ce);
    let mut i: ::core::ffi::c_int = (*ce).default_properties_count - 1 as ::core::ffi::c_int;
    while i >= 0 as ::core::ffi::c_int {
        let mut p: *mut zval =
            (&raw mut (*new_proxy).properties_table as *mut zval).offset(i as isize) as *mut zval;
        (*p).u1.type_info = IS_UNDEF as uint32_t;
        (*p).u2.extra = 0 as uint32_t;
        let mut prop_info: *mut zend_property_info =
            *(*ce).properties_info_table.offset(i as isize) as *mut zend_property_info;
        if crate::zend_type_core::ptr_is_present(prop_info.is_null()) {
            let mut p_0: *mut zval = (&raw mut (*new_proxy).properties_table as *mut zval).offset(
                ((*prop_info).offset.wrapping_sub((40 as usize).wrapping_add(
                    (::core::mem::size_of::<zval>() as usize).wrapping_mul(0 as usize),
                ) as uint32_t) as usize)
                    .wrapping_div(::core::mem::size_of::<zval>() as usize) as isize,
            ) as *mut zval;
            (*p_0).u2.extra = (IS_PROP_UNINIT | IS_PROP_LAZY) as uint32_t;
        }
        i -= 1;
    }
    let mut new_info: *mut zend_lazy_object_info = (if 0 != 0 {
        if ::core::mem::size_of::<zend_lazy_object_info>() as usize <= 8 as usize {
            _emalloc_8()
        } else if ::core::mem::size_of::<zend_lazy_object_info>() as usize <= 16 as usize {
            _emalloc_16()
        } else if ::core::mem::size_of::<zend_lazy_object_info>() as usize <= 24 as usize {
            _emalloc_24()
        } else if ::core::mem::size_of::<zend_lazy_object_info>() as usize <= 32 as usize {
            _emalloc_32()
        } else if ::core::mem::size_of::<zend_lazy_object_info>() as usize <= 40 as usize {
            _emalloc_40()
        } else if ::core::mem::size_of::<zend_lazy_object_info>() as usize <= 48 as usize {
            _emalloc_48()
        } else if ::core::mem::size_of::<zend_lazy_object_info>() as usize <= 56 as usize {
            _emalloc_56()
        } else if ::core::mem::size_of::<zend_lazy_object_info>() as usize <= 64 as usize {
            _emalloc_64()
        } else if ::core::mem::size_of::<zend_lazy_object_info>() as usize <= 80 as usize {
            _emalloc_80()
        } else if ::core::mem::size_of::<zend_lazy_object_info>() as usize <= 96 as usize {
            _emalloc_96()
        } else if ::core::mem::size_of::<zend_lazy_object_info>() as usize <= 112 as usize {
            _emalloc_112()
        } else if ::core::mem::size_of::<zend_lazy_object_info>() as usize <= 128 as usize {
            _emalloc_128()
        } else if ::core::mem::size_of::<zend_lazy_object_info>() as usize <= 160 as usize {
            _emalloc_160()
        } else if ::core::mem::size_of::<zend_lazy_object_info>() as usize <= 192 as usize {
            _emalloc_192()
        } else if ::core::mem::size_of::<zend_lazy_object_info>() as usize <= 224 as usize {
            _emalloc_224()
        } else if ::core::mem::size_of::<zend_lazy_object_info>() as usize <= 256 as usize {
            _emalloc_256()
        } else if ::core::mem::size_of::<zend_lazy_object_info>() as usize <= 320 as usize {
            _emalloc_320()
        } else if ::core::mem::size_of::<zend_lazy_object_info>() as usize <= 384 as usize {
            _emalloc_384()
        } else if ::core::mem::size_of::<zend_lazy_object_info>() as usize <= 448 as usize {
            _emalloc_448()
        } else if ::core::mem::size_of::<zend_lazy_object_info>() as usize <= 512 as usize {
            _emalloc_512()
        } else if ::core::mem::size_of::<zend_lazy_object_info>() as usize <= 640 as usize {
            _emalloc_640()
        } else if ::core::mem::size_of::<zend_lazy_object_info>() as usize <= 768 as usize {
            _emalloc_768()
        } else if ::core::mem::size_of::<zend_lazy_object_info>() as usize <= 896 as usize {
            _emalloc_896()
        } else if ::core::mem::size_of::<zend_lazy_object_info>() as usize <= 1024 as usize {
            _emalloc_1024()
        } else if ::core::mem::size_of::<zend_lazy_object_info>() as usize <= 1280 as usize {
            _emalloc_1280()
        } else if ::core::mem::size_of::<zend_lazy_object_info>() as usize <= 1536 as usize {
            _emalloc_1536()
        } else if ::core::mem::size_of::<zend_lazy_object_info>() as usize <= 1792 as usize {
            _emalloc_1792()
        } else if ::core::mem::size_of::<zend_lazy_object_info>() as usize <= 2048 as usize {
            _emalloc_2048()
        } else if ::core::mem::size_of::<zend_lazy_object_info>() as usize <= 2560 as usize {
            _emalloc_2560()
        } else if ::core::mem::size_of::<zend_lazy_object_info>() as usize <= 3072 as usize {
            _emalloc_3072()
        } else if ::core::mem::size_of::<zend_lazy_object_info>() as usize <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(::core::mem::size_of::<zend_lazy_object_info>() as size_t)
        } else {
            _emalloc_huge(::core::mem::size_of::<zend_lazy_object_info>() as size_t)
        }
    } else {
        _emalloc(::core::mem::size_of::<zend_lazy_object_info>() as size_t)
    }) as *mut zend_lazy_object_info;
    *new_info = *info;
    (*new_info).u.instance = zend_objects_clone_obj((*info).u.instance);
    (*new_proxy).extra_flags = (*old_obj).extra_flags;
    zend_lazy_object_set_info(new_proxy, new_info);
    return new_proxy;
}
#[no_mangle]
pub unsafe extern "C" fn zend_lazy_object_debug_info(
    mut object: *mut zend_object,
    mut is_temp: *mut ::core::ffi::c_int,
) -> *mut HashTable {
    if zend_object_is_lazy_proxy(object) {
        if zend_lazy_object_initialized(object) {
            let mut properties: *mut HashTable = if 0 != 0 {
                if 0 as ::core::ffi::c_int as uint32_t <= HT_MIN_SIZE as uint32_t {
                    _zend_new_array_0()
                } else {
                    _zend_new_array(0 as uint32_t)
                }
            } else {
                _zend_new_array(0 as uint32_t)
            };
            let mut instance: zval = _zval_struct {
                value: _zend_value { lval: 0 },
                u1: C2RustUnnamed_0 { type_info: 0 },
                u2: C2RustUnnamed { next: 0 },
            };
            let mut __z: *mut zval = &raw mut instance;
            (*__z).value.obj = zend_lazy_object_get_instance(object) as *mut zend_object;
            (*__z).u1.type_info = IS_OBJECT_EX as uint32_t;
            zval_addref_p(&raw mut instance);
            zend_hash_str_add(
                properties,
                b"instance\0" as *const u8 as *const ::core::ffi::c_char,
                strlen(b"instance\0" as *const u8 as *const ::core::ffi::c_char),
                &raw mut instance,
            );
            *is_temp = 1 as ::core::ffi::c_int;
            return properties;
        }
    }
    *is_temp = 0 as ::core::ffi::c_int;
    return zend_get_properties_no_lazy_init(object);
}
#[no_mangle]
pub unsafe extern "C" fn zend_lazy_object_get_gc(
    mut zobj: *mut zend_object,
    mut table: *mut *mut zval,
    mut n: *mut ::core::ffi::c_int,
) -> *mut HashTable {
    let mut info: *mut zend_lazy_object_info = zend_lazy_object_get_info(zobj);
    let mut gc_buffer: *mut zend_get_gc_buffer = zend_get_gc_buffer_create();
    if zend_lazy_object_initialized(zobj) {
        zend_get_gc_buffer_add_obj(gc_buffer, (*info).u.instance as *mut zend_object);
        zend_get_gc_buffer_use(gc_buffer, table as *mut *mut zval, n);
        return ::core::ptr::null_mut::<HashTable>();
    }
    let mut fcc: *mut zend_fcall_info_cache = &raw mut (*info).u.initializer.fcc;
    if crate::zend_type_core::ptr_is_present((*fcc).object.is_null()) {
        zend_get_gc_buffer_add_obj(gc_buffer, (*fcc).object as *mut zend_object);
    }
    if crate::zend_type_core::ptr_is_present((*fcc).closure.is_null()) {
        zend_get_gc_buffer_add_obj(gc_buffer, (*fcc).closure as *mut zend_object);
    }
    zend_get_gc_buffer_add_zval(gc_buffer, &raw mut (*info).u.initializer.zv);
    let mut ht: *mut zend_array = ::core::ptr::null_mut::<zend_array>();
    if crate::zend_type_core::ptr_is_present((*zobj).properties.is_null()) && zend_hash_num_elements((*zobj).properties) > 0 as uint32_t {
        ht = (*zobj).properties as *mut zend_array;
    } else {
        let mut prop: *mut zval = &raw mut (*zobj).properties_table as *mut zval;
        let mut end: *mut zval = prop.offset((*(*zobj).ce).default_properties_count as isize);
        while prop < end {
            zend_get_gc_buffer_add_zval(gc_buffer, prop as *mut zval);
            prop = prop.offset(1);
        }
        ht = ::core::ptr::null_mut::<zend_array>();
    }
    zend_get_gc_buffer_use(gc_buffer, table as *mut *mut zval, n);
    return ht as *mut HashTable;
}
#[no_mangle]
pub unsafe extern "C" fn zend_lazy_object_get_property_info_for_slot(
    mut obj: *mut zend_object,
    mut slot: *mut zval,
) -> *mut zend_property_info {
    let mut table: *mut *mut zend_property_info =
        (*(*obj).ce).properties_info_table as *mut *mut zend_property_info;
    let mut prop_num: intptr_t =
        slot.offset_from(&raw mut (*obj).properties_table as *mut zval) as intptr_t;
    if crate::zend_type_core::value_is_nonnegative(prop_num) && prop_num < (*(*obj).ce).default_properties_count as intptr_t {
        if !(*table.offset(prop_num as isize)).is_null() {
            return *table.offset(prop_num as isize) as *mut zend_property_info;
        } else {
            return zend_get_property_info_for_slot_slow(obj, slot) as *mut zend_property_info;
        }
    }
    if !zend_lazy_object_initialized(obj) {
        return ::core::ptr::null_mut::<zend_property_info>();
    }
    obj = zend_lazy_object_get_instance(obj);
    return zend_get_property_info_for_slot(obj, slot) as *mut zend_property_info;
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
#[inline]
unsafe extern "C" fn zend_get_property_info_for_slot(
    mut obj: *mut zend_object,
    mut slot: *mut zval,
) -> *mut zend_property_info {
    if zend_object_is_lazy_proxy(obj) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return zend_lazy_object_get_property_info_for_slot(obj, slot) as *mut zend_property_info;
    }
    let mut table: *mut *mut zend_property_info =
        (*(*obj).ce).properties_info_table as *mut *mut zend_property_info;
    let mut prop_num: intptr_t =
        slot.offset_from(&raw mut (*obj).properties_table as *mut zval) as intptr_t;
    if !(*table.offset(prop_num as isize)).is_null() {
        return *table.offset(prop_num as isize);
    } else {
        return zend_get_property_info_for_slot_slow(obj, slot);
    };
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZEND_MM_CHUNK_SIZE: size_t =
    (2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int =
    4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t =
    ZEND_MM_CHUNK_SIZE.wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
