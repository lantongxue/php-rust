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
    fn free(__ptr: *mut ::core::ffi::c_void);
    static std_object_handlers: zend_object_handlers;
    fn zend_check_protected(ce: *const zend_class_entry, scope: *const zend_class_entry) -> bool;
    fn zend_error(type_0: ::core::ffi::c_int, format: *const ::core::ffi::c_char, ...);
    fn zend_error_noreturn(
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    ) -> !;
    fn zend_throw_error(
        exception_ce: *mut zend_class_entry,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn zend_visibility_string(fn_flags: uint32_t) -> *mut ::core::ffi::c_char;
    fn zend_lazy_object_del_info(obj: *const zend_object);
    fn zend_lazy_object_clone(old_obj: *mut zend_object) -> *mut zend_object;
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
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree_896(_: *mut ::core::ffi::c_void);
    fn _efree_3072(_: *mut ::core::ffi::c_void);
    fn _efree_8(_: *mut ::core::ffi::c_void);
    fn _efree_16(_: *mut ::core::ffi::c_void);
    fn _efree_24(_: *mut ::core::ffi::c_void);
    fn _efree_32(_: *mut ::core::ffi::c_void);
    fn _efree_40(_: *mut ::core::ffi::c_void);
    fn _efree_48(_: *mut ::core::ffi::c_void);
    fn _efree_56(_: *mut ::core::ffi::c_void);
    fn _efree_64(_: *mut ::core::ffi::c_void);
    fn _efree_80(_: *mut ::core::ffi::c_void);
    fn _efree_96(_: *mut ::core::ffi::c_void);
    fn _efree_112(_: *mut ::core::ffi::c_void);
    fn _efree_128(_: *mut ::core::ffi::c_void);
    fn _efree_160(_: *mut ::core::ffi::c_void);
    fn _efree_224(_: *mut ::core::ffi::c_void);
    fn _efree_256(_: *mut ::core::ffi::c_void);
    fn _efree_320(_: *mut ::core::ffi::c_void);
    fn _efree_384(_: *mut ::core::ffi::c_void);
    fn _efree_448(_: *mut ::core::ffi::c_void);
    fn _efree_512(_: *mut ::core::ffi::c_void);
    fn _efree_640(_: *mut ::core::ffi::c_void);
    fn _efree_768(_: *mut ::core::ffi::c_void);
    fn _efree_1024(_: *mut ::core::ffi::c_void);
    fn _efree_1280(_: *mut ::core::ffi::c_void);
    fn _efree_1536(_: *mut ::core::ffi::c_void);
    fn _efree_1792(_: *mut ::core::ffi::c_void);
    fn _efree_2048(_: *mut ::core::ffi::c_void);
    fn _efree_2560(_: *mut ::core::ffi::c_void);
    fn _efree_192(_: *mut ::core::ffi::c_void);
    fn _efree_large(_: *mut ::core::ffi::c_void, size: size_t);
    fn _efree_huge(_: *mut ::core::ffi::c_void, size: size_t);
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn zend_string_hash_func(str: *mut zend_string) -> zend_ulong;
    fn zend_hash_destroy(ht: *mut HashTable);
    fn zend_hash_real_init_mixed(ht: *mut HashTable);
    fn zend_hash_extend(ht: *mut HashTable, nSize: uint32_t, packed: bool);
    fn zend_hash_index_add_new(ht: *mut HashTable, h: zend_ulong, pData: *mut zval) -> *mut zval;
    fn _zend_new_array_0() -> *mut HashTable;
    fn _zend_new_array(size: uint32_t) -> *mut HashTable;
    fn zend_array_destroy(ht: *mut HashTable);
    fn rc_dtor_func(p: *mut zend_refcounted);
    fn zval_add_ref(p: *mut zval);
    fn gc_possible_root(ref_0: *mut zend_refcounted);
    fn zend_long_to_str(num: zend_long) -> *mut zend_string;
    static mut executor_globals: zend_executor_globals;
    fn zend_ref_add_type_source(
        source_list: *mut zend_property_info_source_list,
        prop: *mut zend_property_info,
    );
    fn zend_ref_del_type_source(
        source_list: *mut zend_property_info_source_list,
        prop: *const zend_property_info,
    );
    fn zend_get_executed_scope() -> *mut zend_class_entry;
    fn zend_objects_store_put(object: *mut zend_object);
    fn zend_objects_store_del(object: *mut zend_object);
    fn zend_get_property_info_for_slot_slow(
        obj: *mut zend_object,
        slot: *mut zval,
    ) -> *mut zend_property_info;
    fn zend_exception_set_previous(exception: *mut zend_object, add_previous: *mut zend_object);
    fn zend_weakrefs_notify(object: *mut zend_object);
}
pub type size_t = usize;
pub type __uint8_t = u8;
pub type __uint16_t = u16;
pub type __int32_t = i32;
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __uint64_t = u64;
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
pub type zend_error_handling_t = ::core::ffi::c_uint;
pub const EH_THROW: zend_error_handling_t = 1;
pub const EH_NORMAL: zend_error_handling_t = 0;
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
pub type zend_vm_stack = *mut _zend_vm_stack;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_vm_stack {
    pub top: *mut zval,
    pub end: *mut zval,
    pub prev: zend_vm_stack,
}
pub type zend_executor_globals = _zend_executor_globals;
pub const _ZEND_TYPE_MASK: ::core::ffi::c_uint =
    ((1 as ::core::ffi::c_uint) << 25 as ::core::ffi::c_int).wrapping_sub(1 as ::core::ffi::c_uint);
pub const HT_MIN_SIZE: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const IS_UNDEF: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const IS_OBJECT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const IS_INDIRECT: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_get_type(mut pz: *const zval) -> uint8_t {
    return (*pz).u1.v.type_0;
}
pub const GC_TYPE_MASK: ::core::ffi::c_int = 0xf as ::core::ffi::c_int;
pub const GC_FLAGS_MASK: ::core::ffi::c_int = 0x3f0 as ::core::ffi::c_int;
pub const GC_FLAGS_SHIFT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_gc_type(mut gc_type_info: uint32_t) -> uint8_t {
    return (gc_type_info & GC_TYPE_MASK as uint32_t) as uint8_t;
}
#[inline(always)]
unsafe extern "C" fn zval_gc_flags(mut gc_type_info: uint32_t) -> uint32_t {
    return gc_type_info >> GC_FLAGS_SHIFT & (GC_FLAGS_MASK >> GC_FLAGS_SHIFT) as uint32_t;
}
pub const GC_IMMUTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
pub const GC_OBJECT: ::core::ffi::c_int = IS_OBJECT;
pub const IS_TYPE_COLLECTABLE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const IS_STR_INTERNED: ::core::ffi::c_int = GC_IMMUTABLE;
pub const IS_OBJ_LAZY_UNINITIALIZED: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 31 as ::core::ffi::c_int;
pub const IS_OBJ_LAZY_PROXY: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 30 as ::core::ffi::c_int;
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
unsafe extern "C" fn zval_delref_p(mut pz: *mut zval) -> uint32_t {
    return zend_gc_delref(&raw mut (*(*pz).value.counted).gc);
}
pub const IS_PROP_REINITABLE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const ZEND_ACC_PUBLIC: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const ZEND_ACC_PROTECTED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const ZEND_ACC_PRIVATE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
pub const ZEND_ACC_USE_GUARDS: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 30 as ::core::ffi::c_int;
pub const ZEND_ACC_HAS_READONLY_PROPS: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int;
pub const ZEND_INTERNAL_FUNCTION: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_object_is_lazy(mut obj: *const zend_object) -> bool {
    return (*obj).extra_flags
        & (IS_OBJ_LAZY_UNINITIALIZED as uint32_t | IS_OBJ_LAZY_PROXY as uint32_t)
        != 0;
}
pub const ZEND_HANDLE_EXCEPTION: ::core::ffi::c_int = 149 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_call_known_instance_method(
    mut fn_0: *mut zend_function,
    mut object: *mut zend_object,
    mut retval_ptr: *mut zval,
    mut param_count: uint32_t,
    mut params: *mut zval,
) {
    zend_call_known_function(
        fn_0,
        object,
        (*object).ce as *mut zend_class_entry,
        retval_ptr,
        param_count,
        params,
        ::core::ptr::null_mut::<HashTable>(),
    );
}
#[inline(always)]
unsafe extern "C" fn zend_call_known_instance_method_with_0_params(
    mut fn_0: *mut zend_function,
    mut object: *mut zend_object,
    mut retval_ptr: *mut zval,
) {
    zend_call_known_instance_method(
        fn_0,
        object,
        retval_ptr,
        0 as uint32_t,
        ::core::ptr::null_mut::<zval>(),
    );
}
#[inline(always)]
unsafe extern "C" fn zend_string_hash_val(mut s: *mut zend_string) -> zend_ulong {
    return if crate::zend_type_core::value_is_nonzero((*s).h) {
        (*s).h
    } else {
        zend_string_hash_func(s)
    };
}
#[inline(always)]
unsafe extern "C" fn zend_string_addref(mut s: *mut zend_string) -> uint32_t {
    if crate::zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        return zend_gc_addref(&raw mut (*s).gc);
    }
    return 1 as uint32_t;
}
#[inline(always)]
unsafe extern "C" fn zend_string_release_ex(mut s: *mut zend_string, mut persistent: bool) {
    if crate::zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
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
pub const HASH_FLAG_STATIC_KEYS: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int;
pub const HASH_FLAG_HAS_EMPTY_IND: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_hash_num_elements(mut ht: *const HashTable) -> uint32_t {
    return (*ht).nNumOfElements;
}
#[inline(always)]
unsafe extern "C" fn _zend_hash_append_ex(
    mut ht: *mut HashTable,
    mut key: *mut zend_string,
    mut zv: *mut zval,
    mut key_guaranteed_interned: bool,
) -> *mut zval {
    let fresh0 = (*ht).nNumUsed;
    (*ht).nNumUsed = (*ht).nNumUsed.wrapping_add(1);
    let mut idx: uint32_t = fresh0;
    let mut nIndex: uint32_t = 0;
    let mut p: *mut Bucket = (*ht).c2rust_unnamed.arData.offset(idx as isize);
    let mut _z1: *mut zval = &raw mut (*p).val;
    let mut _z2: *const zval = zv;
    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
    let mut _t: uint32_t = (*_z2).u1.type_info;
    (*_z1).value.counted = _gc;
    (*_z1).u1.type_info = _t;
    if !key_guaranteed_interned
        && crate::zend_type_core::flags_are_clear(zval_gc_flags((*key).gc.u.type_info), IS_STR_INTERNED as uint32_t)
    {
        (*ht).u.flags &= !HASH_FLAG_STATIC_KEYS as uint32_t;
        zend_string_addref(key);
        zend_string_hash_val(key);
    }
    (*p).key = key as *mut zend_string;
    (*p).h = (*key).h;
    nIndex = (*p).h as uint32_t | (*ht).nTableMask;
    (*p).val.u2.next = *(*ht)
        .c2rust_unnamed
        .arHash
        .offset(nIndex as int32_t as isize);
    *(*ht)
        .c2rust_unnamed
        .arHash
        .offset(nIndex as int32_t as isize) = idx;
    (*ht).nNumOfElements = (*ht).nNumOfElements.wrapping_add(1);
    return &raw mut (*p).val;
}
#[inline(always)]
unsafe extern "C" fn _zend_hash_append(
    mut ht: *mut HashTable,
    mut key: *mut zend_string,
    mut zv: *mut zval,
) -> *mut zval {
    return _zend_hash_append_ex(ht, key, zv, 0 as ::core::ffi::c_int != 0);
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
unsafe extern "C" fn zval_ptr_dtor_str(mut zval_ptr: *mut zval) {
    if crate::zend_type_core::value_is_nonzero((*zval_ptr).u1.v.type_flags as ::core::ffi::c_int)
        && zval_delref_p(zval_ptr) == 0
    {
        _efree((*zval_ptr).value.str_0 as *mut ::core::ffi::c_void);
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
unsafe extern "C" fn zend_object_properties_size(mut ce: *mut zend_class_entry) -> size_t {
    return (::core::mem::size_of::<zval>() as size_t).wrapping_mul(
        ((*ce).default_properties_count
            - (if crate::zend_type_core::flags_any_set((*ce).ce_flags, ZEND_ACC_USE_GUARDS as uint32_t) {
                0 as ::core::ffi::c_int
            } else {
                1 as ::core::ffi::c_int
            })) as size_t,
    );
}
#[inline]
unsafe extern "C" fn zend_get_property_info_for_slot_self(
    mut obj: *mut zend_object,
    mut slot: *mut zval,
) -> *mut zend_property_info {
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
#[inline(always)]
unsafe extern "C" fn zend_check_method_accessible(
    mut fn_0: *const zend_function,
    mut scope: *const zend_class_entry,
) -> bool {
    if crate::zend_type_core::flags_are_clear((*fn_0).common.fn_flags, ZEND_ACC_PUBLIC as uint32_t)
        && (*fn_0).common.scope != scope as *mut zend_class_entry
        && (((*fn_0).common.fn_flags
            & ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint32_t
            != 0) as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
            || !zend_check_protected(
                (if crate::zend_type_core::ptr_is_present((*fn_0).common.prototype.is_null()) {
                    (*(*fn_0).common.prototype).common.scope
                } else {
                    (*fn_0).common.scope
                }),
                scope,
            ) as ::core::ffi::c_int as ::core::ffi::c_long
                != 0)
    {
        return false_0 != 0;
    }
    return true_0 != 0;
}
#[inline(always)]
unsafe extern "C" fn _zend_object_std_init(
    mut object: *mut zend_object,
    mut ce: *mut zend_class_entry,
) {
    zend_gc_set_refcount(&raw mut (*object).gc, 1 as uint32_t);
    (*object).gc.u.type_info = GC_OBJECT as uint32_t;
    (*object).ce = ce as *mut zend_class_entry;
    (*object).extra_flags = 0 as uint32_t;
    (*object).handlers = (*ce).default_object_handlers;
    (*object).properties = ::core::ptr::null_mut::<HashTable>();
    zend_objects_store_put(object);
    if ((*ce).ce_flags & ((1 as ::core::ffi::c_int) << 30 as ::core::ffi::c_int) as uint32_t != 0)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        let mut guard_value: *mut zval = (&raw mut (*object).properties_table as *mut zval)
            .offset((*(*object).ce).default_properties_count as isize);
        (*guard_value).u1.type_info = IS_UNDEF as uint32_t;
        (*guard_value).u2.guard = 0 as uint32_t;
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_object_std_init(
    mut object: *mut zend_object,
    mut ce: *mut zend_class_entry,
) {
    _zend_object_std_init(object, ce);
}
#[no_mangle]
pub unsafe extern "C" fn zend_object_dtor_dynamic_properties(mut object: *mut zend_object) {
    if crate::zend_type_core::ptr_is_present((*object).properties.is_null()) {
        if (zval_gc_flags((*(*object).properties).gc.u.type_info)
            & ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t
            == 0) as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            if (zend_gc_delref(&raw mut (*(*object).properties).gc) == 0 as uint32_t)
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
                && (zval_gc_type((*(*object).properties).gc.u.type_info) as ::core::ffi::c_int
                    != 1 as ::core::ffi::c_int) as ::core::ffi::c_int
                    as ::core::ffi::c_long
                    != 0
            {
                zend_array_destroy((*object).properties);
            }
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_object_dtor_property(mut object: *mut zend_object, mut p: *mut zval) {
    if crate::zend_type_core::value_is_nonzero((*p).u1.v.type_flags as ::core::ffi::c_int) {
        if (zval_get_type(p) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
            && (crate::zend_type_core::value_is_nonzero(ZEND_DEBUG) || !(*(*p).value.ref_0).sources.ptr.is_null())
        {
            let mut prop_info: *mut zend_property_info =
                zend_get_property_info_for_slot_self(object, p);
            if (*prop_info).type_0.type_mask & _ZEND_TYPE_MASK as uint32_t != 0 as uint32_t {
                zend_ref_del_type_source(&raw mut (*(*p).value.ref_0).sources, prop_info);
            }
        }
        i_zval_ptr_dtor(p as *mut zval);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_object_std_dtor(mut object: *mut zend_object) {
    let mut p: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut end: *mut zval = ::core::ptr::null_mut::<zval>();
    if (zval_gc_flags((*object).gc.u.type_info)
        & ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int) as uint32_t
        != 0) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        zend_weakrefs_notify(object);
    }
    if zend_object_is_lazy(object) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_lazy_object_del_info(object);
    }
    zend_object_dtor_dynamic_properties(object);
    p = &raw mut (*object).properties_table as *mut zval as *mut zval;
    if ((*(*object).ce).default_properties_count != 0) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        end = p.offset((*(*object).ce).default_properties_count as isize);
        loop {
            zend_object_dtor_property(object, p);
            p = p.offset(1);
            if !(p != end) {
                break;
            }
        }
    }
    if ((*(*object).ce).ce_flags
        & ((1 as ::core::ffi::c_int) << 30 as ::core::ffi::c_int) as uint32_t
        != 0) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        if (zval_get_type(p) as ::core::ffi::c_int == 6 as ::core::ffi::c_int) as ::core::ffi::c_int
            as ::core::ffi::c_long
            != 0
        {
            zval_ptr_dtor_str(p as *mut zval);
        } else if zval_get_type(p) as ::core::ffi::c_int == IS_ARRAY {
            let mut guards: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
            guards = (*p).value.arr as *mut HashTable;
            zend_hash_destroy(guards);
            if 0 != 0 {
                if ::core::mem::size_of::<HashTable>() as usize <= 8 as usize {
                    _efree_8(guards as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 16 as usize {
                    _efree_16(guards as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 24 as usize {
                    _efree_24(guards as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 32 as usize {
                    _efree_32(guards as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 40 as usize {
                    _efree_40(guards as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 48 as usize {
                    _efree_48(guards as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 56 as usize {
                    _efree_56(guards as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 64 as usize {
                    _efree_64(guards as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 80 as usize {
                    _efree_80(guards as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 96 as usize {
                    _efree_96(guards as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 112 as usize {
                    _efree_112(guards as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 128 as usize {
                    _efree_128(guards as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 160 as usize {
                    _efree_160(guards as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 192 as usize {
                    _efree_192(guards as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 224 as usize {
                    _efree_224(guards as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 256 as usize {
                    _efree_256(guards as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 320 as usize {
                    _efree_320(guards as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 384 as usize {
                    _efree_384(guards as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 448 as usize {
                    _efree_448(guards as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 512 as usize {
                    _efree_512(guards as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 640 as usize {
                    _efree_640(guards as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 768 as usize {
                    _efree_768(guards as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 896 as usize {
                    _efree_896(guards as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 1024 as usize {
                    _efree_1024(guards as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 1280 as usize {
                    _efree_1280(guards as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 1536 as usize {
                    _efree_1536(guards as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 1792 as usize {
                    _efree_1792(guards as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 2048 as usize {
                    _efree_2048(guards as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 2560 as usize {
                    _efree_2560(guards as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 3072 as usize {
                    _efree_3072(guards as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= ZEND_MM_MAX_LARGE_SIZE {
                    _efree_large(
                        guards as *mut ::core::ffi::c_void,
                        ::core::mem::size_of::<HashTable>() as size_t,
                    );
                } else {
                    _efree_huge(
                        guards as *mut ::core::ffi::c_void,
                        ::core::mem::size_of::<HashTable>() as size_t,
                    );
                }
            } else {
                _efree(guards as *mut ::core::ffi::c_void);
            }
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_objects_destroy_object(mut object: *mut zend_object) {
    let mut destructor: *mut zend_function = (*(*object).ce).destructor as *mut zend_function;
    if crate::zend_type_core::ptr_is_present(destructor.is_null()) {
        if (crate::zend_type_core::value_is_nonzero(zend_object_is_lazy(object) as ::core::ffi::c_int)
            || (executor_globals.delayed_oom.state as ::core::ffi::c_uint
                != ZEND_OOM_STATE_NONE as ::core::ffi::c_int as ::core::ffi::c_uint)
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0) as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            return;
        }
        let mut old_exception: *mut zend_object = ::core::ptr::null_mut::<zend_object>();
        let mut old_opline_before_exception: *const zend_op = ::core::ptr::null::<zend_op>();
        if (*destructor).common.fn_flags & (ZEND_ACC_PRIVATE | ZEND_ACC_PROTECTED) as uint32_t != 0
        {
            if crate::zend_type_core::ptr_is_present(executor_globals.current_execute_data.is_null()) {
                let mut scope: *mut zend_class_entry = zend_get_executed_scope();
                if !zend_check_method_accessible(destructor, scope) {
                    zend_throw_error(
                        ::core::ptr::null_mut::<zend_class_entry>(),
                        b"Call to %s %s::__destruct() from %s%s\0" as *const u8
                            as *const ::core::ffi::c_char,
                        zend_visibility_string((*destructor).common.fn_flags),
                        &raw mut (*(*(*object).ce).name).val as *mut ::core::ffi::c_char,
                        if crate::zend_type_core::ptr_is_present(scope.is_null()) {
                            b"scope \0" as *const u8 as *const ::core::ffi::c_char
                        } else {
                            b"global scope\0" as *const u8 as *const ::core::ffi::c_char
                        },
                        if crate::zend_type_core::ptr_is_present(scope.is_null()) {
                            &raw mut (*(*scope).name).val as *mut ::core::ffi::c_char
                                as *const ::core::ffi::c_char
                        } else {
                            b"\0" as *const u8 as *const ::core::ffi::c_char
                        },
                    );
                    return;
                }
            } else {
                zend_error(
                    E_WARNING,
                    b"Call to %s %s::__destruct() from global scope during shutdown ignored\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    zend_visibility_string((*destructor).common.fn_flags),
                    &raw mut (*(*(*object).ce).name).val as *mut ::core::ffi::c_char,
                );
                return;
            }
        }
        zend_gc_addref(&raw mut (*object).gc);
        old_exception = ::core::ptr::null_mut::<zend_object>();
        if crate::zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
            if executor_globals.exception == object {
                zend_error_noreturn(
                    E_CORE_ERROR,
                    b"Attempt to destruct pending exception\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            } else {
                if crate::zend_type_core::ptr_is_present(executor_globals.current_execute_data.is_null()) {
                    if crate::zend_type_core::ptr_is_present((*executor_globals.current_execute_data).func.is_null())
                        && (*(*executor_globals.current_execute_data).func)
                            .common
                            .type_0 as ::core::ffi::c_int
                            != ZEND_INTERNAL_FUNCTION
                    {
                        zend_rethrow_exception(
                            executor_globals.current_execute_data as *mut zend_execute_data,
                        );
                    }
                    (*executor_globals.current_execute_data).opline =
                        executor_globals.opline_before_exception;
                    old_opline_before_exception = executor_globals.opline_before_exception;
                }
                old_exception = executor_globals.exception;
                executor_globals.exception = ::core::ptr::null_mut::<zend_object>();
            }
        }
        zend_call_known_instance_method_with_0_params(
            destructor,
            object,
            ::core::ptr::null_mut::<zval>(),
        );
        if crate::zend_type_core::ptr_is_present(old_exception.is_null()) {
            if crate::zend_type_core::ptr_is_present(executor_globals.current_execute_data.is_null()) {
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
        zend_object_release(object);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_objects_new(mut ce: *mut zend_class_entry) -> *mut zend_object {
    let mut object: *mut zend_object = (if 0 != 0 {
        if (::core::mem::size_of::<zend_object>() as usize)
            .wrapping_add(zend_object_properties_size(ce) as usize)
            <= 8 as usize
        {
            _emalloc_8()
        } else if (::core::mem::size_of::<zend_object>() as usize)
            .wrapping_add(zend_object_properties_size(ce) as usize)
            <= 16 as usize
        {
            _emalloc_16()
        } else if (::core::mem::size_of::<zend_object>() as usize)
            .wrapping_add(zend_object_properties_size(ce) as usize)
            <= 24 as usize
        {
            _emalloc_24()
        } else if (::core::mem::size_of::<zend_object>() as usize)
            .wrapping_add(zend_object_properties_size(ce) as usize)
            <= 32 as usize
        {
            _emalloc_32()
        } else if (::core::mem::size_of::<zend_object>() as usize)
            .wrapping_add(zend_object_properties_size(ce) as usize)
            <= 40 as usize
        {
            _emalloc_40()
        } else if (::core::mem::size_of::<zend_object>() as usize)
            .wrapping_add(zend_object_properties_size(ce) as usize)
            <= 48 as usize
        {
            _emalloc_48()
        } else if (::core::mem::size_of::<zend_object>() as usize)
            .wrapping_add(zend_object_properties_size(ce) as usize)
            <= 56 as usize
        {
            _emalloc_56()
        } else if (::core::mem::size_of::<zend_object>() as usize)
            .wrapping_add(zend_object_properties_size(ce) as usize)
            <= 64 as usize
        {
            _emalloc_64()
        } else if (::core::mem::size_of::<zend_object>() as usize)
            .wrapping_add(zend_object_properties_size(ce) as usize)
            <= 80 as usize
        {
            _emalloc_80()
        } else if (::core::mem::size_of::<zend_object>() as usize)
            .wrapping_add(zend_object_properties_size(ce) as usize)
            <= 96 as usize
        {
            _emalloc_96()
        } else if (::core::mem::size_of::<zend_object>() as usize)
            .wrapping_add(zend_object_properties_size(ce) as usize)
            <= 112 as usize
        {
            _emalloc_112()
        } else if (::core::mem::size_of::<zend_object>() as usize)
            .wrapping_add(zend_object_properties_size(ce) as usize)
            <= 128 as usize
        {
            _emalloc_128()
        } else if (::core::mem::size_of::<zend_object>() as usize)
            .wrapping_add(zend_object_properties_size(ce) as usize)
            <= 160 as usize
        {
            _emalloc_160()
        } else if (::core::mem::size_of::<zend_object>() as usize)
            .wrapping_add(zend_object_properties_size(ce) as usize)
            <= 192 as usize
        {
            _emalloc_192()
        } else if (::core::mem::size_of::<zend_object>() as usize)
            .wrapping_add(zend_object_properties_size(ce) as usize)
            <= 224 as usize
        {
            _emalloc_224()
        } else if (::core::mem::size_of::<zend_object>() as usize)
            .wrapping_add(zend_object_properties_size(ce) as usize)
            <= 256 as usize
        {
            _emalloc_256()
        } else if (::core::mem::size_of::<zend_object>() as usize)
            .wrapping_add(zend_object_properties_size(ce) as usize)
            <= 320 as usize
        {
            _emalloc_320()
        } else if (::core::mem::size_of::<zend_object>() as usize)
            .wrapping_add(zend_object_properties_size(ce) as usize)
            <= 384 as usize
        {
            _emalloc_384()
        } else if (::core::mem::size_of::<zend_object>() as usize)
            .wrapping_add(zend_object_properties_size(ce) as usize)
            <= 448 as usize
        {
            _emalloc_448()
        } else if (::core::mem::size_of::<zend_object>() as usize)
            .wrapping_add(zend_object_properties_size(ce) as usize)
            <= 512 as usize
        {
            _emalloc_512()
        } else if (::core::mem::size_of::<zend_object>() as usize)
            .wrapping_add(zend_object_properties_size(ce) as usize)
            <= 640 as usize
        {
            _emalloc_640()
        } else if (::core::mem::size_of::<zend_object>() as usize)
            .wrapping_add(zend_object_properties_size(ce) as usize)
            <= 768 as usize
        {
            _emalloc_768()
        } else if (::core::mem::size_of::<zend_object>() as usize)
            .wrapping_add(zend_object_properties_size(ce) as usize)
            <= 896 as usize
        {
            _emalloc_896()
        } else if (::core::mem::size_of::<zend_object>() as usize)
            .wrapping_add(zend_object_properties_size(ce) as usize)
            <= 1024 as usize
        {
            _emalloc_1024()
        } else if (::core::mem::size_of::<zend_object>() as usize)
            .wrapping_add(zend_object_properties_size(ce) as usize)
            <= 1280 as usize
        {
            _emalloc_1280()
        } else if (::core::mem::size_of::<zend_object>() as usize)
            .wrapping_add(zend_object_properties_size(ce) as usize)
            <= 1536 as usize
        {
            _emalloc_1536()
        } else if (::core::mem::size_of::<zend_object>() as usize)
            .wrapping_add(zend_object_properties_size(ce) as usize)
            <= 1792 as usize
        {
            _emalloc_1792()
        } else if (::core::mem::size_of::<zend_object>() as usize)
            .wrapping_add(zend_object_properties_size(ce) as usize)
            <= 2048 as usize
        {
            _emalloc_2048()
        } else if (::core::mem::size_of::<zend_object>() as usize)
            .wrapping_add(zend_object_properties_size(ce) as usize)
            <= 2560 as usize
        {
            _emalloc_2560()
        } else if (::core::mem::size_of::<zend_object>() as usize)
            .wrapping_add(zend_object_properties_size(ce) as usize)
            <= 3072 as usize
        {
            _emalloc_3072()
        } else if (::core::mem::size_of::<zend_object>() as usize)
            .wrapping_add(zend_object_properties_size(ce) as usize)
            <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(
                (::core::mem::size_of::<zend_object>() as size_t)
                    .wrapping_add(zend_object_properties_size(ce)),
            )
        } else {
            _emalloc_huge(
                (::core::mem::size_of::<zend_object>() as size_t)
                    .wrapping_add(zend_object_properties_size(ce)),
            )
        }
    } else {
        _emalloc(
            (::core::mem::size_of::<zend_object>() as size_t)
                .wrapping_add(zend_object_properties_size(ce)),
        )
    }) as *mut zend_object;
    _zend_object_std_init(object, ce);
    return object;
}
#[no_mangle]
pub unsafe extern "C" fn zend_objects_fnew(mut ce: *mut zend_class_entry) -> *mut zend_object {
    let mut object: *mut zend_object = (if 1 as ::core::ffi::c_int != 0 {
        _femalloc(
            (::core::mem::size_of::<zend_object>() as size_t)
                .wrapping_add(zend_object_properties_size(ce)),
        )
    } else if 0 != 0 {
        if (::core::mem::size_of::<zend_object>() as usize)
            .wrapping_add(zend_object_properties_size(ce) as usize)
            <= 8 as usize
        {
            _emalloc_8()
        } else if (::core::mem::size_of::<zend_object>() as usize)
            .wrapping_add(zend_object_properties_size(ce) as usize)
            <= 16 as usize
        {
            _emalloc_16()
        } else if (::core::mem::size_of::<zend_object>() as usize)
            .wrapping_add(zend_object_properties_size(ce) as usize)
            <= 24 as usize
        {
            _emalloc_24()
        } else if (::core::mem::size_of::<zend_object>() as usize)
            .wrapping_add(zend_object_properties_size(ce) as usize)
            <= 32 as usize
        {
            _emalloc_32()
        } else if (::core::mem::size_of::<zend_object>() as usize)
            .wrapping_add(zend_object_properties_size(ce) as usize)
            <= 40 as usize
        {
            _emalloc_40()
        } else if (::core::mem::size_of::<zend_object>() as usize)
            .wrapping_add(zend_object_properties_size(ce) as usize)
            <= 48 as usize
        {
            _emalloc_48()
        } else if (::core::mem::size_of::<zend_object>() as usize)
            .wrapping_add(zend_object_properties_size(ce) as usize)
            <= 56 as usize
        {
            _emalloc_56()
        } else if (::core::mem::size_of::<zend_object>() as usize)
            .wrapping_add(zend_object_properties_size(ce) as usize)
            <= 64 as usize
        {
            _emalloc_64()
        } else if (::core::mem::size_of::<zend_object>() as usize)
            .wrapping_add(zend_object_properties_size(ce) as usize)
            <= 80 as usize
        {
            _emalloc_80()
        } else if (::core::mem::size_of::<zend_object>() as usize)
            .wrapping_add(zend_object_properties_size(ce) as usize)
            <= 96 as usize
        {
            _emalloc_96()
        } else if (::core::mem::size_of::<zend_object>() as usize)
            .wrapping_add(zend_object_properties_size(ce) as usize)
            <= 112 as usize
        {
            _emalloc_112()
        } else if (::core::mem::size_of::<zend_object>() as usize)
            .wrapping_add(zend_object_properties_size(ce) as usize)
            <= 128 as usize
        {
            _emalloc_128()
        } else if (::core::mem::size_of::<zend_object>() as usize)
            .wrapping_add(zend_object_properties_size(ce) as usize)
            <= 160 as usize
        {
            _emalloc_160()
        } else if (::core::mem::size_of::<zend_object>() as usize)
            .wrapping_add(zend_object_properties_size(ce) as usize)
            <= 192 as usize
        {
            _emalloc_192()
        } else if (::core::mem::size_of::<zend_object>() as usize)
            .wrapping_add(zend_object_properties_size(ce) as usize)
            <= 224 as usize
        {
            _emalloc_224()
        } else if (::core::mem::size_of::<zend_object>() as usize)
            .wrapping_add(zend_object_properties_size(ce) as usize)
            <= 256 as usize
        {
            _emalloc_256()
        } else if (::core::mem::size_of::<zend_object>() as usize)
            .wrapping_add(zend_object_properties_size(ce) as usize)
            <= 320 as usize
        {
            _emalloc_320()
        } else if (::core::mem::size_of::<zend_object>() as usize)
            .wrapping_add(zend_object_properties_size(ce) as usize)
            <= 384 as usize
        {
            _emalloc_384()
        } else if (::core::mem::size_of::<zend_object>() as usize)
            .wrapping_add(zend_object_properties_size(ce) as usize)
            <= 448 as usize
        {
            _emalloc_448()
        } else if (::core::mem::size_of::<zend_object>() as usize)
            .wrapping_add(zend_object_properties_size(ce) as usize)
            <= 512 as usize
        {
            _emalloc_512()
        } else if (::core::mem::size_of::<zend_object>() as usize)
            .wrapping_add(zend_object_properties_size(ce) as usize)
            <= 640 as usize
        {
            _emalloc_640()
        } else if (::core::mem::size_of::<zend_object>() as usize)
            .wrapping_add(zend_object_properties_size(ce) as usize)
            <= 768 as usize
        {
            _emalloc_768()
        } else if (::core::mem::size_of::<zend_object>() as usize)
            .wrapping_add(zend_object_properties_size(ce) as usize)
            <= 896 as usize
        {
            _emalloc_896()
        } else if (::core::mem::size_of::<zend_object>() as usize)
            .wrapping_add(zend_object_properties_size(ce) as usize)
            <= 1024 as usize
        {
            _emalloc_1024()
        } else if (::core::mem::size_of::<zend_object>() as usize)
            .wrapping_add(zend_object_properties_size(ce) as usize)
            <= 1280 as usize
        {
            _emalloc_1280()
        } else if (::core::mem::size_of::<zend_object>() as usize)
            .wrapping_add(zend_object_properties_size(ce) as usize)
            <= 1536 as usize
        {
            _emalloc_1536()
        } else if (::core::mem::size_of::<zend_object>() as usize)
            .wrapping_add(zend_object_properties_size(ce) as usize)
            <= 1792 as usize
        {
            _emalloc_1792()
        } else if (::core::mem::size_of::<zend_object>() as usize)
            .wrapping_add(zend_object_properties_size(ce) as usize)
            <= 2048 as usize
        {
            _emalloc_2048()
        } else if (::core::mem::size_of::<zend_object>() as usize)
            .wrapping_add(zend_object_properties_size(ce) as usize)
            <= 2560 as usize
        {
            _emalloc_2560()
        } else if (::core::mem::size_of::<zend_object>() as usize)
            .wrapping_add(zend_object_properties_size(ce) as usize)
            <= 3072 as usize
        {
            _emalloc_3072()
        } else if (::core::mem::size_of::<zend_object>() as usize)
            .wrapping_add(zend_object_properties_size(ce) as usize)
            <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(
                (::core::mem::size_of::<zend_object>() as size_t)
                    .wrapping_add(zend_object_properties_size(ce)),
            )
        } else {
            _emalloc_huge(
                (::core::mem::size_of::<zend_object>() as size_t)
                    .wrapping_add(zend_object_properties_size(ce)),
            )
        }
    } else {
        _emalloc(
            (::core::mem::size_of::<zend_object>() as size_t)
                .wrapping_add(zend_object_properties_size(ce)),
        )
    }) as *mut zend_object;
    if crate::zend_type_core::ptr_is_absent(object.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return ::core::ptr::null_mut::<zend_object>();
    }
    _zend_object_std_init(object, ce);
    (*object).handlers = &raw const std_object_handlers;
    return object;
}
#[no_mangle]
pub unsafe extern "C" fn zend_objects_clone_members(
    mut new_object: *mut zend_object,
    mut old_object: *mut zend_object,
) {
    let mut has_clone_method: bool = !(*(*old_object).ce).clone.is_null();
    if (*(*old_object).ce).default_properties_count != 0 {
        let mut src: *mut zval = &raw mut (*old_object).properties_table as *mut zval;
        let mut dst: *mut zval = &raw mut (*new_object).properties_table as *mut zval;
        let mut end: *mut zval = src.offset((*(*old_object).ce).default_properties_count as isize);
        loop {
            i_zval_ptr_dtor(dst as *mut zval);
            *dst = *src;
            zval_add_ref(dst as *mut zval);
            if has_clone_method {
                (*dst).u2.extra |= IS_PROP_REINITABLE as uint32_t;
            }
            if (zval_get_type(dst) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
                && (crate::zend_type_core::value_is_nonzero(ZEND_DEBUG) || !(*(*dst).value.ref_0).sources.ptr.is_null())
            {
                let mut prop_info: *mut zend_property_info =
                    zend_get_property_info_for_slot_self(new_object, dst);
                if (*prop_info).type_0.type_mask & _ZEND_TYPE_MASK as uint32_t != 0 as uint32_t {
                    zend_ref_add_type_source(&raw mut (*(*dst).value.ref_0).sources, prop_info);
                }
            }
            src = src.offset(1);
            dst = dst.offset(1);
            if !(src != end) {
                break;
            }
        }
    } else if crate::zend_type_core::ptr_is_present((*old_object).properties.is_null()) && !has_clone_method {
        if ((*old_object).handlers == &raw const std_object_handlers) as ::core::ffi::c_int
            as ::core::ffi::c_long
            != 0
        {
            if (zval_gc_flags((*(*old_object).properties).gc.u.type_info)
                & ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t
                == 0) as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                zend_gc_addref(&raw mut (*(*old_object).properties).gc);
            }
            (*new_object).properties = (*old_object).properties;
            return;
        }
    }
    if crate::zend_type_core::ptr_is_present((*old_object).properties.is_null())
        && (zend_hash_num_elements((*old_object).properties) != 0) as ::core::ffi::c_int
            as ::core::ffi::c_long
            != 0
    {
        let mut prop: *mut zval = ::core::ptr::null_mut::<zval>();
        let mut new_prop: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        let mut num_key: zend_ulong = 0;
        let mut key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        if crate::zend_type_core::ptr_is_absent((*new_object).properties.is_null()) {
            (*new_object).properties = if 0 != 0 {
                if zend_hash_num_elements((*old_object).properties) <= HT_MIN_SIZE as uint32_t {
                    _zend_new_array_0()
                } else {
                    _zend_new_array(zend_hash_num_elements((*old_object).properties))
                }
            } else {
                _zend_new_array(zend_hash_num_elements((*old_object).properties))
            };
            zend_hash_real_init_mixed((*new_object).properties);
        } else {
            zend_hash_extend(
                (*new_object).properties,
                (*(*new_object).properties)
                    .nNumUsed
                    .wrapping_add(zend_hash_num_elements((*old_object).properties)),
                0 as ::core::ffi::c_int != 0,
            );
        }
        (*(*new_object).properties).u.flags |=
            (*(*old_object).properties).u.flags & HASH_FLAG_HAS_EMPTY_IND as uint32_t;
        let mut __ht: *const HashTable = (*old_object).properties;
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
            if !((crate::zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0)
            {
                num_key = (*_p).h;
                key = (*_p).key as *mut zend_string;
                prop = _z;
                if zval_get_type(prop) as ::core::ffi::c_int == IS_INDIRECT {
                    new_prop.value.zv = (&raw mut (*new_object).properties_table as *mut zval)
                        .offset(
                            (*prop)
                                .value
                                .zv
                                .offset_from(&raw mut (*old_object).properties_table as *mut zval)
                                as ::core::ffi::c_long as isize,
                        );
                    new_prop.u1.type_info = IS_INDIRECT as uint32_t;
                } else {
                    let mut _z1: *mut zval = &raw mut new_prop;
                    let mut _z2: *const zval = prop;
                    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
                    let mut _t: uint32_t = (*_z2).u1.type_info;
                    (*_z1).value.counted = _gc;
                    (*_z1).u1.type_info = _t;
                    zval_add_ref(&raw mut new_prop);
                }
                if has_clone_method {
                    new_prop.u2.extra |= IS_PROP_REINITABLE as uint32_t;
                }
                if crate::zend_type_core::ptr_is_present(key.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                    _zend_hash_append(
                        (*new_object).properties,
                        key as *mut zend_string,
                        &raw mut new_prop,
                    );
                } else {
                    zend_hash_index_add_new((*new_object).properties, num_key, &raw mut new_prop);
                }
            }
            _p = _p.offset(1);
        }
    }
    if has_clone_method {
        zend_call_known_instance_method_with_0_params(
            (*(*new_object).ce).clone as *mut zend_function,
            new_object,
            ::core::ptr::null_mut::<zval>(),
        );
        if crate::zend_type_core::flags_any_set((*(*new_object).ce).ce_flags, ZEND_ACC_HAS_READONLY_PROPS as uint32_t) {
            let mut i: uint32_t = 0 as uint32_t;
            while i < (*(*new_object).ce).default_properties_count as uint32_t {
                let mut prop_0: *mut zval = (&raw mut (*new_object).properties_table as *mut zval)
                    .offset(i as isize) as *mut zval;
                (*prop_0).u2.extra &= !IS_PROP_REINITABLE as uint32_t;
                i = i.wrapping_add(1);
            }
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_objects_clone_obj_with(
    mut old_object: *mut zend_object,
    mut scope: *const zend_class_entry,
    mut properties: *const HashTable,
) -> *mut zend_object {
    let mut new_object: *mut zend_object = (*(*old_object).handlers)
        .clone_obj
        .expect("non-null function pointer")(old_object);
    if crate::zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if crate::zend_type_core::flags_any_set((*(*new_object).ce).ce_flags, ZEND_ACC_HAS_READONLY_PROPS as uint32_t) {
            let mut i: uint32_t = 0 as uint32_t;
            while i < (*(*new_object).ce).default_properties_count as uint32_t {
                let mut prop: *mut zval = (&raw mut (*new_object).properties_table as *mut zval)
                    .offset(i as isize) as *mut zval;
                (*prop).u2.extra |= IS_PROP_REINITABLE as uint32_t;
                i = i.wrapping_add(1);
            }
        }
        let mut old_scope: *const zend_class_entry = executor_globals.fake_scope;
        executor_globals.fake_scope = scope;
        let mut __ht: *const HashTable = properties;
        let mut __h: zend_ulong = 0;
        let mut __key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        let mut _idx: uint32_t = 0 as uint32_t;
        let mut _size: size_t = (::core::mem::size_of::<zval>() as size_t).wrapping_add(
            ((!(*__ht).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t).wrapping_mul(
                (::core::mem::size_of::<Bucket>() as size_t)
                    .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                    .wrapping_div(HASH_FLAG_PACKED as size_t),
            ),
        );
        let mut __z: *mut zval = ((*__ht).c2rust_unnamed.arPacked as *mut ::core::ffi::c_char)
            .offset((_idx as size_t).wrapping_mul(_size) as isize)
            as *mut zval;
        let mut _count: uint32_t = (*__ht).nNumUsed.wrapping_sub(_idx);
        while crate::zend_type_core::value_is_positive(_count) {
            let mut _z: *mut zval = __z;
            if crate::zend_type_core::flags_any_set((*__ht).u.flags, HASH_FLAG_PACKED as uint32_t) {
                __z = __z.offset(1);
                __h = _idx as zend_ulong;
                _idx = _idx.wrapping_add(1);
            } else {
                let mut _p: *mut Bucket = __z as *mut Bucket;
                __z = &raw mut (*_p.offset(1 as ::core::ffi::c_int as isize)).val as *mut zval;
                __h = (*_p).h;
                __key = (*_p).key as *mut zend_string;
                if 0 as ::core::ffi::c_int != 0
                    && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT
                {
                    _z = (*_z).value.zv as *mut zval;
                }
            }
            if !((crate::zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0)
            {
                let mut num_key: zend_ulong = __h;
                let mut key: *mut zend_string = __key;
                let mut val: *mut zval = _z;
                if (zval_get_type(val) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    if zval_refcount_p(val) == 1 as uint32_t {
                        val = &raw mut (*(*val).value.ref_0).val as *mut zval;
                    } else {
                        zend_throw_error(
                            ::core::ptr::null_mut::<zend_class_entry>(),
                            b"Cannot assign by reference when cloning with updated properties\0"
                                as *const u8
                                as *const ::core::ffi::c_char,
                        );
                        break;
                    }
                }
                if crate::zend_type_core::ptr_is_absent(key.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                    key = zend_long_to_str(num_key as zend_long);
                    (*(*new_object).handlers)
                        .write_property
                        .expect("non-null function pointer")(
                        new_object,
                        key,
                        val as *mut zval,
                        ::core::ptr::null_mut::<*mut ::core::ffi::c_void>(),
                    );
                    zend_string_release_ex(key as *mut zend_string, false_0 != 0);
                } else {
                    (*(*new_object).handlers)
                        .write_property
                        .expect("non-null function pointer")(
                        new_object,
                        key,
                        val as *mut zval,
                        ::core::ptr::null_mut::<*mut ::core::ffi::c_void>(),
                    );
                }
                if crate::zend_type_core::ptr_is_present(executor_globals.exception.is_null()) as ::core::ffi::c_int
                    as ::core::ffi::c_long
                    != 0
                {
                    break;
                }
            }
            _count = _count.wrapping_sub(1);
        }
        executor_globals.fake_scope = old_scope;
        if crate::zend_type_core::flags_any_set((*(*new_object).ce).ce_flags, ZEND_ACC_HAS_READONLY_PROPS as uint32_t) {
            let mut i_0: uint32_t = 0 as uint32_t;
            while i_0 < (*(*new_object).ce).default_properties_count as uint32_t {
                let mut prop_0: *mut zval = (&raw mut (*new_object).properties_table as *mut zval)
                    .offset(i_0 as isize) as *mut zval;
                (*prop_0).u2.extra &= !IS_PROP_REINITABLE as uint32_t;
                i_0 = i_0.wrapping_add(1);
            }
        }
    }
    return new_object;
}
#[no_mangle]
pub unsafe extern "C" fn zend_objects_clone_obj(
    mut old_object: *mut zend_object,
) -> *mut zend_object {
    let mut new_object: *mut zend_object = ::core::ptr::null_mut::<zend_object>();
    if zend_object_is_lazy(old_object) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return zend_lazy_object_clone(old_object);
    }
    new_object = zend_objects_new((*old_object).ce as *mut zend_class_entry);
    if (*(*new_object).ce).default_properties_count != 0 {
        let mut p: *mut zval = &raw mut (*new_object).properties_table as *mut zval;
        let mut end: *mut zval = p.offset((*(*new_object).ce).default_properties_count as isize);
        loop {
            (*p).u1.type_info = IS_UNDEF as uint32_t;
            p = p.offset(1);
            if !(p != end) {
                break;
            }
        }
    }
    zend_objects_clone_members(new_object, old_object);
    return new_object;
}
#[inline(always)]
unsafe extern "C" fn zend_rethrow_exception(mut execute_data: *mut zend_execute_data) {
    if (*(*execute_data).opline).opcode as ::core::ffi::c_int != ZEND_HANDLE_EXCEPTION {
        executor_globals.opline_before_exception = (*execute_data).opline;
        (*execute_data).opline = &raw mut executor_globals.exception_op as *mut zend_op;
    }
}
pub const ZEND_DEBUG: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_long;
pub const E_CORE_ERROR: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_long;
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const ZEND_MM_CHUNK_SIZE: size_t =
    (2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int =
    4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t =
    ZEND_MM_CHUNK_SIZE.wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
