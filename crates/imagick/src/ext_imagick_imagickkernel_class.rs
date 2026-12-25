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
extern "C" {
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn sqrt(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn fabs(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn zend_parse_parameters(
        num_args: uint32_t,
        type_spec: *const ::core::ffi::c_char,
        ...
    ) -> zend_result;
    fn object_init_ex(arg: *mut zval, ce: *mut zend_class_entry) -> zend_result;
    fn add_next_index_bool(arg: *mut zval, b: bool) -> zend_result;
    fn add_next_index_double(arg: *mut zval, d: ::core::ffi::c_double) -> zend_result;
    fn zend_wrong_parameters_none_error();
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn _zend_hash_init(
        ht: *mut HashTable,
        nSize: uint32_t,
        pDestructor: dtor_func_t,
        persistent: bool,
    );
    fn zend_hash_next_index_insert(ht: *mut HashTable, pData: *mut zval) -> *mut zval;
    fn zend_hash_index_find(ht: *const HashTable, h: zend_ulong) -> *mut zval;
    fn _zend_new_array_0() -> *mut HashTable;
    fn _zend_new_array(size: uint32_t) -> *mut HashTable;
    fn zval_ptr_dtor(zval_ptr: *mut zval);
    fn ParseGeometry(
        _: *const ::core::ffi::c_char,
        _: *mut GeometryInfo,
    ) -> MagickStatusType;
    fn AcquireKernelBuiltIn(
        _: KernelInfoType,
        _: *const GeometryInfo,
    ) -> *mut KernelInfo;
    fn CloneKernelInfo(_: *const KernelInfo) -> *mut KernelInfo;
    fn AcquireKernelInfo(_: *const ::core::ffi::c_char) -> *mut KernelInfo;
    fn ScaleKernelInfo(_: *mut KernelInfo, _: ::core::ffi::c_double, _: GeometryFlags);
    fn UnityAddKernelInfo(_: *mut KernelInfo, _: ::core::ffi::c_double);
    fn AcquireAlignedMemory(_: size_t, _: size_t) -> *mut ::core::ffi::c_void;
    fn RelinquishAlignedMemory(_: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void;
    fn zend_throw_exception(
        exception_ce: *mut zend_class_entry,
        message: *const ::core::ffi::c_char,
        code: zend_long,
    ) -> *mut zend_object;
    fn zend_throw_exception_ex(
        exception_ce: *mut zend_class_entry,
        code: zend_long,
        format: *const ::core::ffi::c_char,
        ...
    ) -> *mut zend_object;
    static mut php_imagickkernel_sc_entry: *mut zend_class_entry;
    static mut php_imagickkernel_exception_class_entry: *mut zend_class_entry;
    fn php_imagick_throw_exception(
        type_0: php_imagick_class_type_t,
        description: *const ::core::ffi::c_char,
    );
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
pub type Quantum = ::core::ffi::c_ushort;
pub type MagickStatusType = ::core::ffi::c_uint;
pub type GeometryFlags = ::core::ffi::c_uint;
pub const AllValues: GeometryFlags = 2147483647;
pub const AlphaValue: GeometryFlags = 2097152;
pub const AspectRatioValue: GeometryFlags = 1048576;
pub const SeparatorValue: GeometryFlags = 524288;
pub const DecimalValue: GeometryFlags = 262144;
pub const AreaValue: GeometryFlags = 131072;
pub const CorrelateNormalizeValue: GeometryFlags = 65536;
pub const MinimumValue: GeometryFlags = 65536;
pub const GreaterValue: GeometryFlags = 32768;
pub const LessValue: GeometryFlags = 16384;
pub const NormalizeValue: GeometryFlags = 8192;
pub const AspectValue: GeometryFlags = 8192;
pub const PercentValue: GeometryFlags = 4096;
pub const ChiNegative: GeometryFlags = 128;
pub const YNegative: GeometryFlags = 64;
pub const PsiNegative: GeometryFlags = 64;
pub const XNegative: GeometryFlags = 32;
pub const XiNegative: GeometryFlags = 32;
pub const ChiValue: GeometryFlags = 16;
pub const SigmaValue: GeometryFlags = 8;
pub const HeightValue: GeometryFlags = 8;
pub const RhoValue: GeometryFlags = 4;
pub const WidthValue: GeometryFlags = 4;
pub const PsiValue: GeometryFlags = 2;
pub const YValue: GeometryFlags = 2;
pub const XiValue: GeometryFlags = 1;
pub const XValue: GeometryFlags = 1;
pub const NoValue: GeometryFlags = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _GeometryInfo {
    pub rho: ::core::ffi::c_double,
    pub sigma: ::core::ffi::c_double,
    pub xi: ::core::ffi::c_double,
    pub psi: ::core::ffi::c_double,
    pub chi: ::core::ffi::c_double,
}
pub type GeometryInfo = _GeometryInfo;
pub type KernelInfoType = ::core::ffi::c_uint;
pub const BinomialKernel: KernelInfoType = 37;
pub const UserDefinedKernel: KernelInfoType = 36;
pub const EuclideanKernel: KernelInfoType = 35;
pub const OctagonalKernel: KernelInfoType = 34;
pub const ManhattanKernel: KernelInfoType = 33;
pub const ChebyshevKernel: KernelInfoType = 32;
pub const SkeletonKernel: KernelInfoType = 31;
pub const ThinSEKernel: KernelInfoType = 30;
pub const ConvexHullKernel: KernelInfoType = 29;
pub const RidgesKernel: KernelInfoType = 28;
pub const LineJunctionsKernel: KernelInfoType = 27;
pub const LineEndsKernel: KernelInfoType = 26;
pub const DiagonalsKernel: KernelInfoType = 25;
pub const CornersKernel: KernelInfoType = 24;
pub const EdgesKernel: KernelInfoType = 23;
pub const PeaksKernel: KernelInfoType = 22;
pub const RingKernel: KernelInfoType = 21;
pub const CrossKernel: KernelInfoType = 20;
pub const PlusKernel: KernelInfoType = 19;
pub const DiskKernel: KernelInfoType = 18;
pub const OctagonKernel: KernelInfoType = 17;
pub const RectangleKernel: KernelInfoType = 16;
pub const SquareKernel: KernelInfoType = 15;
pub const DiamondKernel: KernelInfoType = 14;
pub const KirschKernel: KernelInfoType = 13;
pub const CompassKernel: KernelInfoType = 12;
pub const PrewittKernel: KernelInfoType = 11;
pub const RobertsKernel: KernelInfoType = 10;
pub const FreiChenKernel: KernelInfoType = 9;
pub const SobelKernel: KernelInfoType = 8;
pub const LaplacianKernel: KernelInfoType = 7;
pub const CometKernel: KernelInfoType = 6;
pub const BlurKernel: KernelInfoType = 5;
pub const LoGKernel: KernelInfoType = 4;
pub const DoGKernel: KernelInfoType = 3;
pub const GaussianKernel: KernelInfoType = 2;
pub const UnityKernel: KernelInfoType = 1;
pub const UndefinedKernel: KernelInfoType = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct KernelInfo {
    pub type_0: KernelInfoType,
    pub width: size_t,
    pub height: size_t,
    pub x: ssize_t,
    pub y: ssize_t,
    pub values: *mut ::core::ffi::c_double,
    pub minimum: ::core::ffi::c_double,
    pub maximum: ::core::ffi::c_double,
    pub negative_range: ::core::ffi::c_double,
    pub positive_range: ::core::ffi::c_double,
    pub angle: ::core::ffi::c_double,
    pub next: *mut KernelInfo,
    pub signature: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_imagickkernel_object {
    pub kernel_info: *mut KernelInfo,
    pub zo: zend_object,
}
pub type php_imagickkernel_object = _php_imagickkernel_object;
pub type _php_imagick_class_type_t = ::core::ffi::c_uint;
pub const IMAGICKKERNEL_CLASS: _php_imagick_class_type_t = 4;
pub const IMAGICKPIXEL_CLASS: _php_imagick_class_type_t = 3;
pub const IMAGICKPIXELITERATOR_CLASS: _php_imagick_class_type_t = 2;
pub const IMAGICKDRAW_CLASS: _php_imagick_class_type_t = 1;
pub const IMAGICK_CLASS: _php_imagick_class_type_t = 0;
pub type php_imagick_class_type_t = _php_imagick_class_type_t;
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_FALSE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const IS_LONG: ::core::ffi::c_int = 4;
pub const IS_DOUBLE: ::core::ffi::c_int = 5;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_get_type(mut pz: *const zval) -> uint8_t {
    return (*pz).u1.v.type_0;
}
pub const Z_TYPE_FLAGS_SHIFT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const IS_TYPE_REFCOUNTED: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_int;
pub const IS_TYPE_COLLECTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_int;
pub const IS_ARRAY_EX: ::core::ffi::c_int = IS_ARRAY
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT
    | IS_TYPE_COLLECTABLE << Z_TYPE_FLAGS_SHIFT;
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
unsafe extern "C" fn zend_hash_num_elements(mut ht: *const HashTable) -> uint32_t {
    return (*ht).nNumOfElements;
}
pub const QuantumRange: Quantum = 65535 as ::core::ffi::c_int as Quantum;
pub const MagickEpsilon: ::core::ffi::c_double = 1.0e-12f64;
#[inline]
unsafe extern "C" fn php_imagickkernel_fetch_object(
    mut obj: *mut zend_object,
) -> *mut php_imagickkernel_object {
    return (obj as *mut ::core::ffi::c_char)
        .offset(-(8 as ::core::ffi::c_ulong as isize)) as *mut php_imagickkernel_object;
}
unsafe extern "C" fn php_imagickkernelvalues_to_zval(
    mut zv: *mut zval,
    mut kernel_info: *mut KernelInfo,
) {
    let mut count: ::core::ffi::c_int = 0;
    let mut value: ::core::ffi::c_double = 0.;
    let mut x: ::core::ffi::c_uint = 0;
    let mut y: ::core::ffi::c_uint = 0;
    let mut row: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut p_row: *mut zval = ::core::ptr::null_mut::<zval>();
    count = 0 as ::core::ffi::c_int;
    y = 0 as ::core::ffi::c_uint;
    while (y as size_t) < (*kernel_info).height {
        p_row = &raw mut row;
        let mut __arr: *mut zend_array = if 0 != 0 {
            if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                _zend_new_array_0() as *mut zend_array
            } else {
                _zend_new_array(0 as uint32_t) as *mut zend_array
            }
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        };
        let mut __z: *mut zval = p_row;
        (*__z).value.arr = __arr as *mut zend_array;
        (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
        x = 0 as ::core::ffi::c_uint;
        while (x as size_t) < (*kernel_info).width {
            value = *(*kernel_info).values.offset(count as isize);
            count += 1;
            if value != value {
                add_next_index_bool(p_row, 0 as ::core::ffi::c_int != 0);
            } else {
                add_next_index_double(p_row, value);
            }
            x = x.wrapping_add(1);
        }
        add_next_index_zval(zv, p_row);
        y = y.wrapping_add(1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn php_imagickkernel_get_debug_info(
    mut obj: *mut zend_object,
    mut is_temp: *mut ::core::ffi::c_int,
) -> *mut HashTable {
    let mut internp: *mut php_imagickkernel_object = ::core::ptr::null_mut::<
        php_imagickkernel_object,
    >();
    let mut debug_info: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut kernel_info: *mut KernelInfo = ::core::ptr::null_mut::<KernelInfo>();
    let mut matrix: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    *is_temp = 1 as ::core::ffi::c_int;
    internp = php_imagickkernel_fetch_object(obj);
    kernel_info = (*internp).kernel_info;
    debug_info = (if 0 != 0 {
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
        } else if ::core::mem::size_of::<HashTable>() as usize <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(::core::mem::size_of::<HashTable>() as size_t)
        } else {
            _emalloc_huge(::core::mem::size_of::<HashTable>() as size_t)
        }
    } else {
        _emalloc(::core::mem::size_of::<HashTable>() as size_t)
    }) as *mut HashTable;
    _zend_hash_init(
        debug_info,
        1 as uint32_t,
        Some(zval_ptr_dtor as unsafe extern "C" fn(*mut zval) -> ()),
        0 as ::core::ffi::c_int != 0,
    );
    while php_zend_type_core::ptr_is_present(kernel_info.is_null()) {
        let mut __arr: *mut zend_array = if 0 != 0 {
            if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                _zend_new_array_0() as *mut zend_array
            } else {
                _zend_new_array(0 as uint32_t) as *mut zend_array
            }
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        };
        let mut __z: *mut zval = &raw mut matrix;
        (*__z).value.arr = __arr as *mut zend_array;
        (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
        php_imagickkernelvalues_to_zval(&raw mut matrix, kernel_info);
        zend_hash_next_index_insert(debug_info, &raw mut matrix);
        kernel_info = (*kernel_info).next as *mut KernelInfo;
    }
    return debug_info;
}
unsafe extern "C" fn im_CalcKernelMetaData(mut kernel: *mut KernelInfo) {
    let mut i: size_t = 0;
    (*kernel).maximum = 0.0f64;
    (*kernel).minimum = (*kernel).maximum;
    (*kernel).positive_range = 0.0f64;
    (*kernel).negative_range = (*kernel).positive_range;
    i = 0 as size_t;
    while i < (*kernel).width.wrapping_mul((*kernel).height) {
        if fabs(*(*kernel).values.offset(i as isize)) < MagickEpsilon {
            *(*kernel).values.offset(i as isize) = 0.0f64;
        }
        if *(*kernel).values.offset(i as isize)
            < 0 as ::core::ffi::c_int as ::core::ffi::c_double
        {
            (*kernel).negative_range += *(*kernel).values.offset(i as isize);
        } else {
            (*kernel).positive_range += *(*kernel).values.offset(i as isize);
        }
        if *(*kernel).values.offset(i as isize) < (*kernel).minimum {
            (*kernel).minimum = *(*kernel).values.offset(i as isize);
        }
        if *(*kernel).values.offset(i as isize) > (*kernel).maximum {
            (*kernel).maximum = *(*kernel).values.offset(i as isize);
        }
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn imagick_createKernel(
    mut values: *mut ::core::ffi::c_double,
    mut width: size_t,
    mut height: size_t,
    mut origin_x: size_t,
    mut origin_y: size_t,
) -> *mut KernelInfo {
    let mut kernel_info: *mut KernelInfo = ::core::ptr::null_mut::<KernelInfo>();
    kernel_info = AcquireKernelInfo(::core::ptr::null::<::core::ffi::c_char>());
    if php_zend_type_core::ptr_is_absent(kernel_info.is_null()) {
        return ::core::ptr::null_mut::<KernelInfo>();
    }
    (*kernel_info).width = width;
    (*kernel_info).height = height;
    (*kernel_info).x = origin_x as ssize_t;
    (*kernel_info).y = origin_y as ssize_t;
    if php_zend_type_core::ptr_is_present((*kernel_info).values.is_null()) {
        RelinquishAlignedMemory((*kernel_info).values as *mut ::core::ffi::c_void);
    }
    (*kernel_info).values = values;
    im_CalcKernelMetaData(kernel_info);
    return kernel_info;
}
unsafe extern "C" fn createKernelZval(
    mut pzval: *mut zval,
    mut kernel_info: *mut KernelInfo,
) {
    let mut intern_return: *mut php_imagickkernel_object = ::core::ptr::null_mut::<
        php_imagickkernel_object,
    >();
    object_init_ex(pzval, php_imagickkernel_sc_entry);
    intern_return = php_imagickkernel_fetch_object(
        (*pzval).value.obj as *mut zend_object,
    );
    (*intern_return).kernel_info = kernel_info;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickKernel___construct(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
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
}
pub const MATRIX_ERROR_EMPTY: [::core::ffi::c_char; 39] = unsafe {
    ::core::mem::transmute::<
        [u8; 39],
        [::core::ffi::c_char; 39],
    >(*b"Cannot create kernel, matrix is empty.\0")
};
pub const MATRIX_ERROR_UNEVEN: [::core::ffi::c_char; 68] = unsafe {
    ::core::mem::transmute::<
        [u8; 68],
        [::core::ffi::c_char; 68],
    >(*b"Values must be matrix, with the same number of columns in each row.\0")
};
pub const MATRIX_ERROR_BAD_VALUE: [::core::ffi::c_char; 59] = unsafe {
    ::core::mem::transmute::<
        [u8; 59],
        [::core::ffi::c_char; 59],
    >(*b"Only numbers or false are valid values in a kernel matrix.\0")
};
pub const MATRIX_ORIGIN_REQUIRED: [::core::ffi::c_char; 87] = unsafe {
    ::core::mem::transmute::<
        [u8; 87],
        [::core::ffi::c_char; 87],
    >(
        *b"For kernels with even numbered rows or columns, the origin position must be specified.\0",
    )
};
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickKernel_fromMatrix(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut current_block: u64;
    let mut kernel_array: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut origin_array: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut inner_array: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut kernel_info: *mut KernelInfo = ::core::ptr::null_mut::<KernelInfo>();
    let mut num_rows: ::core::ffi::c_ulong = 0;
    let mut num_columns: ::core::ffi::c_ulong = 0 as ::core::ffi::c_ulong;
    let mut previous_num_columns: ::core::ffi::c_uint = -(1 as ::core::ffi::c_int)
        as ::core::ffi::c_uint;
    let mut row: ::core::ffi::c_uint = 0;
    let mut column: ::core::ffi::c_uint = 0;
    let mut pzval_outer: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut pzval_inner: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut count: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut origin_x: size_t = 0;
    let mut origin_y: size_t = 0;
    let mut tmp: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut values: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<
        ::core::ffi::c_double,
    >();
    let mut notanumber: ::core::ffi::c_double = sqrt(-1.0f64);
    count = 0 as ::core::ffi::c_int;
    row = 0 as ::core::ffi::c_uint;
    origin_array = ::core::ptr::null_mut::<zval>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"a|a!\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut kernel_array,
        &raw mut origin_array,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    num_rows = zend_hash_num_elements((*kernel_array).value.arr) as ::core::ffi::c_ulong;
    if num_rows == 0 as ::core::ffi::c_ulong {
        php_imagick_throw_exception(IMAGICKKERNEL_CLASS, MATRIX_ERROR_EMPTY.as_ptr());
        return;
    }
    row = 0 as ::core::ffi::c_uint;
    's_93: loop {
        if !((row as ::core::ffi::c_ulong) < num_rows) {
            current_block = 2116367355679836638;
            break;
        }
        pzval_outer = zend_hash_index_find((*kernel_array).value.arr, row as zend_ulong)
            as *mut zval;
        if php_zend_type_core::ptr_is_absent(pzval_outer.is_null()) {
            php_imagick_throw_exception(
                IMAGICKKERNEL_CLASS,
                MATRIX_ERROR_UNEVEN.as_ptr(),
            );
            current_block = 11813970045762840806;
            break;
        } else {
            if (zval_get_type(pzval_outer) as ::core::ffi::c_int
                == 10 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                pzval_outer = &raw mut (*(*pzval_outer).value.ref_0).val as *mut zval;
            }
            column = 0 as ::core::ffi::c_uint;
            if zval_get_type(pzval_outer) as ::core::ffi::c_int == IS_ARRAY {
                inner_array = (*pzval_outer).value.arr as *mut HashTable;
                num_columns = zend_hash_num_elements(inner_array)
                    as ::core::ffi::c_ulong;
                if num_columns == 0 as ::core::ffi::c_ulong {
                    php_imagick_throw_exception(
                        IMAGICKKERNEL_CLASS,
                        MATRIX_ERROR_EMPTY.as_ptr(),
                    );
                    current_block = 11813970045762840806;
                    break;
                } else {
                    if php_zend_type_core::ptr_is_absent(values.is_null()) {
                        values = AcquireAlignedMemory(
                            num_columns as size_t,
                            (num_rows as size_t)
                                .wrapping_mul(
                                    ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                                ),
                        ) as *mut ::core::ffi::c_double;
                    }
                    if previous_num_columns
                        != -(1 as ::core::ffi::c_int) as ::core::ffi::c_uint
                    {
                        if previous_num_columns as ::core::ffi::c_ulong != num_columns {
                            php_imagick_throw_exception(
                                IMAGICKKERNEL_CLASS,
                                MATRIX_ERROR_UNEVEN.as_ptr(),
                            );
                            current_block = 11813970045762840806;
                            break;
                        }
                    }
                    previous_num_columns = num_columns as ::core::ffi::c_uint;
                    column = 0 as ::core::ffi::c_uint;
                    while (column as ::core::ffi::c_ulong) < num_columns {
                        pzval_inner = zend_hash_index_find(
                            inner_array,
                            column as zend_ulong,
                        ) as *mut zval;
                        if php_zend_type_core::ptr_is_absent(pzval_inner.is_null()) {
                            php_imagick_throw_exception(
                                IMAGICKKERNEL_CLASS,
                                MATRIX_ERROR_UNEVEN.as_ptr(),
                            );
                            current_block = 11813970045762840806;
                            break 's_93;
                        } else {
                            if (zval_get_type(pzval_inner) as ::core::ffi::c_int
                                == 10 as ::core::ffi::c_int) as ::core::ffi::c_int
                                as ::core::ffi::c_long != 0
                            {
                                pzval_inner = &raw mut (*(*pzval_inner).value.ref_0).val
                                    as *mut zval;
                            }
                            if zval_get_type(pzval_inner) as ::core::ffi::c_int
                                == IS_DOUBLE
                            {
                                *values.offset(count as isize) = (*pzval_inner).value.dval;
                            } else if zval_get_type(pzval_inner) as ::core::ffi::c_int
                                == IS_LONG
                            {
                                *values.offset(count as isize) = (*pzval_inner).value.lval
                                    as ::core::ffi::c_float as ::core::ffi::c_double;
                            } else if zval_get_type(pzval_inner) as ::core::ffi::c_int
                                == IS_FALSE
                            {
                                *values.offset(count as isize) = notanumber;
                            } else {
                                php_imagick_throw_exception(
                                    IMAGICKKERNEL_CLASS,
                                    MATRIX_ERROR_BAD_VALUE.as_ptr(),
                                );
                                current_block = 11813970045762840806;
                                break 's_93;
                            }
                            count += 1;
                            column = column.wrapping_add(1);
                        }
                    }
                    row = row.wrapping_add(1);
                }
            } else {
                php_imagick_throw_exception(
                    IMAGICKKERNEL_CLASS,
                    MATRIX_ERROR_UNEVEN.as_ptr(),
                );
                current_block = 11813970045762840806;
                break;
            }
        }
    }
    match current_block {
        2116367355679836638 => {
            if php_zend_type_core::ptr_is_absent(origin_array.is_null()) {
                if num_columns.wrapping_rem(2 as ::core::ffi::c_ulong)
                    == 0 as ::core::ffi::c_ulong
                    || num_rows.wrapping_rem(2 as ::core::ffi::c_ulong)
                        == 0 as ::core::ffi::c_ulong
                {
                    php_imagick_throw_exception(
                        IMAGICKKERNEL_CLASS,
                        MATRIX_ORIGIN_REQUIRED.as_ptr(),
                    );
                    current_block = 11813970045762840806;
                } else {
                    origin_x = (num_columns.wrapping_sub(1 as ::core::ffi::c_ulong)
                        >> 1 as ::core::ffi::c_int) as size_t;
                    origin_y = (num_rows.wrapping_sub(1 as ::core::ffi::c_ulong)
                        >> 1 as ::core::ffi::c_int) as size_t;
                    current_block = 17688141731389699982;
                }
            } else {
                let mut origin_array_ht: *mut HashTable = ::core::ptr::null_mut::<
                    HashTable,
                >();
                origin_array_ht = (*origin_array).value.arr as *mut HashTable;
                tmp = zend_hash_index_find(origin_array_ht, 0 as zend_ulong)
                    as *mut zval;
                if php_zend_type_core::ptr_is_present(tmp.is_null()) {
                    if (zval_get_type(tmp) as ::core::ffi::c_int
                        == 10 as ::core::ffi::c_int) as ::core::ffi::c_int
                        as ::core::ffi::c_long != 0
                    {
                        tmp = &raw mut (*(*tmp).value.ref_0).val as *mut zval;
                    }
                    origin_x = (*tmp).value.lval as size_t;
                    if origin_x >= num_columns as size_t {
                        zend_throw_exception_ex(
                            php_imagickkernel_exception_class_entry,
                            5 as zend_long,
                            b"origin_x for matrix is outside bounds of columns: %zu\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            origin_x,
                        );
                        current_block = 11813970045762840806;
                    } else {
                        tmp = zend_hash_index_find(origin_array_ht, 1 as zend_ulong)
                            as *mut zval;
                        if php_zend_type_core::ptr_is_present(tmp.is_null()) {
                            if (zval_get_type(tmp) as ::core::ffi::c_int
                                == 10 as ::core::ffi::c_int) as ::core::ffi::c_int
                                as ::core::ffi::c_long != 0
                            {
                                tmp = &raw mut (*(*tmp).value.ref_0).val as *mut zval;
                            }
                            origin_y = (*tmp).value.lval as size_t;
                            if origin_y >= num_rows as size_t {
                                zend_throw_exception_ex(
                                    php_imagickkernel_exception_class_entry,
                                    5 as zend_long,
                                    b"origin_y for matrix is outside bounds of rows: %zu\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    origin_x,
                                );
                                current_block = 11813970045762840806;
                            } else {
                                current_block = 17688141731389699982;
                            }
                        } else {
                            php_imagick_throw_exception(
                                IMAGICKKERNEL_CLASS,
                                MATRIX_ORIGIN_REQUIRED.as_ptr(),
                            );
                            current_block = 11813970045762840806;
                        }
                    }
                } else {
                    php_imagick_throw_exception(
                        IMAGICKKERNEL_CLASS,
                        MATRIX_ORIGIN_REQUIRED.as_ptr(),
                    );
                    current_block = 11813970045762840806;
                }
            }
            match current_block {
                11813970045762840806 => {}
                _ => {
                    kernel_info = imagick_createKernel(
                        values,
                        num_columns as size_t,
                        num_rows as size_t,
                        origin_x,
                        origin_y,
                    );
                    createKernelZval(return_value, kernel_info);
                    return;
                }
            }
        }
        _ => {}
    }
    if php_zend_type_core::ptr_is_present(values.is_null()) {
        RelinquishAlignedMemory(values as *mut ::core::ffi::c_void);
    }
}
unsafe extern "C" fn imagick_fiddle_with_geometry_info(
    mut type_0: ssize_t,
    mut flags: GeometryFlags,
    mut geometry_info: *mut GeometryInfo,
) {
    match type_0 {
        1 => {
            if flags as ::core::ffi::c_uint
                & WidthValue as ::core::ffi::c_int as ::core::ffi::c_uint
                == 0 as ::core::ffi::c_uint
            {
                (*geometry_info).rho = 1.0f64;
            }
        }
        15 | 14 | 17 | 18 | 19 | 20 => {
            if flags as ::core::ffi::c_uint
                & HeightValue as ::core::ffi::c_int as ::core::ffi::c_uint
                == 0 as ::core::ffi::c_uint
            {
                (*geometry_info).sigma = 1.0f64;
            }
        }
        21 => {
            if flags as ::core::ffi::c_uint
                & XValue as ::core::ffi::c_int as ::core::ffi::c_uint
                == 0 as ::core::ffi::c_uint
            {
                (*geometry_info).xi = 1.0f64;
            }
        }
        16 => {
            if flags as ::core::ffi::c_uint
                & WidthValue as ::core::ffi::c_int as ::core::ffi::c_uint
                == 0 as ::core::ffi::c_uint
            {
                (*geometry_info).rho = (*geometry_info).sigma;
            }
            if (*geometry_info).rho < 1.0f64 {
                (*geometry_info).rho = 3 as ::core::ffi::c_int as ::core::ffi::c_double;
            }
            if (*geometry_info).sigma < 1.0f64 {
                (*geometry_info).sigma = (*geometry_info).rho;
            }
            if flags as ::core::ffi::c_uint
                & XValue as ::core::ffi::c_int as ::core::ffi::c_uint
                == 0 as ::core::ffi::c_uint
            {
                (*geometry_info).xi = (((*geometry_info).rho as ssize_t - 1 as ssize_t)
                    / 2 as ssize_t) as ::core::ffi::c_double;
            }
            if flags as ::core::ffi::c_uint
                & YValue as ::core::ffi::c_int as ::core::ffi::c_uint
                == 0 as ::core::ffi::c_uint
            {
                (*geometry_info).psi = (((*geometry_info).sigma as ssize_t
                    - 1 as ssize_t) / 2 as ssize_t) as ::core::ffi::c_double;
            }
        }
        32 | 33 | 34 | 35 => {
            if flags as ::core::ffi::c_uint
                & HeightValue as ::core::ffi::c_int as ::core::ffi::c_uint
                == 0 as ::core::ffi::c_uint
            {
                (*geometry_info).sigma = 100.0f64;
            } else if flags as ::core::ffi::c_uint
                & AspectValue as ::core::ffi::c_int as ::core::ffi::c_uint
                != 0 as ::core::ffi::c_uint
            {
                (*geometry_info).sigma = QuantumRange as ::core::ffi::c_int
                    as ::core::ffi::c_double
                    / ((*geometry_info).sigma
                        + 1 as ::core::ffi::c_int as ::core::ffi::c_double);
            } else if flags as ::core::ffi::c_uint
                & PercentValue as ::core::ffi::c_int as ::core::ffi::c_uint
                != 0 as ::core::ffi::c_uint
            {
                (*geometry_info).sigma
                    *= QuantumRange as ::core::ffi::c_int as ::core::ffi::c_double
                        / 100.0f64;
            }
        }
        _ => {}
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickKernel_fromBuiltin(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut kernel_type: zend_long = 0;
    let mut geometry_info: GeometryInfo = _GeometryInfo {
        rho: 0 as ::core::ffi::c_int as ::core::ffi::c_double,
        sigma: 0 as ::core::ffi::c_int as ::core::ffi::c_double,
        xi: 0 as ::core::ffi::c_int as ::core::ffi::c_double,
        psi: 0 as ::core::ffi::c_int as ::core::ffi::c_double,
        chi: 0 as ::core::ffi::c_int as ::core::ffi::c_double,
    };
    let mut kernel_info: *mut KernelInfo = ::core::ptr::null_mut::<KernelInfo>();
    let mut string: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut string_len: size_t = 0;
    let mut flags: GeometryFlags = NoValue;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"ls\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut kernel_type,
        &raw mut string,
        &raw mut string_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    flags = ParseGeometry(string, &raw mut geometry_info) as GeometryFlags;
    imagick_fiddle_with_geometry_info(
        kernel_type as ssize_t,
        flags,
        &raw mut geometry_info,
    );
    kernel_info = AcquireKernelBuiltIn(
        kernel_type as KernelInfoType,
        &raw mut geometry_info,
    );
    createKernelZval(return_value, kernel_info);
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickKernel_addKernel(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut objvar: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut kernel_info_add_clone: *mut KernelInfo = ::core::ptr::null_mut::<
        KernelInfo,
    >();
    let mut kernel_info: *mut KernelInfo = ::core::ptr::null_mut::<KernelInfo>();
    let mut kernel_info_target: *mut KernelInfo = ::core::ptr::null_mut::<KernelInfo>();
    let mut kernel: *mut php_imagickkernel_object = ::core::ptr::null_mut::<
        php_imagickkernel_object,
    >();
    let mut internp: *mut php_imagickkernel_object = ::core::ptr::null_mut::<
        php_imagickkernel_object,
    >();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"O\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut objvar,
        php_imagickkernel_sc_entry,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    kernel = php_imagickkernel_fetch_object((*objvar).value.obj as *mut zend_object);
    internp = php_imagickkernel_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_zend_type_core::ptr_is_absent((*kernel).kernel_info.is_null()) {
        zend_throw_exception(
            php_imagickkernel_exception_class_entry,
            b"ImagickKernel is empty, cannot be used\0" as *const u8
                as *const ::core::ffi::c_char,
            0 as ::core::ffi::c_int as zend_long,
        );
        (*return_value).u1.type_info = IS_NULL as uint32_t;
        return;
    }
    kernel_info = (*internp).kernel_info;
    loop {
        kernel_info_target = kernel_info;
        kernel_info = (*kernel_info).next as *mut KernelInfo;
        if php_zend_type_core::ptr_is_absent(kernel_info.is_null()) {
            break;
        }
    }
    kernel_info_add_clone = CloneKernelInfo((*kernel).kernel_info);
    (*kernel_info_target).next = kernel_info_add_clone as *mut KernelInfo;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickKernel_separate(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internp: *mut php_imagickkernel_object = ::core::ptr::null_mut::<
        php_imagickkernel_object,
    >();
    let mut kernel_info: *mut KernelInfo = ::core::ptr::null_mut::<KernelInfo>();
    let mut kernel_info_copy: *mut KernelInfo = ::core::ptr::null_mut::<KernelInfo>();
    let mut number_values: ::core::ffi::c_int = 0;
    let mut values_copy: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<
        ::core::ffi::c_double,
    >();
    let mut separate_object: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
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
    internp = php_imagickkernel_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_zend_type_core::ptr_is_absent((*internp).kernel_info.is_null()) {
        zend_throw_exception(
            php_imagickkernel_exception_class_entry,
            b"ImagickKernel is empty, cannot be used\0" as *const u8
                as *const ::core::ffi::c_char,
            0 as ::core::ffi::c_int as zend_long,
        );
        return;
    }
    kernel_info = (*internp).kernel_info;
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
    while php_zend_type_core::ptr_is_present(kernel_info.is_null()) {
        number_values = (*kernel_info).width.wrapping_mul((*kernel_info).height)
            as ::core::ffi::c_int;
        values_copy = AcquireAlignedMemory(
            (*kernel_info).width,
            (*kernel_info)
                .height
                .wrapping_mul(::core::mem::size_of::<::core::ffi::c_double>() as size_t),
        ) as *mut ::core::ffi::c_double;
        memcpy(
            values_copy as *mut ::core::ffi::c_void,
            (*kernel_info).values as *const ::core::ffi::c_void,
            (number_values as size_t)
                .wrapping_mul(::core::mem::size_of::<::core::ffi::c_double>() as size_t),
        );
        kernel_info_copy = imagick_createKernel(
            values_copy,
            (*kernel_info).width,
            (*kernel_info).height,
            (*kernel_info).x as size_t,
            (*kernel_info).y as size_t,
        );
        createKernelZval(&raw mut separate_object, kernel_info_copy);
        add_next_index_zval(return_value, &raw mut separate_object);
        kernel_info = (*kernel_info).next as *mut KernelInfo;
    }
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickKernel_getMatrix(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internp: *mut php_imagickkernel_object = ::core::ptr::null_mut::<
        php_imagickkernel_object,
    >();
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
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
    internp = php_imagickkernel_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_zend_type_core::ptr_is_absent((*internp).kernel_info.is_null()) {
        zend_throw_exception(
            php_imagickkernel_exception_class_entry,
            b"ImagickKernel is empty, cannot be used\0" as *const u8
                as *const ::core::ffi::c_char,
            0 as ::core::ffi::c_int as zend_long,
        );
        return;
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
    php_imagickkernelvalues_to_zval(return_value, (*internp).kernel_info);
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickKernel_scale(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internp: *mut php_imagickkernel_object = ::core::ptr::null_mut::<
        php_imagickkernel_object,
    >();
    let mut scale: ::core::ffi::c_double = 0.;
    let mut normalize_flag: zend_long = 0 as zend_long;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"d|l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut scale,
        &raw mut normalize_flag,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    internp = php_imagickkernel_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_zend_type_core::ptr_is_absent((*internp).kernel_info.is_null()) {
        zend_throw_exception(
            php_imagickkernel_exception_class_entry,
            b"ImagickKernel is empty, cannot be used\0" as *const u8
                as *const ::core::ffi::c_char,
            0 as ::core::ffi::c_int as zend_long,
        );
        return;
    }
    ScaleKernelInfo((*internp).kernel_info, scale, normalize_flag as GeometryFlags);
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickKernel_addUnityKernel(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internp: *mut php_imagickkernel_object = ::core::ptr::null_mut::<
        php_imagickkernel_object,
    >();
    let mut scale: ::core::ffi::c_double = 0.;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"d\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut scale,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    internp = php_imagickkernel_fetch_object(
        (*if zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == 8 as ::core::ffi::c_int
        {
            &raw mut (*execute_data).This
        } else {
            ::core::ptr::null_mut::<zval>()
        })
            .value
            .obj as *mut zend_object,
    );
    if php_zend_type_core::ptr_is_absent((*internp).kernel_info.is_null()) {
        zend_throw_exception(
            php_imagickkernel_exception_class_entry,
            b"ImagickKernel is empty, cannot be used\0" as *const u8
                as *const ::core::ffi::c_char,
            0 as ::core::ffi::c_int as zend_long,
        );
        return;
    }
    UnityAddKernelInfo((*internp).kernel_info, scale);
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const ZEND_MM_CHUNK_SIZE: size_t = (2 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int = 4 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t = ZEND_MM_CHUNK_SIZE
    .wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
