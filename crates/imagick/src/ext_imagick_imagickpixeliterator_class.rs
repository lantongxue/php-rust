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
pub struct _MagickWand {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _PixelWand {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _PixelIterator {
    _private: [u8; 0],
}
extern "C" {
    fn zend_error(type_0: ::core::ffi::c_int, format: *const ::core::ffi::c_char, ...);
    fn zend_parse_parameters(
        num_args: uint32_t,
        type_spec: *const ::core::ffi::c_char,
        ...
    ) -> zend_result;
    fn object_init_ex(arg: *mut zval, ce: *mut zend_class_entry) -> zend_result;
    fn zend_wrong_parameters_none_error();
    fn zend_hash_next_index_insert(ht: *mut HashTable, pData: *mut zval) -> *mut zval;
    fn _zend_new_array_0() -> *mut HashTable;
    fn _zend_new_array(size: uint32_t) -> *mut HashTable;
    fn PixelSetIteratorRow(_: *mut PixelIterator, _: ssize_t) -> MagickBooleanType;
    fn PixelSyncIterator(_: *mut PixelIterator) -> MagickBooleanType;
    fn NewPixelIterator(_: *mut MagickWand) -> *mut PixelIterator;
    fn DestroyPixelIterator(_: *mut PixelIterator) -> *mut PixelIterator;
    fn NewPixelRegionIterator(
        _: *mut MagickWand,
        _: ssize_t,
        _: ssize_t,
        _: size_t,
        _: size_t,
    ) -> *mut PixelIterator;
    fn PixelGetCurrentIteratorRow(
        _: *mut PixelIterator,
        _: *mut size_t,
    ) -> *mut *mut PixelWand;
    fn PixelGetNextIteratorRow(
        _: *mut PixelIterator,
        _: *mut size_t,
    ) -> *mut *mut PixelWand;
    fn PixelGetPreviousIteratorRow(
        _: *mut PixelIterator,
        _: *mut size_t,
    ) -> *mut *mut PixelWand;
    fn PixelGetIteratorRow(_: *mut PixelIterator) -> ssize_t;
    fn PixelSetFirstIteratorRow(_: *mut PixelIterator);
    fn PixelSetLastIteratorRow(_: *mut PixelIterator);
    fn ClearPixelIterator(_: *mut PixelIterator);
    fn PixelResetIterator(_: *mut PixelIterator);
    static mut php_imagick_sc_entry: *mut zend_class_entry;
    static mut php_imagickpixel_sc_entry: *mut zend_class_entry;
    static mut php_imagickpixeliterator_sc_entry: *mut zend_class_entry;
    fn php_imagick_replace_pixelwand(
        obj: *mut php_imagickpixel_object,
        new_wand: *mut PixelWand,
    );
    fn php_imagick_ensure_not_empty(magick_wand: *mut MagickWand) -> zend_bool;
    fn php_imagick_convert_imagickpixeliterator_exception(
        pixel_iterator: *mut PixelIterator,
        default_message: *const ::core::ffi::c_char,
    );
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
pub type zend_bool = bool;
pub type MagickWand = _MagickWand;
pub type MagickBooleanType = ::core::ffi::c_uint;
pub const MagickTrue: MagickBooleanType = 1;
pub const MagickFalse: MagickBooleanType = 0;
pub type PixelWand = _PixelWand;
pub type PixelIterator = _PixelIterator;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_imagick_object {
    pub magick_wand: *mut MagickWand,
    pub progress_monitor_name: *mut ::core::ffi::c_char,
    pub next_out_of_bound: zend_bool,
    pub zo: zend_object,
}
pub type php_imagick_object = _php_imagick_object;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_imagickpixeliterator_object {
    pub pixel_iterator: *mut PixelIterator,
    pub initialized: zend_bool,
    pub zo: zend_object,
}
pub type php_imagickpixeliterator_object = _php_imagickpixeliterator_object;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_imagickpixel_object {
    pub pixel_wand: *mut PixelWand,
    pub initialized_via_iterator: zend_bool,
    pub zo: zend_object,
}
pub type php_imagickpixel_object = _php_imagickpixel_object;
pub type _php_imagick_class_type_t = ::core::ffi::c_uint;
pub const IMAGICKKERNEL_CLASS: _php_imagick_class_type_t = 4;
pub const IMAGICKPIXEL_CLASS: _php_imagick_class_type_t = 3;
pub const IMAGICKPIXELITERATOR_CLASS: _php_imagick_class_type_t = 2;
pub const IMAGICKDRAW_CLASS: _php_imagick_class_type_t = 1;
pub const IMAGICK_CLASS: _php_imagick_class_type_t = 0;
pub type php_imagick_class_type_t = _php_imagick_class_type_t;
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_FALSE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const IS_TRUE: ::core::ffi::c_int = 3;
pub const IS_LONG: ::core::ffi::c_int = 4;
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
#[inline]
unsafe extern "C" fn php_imagick_fetch_object(
    mut obj: *mut zend_object,
) -> *mut php_imagick_object {
    return (obj as *mut ::core::ffi::c_char)
        .offset(-(24 as ::core::ffi::c_ulong as isize)) as *mut php_imagick_object;
}
#[inline]
unsafe extern "C" fn php_imagickpixel_fetch_object(
    mut obj: *mut zend_object,
) -> *mut php_imagickpixel_object {
    return (obj as *mut ::core::ffi::c_char)
        .offset(-(16 as ::core::ffi::c_ulong as isize)) as *mut php_imagickpixel_object;
}
#[inline]
unsafe extern "C" fn php_imagickpixeliterator_fetch_object(
    mut obj: *mut zend_object,
) -> *mut php_imagickpixeliterator_object {
    return (obj as *mut ::core::ffi::c_char)
        .offset(-(16 as ::core::ffi::c_ulong as isize))
        as *mut php_imagickpixeliterator_object;
}
#[no_mangle]
pub unsafe extern "C" fn php_imagick_pixel_iterator_new(
    mut pixel_it: *mut PixelIterator,
    mut return_value: *mut zval,
) {
    let mut internpix: *mut php_imagickpixeliterator_object = ::core::ptr::null_mut::<
        php_imagickpixeliterator_object,
    >();
    object_init_ex(return_value, php_imagickpixeliterator_sc_entry);
    internpix = php_imagickpixeliterator_fetch_object(
        (*return_value).value.obj as *mut zend_object,
    );
    (*internpix).pixel_iterator = pixel_it;
    (*internpix).initialized = 1 as ::core::ffi::c_int != 0;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickPixelIterator___construct(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut magick_object: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut internpix: *mut php_imagickpixeliterator_object = ::core::ptr::null_mut::<
        php_imagickpixeliterator_object,
    >();
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"O|llll\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut magick_object,
        php_imagick_sc_entry,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    internpix = php_imagickpixeliterator_fetch_object(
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
    intern = php_imagick_fetch_object((*magick_object).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*intern).magick_wand.is_null()) {
        php_imagick_throw_exception(
            IMAGICKPIXELITERATOR_CLASS,
            b"Invalid Imagick object passed\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    (*internpix).pixel_iterator = NewPixelIterator((*intern).magick_wand);
    if php_zend_type_core::ptr_is_absent((*internpix).pixel_iterator.is_null()) {
        php_imagick_throw_exception(
            IMAGICKPIXELITERATOR_CLASS,
            b"Can not allocate ImagickPixelIterator\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    (*internpix).initialized = 1 as ::core::ffi::c_int != 0;
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickPixelIterator_rewind(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internpix: *mut php_imagickpixeliterator_object = ::core::ptr::null_mut::<
        php_imagickpixeliterator_object,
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
    internpix = php_imagickpixeliterator_fetch_object(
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
    if !(*internpix).initialized {
        php_imagick_throw_exception(
            IMAGICKPIXELITERATOR_CLASS,
            b"ImagickPixelIterator is not initialized correctly\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    PixelResetIterator((*internpix).pixel_iterator);
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickPixelIterator_resetIterator(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internpix: *mut php_imagickpixeliterator_object = ::core::ptr::null_mut::<
        php_imagickpixeliterator_object,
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
    internpix = php_imagickpixeliterator_fetch_object(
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
    if !(*internpix).initialized {
        php_imagick_throw_exception(
            IMAGICKPIXELITERATOR_CLASS,
            b"ImagickPixelIterator is not initialized correctly\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    PixelResetIterator((*internpix).pixel_iterator);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickPixelIterator_syncIterator(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internpix: *mut php_imagickpixeliterator_object = ::core::ptr::null_mut::<
        php_imagickpixeliterator_object,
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
    internpix = php_imagickpixeliterator_fetch_object(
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
    if !(*internpix).initialized {
        php_imagick_throw_exception(
            IMAGICKPIXELITERATOR_CLASS,
            b"ImagickPixelIterator is not initialized correctly\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    PixelSyncIterator((*internpix).pixel_iterator);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickPixelIterator_setIteratorFirstRow(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internpix: *mut php_imagickpixeliterator_object = ::core::ptr::null_mut::<
        php_imagickpixeliterator_object,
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
    internpix = php_imagickpixeliterator_fetch_object(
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
    if !(*internpix).initialized {
        php_imagick_throw_exception(
            IMAGICKPIXELITERATOR_CLASS,
            b"ImagickPixelIterator is not initialized correctly\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    PixelSetFirstIteratorRow((*internpix).pixel_iterator);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickPixelIterator_setIteratorLastRow(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internpix: *mut php_imagickpixeliterator_object = ::core::ptr::null_mut::<
        php_imagickpixeliterator_object,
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
    internpix = php_imagickpixeliterator_fetch_object(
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
    if !(*internpix).initialized {
        php_imagick_throw_exception(
            IMAGICKPIXELITERATOR_CLASS,
            b"ImagickPixelIterator is not initialized correctly\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    PixelSetLastIteratorRow((*internpix).pixel_iterator);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickPixelIterator_getPixelIterator(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut pixel_it: *mut PixelIterator = ::core::ptr::null_mut::<PixelIterator>();
    let mut magick_object: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"O\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut magick_object,
        php_imagick_sc_entry,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object((*magick_object).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*intern).magick_wand.is_null()) {
        php_imagick_throw_exception(
            IMAGICKPIXELITERATOR_CLASS,
            b"Invalid Imagick object passed\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    pixel_it = NewPixelIterator((*intern).magick_wand);
    if php_zend_type_core::ptr_is_absent(pixel_it.is_null()) {
        php_imagick_throw_exception(
            IMAGICKPIXELITERATOR_CLASS,
            b"Can not allocate ImagickPixelIterator\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    php_imagick_pixel_iterator_new(pixel_it, return_value);
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickPixelIterator_newPixelIterator(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut pixel_it: *mut PixelIterator = ::core::ptr::null_mut::<PixelIterator>();
    let mut magick_object: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut internpix: *mut php_imagickpixeliterator_object = ::core::ptr::null_mut::<
        php_imagickpixeliterator_object,
    >();
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"O\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut magick_object,
        php_imagick_sc_entry,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    zend_error(
        E_DEPRECATED,
        b"%s::%s is deprecated. %s::%s should be used instead\0" as *const u8
            as *const ::core::ffi::c_char,
        b"ImagickPixelIterator\0" as *const u8 as *const ::core::ffi::c_char,
        b"newPixelIterator\0" as *const u8 as *const ::core::ffi::c_char,
        b"ImagickPixelIterator\0" as *const u8 as *const ::core::ffi::c_char,
        b"getPixelIterator\0" as *const u8 as *const ::core::ffi::c_char,
    );
    internpix = php_imagickpixeliterator_fetch_object(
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
    intern = php_imagick_fetch_object((*magick_object).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*intern).magick_wand.is_null()) {
        php_imagick_throw_exception(
            IMAGICKPIXELITERATOR_CLASS,
            b"Invalid Imagick object passed\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    pixel_it = NewPixelIterator((*intern).magick_wand);
    if php_zend_type_core::ptr_is_absent(pixel_it.is_null()) {
        php_imagick_throw_exception(
            IMAGICKPIXELITERATOR_CLASS,
            b"Can not allocate ImagickPixelIterator\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::value_is_nonzero((*internpix).initialized as ::core::ffi::c_int)
        && php_zend_type_core::ptr_is_present((*internpix).pixel_iterator.is_null())
    {
        DestroyPixelIterator((*internpix).pixel_iterator);
    }
    (*internpix).pixel_iterator = pixel_it;
    (*internpix).initialized = 1 as ::core::ffi::c_int != 0;
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickPixelIterator_getPixelRegionIterator(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut pixel_it: *mut PixelIterator = ::core::ptr::null_mut::<PixelIterator>();
    let mut magick_object: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut x: ::core::ffi::c_long = 0;
    let mut y: ::core::ffi::c_long = 0;
    let mut columns: ::core::ffi::c_long = 0;
    let mut rows: ::core::ffi::c_long = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"Ollll\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut magick_object,
        php_imagick_sc_entry,
        &raw mut x,
        &raw mut y,
        &raw mut columns,
        &raw mut rows,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = php_imagick_fetch_object((*magick_object).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*intern).magick_wand.is_null()) {
        php_imagick_throw_exception(
            IMAGICKPIXELITERATOR_CLASS,
            b"Invalid Imagick object passed\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    pixel_it = NewPixelRegionIterator(
        (*intern).magick_wand,
        x as ssize_t,
        y as ssize_t,
        columns as size_t,
        rows as size_t,
    );
    if php_zend_type_core::ptr_is_absent(pixel_it.is_null()) {
        php_imagick_throw_exception(
            IMAGICKPIXELITERATOR_CLASS,
            b"Can not allocate ImagickPixelIterator\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    php_imagick_pixel_iterator_new(pixel_it, return_value);
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickPixelIterator_newPixelRegionIterator(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut pixel_it: *mut PixelIterator = ::core::ptr::null_mut::<PixelIterator>();
    let mut magick_object: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut internpix: *mut php_imagickpixeliterator_object = ::core::ptr::null_mut::<
        php_imagickpixeliterator_object,
    >();
    let mut intern: *mut php_imagick_object = ::core::ptr::null_mut::<
        php_imagick_object,
    >();
    let mut x: ::core::ffi::c_long = 0;
    let mut y: ::core::ffi::c_long = 0;
    let mut columns: ::core::ffi::c_long = 0;
    let mut rows: ::core::ffi::c_long = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"Ollll\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut magick_object,
        php_imagick_sc_entry,
        &raw mut x,
        &raw mut y,
        &raw mut columns,
        &raw mut rows,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    zend_error(
        E_DEPRECATED,
        b"%s::%s is deprecated. %s::%s should be used instead\0" as *const u8
            as *const ::core::ffi::c_char,
        b"ImagickPixelIterator\0" as *const u8 as *const ::core::ffi::c_char,
        b"newPixelRegionIterator\0" as *const u8 as *const ::core::ffi::c_char,
        b"ImagickPixelIterator\0" as *const u8 as *const ::core::ffi::c_char,
        b"getPixelRegionIterator\0" as *const u8 as *const ::core::ffi::c_char,
    );
    internpix = php_imagickpixeliterator_fetch_object(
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
    intern = php_imagick_fetch_object((*magick_object).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*intern).magick_wand.is_null()) {
        php_imagick_throw_exception(
            IMAGICKPIXELITERATOR_CLASS,
            b"Invalid Imagick object passed\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_imagick_ensure_not_empty((*intern).magick_wand) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return;
    }
    pixel_it = NewPixelRegionIterator(
        (*intern).magick_wand,
        x as ssize_t,
        y as ssize_t,
        columns as size_t,
        rows as size_t,
    );
    if php_zend_type_core::ptr_is_absent(pixel_it.is_null()) {
        php_imagick_throw_exception(
            IMAGICKPIXELITERATOR_CLASS,
            b"Can not allocate ImagickPixelIterator\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::value_is_nonzero((*internpix).initialized as ::core::ffi::c_int)
        && php_zend_type_core::ptr_is_present((*internpix).pixel_iterator.is_null())
    {
        DestroyPixelIterator((*internpix).pixel_iterator);
    }
    (*internpix).pixel_iterator = pixel_it;
    (*internpix).initialized = 1 as ::core::ffi::c_int != 0;
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickPixelIterator_getIteratorRow(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internpix: *mut php_imagickpixeliterator_object = ::core::ptr::null_mut::<
        php_imagickpixeliterator_object,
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
    internpix = php_imagickpixeliterator_fetch_object(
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
    if !(*internpix).initialized {
        php_imagick_throw_exception(
            IMAGICKPIXELITERATOR_CLASS,
            b"ImagickPixelIterator is not initialized correctly\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = PixelGetIteratorRow((*internpix).pixel_iterator)
        as ::core::ffi::c_long as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickPixelIterator_setIteratorRow(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internpix: *mut php_imagickpixeliterator_object = ::core::ptr::null_mut::<
        php_imagickpixeliterator_object,
    >();
    let mut status: MagickBooleanType = MagickFalse;
    let mut row: zend_long = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut row,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    internpix = php_imagickpixeliterator_fetch_object(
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
    if !(*internpix).initialized {
        php_imagick_throw_exception(
            IMAGICKPIXELITERATOR_CLASS,
            b"ImagickPixelIterator is not initialized correctly\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    status = PixelSetIteratorRow((*internpix).pixel_iterator, row as ssize_t);
    if status as ::core::ffi::c_uint
        == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagickpixeliterator_exception(
            (*internpix).pixel_iterator,
            b"Unable to set iterator row\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
unsafe extern "C" fn s_pixelwands_to_zval(
    mut wand_array: *mut *mut PixelWand,
    mut num_wands: ::core::ffi::c_ulong,
    mut return_value: *mut zval,
) {
    let mut internp: *mut php_imagickpixel_object = ::core::ptr::null_mut::<
        php_imagickpixel_object,
    >();
    let mut obj: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut i: ::core::ffi::c_ulong = 0;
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
    i = 0 as ::core::ffi::c_ulong;
    while i < num_wands {
        object_init_ex(&raw mut obj, php_imagickpixel_sc_entry);
        internp = php_imagickpixel_fetch_object(obj.value.obj as *mut zend_object);
        (*internp).initialized_via_iterator = 1 as ::core::ffi::c_int != 0;
        php_imagick_replace_pixelwand(internp, *wand_array.offset(i as isize));
        add_next_index_zval(return_value, &raw mut obj);
        i = i.wrapping_add(1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickPixelIterator_getPreviousIteratorRow(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internpix: *mut php_imagickpixeliterator_object = ::core::ptr::null_mut::<
        php_imagickpixeliterator_object,
    >();
    let mut wand_array: *mut *mut PixelWand = ::core::ptr::null_mut::<*mut PixelWand>();
    let mut num_wands: size_t = 0;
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
    internpix = php_imagickpixeliterator_fetch_object(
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
    if !(*internpix).initialized {
        php_imagick_throw_exception(
            IMAGICKPIXELITERATOR_CLASS,
            b"ImagickPixelIterator is not initialized correctly\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    wand_array = PixelGetPreviousIteratorRow(
        (*internpix).pixel_iterator,
        &raw mut num_wands,
    );
    if php_zend_type_core::ptr_is_absent(wand_array.is_null()) {
        (*return_value).u1.type_info = IS_NULL as uint32_t;
        return;
    }
    s_pixelwands_to_zval(wand_array, num_wands as ::core::ffi::c_ulong, return_value);
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickPixelIterator_getCurrentIteratorRow(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internpix: *mut php_imagickpixeliterator_object = ::core::ptr::null_mut::<
        php_imagickpixeliterator_object,
    >();
    let mut wand_array: *mut *mut PixelWand = ::core::ptr::null_mut::<*mut PixelWand>();
    let mut num_wands: size_t = 0;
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
    internpix = php_imagickpixeliterator_fetch_object(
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
    if !(*internpix).initialized {
        php_imagick_throw_exception(
            IMAGICKPIXELITERATOR_CLASS,
            b"ImagickPixelIterator is not initialized correctly\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    wand_array = PixelGetCurrentIteratorRow(
        (*internpix).pixel_iterator,
        &raw mut num_wands,
    );
    if php_zend_type_core::ptr_is_absent(wand_array.is_null()) {
        (*return_value).u1.type_info = IS_NULL as uint32_t;
        return;
    }
    s_pixelwands_to_zval(wand_array, num_wands as ::core::ffi::c_ulong, return_value);
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickPixelIterator_next(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internpix: *mut php_imagickpixeliterator_object = ::core::ptr::null_mut::<
        php_imagickpixeliterator_object,
    >();
    let mut num_wands: size_t = 0;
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
    internpix = php_imagickpixeliterator_fetch_object(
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
    if !(*internpix).initialized {
        php_imagick_throw_exception(
            IMAGICKPIXELITERATOR_CLASS,
            b"ImagickPixelIterator is not initialized correctly\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    PixelGetNextIteratorRow((*internpix).pixel_iterator, &raw mut num_wands);
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickPixelIterator_getNextIteratorRow(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internpix: *mut php_imagickpixeliterator_object = ::core::ptr::null_mut::<
        php_imagickpixeliterator_object,
    >();
    let mut wand_array: *mut *mut PixelWand = ::core::ptr::null_mut::<*mut PixelWand>();
    let mut num_wands: size_t = 0;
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
    internpix = php_imagickpixeliterator_fetch_object(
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
    if !(*internpix).initialized {
        php_imagick_throw_exception(
            IMAGICKPIXELITERATOR_CLASS,
            b"ImagickPixelIterator is not initialized correctly\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    wand_array = PixelGetNextIteratorRow(
        (*internpix).pixel_iterator,
        &raw mut num_wands,
    );
    if php_zend_type_core::ptr_is_absent(wand_array.is_null()) {
        (*return_value).u1.type_info = IS_NULL as uint32_t;
        return;
    }
    s_pixelwands_to_zval(wand_array, num_wands as ::core::ffi::c_ulong, return_value);
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickPixelIterator_clear(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internpix: *mut php_imagickpixeliterator_object = ::core::ptr::null_mut::<
        php_imagickpixeliterator_object,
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
    internpix = php_imagickpixeliterator_fetch_object(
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
    if !(*internpix).initialized {
        php_imagick_throw_exception(
            IMAGICKPIXELITERATOR_CLASS,
            b"ImagickPixelIterator is not initialized correctly\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    ClearPixelIterator((*internpix).pixel_iterator);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ImagickPixelIterator_valid(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut internpix: *mut php_imagickpixeliterator_object = ::core::ptr::null_mut::<
        php_imagickpixeliterator_object,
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
    internpix = php_imagickpixeliterator_fetch_object(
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
    if !(*internpix).initialized {
        php_imagick_throw_exception(
            IMAGICKPIXELITERATOR_CLASS,
            b"ImagickPixelIterator is not initialized correctly\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if PixelSetIteratorRow(
        (*internpix).pixel_iterator,
        PixelGetIteratorRow((*internpix).pixel_iterator),
    ) as u64 != 0
    {
        (*return_value).u1.type_info = IS_TRUE as uint32_t;
        return;
    }
    (*return_value).u1.type_info = IS_FALSE as uint32_t;
}
pub const E_DEPRECATED: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 13 as ::core::ffi::c_long;
