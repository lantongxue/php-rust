// Opaque forward declarations (c2rust emitted these as extern types,
// which are unstable on stable Rust; empty repr(C) structs are equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct _zend_unserialize_data {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _zend_serialize_data {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _zend_strtod_bigint {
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
#[repr(C)]
pub struct _xmlDict {
    _private: [u8; 0],
}
extern "C" {
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn _zend_bailout(filename: *const ::core::ffi::c_char, lineno: uint32_t) -> !;
    fn add_assoc_zval_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
        value: *mut zval,
    );
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    static mut zend_empty_string: *mut zend_string;
    fn zend_hash_next_index_insert(ht: *mut HashTable, pData: *mut zval) -> *mut zval;
    fn zend_hash_find(ht: *const HashTable, key: *mut zend_string) -> *mut zval;
    fn zend_hash_str_find(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
    ) -> *mut zval;
    fn zend_hash_get_current_data_ex(
        ht: *const HashTable,
        pos: *const HashPosition,
    ) -> *mut zval;
    fn zend_hash_internal_pointer_reset_ex(ht: *const HashTable, pos: *mut HashPosition);
    fn _zend_new_array_0() -> *mut HashTable;
    fn _zend_new_array(size: uint32_t) -> *mut HashTable;
    fn zend_array_destroy(ht: *mut HashTable);
    fn rc_dtor_func(p: *mut zend_refcounted);
    fn zval_ptr_dtor(zval_ptr: *mut zval);
    fn _convert_to_string(op: *mut zval);
    fn __sigsetjmp(
        __env: *mut __jmp_buf_tag,
        __savemask: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    static mut executor_globals: zend_executor_globals;
    fn smart_str_ferealloc(str: *mut smart_str, len: size_t, fallible: bool) -> bool;
    fn smart_str_frealloc(str: *mut smart_str, len: size_t, fallible: bool) -> bool;
    fn xmlGetIntSubset(doc: *const xmlDoc) -> xmlDtdPtr;
    fn xmlFreeDoc(cur: xmlDocPtr);
    static mut soap_lang_en: *mut zend_string;
    fn add_soap_fault(
        obj: *mut zval,
        fault_code: *mut ::core::ffi::c_char,
        fault_string: *mut ::core::ffi::c_char,
        fault_actor: *mut ::core::ffi::c_char,
        fault_detail: *mut zval,
        lang: *mut zend_string,
    );
    fn soap_xmlParseMemory(buf: *const ::core::ffi::c_void, size: size_t) -> xmlDocPtr;
    fn attr_is_equal_ex(
        node: xmlAttrPtr,
        name: *const ::core::ffi::c_char,
        ns: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn node_is_equal_ex(
        node: xmlNodePtr,
        name: *const ::core::ffi::c_char,
        ns: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn get_attribute_ex(
        node: xmlAttrPtr,
        name: *const ::core::ffi::c_char,
        ns: *const ::core::ffi::c_char,
    ) -> xmlAttrPtr;
    fn get_node_ex(
        node: xmlNodePtr,
        name: *const ::core::ffi::c_char,
        ns: *const ::core::ffi::c_char,
    ) -> xmlNodePtr;
    fn master_to_zval(ret: *mut zval, encode: encodePtr, data: xmlNodePtr) -> *mut zval;
    fn get_conversion(encode: ::core::ffi::c_int) -> encodePtr;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct smart_str {
    pub s: *mut zend_string,
    pub a: size_t,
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
pub type zend_vm_stack = *mut _zend_vm_stack;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_vm_stack {
    pub top: *mut zval,
    pub end: *mut zval,
    pub prev: zend_vm_stack,
}
pub type zend_executor_globals = _zend_executor_globals;
pub type xmlChar = ::core::ffi::c_uchar;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xmlDoc {
    pub _private: *mut ::core::ffi::c_void,
    pub type_0: xmlElementType,
    pub name: *mut ::core::ffi::c_char,
    pub children: *mut _xmlNode,
    pub last: *mut _xmlNode,
    pub parent: *mut _xmlNode,
    pub next: *mut _xmlNode,
    pub prev: *mut _xmlNode,
    pub doc: *mut _xmlDoc,
    pub compression: ::core::ffi::c_int,
    pub standalone: ::core::ffi::c_int,
    pub intSubset: *mut _xmlDtd,
    pub extSubset: *mut _xmlDtd,
    pub oldNs: *mut _xmlNs,
    pub version: *const xmlChar,
    pub encoding: *const xmlChar,
    pub ids: *mut ::core::ffi::c_void,
    pub refs: *mut ::core::ffi::c_void,
    pub URL: *const xmlChar,
    pub charset: ::core::ffi::c_int,
    pub dict: *mut _xmlDict,
    pub psvi: *mut ::core::ffi::c_void,
    pub parseFlags: ::core::ffi::c_int,
    pub properties: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xmlNs {
    pub next: *mut _xmlNs,
    pub type_0: xmlNsType,
    pub href: *const xmlChar,
    pub prefix: *const xmlChar,
    pub _private: *mut ::core::ffi::c_void,
    pub context: *mut _xmlDoc,
}
pub type xmlElementType = xmlNsType;
pub type xmlNsType = ::core::ffi::c_uint;
pub const XML_DOCB_DOCUMENT_NODE: xmlNsType = 21;
pub const XML_XINCLUDE_END: xmlNsType = 20;
pub const XML_XINCLUDE_START: xmlNsType = 19;
pub const XML_NAMESPACE_DECL: xmlNsType = 18;
pub const XML_ENTITY_DECL: xmlNsType = 17;
pub const XML_ATTRIBUTE_DECL: xmlNsType = 16;
pub const XML_ELEMENT_DECL: xmlNsType = 15;
pub const XML_DTD_NODE: xmlNsType = 14;
pub const XML_HTML_DOCUMENT_NODE: xmlNsType = 13;
pub const XML_NOTATION_NODE: xmlNsType = 12;
pub const XML_DOCUMENT_FRAG_NODE: xmlNsType = 11;
pub const XML_DOCUMENT_TYPE_NODE: xmlNsType = 10;
pub const XML_DOCUMENT_NODE: xmlNsType = 9;
pub const XML_COMMENT_NODE: xmlNsType = 8;
pub const XML_PI_NODE: xmlNsType = 7;
pub const XML_ENTITY_NODE: xmlNsType = 6;
pub const XML_ENTITY_REF_NODE: xmlNsType = 5;
pub const XML_CDATA_SECTION_NODE: xmlNsType = 4;
pub const XML_TEXT_NODE: xmlNsType = 3;
pub const XML_ATTRIBUTE_NODE: xmlNsType = 2;
pub const XML_ELEMENT_NODE: xmlNsType = 1;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xmlDtd {
    pub _private: *mut ::core::ffi::c_void,
    pub type_0: xmlElementType,
    pub name: *const xmlChar,
    pub children: *mut _xmlNode,
    pub last: *mut _xmlNode,
    pub parent: *mut _xmlDoc,
    pub next: *mut _xmlNode,
    pub prev: *mut _xmlNode,
    pub doc: *mut _xmlDoc,
    pub notations: *mut ::core::ffi::c_void,
    pub elements: *mut ::core::ffi::c_void,
    pub attributes: *mut ::core::ffi::c_void,
    pub entities: *mut ::core::ffi::c_void,
    pub ExternalID: *const xmlChar,
    pub SystemID: *const xmlChar,
    pub pentities: *mut ::core::ffi::c_void,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xmlNode {
    pub _private: *mut ::core::ffi::c_void,
    pub type_0: xmlElementType,
    pub name: *const xmlChar,
    pub children: *mut _xmlNode,
    pub last: *mut _xmlNode,
    pub parent: *mut _xmlNode,
    pub next: *mut _xmlNode,
    pub prev: *mut _xmlNode,
    pub doc: *mut _xmlDoc,
    pub ns: *mut xmlNs,
    pub content: *mut xmlChar,
    pub properties: *mut _xmlAttr,
    pub nsDef: *mut xmlNs,
    pub psvi: *mut ::core::ffi::c_void,
    pub line: ::core::ffi::c_ushort,
    pub extra: ::core::ffi::c_ushort,
}
pub type xmlNs = _xmlNs;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xmlAttr {
    pub _private: *mut ::core::ffi::c_void,
    pub type_0: xmlElementType,
    pub name: *const xmlChar,
    pub children: *mut _xmlNode,
    pub last: *mut _xmlNode,
    pub parent: *mut _xmlNode,
    pub next: *mut _xmlAttr,
    pub prev: *mut _xmlAttr,
    pub doc: *mut _xmlDoc,
    pub ns: *mut xmlNs,
    pub atype: xmlAttributeType,
    pub psvi: *mut ::core::ffi::c_void,
}
pub type xmlAttributeType = ::core::ffi::c_uint;
pub const XML_ATTRIBUTE_NOTATION: xmlAttributeType = 10;
pub const XML_ATTRIBUTE_ENUMERATION: xmlAttributeType = 9;
pub const XML_ATTRIBUTE_NMTOKENS: xmlAttributeType = 8;
pub const XML_ATTRIBUTE_NMTOKEN: xmlAttributeType = 7;
pub const XML_ATTRIBUTE_ENTITIES: xmlAttributeType = 6;
pub const XML_ATTRIBUTE_ENTITY: xmlAttributeType = 5;
pub const XML_ATTRIBUTE_IDREFS: xmlAttributeType = 4;
pub const XML_ATTRIBUTE_IDREF: xmlAttributeType = 3;
pub const XML_ATTRIBUTE_ID: xmlAttributeType = 2;
pub const XML_ATTRIBUTE_CDATA: xmlAttributeType = 1;
pub type xmlAttrPtr = *mut xmlAttr;
pub type xmlAttr = _xmlAttr;
pub type xmlNodePtr = *mut xmlNode;
pub type xmlNode = _xmlNode;
pub type xmlDocPtr = *mut xmlDoc;
pub type xmlDoc = _xmlDoc;
pub type xmlDtd = _xmlDtd;
pub type xmlDtdPtr = *mut xmlDtd;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _encodeType {
    pub type_0: ::core::ffi::c_int,
    pub type_str: *mut ::core::ffi::c_char,
    pub ns: *mut ::core::ffi::c_char,
    pub clark_notation: *mut zend_string,
    pub sdl_type: sdlTypePtr,
    pub map: soapMappingPtr,
}
pub type soapMappingPtr = *mut _soapMapping;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _soapMapping {
    pub to_xml: zval,
    pub to_zval: zval,
}
pub type sdlTypePtr = *mut _sdlType;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _sdlType {
    pub kind: sdlTypeKind,
    pub nillable: ::core::ffi::c_char,
    pub name: *mut ::core::ffi::c_char,
    pub namens: *mut ::core::ffi::c_char,
    pub elements: *mut HashTable,
    pub attributes: *mut HashTable,
    pub restrictions: sdlRestrictionsPtr,
    pub encode: encodePtr,
    pub model: sdlContentModelPtr,
    pub def: *mut ::core::ffi::c_char,
    pub fixed: *mut ::core::ffi::c_char,
    pub ref_0: *mut ::core::ffi::c_char,
    pub form: sdlForm,
}
pub type sdlForm = _sdlForm;
pub type _sdlForm = ::core::ffi::c_uint;
pub const XSD_FORM_UNQUALIFIED: _sdlForm = 2;
pub const XSD_FORM_QUALIFIED: _sdlForm = 1;
pub const XSD_FORM_DEFAULT: _sdlForm = 0;
pub type sdlContentModelPtr = *mut _sdlContentModel;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _sdlContentModel {
    pub kind: sdlContentKind,
    pub min_occurs: ::core::ffi::c_int,
    pub max_occurs: ::core::ffi::c_int,
    pub u: C2RustUnnamed_15,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_15 {
    pub element: sdlTypePtr,
    pub group: sdlTypePtr,
    pub content: *mut HashTable,
    pub group_ref: *mut ::core::ffi::c_char,
}
pub type sdlContentKind = _sdlContentKind;
pub type _sdlContentKind = ::core::ffi::c_uint;
pub const XSD_CONTENT_ANY: _sdlContentKind = 6;
pub const XSD_CONTENT_GROUP: _sdlContentKind = 5;
pub const XSD_CONTENT_GROUP_REF: _sdlContentKind = 4;
pub const XSD_CONTENT_CHOICE: _sdlContentKind = 3;
pub const XSD_CONTENT_ALL: _sdlContentKind = 2;
pub const XSD_CONTENT_SEQUENCE: _sdlContentKind = 1;
pub const XSD_CONTENT_ELEMENT: _sdlContentKind = 0;
pub type encodePtr = *mut _encode;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _encode {
    pub details: encodeType,
    pub to_zval: Option<
        unsafe extern "C" fn(*mut zval, encodeTypePtr, xmlNodePtr) -> *mut zval,
    >,
    pub to_xml: Option<
        unsafe extern "C" fn(
            encodeTypePtr,
            *mut zval,
            ::core::ffi::c_int,
            xmlNodePtr,
        ) -> xmlNodePtr,
    >,
}
pub type encodeTypePtr = *mut _encodeType;
pub type encodeType = _encodeType;
pub type sdlRestrictionsPtr = *mut _sdlRestrictions;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _sdlRestrictions {
    pub enumeration: *mut HashTable,
    pub minExclusive: sdlRestrictionIntPtr,
    pub minInclusive: sdlRestrictionIntPtr,
    pub maxExclusive: sdlRestrictionIntPtr,
    pub maxInclusive: sdlRestrictionIntPtr,
    pub totalDigits: sdlRestrictionIntPtr,
    pub fractionDigits: sdlRestrictionIntPtr,
    pub length: sdlRestrictionIntPtr,
    pub minLength: sdlRestrictionIntPtr,
    pub maxLength: sdlRestrictionIntPtr,
    pub whiteSpace: sdlRestrictionCharPtr,
    pub pattern: sdlRestrictionCharPtr,
}
pub type sdlRestrictionCharPtr = *mut _sdlRestrictionChar;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _sdlRestrictionChar {
    pub value: *mut ::core::ffi::c_char,
    pub fixed: ::core::ffi::c_char,
}
pub type sdlRestrictionIntPtr = *mut _sdlRestrictionInt;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _sdlRestrictionInt {
    pub value: ::core::ffi::c_int,
    pub fixed: ::core::ffi::c_char,
}
pub type sdlTypeKind = _sdlTypeKind;
pub type _sdlTypeKind = ::core::ffi::c_uint;
pub const XSD_TYPEKIND_EXTENSION: _sdlTypeKind = 5;
pub const XSD_TYPEKIND_RESTRICTION: _sdlTypeKind = 4;
pub const XSD_TYPEKIND_COMPLEX: _sdlTypeKind = 3;
pub const XSD_TYPEKIND_UNION: _sdlTypeKind = 2;
pub const XSD_TYPEKIND_LIST: _sdlTypeKind = 1;
pub const XSD_TYPEKIND_SIMPLE: _sdlTypeKind = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _sdlParam {
    pub order: ::core::ffi::c_int,
    pub element: sdlTypePtr,
    pub encode: encodePtr,
    pub paramName: *mut ::core::ffi::c_char,
}
pub type sdlParamPtr = *mut _sdlParam;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _sdlFunction {
    pub functionName: *mut ::core::ffi::c_char,
    pub requestName: *mut ::core::ffi::c_char,
    pub responseName: *mut ::core::ffi::c_char,
    pub requestParameters: *mut HashTable,
    pub responseParameters: *mut HashTable,
    pub binding: *mut _sdlBinding,
    pub bindingAttributes: *mut ::core::ffi::c_void,
    pub faults: *mut HashTable,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _sdlBinding {
    pub name: *mut ::core::ffi::c_char,
    pub location: *mut ::core::ffi::c_char,
    pub bindingType: sdlBindingType,
    pub bindingAttributes: *mut ::core::ffi::c_void,
}
pub type sdlBindingType = _sdlBindingType;
pub type _sdlBindingType = ::core::ffi::c_uint;
pub const BINDING_HTTP: _sdlBindingType = 2;
pub const BINDING_SOAP: _sdlBindingType = 1;
pub type sdlFunctionPtr = *mut _sdlFunction;
pub type sdlEncodingStyle = _sdlEncodingStyle;
pub type _sdlEncodingStyle = ::core::ffi::c_uint;
pub const SOAP_DOCUMENT: _sdlEncodingStyle = 2;
pub const SOAP_RPC: _sdlEncodingStyle = 1;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _sdlSoapBindingFunction {
    pub soapAction: *mut ::core::ffi::c_char,
    pub style: sdlEncodingStyle,
    pub input: sdlSoapBindingFunctionBody,
    pub output: sdlSoapBindingFunctionBody,
}
pub type sdlSoapBindingFunctionBody = _sdlSoapBindingFunctionBody;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _sdlSoapBindingFunctionBody {
    pub ns: *mut ::core::ffi::c_char,
    pub use_0: sdlEncodingUse,
    pub encodingStyle: sdlRpcEncodingStyle,
    pub headers: *mut HashTable,
}
pub type sdlRpcEncodingStyle = _sdlRpcEncodingStyle;
pub type _sdlRpcEncodingStyle = ::core::ffi::c_uint;
pub const SOAP_ENCODING_1_2: _sdlRpcEncodingStyle = 2;
pub const SOAP_ENCODING_1_1: _sdlRpcEncodingStyle = 1;
pub const SOAP_ENCODING_DEFAULT: _sdlRpcEncodingStyle = 0;
pub type sdlEncodingUse = _sdlEncodingUse;
pub type _sdlEncodingUse = ::core::ffi::c_uint;
pub const SOAP_LITERAL: _sdlEncodingUse = 2;
pub const SOAP_ENCODED: _sdlEncodingUse = 1;
pub type sdlSoapBindingFunctionPtr = *mut _sdlSoapBindingFunction;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _sdlSoapBindingFunctionHeader {
    pub name: *mut ::core::ffi::c_char,
    pub ns: *mut ::core::ffi::c_char,
    pub use_0: sdlEncodingUse,
    pub encodingStyle: sdlRpcEncodingStyle,
    pub element: sdlTypePtr,
    pub encode: encodePtr,
    pub headerfaults: *mut HashTable,
}
pub type sdlSoapBindingFunctionHeaderPtr = *mut _sdlSoapBindingFunctionHeader;
pub const IS_UNDEF: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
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
    return gc_type_info >> GC_FLAGS_SHIFT
        & (GC_FLAGS_MASK >> GC_FLAGS_SHIFT) as uint32_t;
}
pub const GC_NOT_COLLECTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 4 as ::core::ffi::c_int;
pub const GC_IMMUTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 6 as ::core::ffi::c_int;
pub const GC_PERSISTENT: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 7 as ::core::ffi::c_int;
pub const GC_STRING: ::core::ffi::c_int = IS_STRING
    | GC_NOT_COLLECTABLE << GC_FLAGS_SHIFT;
pub const IS_TYPE_REFCOUNTED: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_int;
pub const IS_TYPE_COLLECTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_int;
pub const IS_ARRAY_EX: ::core::ffi::c_int = IS_ARRAY
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT
    | IS_TYPE_COLLECTABLE << Z_TYPE_FLAGS_SHIFT;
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
unsafe extern "C" fn zend_gc_delref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_sub(1);
    return (*p).refcount;
}
#[inline(always)]
unsafe extern "C" fn zval_delref_p(mut pz: *mut zval) -> uint32_t {
    return zend_gc_delref(&raw mut (*(*pz).value.counted).gc);
}
#[inline(always)]
unsafe extern "C" fn add_assoc_zval(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut value: *mut zval,
) {
    add_assoc_zval_ex(arg, key, strlen(key), value);
}
#[inline(always)]
unsafe extern "C" fn add_next_index_zval(
    mut arg: *mut zval,
    mut value: *mut zval,
) -> zend_result {
    return (if !zend_hash_next_index_insert(
            (*arg).value.arr as *mut HashTable,
            value as *mut zval,
        )
        .is_null()
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        FAILURE as ::core::ffi::c_int
    }) as zend_result;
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
    if (if 0 != 0 { fallible as ::core::ffi::c_int } else { 1 as ::core::ffi::c_int })
        != 0 && php_zend_type_core::ptr_is_absent(ret.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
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
unsafe extern "C" fn zend_string_release_ex(
    mut s: *mut zend_string,
    mut persistent: bool,
) {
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
pub const HASH_FLAG_PACKED: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 2 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_hash_get_current_data(mut ht: *const HashTable) -> *mut zval {
    return zend_hash_get_current_data_ex(ht, &raw const (*ht).nInternalPointer);
}
#[inline(always)]
unsafe extern "C" fn zend_hash_internal_pointer_reset(mut ht: *mut HashTable) {
    zend_hash_internal_pointer_reset_ex(ht, &raw mut (*ht).nInternalPointer);
}
#[inline(always)]
unsafe extern "C" fn zend_hash_num_elements(mut ht: *const HashTable) -> uint32_t {
    return (*ht).nNumOfElements;
}
#[inline(always)]
unsafe extern "C" fn zend_hash_find_ptr(
    mut ht: *const HashTable,
    mut key: *mut zend_string,
) -> *mut ::core::ffi::c_void {
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    zv = zend_hash_find(ht, key);
    if php_zend_type_core::ptr_is_present(zv.is_null()) { return (*zv).value.ptr } else { return NULL };
}
#[inline(always)]
unsafe extern "C" fn smart_str_falloc(
    mut str: *mut smart_str,
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> size_t {
    let mut current_block_11: u64;
    if php_zend_type_core::ptr_is_absent((*str).s.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        current_block_11 = 9439422952634714499;
    } else {
        len = len.wrapping_add((*(*str).s).len);
        if (len >= (*str).a) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            current_block_11 = 9439422952634714499;
        } else {
            current_block_11 = 11050875288958768710;
        }
    }
    match current_block_11 {
        9439422952634714499 => {
            if persistent {
                let mut success: bool = smart_str_frealloc(str, len, fallible);
                if (if 0 != 0 {
                    fallible as ::core::ffi::c_int
                } else {
                    1 as ::core::ffi::c_int
                }) != 0 && !success
                {
                    return -(1 as ::core::ffi::c_int) as size_t;
                }
            } else {
                let mut success_0: bool = smart_str_ferealloc(str, len, fallible);
                if (if 0 != 0 {
                    fallible as ::core::ffi::c_int
                } else {
                    1 as ::core::ffi::c_int
                }) != 0 && !success_0
                {
                    return -(1 as ::core::ffi::c_int) as size_t;
                }
            }
        }
        _ => {}
    }
    return len;
}
#[inline(always)]
unsafe extern "C" fn smart_str_alloc(
    mut str: *mut smart_str,
    mut len: size_t,
    mut persistent: bool,
) -> size_t {
    let mut result: size_t = smart_str_falloc(str, len, persistent, false_0 != 0);
    return result;
}
#[inline(always)]
unsafe extern "C" fn smart_str_free_ex(mut str: *mut smart_str, mut persistent: bool) {
    if php_zend_type_core::ptr_is_present((*str).s.is_null()) {
        zend_string_release_ex((*str).s as *mut zend_string, persistent);
        (*str).s = ::core::ptr::null_mut::<zend_string>();
    }
    (*str).a = 0 as size_t;
}
#[inline(always)]
unsafe extern "C" fn smart_str_free(mut str: *mut smart_str) {
    smart_str_free_ex(str, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn smart_str_0(mut str: *mut smart_str) {
    if php_zend_type_core::ptr_is_present((*str).s.is_null()) {
        *(&raw mut (*(*str).s).val as *mut ::core::ffi::c_char)
            .offset((*(*str).s).len as isize) = '\0' as i32 as ::core::ffi::c_char;
    }
}
#[inline(always)]
unsafe extern "C" fn smart_str_appendc_ex(
    mut dest: *mut smart_str,
    mut ch: ::core::ffi::c_char,
    mut persistent: bool,
) {
    let mut new_len: size_t = smart_str_alloc(dest, 1 as size_t, persistent);
    *(&raw mut (*(*dest).s).val as *mut ::core::ffi::c_char)
        .offset(new_len.wrapping_sub(1 as size_t) as isize) = ch;
    (*(*dest).s).len = new_len;
}
#[inline(always)]
unsafe extern "C" fn smart_str_fappendl_ex(
    mut dest: *mut smart_str,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> bool {
    let mut new_len: size_t = smart_str_falloc(dest, len, persistent, fallible);
    if (if 0 != 0 { fallible as ::core::ffi::c_int } else { 1 as ::core::ffi::c_int })
        != 0 && new_len == -(1 as ::core::ffi::c_int) as size_t
    {
        return false_0 != 0;
    }
    memcpy(
        (&raw mut (*(*dest).s).val as *mut ::core::ffi::c_char)
            .offset((*(*dest).s).len as isize) as *mut ::core::ffi::c_void,
        str as *const ::core::ffi::c_void,
        len,
    );
    (*(*dest).s).len = new_len;
    return true_0 != 0;
}
#[inline(always)]
unsafe extern "C" fn smart_str_appendl_ex(
    mut dest: *mut smart_str,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut persistent: bool,
) {
    smart_str_fappendl_ex(dest, str, len, persistent, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn smart_str_appends(
    mut dest: *mut smart_str,
    mut src: *const ::core::ffi::c_char,
) {
    smart_str_appendl_ex(dest, src, strlen(src), false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn smart_str_appendc(
    mut dest: *mut smart_str,
    mut ch: ::core::ffi::c_char,
) {
    smart_str_appendc_ex(dest, ch, false_0 != 0);
}
pub const XML_XML_NAMESPACE: *const xmlChar = b"http://www.w3.org/XML/1998/namespace\0"
    as *const u8 as *const ::core::ffi::c_char as *const xmlChar;
pub const SOAP_1_1: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const SOAP_1_2: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const SOAP_1_1_ENV_NAMESPACE: [::core::ffi::c_char; 42] = unsafe {
    ::core::mem::transmute::<
        [u8; 42],
        [::core::ffi::c_char; 42],
    >(*b"http://schemas.xmlsoap.org/soap/envelope/\0")
};
pub const SOAP_1_2_ENV_NAMESPACE: [::core::ffi::c_char; 40] = unsafe {
    ::core::mem::transmute::<
        [u8; 40],
        [::core::ffi::c_char; 40],
    >(*b"http://www.w3.org/2003/05/soap-envelope\0")
};
pub const SOAP_1_1_ENC_NAMESPACE: [::core::ffi::c_char; 42] = unsafe {
    ::core::mem::transmute::<
        [u8; 42],
        [::core::ffi::c_char; 42],
    >(*b"http://schemas.xmlsoap.org/soap/encoding/\0")
};
pub const RPC_SOAP12_NAMESPACE: [::core::ffi::c_char; 35] = unsafe {
    ::core::mem::transmute::<
        [u8; 35],
        [::core::ffi::c_char; 35],
    >(*b"http://www.w3.org/2003/05/soap-rpc\0")
};
unsafe extern "C" fn master_to_zval_with_doc_cleanup(
    mut ret: *mut zval,
    mut encode: encodePtr,
    mut data: xmlNodePtr,
    mut doc: xmlDocPtr,
) {
    let mut bailout: bool = false_0 != 0;
    (*ret).u1.type_info = IS_UNDEF as uint32_t;
    let mut __orig_bailout: *mut sigjmp_buf = executor_globals.bailout;
    let __orig_bailout_ptr = &raw mut __orig_bailout;
    let mut __bailout: sigjmp_buf = [__jmp_buf_tag {
        __jmpbuf: [0; 8],
        __mask_was_saved: 0,
        __saved_mask: __sigset_t { __val: [0; 16] },
    }; 1];
    executor_globals.bailout = &raw mut __bailout;
    if __sigsetjmp(&raw mut __bailout as *mut __jmp_buf_tag, 0 as ::core::ffi::c_int)
        == 0 as ::core::ffi::c_int
    {
        master_to_zval(ret, encode, data);
    } else {
        executor_globals.bailout = ::core::ptr::read_volatile(__orig_bailout_ptr);
        bailout = true_0 != 0;
    }
    executor_globals.bailout = ::core::ptr::read_volatile(__orig_bailout_ptr);
    if bailout {
        if !(zval_get_type(ret) as ::core::ffi::c_int == IS_UNDEF) {
            zval_ptr_dtor(ret as *mut zval);
        }
        xmlFreeDoc(doc);
        _zend_bailout(
            b"/home/hatch/workspace/php-src/ext/soap/php_packet_soap.c\0" as *const u8
                as *const ::core::ffi::c_char,
            39 as uint32_t,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn parse_packet_soap(
    mut this_ptr: *mut zval,
    mut buffer: *mut ::core::ffi::c_char,
    mut buffer_size: ::core::ffi::c_int,
    mut fn_0: sdlFunctionPtr,
    mut fn_name: *mut ::core::ffi::c_char,
    mut return_value: *mut zval,
    mut soap_headers: *mut zval,
) -> bool {
    let mut envelope_ns: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut response: xmlDocPtr = ::core::ptr::null_mut::<xmlDoc>();
    let mut trav: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut env: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut head: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut body: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut resp: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut cur: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut fault: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
    let mut attr: xmlAttrPtr = ::core::ptr::null_mut::<xmlAttr>();
    let mut param_count: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut soap_version: ::core::ffi::c_int = SOAP_1_1;
    let mut hdrs: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    (*return_value).u1.type_info = IS_NULL as uint32_t;
    if buffer_size == 0 as ::core::ffi::c_int {
        return true_0 != 0;
    }
    response = soap_xmlParseMemory(
        buffer as *const ::core::ffi::c_void,
        buffer_size as size_t,
    );
    if php_zend_type_core::ptr_is_absent(response.is_null()) {
        add_soap_fault(
            this_ptr,
            b"Client\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            b"looks like we got no XML document\0" as *const u8
                as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            ::core::ptr::null_mut::<::core::ffi::c_char>(),
            ::core::ptr::null_mut::<zval>(),
            soap_lang_en,
        );
        return false_0 != 0;
    }
    if !xmlGetIntSubset(response as *const xmlDoc).is_null() {
        add_soap_fault(
            this_ptr,
            b"Client\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            b"DTD are not supported by SOAP\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            ::core::ptr::null_mut::<::core::ffi::c_char>(),
            ::core::ptr::null_mut::<zval>(),
            soap_lang_en,
        );
        xmlFreeDoc(response);
        return false_0 != 0;
    }
    env = ::core::ptr::null_mut::<xmlNode>();
    trav = (*response).children as xmlNodePtr;
    while php_zend_type_core::ptr_is_present(trav.is_null()) {
        if (*trav).type_0 as ::core::ffi::c_uint
            == XML_ELEMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            if php_zend_type_core::ptr_is_absent(env.is_null())
                && node_is_equal_ex(
                    trav,
                    b"Envelope\0" as *const u8 as *const ::core::ffi::c_char,
                    SOAP_1_1_ENV_NAMESPACE.as_ptr(),
                ) != 0
            {
                env = trav;
                envelope_ns = SOAP_1_1_ENV_NAMESPACE.as_ptr()
                    as *mut ::core::ffi::c_char;
                soap_version = SOAP_1_1;
            } else if php_zend_type_core::ptr_is_absent(env.is_null())
                && node_is_equal_ex(
                    trav,
                    b"Envelope\0" as *const u8 as *const ::core::ffi::c_char,
                    SOAP_1_2_ENV_NAMESPACE.as_ptr(),
                ) != 0
            {
                env = trav;
                envelope_ns = SOAP_1_2_ENV_NAMESPACE.as_ptr()
                    as *mut ::core::ffi::c_char;
                soap_version = SOAP_1_2;
            } else {
                add_soap_fault(
                    this_ptr,
                    b"VersionMismatch\0" as *const u8 as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char,
                    b"Wrong Version\0" as *const u8 as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char,
                    ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    ::core::ptr::null_mut::<zval>(),
                    soap_lang_en,
                );
                xmlFreeDoc(response);
                return false_0 != 0;
            }
        }
        trav = (*trav).next as xmlNodePtr;
    }
    if php_zend_type_core::ptr_is_absent(env.is_null()) {
        add_soap_fault(
            this_ptr,
            b"Client\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            b"looks like we got XML without \"Envelope\" element\0" as *const u8
                as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            ::core::ptr::null_mut::<::core::ffi::c_char>(),
            ::core::ptr::null_mut::<zval>(),
            soap_lang_en,
        );
        xmlFreeDoc(response);
        return false_0 != 0;
    }
    attr = (*env).properties as xmlAttrPtr;
    while php_zend_type_core::ptr_is_present(attr.is_null()) {
        if php_zend_type_core::ptr_is_absent((*attr).ns.is_null()) {
            add_soap_fault(
                this_ptr,
                b"Client\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                b"A SOAP Envelope element cannot have non Namespace qualified attributes\0"
                    as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
                ::core::ptr::null_mut::<zval>(),
                soap_lang_en,
            );
            xmlFreeDoc(response);
            return false_0 != 0;
        } else if attr_is_equal_ex(
            attr,
            b"encodingStyle\0" as *const u8 as *const ::core::ffi::c_char,
            SOAP_1_2_ENV_NAMESPACE.as_ptr(),
        ) != 0
        {
            if soap_version == SOAP_1_2 {
                add_soap_fault(
                    this_ptr,
                    b"Client\0" as *const u8 as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char,
                    b"encodingStyle cannot be specified on the Envelope\0" as *const u8
                        as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                    ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    ::core::ptr::null_mut::<zval>(),
                    soap_lang_en,
                );
                xmlFreeDoc(response);
                return false_0 != 0;
            } else if strcmp(
                (*(*attr).children).content as *mut ::core::ffi::c_char,
                SOAP_1_1_ENC_NAMESPACE.as_ptr(),
            ) != 0 as ::core::ffi::c_int
            {
                add_soap_fault(
                    this_ptr,
                    b"Client\0" as *const u8 as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char,
                    b"Unknown data encoding style\0" as *const u8
                        as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                    ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    ::core::ptr::null_mut::<zval>(),
                    soap_lang_en,
                );
                xmlFreeDoc(response);
                return false_0 != 0;
            }
        }
        attr = (*attr).next as xmlAttrPtr;
    }
    head = ::core::ptr::null_mut::<xmlNode>();
    trav = (*env).children as xmlNodePtr;
    while php_zend_type_core::ptr_is_present(trav.is_null())
        && (*trav).type_0 as ::core::ffi::c_uint
            != XML_ELEMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        trav = (*trav).next as xmlNodePtr;
    }
    if php_zend_type_core::ptr_is_present(trav.is_null())
        && node_is_equal_ex(
            trav,
            b"Header\0" as *const u8 as *const ::core::ffi::c_char,
            envelope_ns,
        ) != 0
    {
        head = trav;
        trav = (*trav).next as xmlNodePtr;
    }
    body = ::core::ptr::null_mut::<xmlNode>();
    while php_zend_type_core::ptr_is_present(trav.is_null())
        && (*trav).type_0 as ::core::ffi::c_uint
            != XML_ELEMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        trav = (*trav).next as xmlNodePtr;
    }
    if php_zend_type_core::ptr_is_present(trav.is_null())
        && node_is_equal_ex(
            trav,
            b"Body\0" as *const u8 as *const ::core::ffi::c_char,
            envelope_ns,
        ) != 0
    {
        body = trav;
        trav = (*trav).next as xmlNodePtr;
    }
    while php_zend_type_core::ptr_is_present(trav.is_null())
        && (*trav).type_0 as ::core::ffi::c_uint
            != XML_ELEMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        trav = (*trav).next as xmlNodePtr;
    }
    if php_zend_type_core::ptr_is_absent(body.is_null()) {
        add_soap_fault(
            this_ptr,
            b"Client\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            b"Body must be present in a SOAP envelope\0" as *const u8
                as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            ::core::ptr::null_mut::<::core::ffi::c_char>(),
            ::core::ptr::null_mut::<zval>(),
            soap_lang_en,
        );
        xmlFreeDoc(response);
        return false_0 != 0;
    }
    attr = (*body).properties as xmlAttrPtr;
    while php_zend_type_core::ptr_is_present(attr.is_null()) {
        if php_zend_type_core::ptr_is_absent((*attr).ns.is_null()) {
            if soap_version == SOAP_1_2 {
                add_soap_fault(
                    this_ptr,
                    b"Client\0" as *const u8 as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char,
                    b"A SOAP Body element cannot have non Namespace qualified attributes\0"
                        as *const u8 as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char,
                    ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    ::core::ptr::null_mut::<zval>(),
                    soap_lang_en,
                );
                xmlFreeDoc(response);
                return false_0 != 0;
            }
        } else if attr_is_equal_ex(
            attr,
            b"encodingStyle\0" as *const u8 as *const ::core::ffi::c_char,
            SOAP_1_2_ENV_NAMESPACE.as_ptr(),
        ) != 0
        {
            if soap_version == SOAP_1_2 {
                add_soap_fault(
                    this_ptr,
                    b"Client\0" as *const u8 as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char,
                    b"encodingStyle cannot be specified on the Body\0" as *const u8
                        as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                    ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    ::core::ptr::null_mut::<zval>(),
                    soap_lang_en,
                );
                xmlFreeDoc(response);
                return false_0 != 0;
            } else if strcmp(
                (*(*attr).children).content as *mut ::core::ffi::c_char,
                SOAP_1_1_ENC_NAMESPACE.as_ptr(),
            ) != 0 as ::core::ffi::c_int
            {
                add_soap_fault(
                    this_ptr,
                    b"Client\0" as *const u8 as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char,
                    b"Unknown data encoding style\0" as *const u8
                        as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                    ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    ::core::ptr::null_mut::<zval>(),
                    soap_lang_en,
                );
                xmlFreeDoc(response);
                return false_0 != 0;
            }
        }
        attr = (*attr).next as xmlAttrPtr;
    }
    if php_zend_type_core::ptr_is_present(trav.is_null()) && soap_version == SOAP_1_2 {
        add_soap_fault(
            this_ptr,
            b"Client\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            b"A SOAP 1.2 envelope can contain only Header and Body\0" as *const u8
                as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            ::core::ptr::null_mut::<::core::ffi::c_char>(),
            ::core::ptr::null_mut::<zval>(),
            soap_lang_en,
        );
        xmlFreeDoc(response);
        return false_0 != 0;
    }
    if php_zend_type_core::ptr_is_present(head.is_null()) {
        attr = (*head).properties as xmlAttrPtr;
        while php_zend_type_core::ptr_is_present(attr.is_null()) {
            if php_zend_type_core::ptr_is_absent((*attr).ns.is_null()) {
                add_soap_fault(
                    this_ptr,
                    b"Client\0" as *const u8 as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char,
                    b"A SOAP Header element cannot have non Namespace qualified attributes\0"
                        as *const u8 as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char,
                    ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    ::core::ptr::null_mut::<zval>(),
                    soap_lang_en,
                );
                xmlFreeDoc(response);
                return false_0 != 0;
            } else if attr_is_equal_ex(
                attr,
                b"encodingStyle\0" as *const u8 as *const ::core::ffi::c_char,
                SOAP_1_2_ENV_NAMESPACE.as_ptr(),
            ) != 0
            {
                if soap_version == SOAP_1_2 {
                    add_soap_fault(
                        this_ptr,
                        b"Client\0" as *const u8 as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        b"encodingStyle cannot be specified on the Header\0" as *const u8
                            as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                        ::core::ptr::null_mut::<zval>(),
                        soap_lang_en,
                    );
                    xmlFreeDoc(response);
                    return false_0 != 0;
                } else if strcmp(
                    (*(*attr).children).content as *mut ::core::ffi::c_char,
                    SOAP_1_1_ENC_NAMESPACE.as_ptr(),
                ) != 0 as ::core::ffi::c_int
                {
                    add_soap_fault(
                        this_ptr,
                        b"Client\0" as *const u8 as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        b"Unknown data encoding style\0" as *const u8
                            as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                        ::core::ptr::null_mut::<zval>(),
                        soap_lang_en,
                    );
                    xmlFreeDoc(response);
                    return false_0 != 0;
                }
            }
            attr = (*attr).next as xmlAttrPtr;
        }
    }
    fault = get_node_ex(
        (*body).children as xmlNodePtr,
        b"Fault\0" as *const u8 as *const ::core::ffi::c_char,
        envelope_ns,
    );
    if php_zend_type_core::ptr_is_present(fault.is_null()) {
        let mut faultcode: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        let mut lang: *mut zend_string = zend_empty_string as *mut zend_string;
        let mut faultstring: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        let mut faultactor: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        let mut details: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        let mut tmp: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
        details.u1.type_info = IS_UNDEF as uint32_t;
        if soap_version == SOAP_1_1 {
            tmp = get_node_ex(
                (*fault).children as xmlNodePtr,
                b"faultcode\0" as *const u8 as *const ::core::ffi::c_char,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            if php_zend_type_core::ptr_is_present(tmp.is_null()) && php_zend_type_core::ptr_is_present((*tmp).children.is_null()) {
                faultcode = (*(*tmp).children).content as *mut ::core::ffi::c_char;
            }
            tmp = get_node_ex(
                (*fault).children as xmlNodePtr,
                b"faultstring\0" as *const u8 as *const ::core::ffi::c_char,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            if php_zend_type_core::ptr_is_present(tmp.is_null()) && php_zend_type_core::ptr_is_present((*tmp).children.is_null()) {
                let mut zv: zval = _zval_struct {
                    value: _zend_value { lval: 0 },
                    u1: C2RustUnnamed_0 { type_info: 0 },
                    u2: C2RustUnnamed { next: 0 },
                };
                master_to_zval_with_doc_cleanup(
                    &raw mut zv,
                    get_conversion(IS_STRING),
                    tmp,
                    response,
                );
                if zval_get_type(&raw mut zv) as ::core::ffi::c_int != IS_STRING {
                    _convert_to_string(&raw mut zv);
                }
                faultstring = zv.value.str_0 as *mut zend_string;
            }
            tmp = get_node_ex(
                (*fault).children as xmlNodePtr,
                b"faultactor\0" as *const u8 as *const ::core::ffi::c_char,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            if php_zend_type_core::ptr_is_present(tmp.is_null()) && php_zend_type_core::ptr_is_present((*tmp).children.is_null()) {
                let mut zv_0: zval = _zval_struct {
                    value: _zend_value { lval: 0 },
                    u1: C2RustUnnamed_0 { type_info: 0 },
                    u2: C2RustUnnamed { next: 0 },
                };
                master_to_zval_with_doc_cleanup(
                    &raw mut zv_0,
                    get_conversion(IS_STRING),
                    tmp,
                    response,
                );
                if zval_get_type(&raw mut zv_0) as ::core::ffi::c_int != IS_STRING {
                    _convert_to_string(&raw mut zv_0);
                }
                faultactor = zv_0.value.str_0 as *mut zend_string;
            }
            tmp = get_node_ex(
                (*fault).children as xmlNodePtr,
                b"detail\0" as *const u8 as *const ::core::ffi::c_char,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            if php_zend_type_core::ptr_is_present(tmp.is_null()) {
                master_to_zval_with_doc_cleanup(
                    &raw mut details,
                    ::core::ptr::null_mut::<_encode>(),
                    tmp,
                    response,
                );
            }
        } else {
            tmp = get_node_ex(
                (*fault).children as xmlNodePtr,
                b"Code\0" as *const u8 as *const ::core::ffi::c_char,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            if php_zend_type_core::ptr_is_present(tmp.is_null()) && php_zend_type_core::ptr_is_present((*tmp).children.is_null()) {
                tmp = get_node_ex(
                    (*tmp).children as xmlNodePtr,
                    b"Value\0" as *const u8 as *const ::core::ffi::c_char,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                if php_zend_type_core::ptr_is_present(tmp.is_null()) && php_zend_type_core::ptr_is_present((*tmp).children.is_null()) {
                    faultcode = (*(*tmp).children).content as *mut ::core::ffi::c_char;
                }
            }
            tmp = get_node_ex(
                (*fault).children as xmlNodePtr,
                b"Reason\0" as *const u8 as *const ::core::ffi::c_char,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            if php_zend_type_core::ptr_is_present(tmp.is_null()) && php_zend_type_core::ptr_is_present((*tmp).children.is_null()) {
                tmp = get_node_ex(
                    (*tmp).children as xmlNodePtr,
                    b"Text\0" as *const u8 as *const ::core::ffi::c_char,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                if php_zend_type_core::ptr_is_present(tmp.is_null()) && php_zend_type_core::ptr_is_present((*tmp).children.is_null()) {
                    let mut zv_1: zval = _zval_struct {
                        value: _zend_value { lval: 0 },
                        u1: C2RustUnnamed_0 { type_info: 0 },
                        u2: C2RustUnnamed { next: 0 },
                    };
                    master_to_zval_with_doc_cleanup(
                        &raw mut zv_1,
                        get_conversion(IS_STRING),
                        tmp,
                        response,
                    );
                    if zval_get_type(&raw mut zv_1) as ::core::ffi::c_int != IS_STRING {
                        _convert_to_string(&raw mut zv_1);
                    }
                    faultstring = zv_1.value.str_0 as *mut zend_string;
                    let mut lang_attr: xmlAttrPtr = get_attribute_ex(
                        (*tmp).properties as xmlAttrPtr,
                        b"lang\0" as *const u8 as *const ::core::ffi::c_char,
                        XML_XML_NAMESPACE as *const ::core::ffi::c_char,
                    );
                    if php_zend_type_core::ptr_is_present(lang_attr.is_null()) && php_zend_type_core::ptr_is_present((*lang_attr).children.is_null()) {
                        let mut lang_str: *const ::core::ffi::c_char = (*(*lang_attr)
                            .children)
                            .content as *const ::core::ffi::c_char;
                        lang = zend_string_init(lang_str, strlen(lang_str), false_0 != 0)
                            as *mut zend_string;
                    }
                }
            }
            tmp = get_node_ex(
                (*fault).children as xmlNodePtr,
                b"Detail\0" as *const u8 as *const ::core::ffi::c_char,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            if php_zend_type_core::ptr_is_present(tmp.is_null()) {
                master_to_zval_with_doc_cleanup(
                    &raw mut details,
                    ::core::ptr::null_mut::<_encode>(),
                    tmp,
                    response,
                );
            }
        }
        add_soap_fault(
            this_ptr,
            faultcode,
            if php_zend_type_core::ptr_is_present(faultstring.is_null()) {
                &raw mut (*faultstring).val as *mut ::core::ffi::c_char
            } else {
                ::core::ptr::null_mut::<::core::ffi::c_char>()
            },
            if php_zend_type_core::ptr_is_present(faultactor.is_null()) {
                &raw mut (*faultactor).val as *mut ::core::ffi::c_char
            } else {
                ::core::ptr::null_mut::<::core::ffi::c_char>()
            },
            &raw mut details,
            lang,
        );
        if php_zend_type_core::ptr_is_present(faultstring.is_null()) {
            zend_string_release_ex(
                faultstring as *mut zend_string,
                0 as ::core::ffi::c_int != 0,
            );
        }
        if php_zend_type_core::ptr_is_present(faultactor.is_null()) {
            zend_string_release_ex(
                faultactor as *mut zend_string,
                0 as ::core::ffi::c_int != 0,
            );
        }
        zend_string_release_ex(lang as *mut zend_string, false_0 != 0);
        if php_zend_type_core::value_is_nonzero(details.u1.v.type_flags as ::core::ffi::c_int) {
            zval_delref_p(&raw mut details);
        }
        xmlFreeDoc(response);
        return false_0 != 0;
    }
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
    resp = (*body).children as xmlNodePtr;
    while php_zend_type_core::ptr_is_present(resp.is_null())
        && (*resp).type_0 as ::core::ffi::c_uint
            != XML_ELEMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        resp = (*resp).next as xmlNodePtr;
    }
    if php_zend_type_core::ptr_is_present(resp.is_null()) {
        if php_zend_type_core::ptr_is_present(fn_0.is_null()) && php_zend_type_core::ptr_is_present((*fn_0).binding.is_null())
            && (*(*fn_0).binding).bindingType as ::core::ffi::c_uint
                == BINDING_SOAP as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            let mut param: sdlParamPtr = ::core::ptr::null_mut::<_sdlParam>();
            let mut val: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
            let mut name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                ::core::ffi::c_char,
            >();
            let mut ns: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                ::core::ffi::c_char,
            >();
            let mut tmp_0: zval = _zval_struct {
                value: _zend_value { lval: 0 },
                u1: C2RustUnnamed_0 { type_info: 0 },
                u2: C2RustUnnamed { next: 0 },
            };
            let mut fnb: sdlSoapBindingFunctionPtr = (*fn_0).bindingAttributes
                as sdlSoapBindingFunctionPtr;
            let mut res_count: ::core::ffi::c_int = 0;
            hdrs = (*fnb).output.headers;
            if php_zend_type_core::ptr_is_present((*fn_0).responseParameters.is_null()) {
                res_count = zend_hash_num_elements((*fn_0).responseParameters)
                    as ::core::ffi::c_int;
                let mut __ht: *const HashTable = (*fn_0).responseParameters;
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
                while php_zend_type_core::value_is_positive(_count) {
                    if !((zval_get_type(_z) as ::core::ffi::c_int
                        == 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                        as ::core::ffi::c_long != 0)
                    {
                        param = (*_z).value.ptr as sdlParamPtr;
                        if (*fnb).style as ::core::ffi::c_uint
                            == SOAP_DOCUMENT as ::core::ffi::c_int as ::core::ffi::c_uint
                        {
                            if php_zend_type_core::ptr_is_present((*param).element.is_null()) {
                                name = (*(*param).element).name;
                                ns = (*(*param).element).namens;
                            } else {
                                name = (*param).paramName;
                            }
                        } else {
                            name = (*fn_0).responseName;
                        }
                        cur = get_node_ex(resp, name, ns);
                        if php_zend_type_core::ptr_is_absent(cur.is_null()) {
                            cur = get_node_ex(
                                resp,
                                name,
                                ::core::ptr::null::<::core::ffi::c_char>(),
                            );
                        }
                        if php_zend_type_core::ptr_is_absent(cur.is_null())
                            && (*fnb).style as ::core::ffi::c_uint
                                == SOAP_RPC as ::core::ffi::c_int as ::core::ffi::c_uint
                        {
                            cur = resp;
                        }
                        if php_zend_type_core::ptr_is_present(cur.is_null()) {
                            if (*fnb).style as ::core::ffi::c_uint
                                == SOAP_DOCUMENT as ::core::ffi::c_int
                                    as ::core::ffi::c_uint
                            {
                                val = cur;
                            } else {
                                val = get_node_ex(
                                    (*cur).children as xmlNodePtr,
                                    (*param).paramName,
                                    ::core::ptr::null::<::core::ffi::c_char>(),
                                );
                                if res_count == 1 as ::core::ffi::c_int {
                                    if php_zend_type_core::ptr_is_absent(val.is_null()) {
                                        val = get_node_ex(
                                            (*cur).children as xmlNodePtr,
                                            b"return\0" as *const u8 as *const ::core::ffi::c_char,
                                            ::core::ptr::null::<::core::ffi::c_char>(),
                                        );
                                    }
                                    if php_zend_type_core::ptr_is_absent(val.is_null()) {
                                        val = get_node_ex(
                                            (*cur).children as xmlNodePtr,
                                            b"result\0" as *const u8 as *const ::core::ffi::c_char,
                                            ::core::ptr::null::<::core::ffi::c_char>(),
                                        );
                                    }
                                    if php_zend_type_core::ptr_is_absent(val.is_null()) && php_zend_type_core::ptr_is_present((*cur).children.is_null())
                                        && (*(*cur).children).next.is_null()
                                    {
                                        val = (*cur).children as xmlNodePtr;
                                    }
                                }
                            }
                        }
                        if php_zend_type_core::ptr_is_absent(val.is_null()) {
                            tmp_0.u1.type_info = IS_NULL as uint32_t;
                        } else if php_zend_type_core::ptr_is_present(param.is_null()) {
                            master_to_zval_with_doc_cleanup(
                                &raw mut tmp_0,
                                (*param).encode,
                                val,
                                response,
                            );
                        } else {
                            master_to_zval_with_doc_cleanup(
                                &raw mut tmp_0,
                                ::core::ptr::null_mut::<_encode>(),
                                val,
                                response,
                            );
                        }
                        add_assoc_zval(return_value, (*param).paramName, &raw mut tmp_0);
                        param_count += 1;
                    }
                    _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize)
                        as *mut zval;
                    _count = _count.wrapping_sub(1);
                }
            }
        } else {
            let mut val_0: xmlNodePtr = ::core::ptr::null_mut::<xmlNode>();
            val_0 = (*resp).children as xmlNodePtr;
            while php_zend_type_core::ptr_is_present(val_0.is_null()) {
                while php_zend_type_core::ptr_is_present(val_0.is_null())
                    && (*val_0).type_0 as ::core::ffi::c_uint
                        != XML_ELEMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
                {
                    val_0 = (*val_0).next as xmlNodePtr;
                }
                if php_zend_type_core::ptr_is_present(val_0.is_null()) {
                    if node_is_equal_ex(
                        val_0,
                        b"result\0" as *const u8 as *const ::core::ffi::c_char,
                        RPC_SOAP12_NAMESPACE.as_ptr(),
                    ) == 0
                    {
                        let mut tmp_1: zval = _zval_struct {
                            value: _zend_value { lval: 0 },
                            u1: C2RustUnnamed_0 { type_info: 0 },
                            u2: C2RustUnnamed { next: 0 },
                        };
                        let mut arr: *mut zval = ::core::ptr::null_mut::<zval>();
                        master_to_zval_with_doc_cleanup(
                            &raw mut tmp_1,
                            ::core::ptr::null_mut::<_encode>(),
                            val_0,
                            response,
                        );
                        if php_zend_type_core::ptr_is_present((*val_0).name.is_null()) {
                            arr = zend_hash_str_find(
                                (*return_value).value.arr,
                                (*val_0).name as *mut ::core::ffi::c_char,
                                strlen((*val_0).name as *mut ::core::ffi::c_char),
                            ) as *mut zval;
                            if php_zend_type_core::ptr_is_present(arr.is_null()) {
                                add_next_index_zval(arr, &raw mut tmp_1);
                            } else if php_zend_type_core::ptr_is_present((*val_0).next.is_null())
                                && !get_node_ex(
                                        (*val_0).next as xmlNodePtr,
                                        (*val_0).name as *mut ::core::ffi::c_char,
                                        ::core::ptr::null::<::core::ffi::c_char>(),
                                    )
                                    .is_null()
                            {
                                let mut arr_0: zval = _zval_struct {
                                    value: _zend_value { lval: 0 },
                                    u1: C2RustUnnamed_0 { type_info: 0 },
                                    u2: C2RustUnnamed { next: 0 },
                                };
                                let mut __arr_0: *mut zend_array = if 0 != 0 {
                                    if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                                        _zend_new_array_0() as *mut zend_array
                                    } else {
                                        _zend_new_array(0 as uint32_t) as *mut zend_array
                                    }
                                } else {
                                    _zend_new_array(0 as uint32_t) as *mut zend_array
                                };
                                let mut __z_0: *mut zval = &raw mut arr_0;
                                (*__z_0).value.arr = __arr_0 as *mut zend_array;
                                (*__z_0).u1.type_info = IS_ARRAY_EX as uint32_t;
                                add_next_index_zval(&raw mut arr_0, &raw mut tmp_1);
                                add_assoc_zval(
                                    return_value,
                                    (*val_0).name as *mut ::core::ffi::c_char,
                                    &raw mut arr_0,
                                );
                            } else {
                                add_assoc_zval(
                                    return_value,
                                    (*val_0).name as *mut ::core::ffi::c_char,
                                    &raw mut tmp_1,
                                );
                            }
                        } else {
                            add_next_index_zval(return_value, &raw mut tmp_1);
                        }
                        param_count += 1;
                    }
                    val_0 = (*val_0).next as xmlNodePtr;
                }
            }
        }
    }
    if zval_get_type(return_value) as ::core::ffi::c_int == IS_ARRAY {
        if param_count == 0 as ::core::ffi::c_int {
            zend_array_destroy((*return_value).value.arr as *mut HashTable);
            (*return_value).u1.type_info = IS_NULL as uint32_t;
        } else if param_count == 1 as ::core::ffi::c_int {
            let mut tmp_2: *mut zval = ::core::ptr::null_mut::<zval>();
            zend_hash_internal_pointer_reset(
                (*return_value).value.arr as *mut HashTable,
            );
            tmp_2 = zend_hash_get_current_data((*return_value).value.arr) as *mut zval;
            if !((*return_value).u1.v.type_flags as ::core::ffi::c_int
                != 0 as ::core::ffi::c_int)
            {
                let mut _z1: *mut zval = return_value;
                let mut _z2: *const zval = tmp_2;
                let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
                let mut _t: uint32_t = (*_z2).u1.type_info;
                (*_z1).value.counted = _gc;
                (*_z1).u1.type_info = _t;
                if php_zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
                    zend_gc_addref(&raw mut (*_gc).gc);
                }
            } else {
                let mut garbage: *mut zend_refcounted = (*return_value).value.counted;
                let mut _z1_0: *mut zval = return_value;
                let mut _z2_0: *const zval = tmp_2;
                let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
                let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
                (*_z1_0).value.counted = _gc_0;
                (*_z1_0).u1.type_info = _t_0;
                if php_zend_type_core::flags_any_set(_t_0, Z_TYPE_FLAGS_MASK as uint32_t) {
                    zend_gc_addref(&raw mut (*_gc_0).gc);
                }
                rc_dtor_func(garbage);
            }
        }
    }
    if php_zend_type_core::ptr_is_present(soap_headers.is_null()) && php_zend_type_core::ptr_is_present(head.is_null()) {
        trav = (*head).children as xmlNodePtr;
        while php_zend_type_core::ptr_is_present(trav.is_null()) {
            if (*trav).type_0 as ::core::ffi::c_uint
                == XML_ELEMENT_NODE as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                let mut enc: encodePtr = ::core::ptr::null_mut::<_encode>();
                let mut val_1: zval = _zval_struct {
                    value: _zend_value { lval: 0 },
                    u1: C2RustUnnamed_0 { type_info: 0 },
                    u2: C2RustUnnamed { next: 0 },
                };
                if php_zend_type_core::ptr_is_present(hdrs.is_null()) {
                    let mut key: smart_str = smart_str {
                        s: ::core::ptr::null_mut::<zend_string>(),
                        a: 0,
                    };
                    let mut hdr: sdlSoapBindingFunctionHeaderPtr = ::core::ptr::null_mut::<
                        _sdlSoapBindingFunctionHeader,
                    >();
                    if php_zend_type_core::ptr_is_present((*trav).ns.is_null()) {
                        smart_str_appends(
                            &raw mut key,
                            (*(*trav).ns).href as *mut ::core::ffi::c_char,
                        );
                        smart_str_appendc(
                            &raw mut key,
                            ':' as i32 as ::core::ffi::c_char,
                        );
                    }
                    smart_str_appends(
                        &raw mut key,
                        (*trav).name as *mut ::core::ffi::c_char,
                    );
                    smart_str_0(&raw mut key);
                    hdr = zend_hash_find_ptr(hdrs, key.s as *mut zend_string)
                        as sdlSoapBindingFunctionHeaderPtr;
                    if php_zend_type_core::ptr_is_present(hdr.is_null()) {
                        enc = (*hdr).encode;
                    }
                    smart_str_free(&raw mut key);
                }
                master_to_zval_with_doc_cleanup(&raw mut val_1, enc, trav, response);
                add_assoc_zval(
                    soap_headers,
                    (*trav).name as *mut ::core::ffi::c_char,
                    &raw mut val_1,
                );
            }
            trav = (*trav).next as xmlNodePtr;
        }
    }
    xmlFreeDoc(response);
    return true_0 != 0;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZEND_MM_CHUNK_SIZE: size_t = (2 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int = 4 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t = ZEND_MM_CHUNK_SIZE
    .wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
