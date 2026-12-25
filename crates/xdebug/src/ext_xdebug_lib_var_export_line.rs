#[repr(C)]
pub struct _zend_unserialize_data {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _zend_serialize_data {
    _private: [u8; 0],
}
extern "C" {
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn zend_array_destroy(ht: *mut HashTable);
    fn zend_rsrc_list_get_rsrc_type(
        res: *mut zend_resource,
    ) -> *const ::core::ffi::c_char;
    static mut core_globals: _php_core_globals;
    fn php_addcslashes_str(
        str: *const ::core::ffi::c_char,
        len: size_t,
        what: *const ::core::ffi::c_char,
        what_len: size_t,
    ) -> *mut zend_string;
    fn php_addcslashes(
        str: *mut zend_string,
        what: *const ::core::ffi::c_char,
        what_len: size_t,
    ) -> *mut zend_string;
    fn xdebug_str_add(
        xs: *mut xdebug_str,
        str: *const ::core::ffi::c_char,
        f: ::core::ffi::c_int,
    );
    fn xdebug_str_addl(
        xs: *mut xdebug_str,
        str: *const ::core::ffi::c_char,
        le: ::core::ffi::c_int,
        f: ::core::ffi::c_int,
    );
    fn xdebug_str_add_str(xs: *mut xdebug_str, str: *const xdebug_str);
    fn xdebug_str_add_zstr(xs: *mut xdebug_str, str: *const zend_string);
    fn xdebug_str_add_fmt(xs: *mut xdebug_str, fmt: *const ::core::ffi::c_char, ...);
    fn xdebug_str_addc(xs: *mut xdebug_str, letter: ::core::ffi::c_char);
    fn xdebug_str_chop(xs: *mut xdebug_str, c: size_t);
    fn xdebug_str_new() -> *mut xdebug_str;
    fn xdebug_str_free(s: *mut xdebug_str);
    fn xdebug_zend_hash_is_recursive(ht: *mut HashTable) -> zend_bool;
    fn xdebug_zend_hash_apply_protection_begin(ht: *mut HashTable) -> zend_bool;
    fn xdebug_zend_hash_apply_protection_end(ht: *mut HashTable) -> zend_bool;
    fn xdebug_var_export_options_from_ini() -> *mut xdebug_var_export_options;
    fn xdebug_get_property_type(object: *mut zval, val: *mut zval) -> *mut xdebug_str;
    fn xdebug_get_property_info(
        mangled_property: *mut ::core::ffi::c_char,
        mangled_len: ::core::ffi::c_int,
        modifier: *mut *const ::core::ffi::c_char,
        class_name: *mut *mut ::core::ffi::c_char,
    ) -> *mut xdebug_str;
    fn xdebug_objdebug_pp(
        zval_pp: *mut *mut zval,
        flags: ::core::ffi::c_int,
    ) -> *mut HashTable;
    fn xdebug_add_variable_attributes(
        str: *mut xdebug_str,
        struc: *mut zval,
        fancy: zend_bool,
    );
}
pub type size_t = usize;
pub type __uint8_t = u8;
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __uint64_t = u64;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_core_globals {
    pub output_buffering: zend_long,
    pub implicit_flush: bool,
    pub enable_dl: bool,
    pub display_errors: uint8_t,
    pub display_startup_errors: bool,
    pub log_errors: bool,
    pub ignore_repeated_errors: bool,
    pub ignore_repeated_source: bool,
    pub report_memleaks: bool,
    pub output_handler: *mut ::core::ffi::c_char,
    pub unserialize_callback_func: *mut ::core::ffi::c_char,
    pub serialize_precision: zend_long,
    pub memory_limit: zend_long,
    pub max_memory_limit: zend_long,
    pub max_input_time: zend_long,
    pub error_log: *mut ::core::ffi::c_char,
    pub doc_root: *mut ::core::ffi::c_char,
    pub user_dir: *mut ::core::ffi::c_char,
    pub include_path: *mut ::core::ffi::c_char,
    pub open_basedir: *mut ::core::ffi::c_char,
    pub open_basedir_modified: bool,
    pub extension_dir: *mut ::core::ffi::c_char,
    pub php_binary: *mut ::core::ffi::c_char,
    pub sys_temp_dir: *mut ::core::ffi::c_char,
    pub upload_tmp_dir: *mut ::core::ffi::c_char,
    pub upload_max_filesize: zend_long,
    pub error_append_string: *mut ::core::ffi::c_char,
    pub error_prepend_string: *mut ::core::ffi::c_char,
    pub auto_prepend_file: *mut ::core::ffi::c_char,
    pub auto_append_file: *mut ::core::ffi::c_char,
    pub input_encoding: *mut ::core::ffi::c_char,
    pub internal_encoding: *mut ::core::ffi::c_char,
    pub output_encoding: *mut ::core::ffi::c_char,
    pub arg_separator: arg_separators,
    pub variables_order: *mut ::core::ffi::c_char,
    pub rfc1867_protected_variables: HashTable,
    pub connection_status: ::core::ffi::c_short,
    pub ignore_user_abort: bool,
    pub header_is_being_sent: ::core::ffi::c_uchar,
    pub tick_functions: zend_llist,
    pub http_globals: [zval; 6],
    pub expose_php: bool,
    pub register_argc_argv: bool,
    pub auto_globals_jit: bool,
    pub html_errors: bool,
    pub xmlrpc_errors: bool,
    pub docref_root: *mut ::core::ffi::c_char,
    pub docref_ext: *mut ::core::ffi::c_char,
    pub xmlrpc_error_number: zend_long,
    pub activated_auto_globals: [bool; 8],
    pub modules_activated: bool,
    pub file_uploads: bool,
    pub during_request_startup: bool,
    pub allow_url_fopen: bool,
    pub enable_post_data_reading: bool,
    pub report_zend_debug: bool,
    pub last_error_type: ::core::ffi::c_int,
    pub last_error_lineno: ::core::ffi::c_int,
    pub last_error_message: *mut zend_string,
    pub last_error_file: *mut zend_string,
    pub php_sys_temp_dir: *mut ::core::ffi::c_char,
    pub max_input_nesting_level: zend_long,
    pub max_input_vars: zend_long,
    pub user_ini_filename: *mut ::core::ffi::c_char,
    pub user_ini_cache_ttl: zend_long,
    pub request_order: *mut ::core::ffi::c_char,
    pub mail_log: *mut ::core::ffi::c_char,
    pub mail_cr_lf_mode: *mut zend_string,
    pub mail_x_header: bool,
    pub mail_mixed_lf_and_crlf: bool,
    pub in_error_log: bool,
    pub allow_url_include: bool,
    pub in_user_include: bool,
    pub have_called_openlog: bool,
    pub syslog_facility: zend_long,
    pub syslog_ident: *mut ::core::ffi::c_char,
    pub syslog_filter: zend_long,
    pub error_log_mode: zend_long,
}
pub type arg_separators = _arg_separators;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _arg_separators {
    pub output: *mut zend_string,
    pub input: *mut zend_string,
}
pub type zend_bool = bool;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct xdebug_str {
    pub l: size_t,
    pub a: size_t,
    pub d: *mut ::core::ffi::c_char,
    pub rc: size_t,
    pub is_static: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct xdebug_var_runtime_page {
    pub page: ::core::ffi::c_int,
    pub current_element_nr: ::core::ffi::c_int,
    pub start_element_nr: ::core::ffi::c_int,
    pub end_element_nr: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct xdebug_var_export_options {
    pub max_children: ::core::ffi::c_int,
    pub max_data: ::core::ffi::c_int,
    pub max_depth: ::core::ffi::c_int,
    pub show_hidden: ::core::ffi::c_int,
    pub extended_properties: ::core::ffi::c_int,
    pub encode_as_extended_property: ::core::ffi::c_int,
    pub show_location: ::core::ffi::c_int,
    pub runtime: *mut xdebug_var_runtime_page,
    pub no_decoration: ::core::ffi::c_int,
}
pub const IS_UNDEF: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_FALSE: ::core::ffi::c_int = 2;
pub const IS_TRUE: ::core::ffi::c_int = 3;
pub const IS_LONG: ::core::ffi::c_int = 4;
pub const IS_DOUBLE: ::core::ffi::c_int = 5;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const IS_OBJECT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const IS_RESOURCE: ::core::ffi::c_int = 9;
pub const IS_REFERENCE: ::core::ffi::c_int = 10;
pub const IS_INDIRECT: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_get_type(mut pz: *const zval) -> uint8_t {
    return (*pz).u1.v.type_0;
}
pub const GC_FLAGS_MASK: ::core::ffi::c_int = 0x3f0 as ::core::ffi::c_int;
pub const GC_FLAGS_SHIFT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_gc_flags(mut gc_type_info: uint32_t) -> uint32_t {
    return gc_type_info >> GC_FLAGS_SHIFT
        & (GC_FLAGS_MASK >> GC_FLAGS_SHIFT) as uint32_t;
}
pub const GC_IMMUTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 6 as ::core::ffi::c_int;
pub const IS_STR_INTERNED: ::core::ffi::c_int = GC_IMMUTABLE;
pub const IS_ARRAY_IMMUTABLE: ::core::ffi::c_int = GC_IMMUTABLE;
pub const IS_OBJ_LAZY_UNINITIALIZED: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 31 as ::core::ffi::c_int;
pub const IS_OBJ_LAZY_PROXY: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 30 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_gc_delref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_sub(1);
    return (*p).refcount;
}
pub const ZEND_ACC_ENUM: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 28 as ::core::ffi::c_int;
pub const ZEND_INTERNAL_CLASS: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_object_is_lazy(mut obj: *const zend_object) -> bool {
    return (*obj).extra_flags
        & (IS_OBJ_LAZY_UNINITIALIZED as uint32_t | IS_OBJ_LAZY_PROXY as uint32_t) != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_lazy_object_initialized(mut obj: *const zend_object) -> bool {
    return php_zend_type_core::flags_are_clear((*obj).extra_flags, IS_OBJ_LAZY_UNINITIALIZED as uint32_t);
}
#[inline(always)]
unsafe extern "C" fn zend_string_release(mut s: *mut zend_string) {
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        if zend_gc_delref(&raw mut (*s).gc) == 0 as uint32_t {
            if zval_gc_flags((*s).gc.u.type_info)
                & ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int) as uint32_t != 0
            {
                free(s as *mut ::core::ffi::c_void);
            } else {
                _efree(s as *mut ::core::ffi::c_void);
            };
        }
    }
}
pub const HASH_FLAG_PACKED: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 2 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_array_release(mut array: *mut zend_array) {
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*array).gc.u.type_info), IS_ARRAY_IMMUTABLE as uint32_t) {
        if zend_gc_delref(&raw mut (*array).gc) == 0 as uint32_t {
            zend_array_destroy(array as *mut HashTable);
        }
    }
}
#[inline(always)]
unsafe extern "C" fn zend_enum_fetch_case_name(mut zobj: *mut zend_object) -> *mut zval {
    return (&raw mut (*zobj).properties_table as *mut zval)
        .offset(0 as ::core::ffi::c_int as isize) as *mut zval;
}
#[inline(always)]
unsafe extern "C" fn zend_enum_fetch_case_value(
    mut zobj: *mut zend_object,
) -> *mut zval {
    return (&raw mut (*zobj).properties_table as *mut zval)
        .offset(1 as ::core::ffi::c_int as isize) as *mut zval;
}
pub const XDEBUG_INT_FMT: [::core::ffi::c_char; 5] = unsafe {
    ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"%lld\0")
};
pub const XDEBUG_VAR_OBJDEBUG_USE_DEBUGINFO: ::core::ffi::c_int = 0x1
    as ::core::ffi::c_int;
pub const XDEBUG_VAR_ATTR_TEXT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
unsafe extern "C" fn xdebug_array_element_export(
    mut zv_nptr: *mut zval,
    mut index_key: zend_ulong,
    mut hash_key: *mut zend_string,
    mut level: ::core::ffi::c_int,
    mut str: *mut xdebug_str,
    mut debug_zval: ::core::ffi::c_int,
    mut options: *mut xdebug_var_export_options,
) -> ::core::ffi::c_int {
    let mut zv: *mut *mut zval = &raw mut zv_nptr;
    if (*(*options).runtime.offset(level as isize)).current_element_nr
        >= (*(*options).runtime.offset(level as isize)).start_element_nr
        && (*(*options).runtime.offset(level as isize)).current_element_nr
            < (*(*options).runtime.offset(level as isize)).end_element_nr
    {
        if php_zend_type_core::ptr_is_absent(hash_key.is_null()) {
            xdebug_str_add_fmt(
                str,
                b"%lld => \0" as *const u8 as *const ::core::ffi::c_char,
                index_key,
            );
        } else {
            let mut tmp_zstr: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
            tmp_zstr = php_addcslashes(
                hash_key,
                b"'\\\0..\x1F\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                7 as size_t,
            );
            xdebug_str_addc(str, '\'' as i32 as ::core::ffi::c_char);
            xdebug_str_add_zstr(str, tmp_zstr);
            xdebug_str_addl(
                str,
                b"' => \0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as usize)
                    .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
            zend_string_release(tmp_zstr as *mut zend_string);
        }
        xdebug_var_export_line(
            zv,
            str,
            level + 2 as ::core::ffi::c_int,
            debug_zval,
            options,
        );
        xdebug_str_addl(
            str,
            b", \0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
    }
    if (*(*options).runtime.offset(level as isize)).current_element_nr
        == (*(*options).runtime.offset(level as isize)).end_element_nr
    {
        xdebug_str_addl(
            str,
            b"..., \0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
    }
    let ref mut fresh1 = (*(*options).runtime.offset(level as isize)).current_element_nr;
    *fresh1 += 1;
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn xdebug_object_element_export(
    mut object: *mut zval,
    mut zv_nptr: *mut zval,
    mut index_key: zend_ulong,
    mut hash_key: *mut zend_string,
    mut level: ::core::ffi::c_int,
    mut str: *mut xdebug_str,
    mut debug_zval: ::core::ffi::c_int,
    mut options: *mut xdebug_var_export_options,
    mut class_name: *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut zv: *mut *mut zval = &raw mut zv_nptr;
    if (*(*options).runtime.offset(level as isize)).current_element_nr
        >= (*(*options).runtime.offset(level as isize)).start_element_nr
        && (*(*options).runtime.offset(level as isize)).current_element_nr
            < (*(*options).runtime.offset(level as isize)).end_element_nr
    {
        if php_zend_type_core::ptr_is_present(hash_key.is_null()) {
            let mut property_name: *mut xdebug_str = ::core::ptr::null_mut::<
                xdebug_str,
            >();
            let mut property_type: *mut xdebug_str = ::core::ptr::null_mut::<
                xdebug_str,
            >();
            let mut prop_class_name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                ::core::ffi::c_char,
            >();
            let mut modifier: *const ::core::ffi::c_char = ::core::ptr::null::<
                ::core::ffi::c_char,
            >();
            property_type = xdebug_get_property_type(object, zv_nptr);
            property_name = xdebug_get_property_info(
                &raw mut (*hash_key).val as *mut ::core::ffi::c_char,
                (*hash_key).len.wrapping_add(1 as size_t) as ::core::ffi::c_int,
                &raw mut modifier,
                &raw mut prop_class_name,
            );
            xdebug_str_add(str, modifier, 0 as ::core::ffi::c_int);
            if php_zend_type_core::ptr_is_present(property_type.is_null()) {
                xdebug_str_addc(str, ' ' as i32 as ::core::ffi::c_char);
                xdebug_str_add_str(str, property_type);
            }
            xdebug_str_addl(
                str,
                b" $\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as usize)
                    .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
            if strcmp(modifier, b"private\0" as *const u8 as *const ::core::ffi::c_char)
                != 0 as ::core::ffi::c_int
                || strcmp(class_name, prop_class_name) == 0 as ::core::ffi::c_int
            {
                xdebug_str_add_str(str, property_name);
                xdebug_str_addl(
                    str,
                    b" = \0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as usize)
                        .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                    0 as ::core::ffi::c_int,
                );
            } else {
                xdebug_str_addc(str, '{' as i32 as ::core::ffi::c_char);
                xdebug_str_add(str, prop_class_name, 0 as ::core::ffi::c_int);
                xdebug_str_addc(str, '}' as i32 as ::core::ffi::c_char);
                xdebug_str_add_str(str, property_name);
                xdebug_str_addl(
                    str,
                    b" = \0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as usize)
                        .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                    0 as ::core::ffi::c_int,
                );
            }
            if php_zend_type_core::ptr_is_present(property_type.is_null()) {
                xdebug_str_free(property_type);
            }
            xdebug_str_free(property_name);
            free(prop_class_name as *mut ::core::ffi::c_void);
        } else {
            xdebug_str_add_fmt(
                str,
                b"public $%d = \0" as *const u8 as *const ::core::ffi::c_char,
                index_key,
            );
        }
        xdebug_var_export_line(
            zv,
            str,
            level + 2 as ::core::ffi::c_int,
            debug_zval,
            options,
        );
        xdebug_str_addl(
            str,
            b"; \0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
    }
    if (*(*options).runtime.offset(level as isize)).current_element_nr
        == (*(*options).runtime.offset(level as isize)).end_element_nr
    {
        xdebug_str_addl(
            str,
            b"...; \0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
    }
    let ref mut fresh0 = (*(*options).runtime.offset(level as isize)).current_element_nr;
    *fresh0 += 1;
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_var_export_line(
    mut struc: *mut *mut zval,
    mut str: *mut xdebug_str,
    mut level: ::core::ffi::c_int,
    mut debug_zval: ::core::ffi::c_int,
    mut options: *mut xdebug_var_export_options,
) {
    let mut myht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut num: zend_ulong = 0;
    let mut key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut val: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut tmpz: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut z_type: ::core::ffi::c_int = 0;
    if php_zend_type_core::ptr_is_absent(struc.is_null()) || php_zend_type_core::ptr_is_absent((*struc).is_null()) {
        return;
    }
    z_type = zval_get_type(*struc) as ::core::ffi::c_int;
    if php_zend_type_core::value_is_nonzero(debug_zval) {
        xdebug_add_variable_attributes(str, *struc, php_zend_type_core::value_is_nonzero(XDEBUG_VAR_ATTR_TEXT));
    }
    if z_type == IS_INDIRECT {
        tmpz = (**struc).value.zv as *mut zval;
        struc = &raw mut tmpz;
        z_type = zval_get_type(*struc) as ::core::ffi::c_int;
    }
    if z_type == IS_REFERENCE {
        tmpz = &raw mut (*(**struc).value.ref_0).val as *mut zval;
        struc = &raw mut tmpz;
        z_type = zval_get_type(*struc) as ::core::ffi::c_int;
    }
    match z_type {
        IS_TRUE => {
            xdebug_str_addl(
                str,
                b"TRUE\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize)
                    .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
        }
        IS_FALSE => {
            xdebug_str_addl(
                str,
                b"FALSE\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as usize)
                    .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
        }
        IS_NULL => {
            xdebug_str_addl(
                str,
                b"NULL\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize)
                    .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
        }
        IS_LONG => {
            xdebug_str_add_fmt(str, XDEBUG_INT_FMT.as_ptr(), (**struc).value.lval);
        }
        IS_DOUBLE => {
            xdebug_str_add_fmt(
                str,
                b"%.*H\0" as *const u8 as *const ::core::ffi::c_char,
                core_globals.serialize_precision as ::core::ffi::c_int,
                (**struc).value.dval,
            );
        }
        IS_STRING => {
            if php_zend_type_core::value_is_nonzero((*options).no_decoration) {
                xdebug_str_add_zstr(str, (**struc).value.str_0);
            } else if (*(**struc).value.str_0).len <= (*options).max_data as size_t {
                let mut tmp_zstr: *mut zend_string = ::core::ptr::null_mut::<
                    zend_string,
                >();
                tmp_zstr = php_addcslashes(
                    (**struc).value.str_0 as *mut zend_string,
                    b"'\\\0..\x1F\0" as *const u8 as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char,
                    7 as size_t,
                );
                xdebug_str_addc(str, '\'' as i32 as ::core::ffi::c_char);
                xdebug_str_add_zstr(str, tmp_zstr);
                xdebug_str_addc(str, '\'' as i32 as ::core::ffi::c_char);
                zend_string_release(tmp_zstr as *mut zend_string);
            } else {
                let mut tmp_zstr_0: *mut zend_string = php_addcslashes_str(
                    &raw mut (*(**struc).value.str_0).val as *mut ::core::ffi::c_char,
                    (*options).max_data as size_t,
                    b"'\\\0..\x1F\0" as *const u8 as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char,
                    7 as size_t,
                );
                xdebug_str_addc(str, '\'' as i32 as ::core::ffi::c_char);
                xdebug_str_add_zstr(str, tmp_zstr_0);
                xdebug_str_addl(
                    str,
                    b"'...\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize)
                        .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                    0 as ::core::ffi::c_int,
                );
                zend_string_release(tmp_zstr_0 as *mut zend_string);
            }
        }
        IS_ARRAY => {
            myht = (**struc).value.arr as *mut HashTable;
            if !xdebug_zend_hash_is_recursive(myht) {
                if php_zend_type_core::value_is_nonzero(debug_zval) {
                    xdebug_str_addl(
                        str,
                        b"array (\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                            .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                        0 as ::core::ffi::c_int,
                    );
                } else {
                    xdebug_str_addc(str, '[' as i32 as ::core::ffi::c_char);
                }
                if level <= (*options).max_depth {
                    (*(*options).runtime.offset(level as isize)).current_element_nr = 0
                        as ::core::ffi::c_int;
                    (*(*options).runtime.offset(level as isize)).start_element_nr = 0
                        as ::core::ffi::c_int;
                    (*(*options).runtime.offset(level as isize)).end_element_nr = (*options)
                        .max_children;
                    xdebug_zend_hash_apply_protection_begin(myht);
                    let mut __ht: *const HashTable = myht;
                    let mut __h: zend_ulong = 0;
                    let mut __key: *mut zend_string = ::core::ptr::null_mut::<
                        zend_string,
                    >();
                    let mut _idx: uint32_t = 0 as uint32_t;
                    let mut _size: size_t = (::core::mem::size_of::<zval>() as size_t)
                        .wrapping_add(
                            ((!(*__ht).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t)
                                .wrapping_mul(
                                    (::core::mem::size_of::<Bucket>() as size_t)
                                        .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                                        .wrapping_div(HASH_FLAG_PACKED as size_t),
                                ),
                        );
                    let mut __z: *mut zval = ((*__ht).c2rust_unnamed.arPacked
                        as *mut ::core::ffi::c_char)
                        .offset((_idx as size_t).wrapping_mul(_size) as isize)
                        as *mut zval;
                    let mut _count: uint32_t = (*__ht).nNumUsed.wrapping_sub(_idx);
                    while php_zend_type_core::value_is_positive(_count) {
                        let mut _z: *mut zval = __z;
                        if php_zend_type_core::flags_any_set((*__ht).u.flags, HASH_FLAG_PACKED as uint32_t)
                        {
                            __z = __z.offset(1);
                            __h = _idx as zend_ulong;
                            _idx = _idx.wrapping_add(1);
                        } else {
                            let mut _p: *mut Bucket = __z as *mut Bucket;
                            __z = &raw mut (*_p.offset(1 as ::core::ffi::c_int as isize))
                                .val as *mut zval;
                            __h = (*_p).h;
                            __key = (*_p).key as *mut zend_string;
                            if 1 as ::core::ffi::c_int != 0
                                && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT
                            {
                                _z = (*_z).value.zv as *mut zval;
                            }
                        }
                        if !((zval_get_type(_z) as ::core::ffi::c_int
                            == 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                            as ::core::ffi::c_long != 0)
                        {
                            num = __h;
                            key = __key;
                            val = _z;
                            xdebug_array_element_export(
                                val,
                                num,
                                key,
                                level,
                                str,
                                debug_zval,
                                options,
                            );
                        }
                        _count = _count.wrapping_sub(1);
                    }
                    xdebug_zend_hash_apply_protection_end(myht);
                    if php_zend_type_core::value_is_positive((*myht).nNumOfElements) {
                        xdebug_str_chop(str, 2 as size_t);
                    }
                } else {
                    xdebug_str_addl(
                        str,
                        b"...\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as usize)
                            .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                        0 as ::core::ffi::c_int,
                    );
                }
                xdebug_str_addc(
                    str,
                    (if php_zend_type_core::value_is_nonzero(debug_zval) { ')' as i32 } else { ']' as i32 })
                        as ::core::ffi::c_char,
                );
            } else {
                xdebug_str_addl(
                    str,
                    b"...\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as usize)
                        .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                    0 as ::core::ffi::c_int,
                );
            }
        }
        IS_OBJECT => {
            let mut ce: *mut zend_class_entry = (*(**struc).value.obj).ce
                as *mut zend_class_entry;
            if (*ce).type_0 as ::core::ffi::c_int != ZEND_INTERNAL_CLASS
                && php_zend_type_core::value_is_nonzero(zend_object_is_lazy((**struc).value.obj) as ::core::ffi::c_int)
                && !zend_lazy_object_initialized((**struc).value.obj)
            {
                xdebug_str_addl(
                    str,
                    b"class \0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as usize)
                        .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                    0 as ::core::ffi::c_int,
                );
                xdebug_str_add(
                    str,
                    &raw mut (*(*(*(**struc).value.obj).ce).name).val
                        as *mut ::core::ffi::c_char,
                    0 as ::core::ffi::c_int,
                );
                xdebug_str_addl(
                    str,
                    b" { *uninitialized ghost* }\0" as *const u8
                        as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 27]>() as usize)
                        .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                    0 as ::core::ffi::c_int,
                );
            } else if php_zend_type_core::flags_any_set((*ce).ce_flags, ZEND_ACC_ENUM as uint32_t) {
                let mut case_name_zval: *mut zval = zend_enum_fetch_case_name(
                    (**struc).value.obj as *mut zend_object,
                );
                xdebug_str_add_fmt(
                    str,
                    b"enum %s::%s\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
                    &raw mut (*(*case_name_zval).value.str_0).val
                        as *mut ::core::ffi::c_char,
                );
                if (*ce).enum_backing_type != IS_UNDEF as uint32_t {
                    let mut value: *mut zval = zend_enum_fetch_case_value(
                        (**struc).value.obj as *mut zend_object,
                    );
                    if (*ce).enum_backing_type == IS_LONG as uint32_t {
                        xdebug_str_add_fmt(
                            str,
                            b"(%lld)\0" as *const u8 as *const ::core::ffi::c_char,
                            (*value).value.lval,
                        );
                    }
                    if (*ce).enum_backing_type == IS_STRING as uint32_t {
                        let mut tmp_zstr_1: *mut zend_string = php_addcslashes(
                            (*value).value.str_0 as *mut zend_string,
                            b"'\\\0..\x1F\0" as *const u8 as *const ::core::ffi::c_char
                                as *mut ::core::ffi::c_char,
                            7 as size_t,
                        );
                        xdebug_str_addl(
                            str,
                            b"('\0" as *const u8 as *const ::core::ffi::c_char,
                            (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as usize)
                                .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                            0 as ::core::ffi::c_int,
                        );
                        xdebug_str_add_zstr(str, tmp_zstr_1);
                        xdebug_str_addl(
                            str,
                            b"')\0" as *const u8 as *const ::core::ffi::c_char,
                            (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as usize)
                                .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                            0 as ::core::ffi::c_int,
                        );
                        zend_string_release(tmp_zstr_1 as *mut zend_string);
                    }
                }
            } else {
                myht = xdebug_objdebug_pp(struc, XDEBUG_VAR_OBJDEBUG_USE_DEBUGINFO);
                if php_zend_type_core::ptr_is_absent(myht.is_null()) || !xdebug_zend_hash_is_recursive(myht) {
                    xdebug_str_addl(
                        str,
                        b"class \0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as usize)
                            .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                        0 as ::core::ffi::c_int,
                    );
                    xdebug_str_add(
                        str,
                        &raw mut (*(*(*(**struc).value.obj).ce).name).val
                            as *mut ::core::ffi::c_char,
                        0 as ::core::ffi::c_int,
                    );
                    xdebug_str_addl(
                        str,
                        b" { \0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as usize)
                            .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                        0 as ::core::ffi::c_int,
                    );
                    if php_zend_type_core::ptr_is_present(myht.is_null()) && level <= (*options).max_depth {
                        (*(*options).runtime.offset(level as isize))
                            .current_element_nr = 0 as ::core::ffi::c_int;
                        (*(*options).runtime.offset(level as isize)).start_element_nr = 0
                            as ::core::ffi::c_int;
                        (*(*options).runtime.offset(level as isize)).end_element_nr = (*options)
                            .max_children;
                        xdebug_zend_hash_apply_protection_begin(myht);
                        let mut __ht_0: *const HashTable = myht;
                        let mut __h_0: zend_ulong = 0;
                        let mut __key_0: *mut zend_string = ::core::ptr::null_mut::<
                            zend_string,
                        >();
                        let mut _idx_0: uint32_t = 0 as uint32_t;
                        let mut _size_0: size_t = (::core::mem::size_of::<zval>()
                            as size_t)
                            .wrapping_add(
                                ((!(*__ht_0).u.flags & HASH_FLAG_PACKED as uint32_t)
                                    as size_t)
                                    .wrapping_mul(
                                        (::core::mem::size_of::<Bucket>() as size_t)
                                            .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                                            .wrapping_div(HASH_FLAG_PACKED as size_t),
                                    ),
                            );
                        let mut __z_0: *mut zval = ((*__ht_0).c2rust_unnamed.arPacked
                            as *mut ::core::ffi::c_char)
                            .offset((_idx_0 as size_t).wrapping_mul(_size_0) as isize)
                            as *mut zval;
                        let mut _count_0: uint32_t = (*__ht_0)
                            .nNumUsed
                            .wrapping_sub(_idx_0);
                        while php_zend_type_core::value_is_positive(_count_0) {
                            let mut _z_0: *mut zval = __z_0;
                            if php_zend_type_core::flags_any_set((*__ht_0).u.flags, HASH_FLAG_PACKED as uint32_t)
                            {
                                __z_0 = __z_0.offset(1);
                                __h_0 = _idx_0 as zend_ulong;
                                _idx_0 = _idx_0.wrapping_add(1);
                            } else {
                                let mut _p_0: *mut Bucket = __z_0 as *mut Bucket;
                                __z_0 = &raw mut (*_p_0
                                    .offset(1 as ::core::ffi::c_int as isize))
                                    .val as *mut zval;
                                __h_0 = (*_p_0).h;
                                __key_0 = (*_p_0).key as *mut zend_string;
                                if 0 as ::core::ffi::c_int != 0
                                    && zval_get_type(_z_0) as ::core::ffi::c_int == IS_INDIRECT
                                {
                                    _z_0 = (*_z_0).value.zv as *mut zval;
                                }
                            }
                            if !((zval_get_type(_z_0) as ::core::ffi::c_int
                                == 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                                as ::core::ffi::c_long != 0)
                            {
                                num = __h_0;
                                key = __key_0;
                                val = _z_0;
                                xdebug_object_element_export(
                                    *struc,
                                    val,
                                    num,
                                    key,
                                    level,
                                    str,
                                    debug_zval,
                                    options,
                                    &raw mut (*(*(*(**struc).value.obj).ce).name).val
                                        as *mut ::core::ffi::c_char,
                                );
                            }
                            _count_0 = _count_0.wrapping_sub(1);
                        }
                        xdebug_zend_hash_apply_protection_end(myht);
                    } else {
                        xdebug_str_addl(
                            str,
                            b"...\0" as *const u8 as *const ::core::ffi::c_char,
                            (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as usize)
                                .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                            0 as ::core::ffi::c_int,
                        );
                    }
                    if (*str).l > 2 as size_t
                        && (*(*str).d.offset((*str).l.wrapping_sub(2 as size_t) as isize)
                            as ::core::ffi::c_int == ',' as i32
                            || *(*str)
                                .d
                                .offset((*str).l.wrapping_sub(2 as size_t) as isize)
                                as ::core::ffi::c_int == ';' as i32)
                        && *(*str).d.offset((*str).l.wrapping_sub(1 as size_t) as isize)
                            as ::core::ffi::c_int == ' ' as i32
                    {
                        xdebug_str_chop(str, 2 as size_t);
                    }
                    xdebug_str_addl(
                        str,
                        b" }\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as usize)
                            .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                        0 as ::core::ffi::c_int,
                    );
                } else {
                    xdebug_str_addl(
                        str,
                        b"...\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as usize)
                            .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                        0 as ::core::ffi::c_int,
                    );
                }
                if php_zend_type_core::ptr_is_present(myht.is_null()) {
                    zend_array_release(myht as *mut zend_array);
                }
            }
        }
        IS_RESOURCE => {
            let mut type_name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                ::core::ffi::c_char,
            >();
            type_name = zend_rsrc_list_get_rsrc_type((**struc).value.res)
                as *mut ::core::ffi::c_char;
            xdebug_str_add_fmt(
                str,
                b"resource(%ld) of type (%s)\0" as *const u8
                    as *const ::core::ffi::c_char,
                (*(**struc).value.res).handle,
                if php_zend_type_core::ptr_is_present(type_name.is_null()) {
                    type_name as *const ::core::ffi::c_char
                } else {
                    b"Unknown\0" as *const u8 as *const ::core::ffi::c_char
                },
            );
        }
        IS_UNDEF => {
            xdebug_str_addl(
                str,
                b"*uninitialized*\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as usize)
                    .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
        }
        _ => {
            xdebug_str_addl(
                str,
                b"NFC\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as usize)
                    .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_get_zval_value_line(
    mut val: *mut zval,
    mut debug_zval: ::core::ffi::c_int,
    mut options: *mut xdebug_var_export_options,
) -> *mut xdebug_str {
    let mut str: *mut xdebug_str = xdebug_str_new();
    let mut default_options: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    if php_zend_type_core::ptr_is_absent(options.is_null()) {
        options = xdebug_var_export_options_from_ini();
        default_options = 1 as ::core::ffi::c_int;
    }
    xdebug_var_export_line(
        &raw mut val,
        str,
        1 as ::core::ffi::c_int,
        debug_zval,
        options,
    );
    if php_zend_type_core::value_is_nonzero(default_options) {
        free((*options).runtime as *mut ::core::ffi::c_void);
        free(options as *mut ::core::ffi::c_void);
    }
    return str;
}
unsafe extern "C" fn xdebug_var_synopsis(
    mut struc: *mut *mut zval,
    mut str: *mut xdebug_str,
    mut level: ::core::ffi::c_int,
    mut debug_zval: ::core::ffi::c_int,
    mut options: *mut xdebug_var_export_options,
) {
    let mut myht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut tmpz: *mut zval = ::core::ptr::null_mut::<zval>();
    if php_zend_type_core::ptr_is_absent(struc.is_null()) || php_zend_type_core::ptr_is_absent((*struc).is_null()) {
        return;
    }
    if php_zend_type_core::value_is_nonzero(debug_zval) {
        xdebug_add_variable_attributes(str, *struc, php_zend_type_core::value_is_nonzero(XDEBUG_VAR_ATTR_TEXT));
    }
    if zval_get_type(*struc) as ::core::ffi::c_int == IS_REFERENCE {
        tmpz = &raw mut (*(**struc).value.ref_0).val as *mut zval;
        struc = &raw mut tmpz;
    }
    match zval_get_type(*struc) as ::core::ffi::c_int {
        IS_TRUE => {
            xdebug_str_addl(
                str,
                b"true\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize)
                    .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
        }
        IS_FALSE => {
            xdebug_str_addl(
                str,
                b"false\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as usize)
                    .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
        }
        IS_NULL => {
            xdebug_str_addl(
                str,
                b"null\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize)
                    .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
        }
        IS_LONG => {
            xdebug_str_addl(
                str,
                b"long\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize)
                    .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
        }
        IS_DOUBLE => {
            xdebug_str_addl(
                str,
                b"double\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as usize)
                    .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
        }
        IS_STRING => {
            xdebug_str_add_fmt(
                str,
                b"string(%d)\0" as *const u8 as *const ::core::ffi::c_char,
                (*(**struc).value.str_0).len,
            );
        }
        IS_ARRAY => {
            myht = (**struc).value.arr as *mut HashTable;
            xdebug_str_add_fmt(
                str,
                b"array(%d)\0" as *const u8 as *const ::core::ffi::c_char,
                (*myht).nNumOfElements,
            );
        }
        IS_OBJECT => {
            xdebug_str_addl(
                str,
                b"class \0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as usize)
                    .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
            xdebug_str_add(
                str,
                &raw mut (*(*(*(**struc).value.obj).ce).name).val
                    as *mut ::core::ffi::c_char,
                0 as ::core::ffi::c_int,
            );
        }
        IS_RESOURCE => {
            let mut type_name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                ::core::ffi::c_char,
            >();
            type_name = zend_rsrc_list_get_rsrc_type((**struc).value.res)
                as *mut ::core::ffi::c_char;
            xdebug_str_add_fmt(
                str,
                b"resource(%ld) of type (%s)\0" as *const u8
                    as *const ::core::ffi::c_char,
                (*(**struc).value.res).handle,
                if php_zend_type_core::ptr_is_present(type_name.is_null()) {
                    type_name as *const ::core::ffi::c_char
                } else {
                    b"Unknown\0" as *const u8 as *const ::core::ffi::c_char
                },
            );
        }
        IS_UNDEF => {
            xdebug_str_addl(
                str,
                b"*uninitialized*\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as usize)
                    .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
        }
        _ => {
            xdebug_str_addl(
                str,
                b"NFC\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as usize)
                    .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_get_zval_synopsis_line(
    mut val: *mut zval,
    mut debug_zval: ::core::ffi::c_int,
    mut options: *mut xdebug_var_export_options,
) -> *mut xdebug_str {
    let mut str: *mut xdebug_str = xdebug_str_new();
    let mut default_options: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    if php_zend_type_core::ptr_is_absent(options.is_null()) {
        options = xdebug_var_export_options_from_ini();
        default_options = 1 as ::core::ffi::c_int;
    }
    xdebug_var_synopsis(&raw mut val, str, 1 as ::core::ffi::c_int, debug_zval, options);
    if php_zend_type_core::value_is_nonzero(default_options) {
        free((*options).runtime as *mut ::core::ffi::c_void);
        free(options as *mut ::core::ffi::c_void);
    }
    return str;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
