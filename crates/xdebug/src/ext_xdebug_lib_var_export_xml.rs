#[repr(C)]
pub struct _zend_unserialize_data {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _zend_serialize_data {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _zend_encoding {
    _private: [u8; 0],
}
extern "C" {
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn calloc(__nmemb: size_t, __size: size_t) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn memchr(
        __s: *const ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn strdup(__s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn zend_class_init_statics(ce: *mut zend_class_entry);
    fn zend_get_property_info(
        ce: *const zend_class_entry,
        member: *mut zend_string,
        silent: ::core::ffi::c_int,
    ) -> *mut _zend_property_info;
    fn zend_get_properties_no_lazy_init(zobj: *mut zend_object) -> *mut HashTable;
    fn zend_unmangle_property_name_ex(
        name: *const zend_string,
        class_name: *mut *const ::core::ffi::c_char,
        prop_name: *mut *const ::core::ffi::c_char,
        prop_len: *mut size_t,
    ) -> zend_result;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree_1024(_: *mut ::core::ffi::c_void);
    fn _efree_48(_: *mut ::core::ffi::c_void);
    fn _efree_96(_: *mut ::core::ffi::c_void);
    fn _efree_112(_: *mut ::core::ffi::c_void);
    fn _efree_128(_: *mut ::core::ffi::c_void);
    fn _efree_160(_: *mut ::core::ffi::c_void);
    fn _efree_192(_: *mut ::core::ffi::c_void);
    fn _efree_224(_: *mut ::core::ffi::c_void);
    fn _efree_80(_: *mut ::core::ffi::c_void);
    fn _efree_256(_: *mut ::core::ffi::c_void);
    fn _efree_320(_: *mut ::core::ffi::c_void);
    fn _efree_384(_: *mut ::core::ffi::c_void);
    fn _efree_448(_: *mut ::core::ffi::c_void);
    fn _efree_512(_: *mut ::core::ffi::c_void);
    fn _efree_640(_: *mut ::core::ffi::c_void);
    fn _efree_768(_: *mut ::core::ffi::c_void);
    fn _efree_896(_: *mut ::core::ffi::c_void);
    fn _efree_56(_: *mut ::core::ffi::c_void);
    fn _efree_1280(_: *mut ::core::ffi::c_void);
    fn _efree_1536(_: *mut ::core::ffi::c_void);
    fn _efree_1792(_: *mut ::core::ffi::c_void);
    fn _efree_2048(_: *mut ::core::ffi::c_void);
    fn _efree_2560(_: *mut ::core::ffi::c_void);
    fn _efree_3072(_: *mut ::core::ffi::c_void);
    fn _efree_8(_: *mut ::core::ffi::c_void);
    fn _efree_16(_: *mut ::core::ffi::c_void);
    fn _efree_24(_: *mut ::core::ffi::c_void);
    fn _efree_32(_: *mut ::core::ffi::c_void);
    fn _efree_40(_: *mut ::core::ffi::c_void);
    fn _efree_64(_: *mut ::core::ffi::c_void);
    fn _efree_large(_: *mut ::core::ffi::c_void, size: size_t);
    fn _efree_huge(_: *mut ::core::ffi::c_void, size: size_t);
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    static mut zend_string_init_interned: zend_string_init_interned_func_t;
    fn _zend_hash_init(
        ht: *mut HashTable,
        nSize: uint32_t,
        pDestructor: dtor_func_t,
        persistent: bool,
    );
    fn zend_hash_destroy(ht: *mut HashTable);
    fn zend_hash_next_index_insert(ht: *mut HashTable, pData: *mut zval) -> *mut zval;
    fn zend_hash_str_find(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
    ) -> *mut zval;
    fn zend_hash_index_find(ht: *const HashTable, h: zend_ulong) -> *mut zval;
    fn zend_array_destroy(ht: *mut HashTable);
    fn _zend_handle_numeric_str_ex(
        key: *const ::core::ffi::c_char,
        length: size_t,
        idx: *mut zend_ulong,
    ) -> bool;
    fn instanceof_function_slow(
        instance_ce: *const zend_class_entry,
        ce: *const zend_class_entry,
    ) -> bool;
    static mut compiler_globals: _zend_compiler_globals;
    fn zend_fetch_class(
        class_name: *mut zend_string,
        fetch_type: uint32_t,
    ) -> *mut zend_class_entry;
    fn zend_rsrc_list_get_rsrc_type(
        res: *mut zend_resource,
    ) -> *const ::core::ffi::c_char;
    static mut core_globals: _php_core_globals;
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
    fn xdebug_str_addc(xs: *mut xdebug_str, letter: ::core::ffi::c_char);
    fn xdebug_str_chop(xs: *mut xdebug_str, c: size_t);
    fn xdebug_str_new() -> *mut xdebug_str;
    fn xdebug_str_create_from_char(c: *mut ::core::ffi::c_char) -> *mut xdebug_str;
    fn xdebug_str_create(c: *const ::core::ffi::c_char, len: size_t) -> *mut xdebug_str;
    fn xdebug_str_copy(orig: *mut xdebug_str) -> *mut xdebug_str;
    fn xdebug_str_clone(orig: *mut xdebug_str) -> *mut xdebug_str;
    fn xdebug_str_destroy(s: *mut xdebug_str);
    fn xdebug_str_free(s: *mut xdebug_str);
    fn xdebug_sprintf(fmt: *const ::core::ffi::c_char, ...) -> *mut ::core::ffi::c_char;
    fn xdebug_base64_encode(
        data: *mut ::core::ffi::c_uchar,
        data_len: size_t,
        new_len: *mut size_t,
    ) -> *mut ::core::ffi::c_uchar;
    fn xdebug_addslashes(str: *mut zend_string) -> *mut zend_string;
    fn xdebug_zend_hash_is_recursive(ht: *mut HashTable) -> zend_bool;
    fn xdebug_zend_hash_apply_protection_begin(ht: *mut HashTable) -> zend_bool;
    fn xdebug_zend_hash_apply_protection_end(ht: *mut HashTable) -> zend_bool;
    fn xdebug_xml_node_init_ex(
        tag: *const ::core::ffi::c_char,
        free_tag: ::core::ffi::c_int,
    ) -> *mut xdebug_xml_node;
    fn xdebug_xml_add_attribute_exl(
        xml: *mut xdebug_xml_node,
        attribute: *const ::core::ffi::c_char,
        attribute_len: size_t,
        value: *const ::core::ffi::c_char,
        value_len: size_t,
        free_name: ::core::ffi::c_int,
        free_value: ::core::ffi::c_int,
    );
    fn xdebug_xml_add_child(xml: *mut xdebug_xml_node, child: *mut xdebug_xml_node);
    fn xdebug_xml_add_text_ex(
        xml: *mut xdebug_xml_node,
        text: *mut ::core::ffi::c_char,
        length: ::core::ffi::c_int,
        free_text: ::core::ffi::c_int,
        encode: ::core::ffi::c_int,
    );
    fn xdebug_xml_add_text(xml: *mut xdebug_xml_node, text: *mut ::core::ffi::c_char);
    fn xdebug_xml_get_attribute_value(
        xml: *mut xdebug_xml_node,
        attribute: *const ::core::ffi::c_char,
    ) -> *mut xdebug_str;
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
    fn xdebug_strndup(
        s: *const ::core::ffi::c_char,
        length: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
    static mut zend_ce_closure: *mut zend_class_entry;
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
pub type intptr_t = isize;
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
pub struct _zend_ast {
    pub kind: zend_ast_kind,
    pub attr: zend_ast_attr,
    pub lineno: uint32_t,
    pub child: [*mut zend_ast; 1],
}
pub type zend_ast = _zend_ast;
pub type zend_ast_attr = uint16_t;
pub type zend_ast_kind = uint16_t;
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
pub type zend_string_init_interned_func_t = Option<
    unsafe extern "C" fn(*const ::core::ffi::c_char, size_t, bool) -> *mut zend_string,
>;
pub type zend_property_hook_kind = ::core::ffi::c_uint;
pub const ZEND_PROPERTY_HOOK_SET: zend_property_hook_kind = 1;
pub const ZEND_PROPERTY_HOOK_GET: zend_property_hook_kind = 0;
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
pub struct _zend_ini_parser_param {
    pub ini_parser_cb: zend_ini_parser_cb_t,
    pub arg: *mut ::core::ffi::c_void,
}
pub type zend_ini_parser_cb_t = Option<
    unsafe extern "C" fn(
        *mut zval,
        *mut zval,
        *mut zval,
        ::core::ffi::c_int,
        *mut ::core::ffi::c_void,
    ) -> (),
>;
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
pub struct _xdebug_xml_attribute {
    pub name: *mut ::core::ffi::c_char,
    pub name_len: ::core::ffi::c_int,
    pub value: *mut xdebug_str,
    pub next: *mut _xdebug_xml_attribute,
    pub free_name: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_xml_text_node {
    pub text: *mut ::core::ffi::c_char,
    pub free_value: ::core::ffi::c_int,
    pub encode: ::core::ffi::c_int,
    pub text_len: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_xml_node {
    pub tag: *mut ::core::ffi::c_char,
    pub text: *mut _xdebug_xml_text_node,
    pub attribute: *mut _xdebug_xml_attribute,
    pub child: *mut _xdebug_xml_node,
    pub next: *mut _xdebug_xml_node,
    pub free_tag: ::core::ffi::c_int,
}
pub type xdebug_xml_node = _xdebug_xml_node;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct xdebug_object_item {
    pub type_0: ::core::ffi::c_char,
    pub name: *mut ::core::ffi::c_char,
    pub name_len: ::core::ffi::c_int,
    pub index_key: ::core::ffi::c_ulong,
    pub zv: *mut zval,
    pub zobj: *mut zend_object,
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
pub const IS_PTR: ::core::ffi::c_int = 13 as ::core::ffi::c_int;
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
pub const GC_NOT_COLLECTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 4 as ::core::ffi::c_int;
pub const GC_IMMUTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 6 as ::core::ffi::c_int;
pub const GC_PERSISTENT: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 7 as ::core::ffi::c_int;
pub const GC_STRING: ::core::ffi::c_int = IS_STRING
    | GC_NOT_COLLECTABLE << GC_FLAGS_SHIFT;
pub const IS_STR_INTERNED: ::core::ffi::c_int = GC_IMMUTABLE;
pub const IS_STR_PERSISTENT: ::core::ffi::c_int = GC_PERSISTENT;
pub const IS_ARRAY_IMMUTABLE: ::core::ffi::c_int = GC_IMMUTABLE;
pub const IS_OBJ_LAZY_UNINITIALIZED: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 31 as ::core::ffi::c_int;
pub const IS_OBJ_LAZY_PROXY: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 30 as ::core::ffi::c_int;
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
pub const ZEND_WRONG_PROPERTY_INFO: *mut _zend_property_info = -(1 as ::core::ffi::c_int)
    as intptr_t as *mut _zend_property_info;
pub const ZEND_ACC_STATIC: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 4 as ::core::ffi::c_int;
pub const ZEND_ACC_READONLY: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 7 as ::core::ffi::c_int;
pub const ZEND_ACC_VIRTUAL: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 9 as ::core::ffi::c_int;
pub const ZEND_ACC_ENUM: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 28 as ::core::ffi::c_int;
pub const ZEND_FETCH_CLASS_DEFAULT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZEND_INTERNAL_FUNCTION: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_INTERNAL_CLASS: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_object_is_lazy(mut obj: *const zend_object) -> bool {
    return (*obj).extra_flags
        & (IS_OBJ_LAZY_UNINITIALIZED as uint32_t | IS_OBJ_LAZY_PROXY as uint32_t) != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_object_is_lazy_proxy(mut obj: *const zend_object) -> bool {
    return php_zend_type_core::flags_any_set((*obj).extra_flags, IS_OBJ_LAZY_PROXY as uint32_t);
}
#[inline(always)]
unsafe extern "C" fn zend_lazy_object_initialized(mut obj: *const zend_object) -> bool {
    return php_zend_type_core::flags_are_clear((*obj).extra_flags, IS_OBJ_LAZY_UNINITIALIZED as uint32_t);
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
unsafe extern "C" fn zend_hash_num_elements(mut ht: *const HashTable) -> uint32_t {
    return (*ht).nNumOfElements;
}
#[inline(always)]
unsafe extern "C" fn zend_array_release(mut array: *mut zend_array) {
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*array).gc.u.type_info), IS_ARRAY_IMMUTABLE as uint32_t) {
        if zend_gc_delref(&raw mut (*array).gc) == 0 as uint32_t {
            zend_array_destroy(array as *mut HashTable);
        }
    }
}
#[inline(always)]
unsafe extern "C" fn _zend_handle_numeric_str(
    mut key: *const ::core::ffi::c_char,
    mut length: size_t,
    mut idx: *mut zend_ulong,
) -> bool {
    let mut tmp: *const ::core::ffi::c_char = key;
    if (*tmp as ::core::ffi::c_int > '9' as i32) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        return 0 as ::core::ffi::c_int != 0
    } else if (*tmp as ::core::ffi::c_int) < '0' as i32 {
        if *tmp as ::core::ffi::c_int != '-' as i32 {
            return 0 as ::core::ffi::c_int != 0;
        }
        tmp = tmp.offset(1);
        if *tmp as ::core::ffi::c_int > '9' as i32
            || (*tmp as ::core::ffi::c_int) < '0' as i32
        {
            return 0 as ::core::ffi::c_int != 0;
        }
    }
    return _zend_handle_numeric_str_ex(key, length, idx);
}
#[inline(always)]
unsafe extern "C" fn zend_symtable_str_find(
    mut ht: *mut HashTable,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
) -> *mut zval {
    let mut idx: zend_ulong = 0;
    if _zend_handle_numeric_str(str, len, &raw mut idx) {
        return zend_hash_index_find(ht, idx)
    } else {
        return zend_hash_str_find(ht, str, len)
    };
}
#[inline(always)]
unsafe extern "C" fn zend_hash_next_index_insert_ptr(
    mut ht: *mut HashTable,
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
    zv = zend_hash_next_index_insert(ht, &raw mut tmp);
    if php_zend_type_core::ptr_is_present(zv.is_null()) { return (*zv).value.ptr } else { return NULL };
}
#[inline(always)]
unsafe extern "C" fn instanceof_function(
    mut instance_ce: *const zend_class_entry,
    mut ce: *const zend_class_entry,
) -> bool {
    return instance_ce == ce
        || php_zend_type_core::value_is_nonzero(instanceof_function_slow(instance_ce, ce) as ::core::ffi::c_int);
}
pub const XDEBUG_INT_FMT: [::core::ffi::c_char; 5] = unsafe {
    ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"%lld\0")
};
pub const XDEBUG_VAR_TYPE_NORMAL: ::core::ffi::c_int = 0;
pub const XDEBUG_VAR_TYPE_STATIC: ::core::ffi::c_int = 0x1 as ::core::ffi::c_int;
pub const XDEBUG_VAR_TYPE_CONSTANT: ::core::ffi::c_int = 2;
pub const XDEBUG_VAR_OBJDEBUG_DEFAULT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
unsafe extern "C" fn prepare_variable_name(
    mut name: *mut xdebug_str,
) -> *mut xdebug_str {
    let mut tmp_name: *mut xdebug_str = ::core::ptr::null_mut::<xdebug_str>();
    if *(*name).d.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
        == '$' as i32
        || *(*name).d.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == ':' as i32
    {
        tmp_name = xdebug_str_copy(name);
    } else {
        tmp_name = xdebug_str_new();
        xdebug_str_addc(tmp_name, '$' as i32 as ::core::ffi::c_char);
        xdebug_str_add_str(tmp_name, name);
    }
    if *(*tmp_name).d.offset((*tmp_name).l.wrapping_sub(2 as size_t) as isize)
        as ::core::ffi::c_int == ':' as i32
        && *(*tmp_name).d.offset((*tmp_name).l.wrapping_sub(1 as size_t) as isize)
            as ::core::ffi::c_int == ':' as i32
    {
        xdebug_str_chop(tmp_name, 2 as size_t);
    }
    return tmp_name;
}
unsafe extern "C" fn encoding_requested(
    mut value: *mut ::core::ffi::c_char,
    mut value_len: size_t,
) -> ::core::ffi::c_int {
    let mut i: size_t = 0;
    i = 0 as size_t;
    while i < value_len {
        if (*value.offset(i as isize) as ::core::ffi::c_int) < 0x20 as ::core::ffi::c_int
        {
            return 1 as ::core::ffi::c_int;
        }
        i = i.wrapping_add(1);
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn check_if_extended_properties_are_needed(
    mut options: *mut xdebug_var_export_options,
    mut name: *mut xdebug_str,
    mut fullname: *mut xdebug_str,
    mut value: *mut zval,
) {
    if php_zend_type_core::value_is_zero((*options).extended_properties) || php_zend_type_core::value_is_nonzero((*options).encode_as_extended_property)
    {
        return;
    }
    if php_zend_type_core::ptr_is_present(name.is_null()) && encoding_requested((*name).d, (*name).l) != 0 {
        (*options).encode_as_extended_property = 1 as ::core::ffi::c_int;
        return;
    }
    if php_zend_type_core::ptr_is_present(fullname.is_null()) && encoding_requested((*fullname).d, (*fullname).l) != 0 {
        (*options).encode_as_extended_property = 1 as ::core::ffi::c_int;
        return;
    }
    if php_zend_type_core::ptr_is_absent(value.is_null()) {
        return;
    }
    if zval_get_type(value) as ::core::ffi::c_int == IS_STRING {
        if encoding_requested(
            &raw mut (*(*value).value.str_0).val as *mut ::core::ffi::c_char,
            (*(*value).value.str_0).len,
        ) != 0
        {
            (*options).encode_as_extended_property = 1 as ::core::ffi::c_int;
            return;
        }
    }
    if zval_get_type(value) as ::core::ffi::c_int == IS_OBJECT {
        if encoding_requested(
            &raw mut (*(*(*(*value).value.obj).ce).name).val as *mut ::core::ffi::c_char,
            (*(*(*(*value).value.obj).ce).name).len,
        ) != 0
        {
            (*options).encode_as_extended_property = 1 as ::core::ffi::c_int;
            return;
        }
    }
}
unsafe extern "C" fn add_xml_attribute_or_element(
    mut options: *mut xdebug_var_export_options,
    mut node: *mut xdebug_xml_node,
    mut field: *const ::core::ffi::c_char,
    mut field_len: ::core::ffi::c_int,
    mut value: *mut xdebug_str,
) {
    if php_zend_type_core::value_is_nonzero((*options).encode_as_extended_property)
        || encoding_requested((*value).d, (*value).l) != 0
            && php_zend_type_core::value_is_nonzero((*options).extended_properties)
    {
        let mut element: *mut xdebug_xml_node = ::core::ptr::null_mut::<
            xdebug_xml_node,
        >();
        let mut tmp_base64: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<
            ::core::ffi::c_uchar,
        >();
        let mut new_len: size_t = 0;
        (*options).encode_as_extended_property = 1 as ::core::ffi::c_int;
        element = xdebug_xml_node_init_ex(field, 0 as ::core::ffi::c_int);
        let mut ta: *const ::core::ffi::c_char = b"encoding\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv: *const ::core::ffi::c_char = b"base64\0" as *const u8
            as *const ::core::ffi::c_char;
        xdebug_xml_add_attribute_exl(
            element,
            ta,
            strlen(ta),
            tv,
            strlen(tv),
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
        tmp_base64 = xdebug_base64_encode(
            (*value).d as *mut ::core::ffi::c_uchar,
            (*value).l,
            &raw mut new_len,
        );
        xdebug_xml_add_text_ex(
            element,
            tmp_base64 as *mut ::core::ffi::c_char,
            new_len as ::core::ffi::c_int,
            1 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
        xdebug_xml_add_child(node, element);
    } else {
        xdebug_xml_add_attribute_exl(
            node,
            field,
            field_len as size_t,
            xdebug_strndup((*value).d, (*value).l as ::core::ffi::c_int),
            (*value).l,
            0 as ::core::ffi::c_int,
            1 as ::core::ffi::c_int,
        );
    };
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_var_xml_attach_uninitialized_var(
    mut options: *mut xdebug_var_export_options,
    mut node: *mut xdebug_xml_node,
    mut name: *mut xdebug_str,
) {
    let mut contents: *mut xdebug_xml_node = ::core::ptr::null_mut::<xdebug_xml_node>();
    let mut tmp_name: *mut xdebug_str = ::core::ptr::null_mut::<xdebug_str>();
    contents = xdebug_xml_node_init_ex(
        b"property\0" as *const u8 as *const ::core::ffi::c_char,
        0 as ::core::ffi::c_int,
    );
    (*options).encode_as_extended_property = 0 as ::core::ffi::c_int;
    tmp_name = prepare_variable_name(name);
    add_xml_attribute_or_element(
        options,
        contents,
        b"name\0" as *const u8 as *const ::core::ffi::c_char,
        4 as ::core::ffi::c_int,
        tmp_name,
    );
    add_xml_attribute_or_element(
        options,
        contents,
        b"fullname\0" as *const u8 as *const ::core::ffi::c_char,
        8 as ::core::ffi::c_int,
        tmp_name,
    );
    xdebug_str_free(tmp_name);
    let mut ta: *const ::core::ffi::c_char = b"type\0" as *const u8
        as *const ::core::ffi::c_char;
    let mut tv: *const ::core::ffi::c_char = b"uninitialized\0" as *const u8
        as *const ::core::ffi::c_char;
    xdebug_xml_add_attribute_exl(
        contents,
        ta,
        strlen(ta),
        tv,
        strlen(tv),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    xdebug_xml_add_child(node, contents);
}
pub const XDEBUG_OBJECT_ITEM_TYPE_PROPERTY: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const XDEBUG_OBJECT_ITEM_TYPE_STATIC_PROPERTY: ::core::ffi::c_int = (1
    as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const XDEBUG_OBJECT_ITEM_TYPE_READONLY: ::core::ffi::c_int = (1
    as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
unsafe extern "C" fn merged_hash_object_item_dtor(mut data: *mut zval) {
    let mut item: *mut xdebug_object_item = (*data).value.ptr as *mut xdebug_object_item;
    free(item as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn object_item_add_to_merged_hash(
    mut zv_nptr: *mut zval,
    mut index_key: zend_ulong,
    mut hash_key: *mut zend_string,
    mut merged: *mut HashTable,
    mut object_type: ::core::ffi::c_int,
    mut zobj: *mut zend_object,
) -> ::core::ffi::c_int {
    let mut zv: *mut *mut zval = &raw mut zv_nptr;
    let mut item: *mut xdebug_object_item = ::core::ptr::null_mut::<
        xdebug_object_item,
    >();
    item = calloc(1 as size_t, ::core::mem::size_of::<xdebug_object_item>() as size_t)
        as *mut xdebug_object_item;
    (*item).type_0 = object_type as ::core::ffi::c_char;
    (*item).zv = *zv;
    (*item).zobj = zobj;
    if php_zend_type_core::ptr_is_present(hash_key.is_null()) {
        (*item).name = &raw mut (*hash_key).val as *mut ::core::ffi::c_char;
        (*item).name_len = (*hash_key)
            .len
            .wrapping_add(1 as size_t)
            .wrapping_sub(1 as size_t) as ::core::ffi::c_int;
        (*item).index_key = (*hash_key).h as ::core::ffi::c_ulong;
    } else {
        (*item).name = xdebug_sprintf(XDEBUG_INT_FMT.as_ptr(), index_key);
        (*item).name_len = strlen((*item).name) as ::core::ffi::c_int;
    }
    zend_hash_next_index_insert_ptr(merged, item as *mut ::core::ffi::c_void);
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn object_item_add_zend_prop_to_merged_hash(
    mut zpp: *mut zend_property_info,
    mut merged: *mut HashTable,
    mut object_type: ::core::ffi::c_int,
    mut zobj: *mut zend_object,
    mut ce: *mut zend_class_entry,
) -> ::core::ffi::c_int {
    let mut item: *mut xdebug_object_item = ::core::ptr::null_mut::<
        xdebug_object_item,
    >();
    if php_zend_type_core::flags_are_clear((*zpp).flags, ZEND_ACC_STATIC as uint32_t) {
        return 0 as ::core::ffi::c_int;
    }
    item = malloc(::core::mem::size_of::<xdebug_object_item>() as size_t)
        as *mut xdebug_object_item;
    (*item).type_0 = object_type as ::core::ffi::c_char;
    (*item).zv = ((if (*ce).static_members_table__ptr as uintptr_t
        & 1 as ::core::ffi::c_long as uintptr_t != 0
    {
        *((compiler_globals.map_ptr_base as *mut ::core::ffi::c_char)
            .offset((*ce).static_members_table__ptr as intptr_t as isize)
            as *mut *mut ::core::ffi::c_void)
    } else {
        (*ce).static_members_table__ptr as *mut ::core::ffi::c_void
    }) as *mut zval)
        .offset((*zpp).offset as isize) as *mut zval;
    (*item).zobj = zobj;
    (*item).name = &raw mut (*(*zpp).name).val as *mut ::core::ffi::c_char;
    (*item).name_len = (*(*zpp).name).len as ::core::ffi::c_int;
    zend_hash_next_index_insert_ptr(merged, item as *mut ::core::ffi::c_void);
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn add_unencoded_text_value_attribute_or_element(
    mut options: *mut xdebug_var_export_options,
    mut node: *mut xdebug_xml_node,
    mut value: *mut ::core::ffi::c_char,
) {
    if php_zend_type_core::value_is_nonzero((*options).encode_as_extended_property) {
        let mut element: *mut xdebug_xml_node = ::core::ptr::null_mut::<
            xdebug_xml_node,
        >();
        let mut tmp_base64: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<
            ::core::ffi::c_uchar,
        >();
        let mut new_len: size_t = 0;
        element = xdebug_xml_node_init_ex(
            b"value\0" as *const u8 as *const ::core::ffi::c_char,
            0 as ::core::ffi::c_int,
        );
        let mut ta: *const ::core::ffi::c_char = b"encoding\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv: *const ::core::ffi::c_char = b"base64\0" as *const u8
            as *const ::core::ffi::c_char;
        xdebug_xml_add_attribute_exl(
            element,
            ta,
            strlen(ta),
            tv,
            strlen(tv),
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
        tmp_base64 = xdebug_base64_encode(
            value as *mut ::core::ffi::c_uchar,
            strlen(value),
            &raw mut new_len,
        );
        xdebug_xml_add_text_ex(
            element,
            tmp_base64 as *mut ::core::ffi::c_char,
            new_len as ::core::ffi::c_int,
            1 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
        xdebug_xml_add_child(node, element);
    } else {
        xdebug_xml_add_text(node, value);
    };
}
unsafe extern "C" fn add_encoded_text_value_attribute_or_element(
    mut options: *mut xdebug_var_export_options,
    mut node: *mut xdebug_xml_node,
    mut value: *mut ::core::ffi::c_char,
    mut value_len: size_t,
) {
    if php_zend_type_core::value_is_nonzero((*options).encode_as_extended_property) {
        let mut element: *mut xdebug_xml_node = ::core::ptr::null_mut::<
            xdebug_xml_node,
        >();
        let mut tmp_base64: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<
            ::core::ffi::c_uchar,
        >();
        let mut new_len: size_t = 0;
        element = xdebug_xml_node_init_ex(
            b"value\0" as *const u8 as *const ::core::ffi::c_char,
            0 as ::core::ffi::c_int,
        );
        let mut ta: *const ::core::ffi::c_char = b"encoding\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv: *const ::core::ffi::c_char = b"base64\0" as *const u8
            as *const ::core::ffi::c_char;
        xdebug_xml_add_attribute_exl(
            element,
            ta,
            strlen(ta),
            tv,
            strlen(tv),
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
        tmp_base64 = xdebug_base64_encode(
            value as *mut ::core::ffi::c_uchar,
            value_len,
            &raw mut new_len,
        );
        xdebug_xml_add_text_ex(
            element,
            tmp_base64 as *mut ::core::ffi::c_char,
            new_len as ::core::ffi::c_int,
            1 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
        xdebug_xml_add_child(node, element);
        free(value as *mut ::core::ffi::c_void);
    } else {
        xdebug_xml_add_text_ex(
            node,
            value,
            value_len as ::core::ffi::c_int,
            1 as ::core::ffi::c_int,
            1 as ::core::ffi::c_int,
        );
    };
}
unsafe extern "C" fn xdebug_array_element_export_xml_node(
    mut zv_nptr: *mut zval,
    mut index_key: zend_ulong,
    mut hash_key: *mut zend_string,
    mut level: ::core::ffi::c_int,
    mut parent: *mut xdebug_xml_node,
    mut parent_name: *mut xdebug_str,
    mut options: *mut xdebug_var_export_options,
) -> ::core::ffi::c_int {
    let mut zv: *mut *mut zval = &raw mut zv_nptr;
    let mut node: *mut xdebug_xml_node = ::core::ptr::null_mut::<xdebug_xml_node>();
    let mut name: *mut xdebug_str = ::core::ptr::null_mut::<xdebug_str>();
    let mut full_name: xdebug_str = xdebug_str {
        l: 0 as size_t,
        a: 0 as size_t,
        d: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        rc: 0 as size_t,
        is_static: true_0 != 0,
    };
    if (*(*options).runtime.offset(level as isize)).current_element_nr
        >= (*(*options).runtime.offset(level as isize)).start_element_nr
        && (*(*options).runtime.offset(level as isize)).current_element_nr
            < (*(*options).runtime.offset(level as isize)).end_element_nr
    {
        node = xdebug_xml_node_init_ex(
            b"property\0" as *const u8 as *const ::core::ffi::c_char,
            0 as ::core::ffi::c_int,
        );
        (*options).encode_as_extended_property = 0 as ::core::ffi::c_int;
        if php_zend_type_core::ptr_is_present(hash_key.is_null()) {
            let mut i_string: *mut zend_string = zend_string_init(
                &raw mut (*hash_key).val as *mut ::core::ffi::c_char,
                (*hash_key).len.wrapping_add(1 as size_t).wrapping_sub(1 as size_t),
                0 as ::core::ffi::c_int != 0,
            ) as *mut zend_string;
            let mut tmp_fullname_zstr: *mut zend_string = ::core::ptr::null_mut::<
                zend_string,
            >();
            tmp_fullname_zstr = xdebug_addslashes(i_string);
            name = xdebug_str_create(
                &raw mut (*hash_key).val as *mut ::core::ffi::c_char,
                (*hash_key).len.wrapping_add(1 as size_t).wrapping_sub(1 as size_t),
            );
            if php_zend_type_core::ptr_is_present(parent_name.is_null()) {
                xdebug_str_add_str(&raw mut full_name, parent_name);
                xdebug_str_addl(
                    &raw mut full_name,
                    b"[\"\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as usize)
                        .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                    0 as ::core::ffi::c_int,
                );
                xdebug_str_addl(
                    &raw mut full_name,
                    &raw mut (*tmp_fullname_zstr).val as *mut ::core::ffi::c_char,
                    (*tmp_fullname_zstr).len as ::core::ffi::c_int,
                    0 as ::core::ffi::c_int,
                );
                xdebug_str_addl(
                    &raw mut full_name,
                    b"\"]\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as usize)
                        .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                    0 as ::core::ffi::c_int,
                );
            }
            zend_string_release(tmp_fullname_zstr as *mut zend_string);
            zend_string_release(i_string as *mut zend_string);
        } else {
            let mut tmp_idx: *mut ::core::ffi::c_char = xdebug_sprintf(
                XDEBUG_INT_FMT.as_ptr(),
                index_key,
            );
            name = xdebug_str_create(tmp_idx, strlen(tmp_idx));
            if php_zend_type_core::ptr_is_present(parent_name.is_null()) {
                xdebug_str_add_str(&raw mut full_name, parent_name);
                xdebug_str_addc(&raw mut full_name, '[' as i32 as ::core::ffi::c_char);
                xdebug_str_add_str(&raw mut full_name, name);
                xdebug_str_addc(&raw mut full_name, ']' as i32 as ::core::ffi::c_char);
            }
            free(tmp_idx as *mut ::core::ffi::c_void);
        }
        check_if_extended_properties_are_needed(
            options,
            name,
            if php_zend_type_core::value_is_nonzero(full_name.l) {
                &raw mut full_name
            } else {
                ::core::ptr::null_mut::<xdebug_str>()
            },
            *zv,
        );
        add_xml_attribute_or_element(
            options,
            node,
            b"name\0" as *const u8 as *const ::core::ffi::c_char,
            4 as ::core::ffi::c_int,
            name,
        );
        if php_zend_type_core::value_is_nonzero(full_name.l) {
            add_xml_attribute_or_element(
                options,
                node,
                b"fullname\0" as *const u8 as *const ::core::ffi::c_char,
                8 as ::core::ffi::c_int,
                &raw mut full_name,
            );
        }
        xdebug_xml_add_child(parent, node);
        xdebug_var_export_xml_node(
            zv,
            &raw mut full_name,
            node,
            options,
            level + 1 as ::core::ffi::c_int,
        );
        xdebug_str_destroy(&raw mut full_name);
        xdebug_str_free(name);
    }
    let ref mut fresh1 = (*(*options).runtime.offset(level as isize)).current_element_nr;
    *fresh1 += 1;
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn xdebug_object_element_export_xml_node(
    mut item_nptr: *mut xdebug_object_item,
    mut level: ::core::ffi::c_int,
    mut parent: *mut xdebug_xml_node,
    mut parent_name: *mut xdebug_str,
    mut options: *mut xdebug_var_export_options,
    mut class_name: *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut item: *mut *mut xdebug_object_item = &raw mut item_nptr;
    let mut node: *mut xdebug_xml_node = ::core::ptr::null_mut::<xdebug_xml_node>();
    if (*(*options).runtime.offset(level as isize)).current_element_nr
        >= (*(*options).runtime.offset(level as isize)).start_element_nr
        && (*(*options).runtime.offset(level as isize)).current_element_nr
            < (*(*options).runtime.offset(level as isize)).end_element_nr
    {
        let mut modifier: *const ::core::ffi::c_char = ::core::ptr::null::<
            ::core::ffi::c_char,
        >();
        let mut tmp_name: *mut xdebug_str = ::core::ptr::null_mut::<xdebug_str>();
        let mut tmp_fullname: *mut xdebug_str = ::core::ptr::null_mut::<xdebug_str>();
        node = xdebug_xml_node_init_ex(
            b"property\0" as *const u8 as *const ::core::ffi::c_char,
            0 as ::core::ffi::c_int,
        );
        (*options).encode_as_extended_property = 0 as ::core::ffi::c_int;
        if !(**item).name.is_null() {
            let mut prop_class_name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                ::core::ffi::c_char,
            >();
            let mut property_name: *mut xdebug_str = ::core::ptr::null_mut::<
                xdebug_str,
            >();
            property_name = xdebug_get_property_info(
                (**item).name,
                (**item).name_len + 1 as ::core::ffi::c_int,
                &raw mut modifier,
                &raw mut prop_class_name,
            );
            if strcmp(modifier, b"private\0" as *const u8 as *const ::core::ffi::c_char)
                != 0 as ::core::ffi::c_int
                || strcmp(class_name, prop_class_name) == 0 as ::core::ffi::c_int
            {
                tmp_name = xdebug_str_copy(property_name);
            } else {
                tmp_name = xdebug_str_new();
                xdebug_str_addc(tmp_name, '*' as i32 as ::core::ffi::c_char);
                xdebug_str_add(tmp_name, prop_class_name, 0 as ::core::ffi::c_int);
                xdebug_str_addc(tmp_name, '*' as i32 as ::core::ffi::c_char);
                xdebug_str_add_str(tmp_name, property_name);
            }
            if php_zend_type_core::ptr_is_present(parent_name.is_null()) {
                tmp_fullname = xdebug_str_new();
                xdebug_str_add_str(tmp_fullname, parent_name);
                if (**item).type_0 as ::core::ffi::c_int & XDEBUG_OBJECT_ITEM_TYPE_STATIC_PROPERTY != 0
                {
                    xdebug_str_addl(
                        tmp_fullname,
                        b"::\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as usize)
                            .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                        0 as ::core::ffi::c_int,
                    );
                } else {
                    xdebug_str_addl(
                        tmp_fullname,
                        b"->\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as usize)
                            .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                        0 as ::core::ffi::c_int,
                    );
                }
                if strcmp(
                    modifier,
                    b"private\0" as *const u8 as *const ::core::ffi::c_char,
                ) != 0 as ::core::ffi::c_int
                    || strcmp(class_name, prop_class_name) == 0 as ::core::ffi::c_int
                {
                    if php_zend_type_core::value_is_zero((*property_name).l) {
                        xdebug_str_addl(
                            tmp_fullname,
                            b"{\"\"}\0" as *const u8 as *const ::core::ffi::c_char,
                            (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize)
                                .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                            0 as ::core::ffi::c_int,
                        );
                    } else if memchr(
                            (*property_name).d as *const ::core::ffi::c_void,
                            '-' as i32,
                            (*property_name).l,
                        )
                        .is_null()
                        && memchr(
                                (*property_name).d as *const ::core::ffi::c_void,
                                '[' as i32,
                                (*property_name).l,
                            )
                            .is_null()
                        && memchr(
                                (*property_name).d as *const ::core::ffi::c_void,
                                '{' as i32,
                                (*property_name).l,
                            )
                            .is_null()
                    {
                        xdebug_str_add_str(tmp_fullname, property_name);
                    } else {
                        let mut tmp_string: *mut zend_string = zend_string_init(
                            (*property_name).d,
                            (*property_name).l,
                            0 as ::core::ffi::c_int != 0,
                        ) as *mut zend_string;
                        let mut tmp_slashed_string: *mut zend_string = ::core::ptr::null_mut::<
                            zend_string,
                        >();
                        tmp_slashed_string = xdebug_addslashes(tmp_string);
                        xdebug_str_addl(
                            tmp_fullname,
                            b"{\"\0" as *const u8 as *const ::core::ffi::c_char,
                            (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as usize)
                                .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                            0 as ::core::ffi::c_int,
                        );
                        xdebug_str_add_zstr(tmp_fullname, tmp_slashed_string);
                        xdebug_str_addl(
                            tmp_fullname,
                            b"\"}\0" as *const u8 as *const ::core::ffi::c_char,
                            (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as usize)
                                .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                            0 as ::core::ffi::c_int,
                        );
                        zend_string_release(tmp_slashed_string as *mut zend_string);
                        zend_string_release(tmp_string as *mut zend_string);
                    }
                } else {
                    xdebug_str_addc(tmp_fullname, '*' as i32 as ::core::ffi::c_char);
                    xdebug_str_add(
                        tmp_fullname,
                        prop_class_name,
                        0 as ::core::ffi::c_int,
                    );
                    xdebug_str_addc(tmp_fullname, '*' as i32 as ::core::ffi::c_char);
                    xdebug_str_add_str(tmp_fullname, property_name);
                }
            }
            xdebug_str_free(property_name);
            free(prop_class_name as *mut ::core::ffi::c_void);
        } else {
            modifier = b"public\0" as *const u8 as *const ::core::ffi::c_char;
            let mut tmp_formatted_prop: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                ::core::ffi::c_char,
            >();
            tmp_formatted_prop = xdebug_sprintf(
                XDEBUG_INT_FMT.as_ptr(),
                (**item).index_key,
            );
            tmp_name = xdebug_str_create_from_char(tmp_formatted_prop);
            add_xml_attribute_or_element(
                options,
                node,
                b"name\0" as *const u8 as *const ::core::ffi::c_char,
                4 as ::core::ffi::c_int,
                tmp_name,
            );
            free(tmp_formatted_prop as *mut ::core::ffi::c_void);
            if php_zend_type_core::ptr_is_present(parent_name.is_null()) {
                let mut tmp_formatted_prop_0: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                    ::core::ffi::c_char,
                >();
                tmp_formatted_prop_0 = xdebug_sprintf(
                    b"%s%s%lld\0" as *const u8 as *const ::core::ffi::c_char,
                    parent_name,
                    if (**item).type_0 as ::core::ffi::c_int & XDEBUG_OBJECT_ITEM_TYPE_STATIC_PROPERTY != 0
                    {
                        b"::\0" as *const u8 as *const ::core::ffi::c_char
                    } else {
                        b"->\0" as *const u8 as *const ::core::ffi::c_char
                    },
                    (**item).index_key,
                );
                tmp_fullname = xdebug_str_create_from_char(tmp_formatted_prop_0);
                free(tmp_formatted_prop_0 as *mut ::core::ffi::c_void);
            }
        }
        check_if_extended_properties_are_needed(
            options,
            tmp_name,
            tmp_fullname,
            (**item).zv,
        );
        add_xml_attribute_or_element(
            options,
            node,
            b"name\0" as *const u8 as *const ::core::ffi::c_char,
            4 as ::core::ffi::c_int,
            tmp_name,
        );
        if php_zend_type_core::ptr_is_present(tmp_fullname.is_null()) {
            add_xml_attribute_or_element(
                options,
                node,
                b"fullname\0" as *const u8 as *const ::core::ffi::c_char,
                8 as ::core::ffi::c_int,
                tmp_fullname,
            );
        }
        if (**item).type_0 as ::core::ffi::c_int & XDEBUG_OBJECT_ITEM_TYPE_STATIC_PROPERTY != 0
        {
            let mut orig_value: *mut xdebug_str = xdebug_xml_get_attribute_value(
                node,
                b"facet\0" as *const u8 as *const ::core::ffi::c_char,
            );
            if php_zend_type_core::ptr_is_present(orig_value.is_null()) {
                xdebug_str_addc(orig_value, ' ' as i32 as ::core::ffi::c_char);
                xdebug_str_add(
                    orig_value,
                    b"static\0" as *const u8 as *const ::core::ffi::c_char,
                    0 as ::core::ffi::c_int,
                );
            } else {
                let mut ta: *const ::core::ffi::c_char = b"facet\0" as *const u8
                    as *const ::core::ffi::c_char;
                let mut tv: *const ::core::ffi::c_char = b"static\0" as *const u8
                    as *const ::core::ffi::c_char;
                xdebug_xml_add_attribute_exl(
                    node,
                    ta,
                    strlen(ta),
                    tv,
                    strlen(tv),
                    0 as ::core::ffi::c_int,
                    0 as ::core::ffi::c_int,
                );
            }
        }
        let mut orig_value_0: *mut xdebug_str = xdebug_xml_get_attribute_value(
            node,
            b"facet\0" as *const u8 as *const ::core::ffi::c_char,
        );
        if php_zend_type_core::ptr_is_present(orig_value_0.is_null()) {
            xdebug_str_addc(orig_value_0, ' ' as i32 as ::core::ffi::c_char);
            xdebug_str_add(orig_value_0, modifier, 0 as ::core::ffi::c_int);
        } else {
            let mut ta_0: *const ::core::ffi::c_char = b"facet\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut tv_0: *const ::core::ffi::c_char = modifier;
            xdebug_xml_add_attribute_exl(
                node,
                ta_0,
                strlen(ta_0),
                tv_0,
                strlen(tv_0),
                0 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
        }
        if (**item).type_0 as ::core::ffi::c_int & XDEBUG_OBJECT_ITEM_TYPE_READONLY != 0
        {
            let mut orig_value_1: *mut xdebug_str = xdebug_xml_get_attribute_value(
                node,
                b"facet\0" as *const u8 as *const ::core::ffi::c_char,
            );
            if php_zend_type_core::ptr_is_present(orig_value_1.is_null()) {
                xdebug_str_addc(orig_value_1, ' ' as i32 as ::core::ffi::c_char);
                xdebug_str_add(
                    orig_value_1,
                    b"readonly\0" as *const u8 as *const ::core::ffi::c_char,
                    0 as ::core::ffi::c_int,
                );
            } else {
                let mut ta_1: *const ::core::ffi::c_char = b"facet\0" as *const u8
                    as *const ::core::ffi::c_char;
                let mut tv_1: *const ::core::ffi::c_char = b"readonly\0" as *const u8
                    as *const ::core::ffi::c_char;
                xdebug_xml_add_attribute_exl(
                    node,
                    ta_1,
                    strlen(ta_1),
                    tv_1,
                    strlen(tv_1),
                    0 as ::core::ffi::c_int,
                    0 as ::core::ffi::c_int,
                );
            }
        }
        xdebug_xml_add_child(parent, node);
        if (*(*(**item).zobj).ce).type_0 as ::core::ffi::c_int != ZEND_INTERNAL_FUNCTION
            && zval_get_type((**item).zv) as ::core::ffi::c_int == IS_PTR
        {
            let mut prop_info: *mut zend_property_info = (*(**item).zv).value.ptr
                as *mut zend_property_info;
            let mut props: *mut HashTable = zend_get_properties_no_lazy_init(
                (**item).zobj,
            );
            let mut tmp_value_for_ptr: *mut zval = zend_symtable_str_find(
                props,
                &raw mut (*(*prop_info).name).val as *mut ::core::ffi::c_char,
                (*(*prop_info).name).len,
            ) as *mut zval;
            xdebug_var_export_xml_node(
                &raw mut tmp_value_for_ptr,
                if php_zend_type_core::ptr_is_present(tmp_fullname.is_null()) {
                    tmp_fullname
                } else {
                    ::core::ptr::null_mut::<xdebug_str>()
                },
                node,
                options,
                level + 1 as ::core::ffi::c_int,
            );
        } else {
            xdebug_var_export_xml_node(
                &raw mut (**item).zv,
                if php_zend_type_core::ptr_is_present(tmp_fullname.is_null()) {
                    tmp_fullname
                } else {
                    ::core::ptr::null_mut::<xdebug_str>()
                },
                node,
                options,
                level + 1 as ::core::ffi::c_int,
            );
        }
        if php_zend_type_core::ptr_is_present(tmp_name.is_null()) {
            xdebug_str_free(tmp_name);
        }
        if php_zend_type_core::ptr_is_present(tmp_fullname.is_null()) {
            xdebug_str_free(tmp_fullname);
        }
    }
    let ref mut fresh0 = (*(*options).runtime.offset(level as isize)).current_element_nr;
    *fresh0 += 1;
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn xdebug_var_xml_attach_property_with_contents(
    mut prop_info: *mut zend_property_info,
    mut node: *mut xdebug_xml_node,
    mut options: *mut xdebug_var_export_options,
    mut class_entry: *mut zend_class_entry,
    mut class_name: *mut ::core::ffi::c_char,
    mut children_count: *mut ::core::ffi::c_int,
) {
    let mut modifier: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut contents: *mut xdebug_xml_node = ::core::ptr::null_mut::<xdebug_xml_node>();
    let mut prop_class_name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut property_name: *mut xdebug_str = ::core::ptr::null_mut::<xdebug_str>();
    if php_zend_type_core::flags_are_clear((*prop_info).flags, ZEND_ACC_STATIC as uint32_t) {
        return;
    }
    *children_count += 1;
    property_name = xdebug_get_property_info(
        &raw mut (*(*prop_info).name).val as *mut ::core::ffi::c_char,
        (*(*prop_info).name).len.wrapping_add(1 as size_t) as ::core::ffi::c_int,
        &raw mut modifier,
        &raw mut prop_class_name,
    );
    if strcmp(modifier, b"private\0" as *const u8 as *const ::core::ffi::c_char)
        != 0 as ::core::ffi::c_int
        || strcmp(class_name, prop_class_name) == 0 as ::core::ffi::c_int
    {
        contents = xdebug_get_zval_value_xml_node_ex(
            property_name,
            ((if (*class_entry).static_members_table__ptr as uintptr_t
                & 1 as ::core::ffi::c_long as uintptr_t != 0
            {
                *((compiler_globals.map_ptr_base as *mut ::core::ffi::c_char)
                    .offset(
                        (*class_entry).static_members_table__ptr as intptr_t as isize,
                    ) as *mut *mut ::core::ffi::c_void)
            } else {
                (*class_entry).static_members_table__ptr as *mut ::core::ffi::c_void
            }) as *mut zval)
                .offset((*prop_info).offset as isize) as *mut zval,
            XDEBUG_VAR_TYPE_STATIC,
            options,
        );
    } else {
        let mut priv_name: *mut xdebug_str = xdebug_str_new();
        xdebug_str_addc(priv_name, '*' as i32 as ::core::ffi::c_char);
        xdebug_str_add(priv_name, prop_class_name, 0 as ::core::ffi::c_int);
        xdebug_str_addc(priv_name, '*' as i32 as ::core::ffi::c_char);
        xdebug_str_add_str(priv_name, property_name);
        contents = xdebug_get_zval_value_xml_node_ex(
            priv_name,
            ((if (*class_entry).static_members_table__ptr as uintptr_t
                & 1 as ::core::ffi::c_long as uintptr_t != 0
            {
                *((compiler_globals.map_ptr_base as *mut ::core::ffi::c_char)
                    .offset(
                        (*class_entry).static_members_table__ptr as intptr_t as isize,
                    ) as *mut *mut ::core::ffi::c_void)
            } else {
                (*class_entry).static_members_table__ptr as *mut ::core::ffi::c_void
            }) as *mut zval)
                .offset((*prop_info).offset as isize) as *mut zval,
            XDEBUG_VAR_TYPE_STATIC,
            options,
        );
        xdebug_str_free(priv_name);
    }
    xdebug_str_free(property_name);
    free(prop_class_name as *mut ::core::ffi::c_void);
    if php_zend_type_core::ptr_is_present(contents.is_null()) {
        let mut orig_value: *mut xdebug_str = xdebug_xml_get_attribute_value(
            contents,
            b"facet\0" as *const u8 as *const ::core::ffi::c_char,
        );
        if php_zend_type_core::ptr_is_present(orig_value.is_null()) {
            xdebug_str_addc(orig_value, ' ' as i32 as ::core::ffi::c_char);
            xdebug_str_add(
                orig_value,
                b"static\0" as *const u8 as *const ::core::ffi::c_char,
                0 as ::core::ffi::c_int,
            );
        } else {
            let mut ta: *const ::core::ffi::c_char = b"facet\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut tv: *const ::core::ffi::c_char = b"static\0" as *const u8
                as *const ::core::ffi::c_char;
            xdebug_xml_add_attribute_exl(
                contents,
                ta,
                strlen(ta),
                tv,
                strlen(tv),
                0 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
        }
        let mut orig_value_0: *mut xdebug_str = xdebug_xml_get_attribute_value(
            contents,
            b"facet\0" as *const u8 as *const ::core::ffi::c_char,
        );
        if php_zend_type_core::ptr_is_present(orig_value_0.is_null()) {
            xdebug_str_addc(orig_value_0, ' ' as i32 as ::core::ffi::c_char);
            xdebug_str_add(orig_value_0, modifier, 0 as ::core::ffi::c_int);
        } else {
            let mut ta_0: *const ::core::ffi::c_char = b"facet\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut tv_0: *const ::core::ffi::c_char = modifier;
            xdebug_xml_add_attribute_exl(
                contents,
                ta_0,
                strlen(ta_0),
                tv_0,
                strlen(tv_0),
                0 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
        }
        xdebug_xml_add_child(node, contents);
    } else {
        xdebug_var_xml_attach_uninitialized_var(
            options,
            node,
            xdebug_str_create(
                &raw mut (*(*prop_info).name).val as *mut ::core::ffi::c_char,
                (*(*prop_info).name).len,
            ),
        );
    };
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_var_xml_attach_static_vars(
    mut node: *mut xdebug_xml_node,
    mut options: *mut xdebug_var_export_options,
    mut ce: *mut zend_class_entry,
) {
    let mut static_members: *mut HashTable = &raw mut (*ce).properties_info;
    let mut children: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut static_container: *mut xdebug_xml_node = ::core::ptr::null_mut::<
        xdebug_xml_node,
    >();
    let mut zpi: *mut zend_property_info = ::core::ptr::null_mut::<zend_property_info>();
    static_container = xdebug_xml_node_init_ex(
        b"property\0" as *const u8 as *const ::core::ffi::c_char,
        0 as ::core::ffi::c_int,
    );
    (*options).encode_as_extended_property = 0 as ::core::ffi::c_int;
    let mut ta: *const ::core::ffi::c_char = b"name\0" as *const u8
        as *const ::core::ffi::c_char;
    let mut tv: *const ::core::ffi::c_char = b"::\0" as *const u8
        as *const ::core::ffi::c_char;
    xdebug_xml_add_attribute_exl(
        static_container,
        ta,
        strlen(ta),
        tv,
        strlen(tv),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    let mut ta_0: *const ::core::ffi::c_char = b"fullname\0" as *const u8
        as *const ::core::ffi::c_char;
    let mut tv_0: *const ::core::ffi::c_char = b"::\0" as *const u8
        as *const ::core::ffi::c_char;
    xdebug_xml_add_attribute_exl(
        static_container,
        ta_0,
        strlen(ta_0),
        tv_0,
        strlen(tv_0),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    let mut ta_1: *const ::core::ffi::c_char = b"type\0" as *const u8
        as *const ::core::ffi::c_char;
    let mut tv_1: *const ::core::ffi::c_char = b"object\0" as *const u8
        as *const ::core::ffi::c_char;
    xdebug_xml_add_attribute_exl(
        static_container,
        ta_1,
        strlen(ta_1),
        tv_1,
        strlen(tv_1),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    let mut ta_2: *const ::core::ffi::c_char = b"classname\0" as *const u8
        as *const ::core::ffi::c_char;
    let mut tv_2: *const ::core::ffi::c_char = strdup(
        &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
    );
    xdebug_xml_add_attribute_exl(
        static_container,
        ta_2,
        strlen(ta_2),
        tv_2,
        strlen(tv_2),
        0 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
    );
    xdebug_zend_hash_apply_protection_begin(static_members);
    if php_zend_type_core::value_is_nonzero((*ce).default_static_members_count)
        && ((if (*ce).static_members_table__ptr as uintptr_t
            & 1 as ::core::ffi::c_long as uintptr_t != 0
        {
            *((compiler_globals.map_ptr_base as *mut ::core::ffi::c_char)
                .offset((*ce).static_members_table__ptr as intptr_t as isize)
                as *mut *mut ::core::ffi::c_void)
        } else {
            (*ce).static_members_table__ptr as *mut ::core::ffi::c_void
        }) as *mut zval)
            .is_null()
    {
        zend_class_init_statics(ce);
    }
    let mut __ht: *const HashTable = static_members;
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
        if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long != 0)
        {
            zpi = (*_z).value.ptr as *mut zend_property_info;
            xdebug_var_xml_attach_property_with_contents(
                zpi,
                static_container,
                options,
                ce,
                &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
                &raw mut children,
            );
        }
        _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize) as *mut zval;
        _count = _count.wrapping_sub(1);
    }
    xdebug_zend_hash_apply_protection_end(static_members);
    let mut ta_3: *const ::core::ffi::c_char = b"children\0" as *const u8
        as *const ::core::ffi::c_char;
    let mut tv_3: *const ::core::ffi::c_char = if children > 0 as ::core::ffi::c_int {
        b"1\0" as *const u8 as *const ::core::ffi::c_char
    } else {
        b"0\0" as *const u8 as *const ::core::ffi::c_char
    };
    xdebug_xml_add_attribute_exl(
        static_container,
        ta_3,
        strlen(ta_3),
        tv_3,
        strlen(tv_3),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    let mut ta_4: *const ::core::ffi::c_char = b"numchildren\0" as *const u8
        as *const ::core::ffi::c_char;
    let mut tv_4: *const ::core::ffi::c_char = xdebug_sprintf(
        b"%d\0" as *const u8 as *const ::core::ffi::c_char,
        children,
    );
    xdebug_xml_add_attribute_exl(
        static_container,
        ta_4,
        strlen(ta_4),
        tv_4,
        strlen(tv_4),
        0 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
    );
    xdebug_xml_add_child(node, static_container);
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_var_export_xml_node(
    mut struc: *mut *mut zval,
    mut name: *mut xdebug_str,
    mut node: *mut xdebug_xml_node,
    mut options: *mut xdebug_var_export_options,
    mut level: ::core::ffi::c_int,
) {
    let mut myht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut num: zend_ulong = 0;
    let mut key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut z_val: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut xoi_val: *mut xdebug_object_item =
        ::core::ptr::null_mut::<xdebug_object_item>();
    let mut tmpz: *mut zval = ::core::ptr::null_mut::<zval>();
    if php_zend_type_core::ptr_is_absent((*struc).is_null()) {
xdebug_xml_add_attribute_exl(node, b"type\0" as *const u8 as *const ::core::ffi::c_char, strlen(b"type\0" as *const u8 as *const ::core::ffi::c_char), b"uninitialized\0" as *const u8 as *const ::core::ffi::c_char, strlen(b"uninitialized\0" as *const u8 as *const ::core::ffi::c_char), 0 as ::core::ffi::c_int, 0 as ::core::ffi::c_int);
        return;
    }
    if zval_get_type(*struc) as ::core::ffi::c_int == IS_INDIRECT {
        tmpz = (**struc).value.zv;
        struc = &raw mut tmpz;
    }
    if zval_get_type(*struc) as ::core::ffi::c_int == IS_REFERENCE {
        tmpz = &raw mut (*(**struc).value.ref_0).val;
        struc = &raw mut tmpz;
    }
    match zval_get_type(*struc) as ::core::ffi::c_int {
        IS_TRUE | IS_FALSE => {
xdebug_xml_add_attribute_exl(node, b"type\0" as *const u8 as *const ::core::ffi::c_char, strlen(b"type\0" as *const u8 as *const ::core::ffi::c_char), b"bool\0" as *const u8 as *const ::core::ffi::c_char, strlen(b"bool\0" as *const u8 as *const ::core::ffi::c_char), 0 as ::core::ffi::c_int, 0 as ::core::ffi::c_int);
            add_unencoded_text_value_attribute_or_element(
                options,
                node,
                xdebug_sprintf(
                    b"%d\0" as *const u8 as *const ::core::ffi::c_char,
                    if zval_get_type(*struc) as ::core::ffi::c_int == IS_TRUE {
                        1 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    },
                ),
            );
        }
        IS_NULL => {
xdebug_xml_add_attribute_exl(node, b"type\0" as *const u8 as *const ::core::ffi::c_char, strlen(b"type\0" as *const u8 as *const ::core::ffi::c_char), b"null\0" as *const u8 as *const ::core::ffi::c_char, strlen(b"null\0" as *const u8 as *const ::core::ffi::c_char), 0 as ::core::ffi::c_int, 0 as ::core::ffi::c_int);
        }
        IS_LONG => {
xdebug_xml_add_attribute_exl(node, b"type\0" as *const u8 as *const ::core::ffi::c_char, strlen(b"type\0" as *const u8 as *const ::core::ffi::c_char), b"int\0" as *const u8 as *const ::core::ffi::c_char, strlen(b"int\0" as *const u8 as *const ::core::ffi::c_char), 0 as ::core::ffi::c_int, 0 as ::core::ffi::c_int);
            add_unencoded_text_value_attribute_or_element(
                options,
                node,
                xdebug_sprintf(XDEBUG_INT_FMT.as_ptr(), (**struc).value.lval),
            );
        }
        IS_DOUBLE => {
xdebug_xml_add_attribute_exl(node, b"type\0" as *const u8 as *const ::core::ffi::c_char, strlen(b"type\0" as *const u8 as *const ::core::ffi::c_char), b"float\0" as *const u8 as *const ::core::ffi::c_char, strlen(b"float\0" as *const u8 as *const ::core::ffi::c_char), 0 as ::core::ffi::c_int, 0 as ::core::ffi::c_int);
            add_unencoded_text_value_attribute_or_element(
                options,
                node,
                xdebug_sprintf(
                    b"%.*H\0" as *const u8 as *const ::core::ffi::c_char,
                    core_globals.serialize_precision as ::core::ffi::c_int,
                    (**struc).value.dval,
                ),
            );
        }
        IS_STRING => {
xdebug_xml_add_attribute_exl(node, b"type\0" as *const u8 as *const ::core::ffi::c_char, strlen(b"type\0" as *const u8 as *const ::core::ffi::c_char), b"string\0" as *const u8 as *const ::core::ffi::c_char, strlen(b"string\0" as *const u8 as *const ::core::ffi::c_char), 0 as ::core::ffi::c_int, 0 as ::core::ffi::c_int);
            if (*options).max_data == 0 as ::core::ffi::c_int
                || (*(**struc).value.str_0).len <= (*options).max_data as size_t
            {
                add_encoded_text_value_attribute_or_element(
                    options,
                    node,
                    xdebug_strndup(
                        &raw mut (*(**struc).value.str_0).val
                            as *mut ::core::ffi::c_char,
                        (*(**struc).value.str_0).len as ::core::ffi::c_int,
                    ),
                    (*(**struc).value.str_0).len,
                );
            } else {
                add_encoded_text_value_attribute_or_element(
                    options,
                    node,
                    xdebug_strndup(
                        &raw mut (*(**struc).value.str_0).val
                            as *mut ::core::ffi::c_char,
                        (*options).max_data,
                    ),
                    (*options).max_data as size_t,
                );
            }
{ let tv: *const ::core::ffi::c_char = xdebug_sprintf(b"%d\0" as *const u8 as *const ::core::ffi::c_char, (*(**struc).value.str_0).len); xdebug_xml_add_attribute_exl(node, b"size\0" as *const u8 as *const ::core::ffi::c_char, strlen(b"size\0" as *const u8 as *const ::core::ffi::c_char), tv, strlen(tv), 0 as ::core::ffi::c_int, 1 as ::core::ffi::c_int); }
        }
        IS_ARRAY => {
            myht = (**struc).value.arr as *mut HashTable;
xdebug_xml_add_attribute_exl(node, b"type\0" as *const u8 as *const ::core::ffi::c_char, strlen(b"type\0" as *const u8 as *const ::core::ffi::c_char), b"array\0" as *const u8 as *const ::core::ffi::c_char, strlen(b"array\0" as *const u8 as *const ::core::ffi::c_char), 0 as ::core::ffi::c_int, 0 as ::core::ffi::c_int);
xdebug_xml_add_attribute_exl(node, b"children\0" as *const u8 as *const ::core::ffi::c_char, strlen(b"children\0" as *const u8 as *const ::core::ffi::c_char), if php_zend_type_core::value_is_positive((*myht).nNumOfElements) { b"1\0" as *const u8 as *const ::core::ffi::c_char } else { b"0\0" as *const u8 as *const ::core::ffi::c_char }, strlen(if php_zend_type_core::value_is_positive((*myht).nNumOfElements) { b"1\0" as *const u8 as *const ::core::ffi::c_char } else { b"0\0" as *const u8 as *const ::core::ffi::c_char }), 0 as ::core::ffi::c_int, 0 as ::core::ffi::c_int);
            if !xdebug_zend_hash_is_recursive(myht) {
{ let tv: *const ::core::ffi::c_char = xdebug_sprintf(b"%d\0" as *const u8 as *const ::core::ffi::c_char, (*myht).nNumOfElements); xdebug_xml_add_attribute_exl(node, b"numchildren\0" as *const u8 as *const ::core::ffi::c_char, strlen(b"numchildren\0" as *const u8 as *const ::core::ffi::c_char), tv, strlen(tv), 0 as ::core::ffi::c_int, 1 as ::core::ffi::c_int); }
                if level < (*options).max_depth {
{ let tv: *const ::core::ffi::c_char = xdebug_sprintf(b"%d\0" as *const u8 as *const ::core::ffi::c_char, (*(*options).runtime.offset(level as isize)).page); xdebug_xml_add_attribute_exl(node, b"page\0" as *const u8 as *const ::core::ffi::c_char, strlen(b"page\0" as *const u8 as *const ::core::ffi::c_char), tv, strlen(tv), 0 as ::core::ffi::c_int, 1 as ::core::ffi::c_int); }
{ let tv: *const ::core::ffi::c_char = xdebug_sprintf(b"%d\0" as *const u8 as *const ::core::ffi::c_char, (*options).max_children); xdebug_xml_add_attribute_exl(node, b"pagesize\0" as *const u8 as *const ::core::ffi::c_char, strlen(b"pagesize\0" as *const u8 as *const ::core::ffi::c_char), tv, strlen(tv), 0 as ::core::ffi::c_int, 1 as ::core::ffi::c_int); }
                    (*(*options).runtime.offset(level as isize))
                        .current_element_nr = 0 as ::core::ffi::c_int;
                    if level == 0 as ::core::ffi::c_int {
                        (*(*options).runtime.offset(level as isize))
                            .start_element_nr = (*options).max_children
                            * (*(*options).runtime.offset(level as isize)).page;
                        (*(*options).runtime.offset(level as isize))
                            .end_element_nr = (*options).max_children
                            * ((*(*options).runtime.offset(level as isize)).page
                                + 1 as ::core::ffi::c_int);
                    } else {
                        (*(*options).runtime.offset(level as isize))
                            .start_element_nr = 0 as ::core::ffi::c_int;
                        (*(*options).runtime.offset(level as isize))
                            .end_element_nr = (*options).max_children;
                    }
                    xdebug_zend_hash_apply_protection_begin(myht);
{
        let __ht: *const HashTable = myht;
        let mut __h: zend_ulong = 0;
        let mut __key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        let mut _idx: uint32_t = 0 as uint32_t;
        let _size: size_t = (::core::mem::size_of::<zval>() as size_t).wrapping_add(
            ((!(*__ht).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t).wrapping_mul(
                (::core::mem::size_of::<Bucket>() as size_t)
                    .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                    .wrapping_div(HASH_FLAG_PACKED as size_t),
            ),
        );
        let mut __z: *mut zval = ((*__ht).c2rust_unnamed.arPacked
            as *mut ::core::ffi::c_char)
            .offset((_idx as size_t).wrapping_mul(_size) as isize) as *mut zval;
        let mut _count: uint32_t = (*__ht).nNumUsed.wrapping_sub(_idx);
        while php_zend_type_core::value_is_positive(_count) {
            let mut _z: *mut zval = __z;
            if php_zend_type_core::flags_any_set((*__ht).u.flags, HASH_FLAG_PACKED as uint32_t) {
                __z = __z.offset(1);
                __h = _idx as zend_ulong;
                _idx = _idx.wrapping_add(1);
            } else {
                let _p: *mut Bucket = __z as *mut Bucket;
                __z = &raw mut (*_p.offset(1 as ::core::ffi::c_int as isize)).val
                    as *mut zval;
                __h = (*_p).h;
                __key = (*_p).key as *mut zend_string;
                if 1 as ::core::ffi::c_int != 0
                    && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT
                {
                    _z = (*_z).value.zv as *mut zval;
                }
            }
            if !(php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int)) {
                num = __h;
                key = __key;
                z_val = _z;
                xdebug_array_element_export_xml_node(
                    z_val, num, key, level, node, name, options,
                );
            }
            _count = _count.wrapping_sub(1);
        }
    }
                    xdebug_zend_hash_apply_protection_end(myht);
                }
            } else {
xdebug_xml_add_attribute_exl(node, b"recursive\0" as *const u8 as *const ::core::ffi::c_char, strlen(b"recursive\0" as *const u8 as *const ::core::ffi::c_char), b"1\0" as *const u8 as *const ::core::ffi::c_char, strlen(b"1\0" as *const u8 as *const ::core::ffi::c_char), 0 as ::core::ffi::c_int, 0 as ::core::ffi::c_int);
            }
        }
        IS_OBJECT => {
            let mut merged_hash: *mut HashTable =
                ::core::ptr::null_mut::<HashTable>();
            let mut class_name: *mut zend_string =
                ::core::ptr::null_mut::<zend_string>();
            let mut ce: *mut zend_class_entry =
                ::core::ptr::null_mut::<zend_class_entry>();
            let mut extra_children: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
            let mut zpi_val: *mut zend_property_info =
                ::core::ptr::null_mut::<zend_property_info>();
            class_name = (*(*(**struc).value.obj).ce).name;
            ce = zend_fetch_class(class_name, ZEND_FETCH_CLASS_DEFAULT as uint32_t);
            if (*ce).type_0 as ::core::ffi::c_int != ZEND_INTERNAL_CLASS
                && zend_object_is_lazy((**struc).value.obj)
            {
                if zend_object_is_lazy_proxy((**struc).value.obj) {
{ let orig_value: *mut xdebug_str = xdebug_xml_get_attribute_value(node, b"facet\0" as *const u8 as *const ::core::ffi::c_char); if php_zend_type_core::ptr_is_present(orig_value.is_null()) { xdebug_str_addc(orig_value, ' ' as i32 as ::core::ffi::c_char); xdebug_str_add(orig_value, b"lazy-proxy\0" as *const u8 as *const ::core::ffi::c_char, 0 as ::core::ffi::c_int); } else { xdebug_xml_add_attribute_exl(node, b"facet\0" as *const u8 as *const ::core::ffi::c_char, strlen(b"facet\0" as *const u8 as *const ::core::ffi::c_char), b"lazy-proxy\0" as *const u8 as *const ::core::ffi::c_char, strlen(b"lazy-proxy\0" as *const u8 as *const ::core::ffi::c_char), 0 as ::core::ffi::c_int, 0 as ::core::ffi::c_int); } }
                } else if !zend_lazy_object_initialized((**struc).value.obj) {
xdebug_xml_add_attribute_exl(node, b"type\0" as *const u8 as *const ::core::ffi::c_char, strlen(b"type\0" as *const u8 as *const ::core::ffi::c_char), b"object\0" as *const u8 as *const ::core::ffi::c_char, strlen(b"object\0" as *const u8 as *const ::core::ffi::c_char), 0 as ::core::ffi::c_int, 0 as ::core::ffi::c_int);
{ let orig_value: *mut xdebug_str = xdebug_xml_get_attribute_value(node, b"facet\0" as *const u8 as *const ::core::ffi::c_char); if php_zend_type_core::ptr_is_present(orig_value.is_null()) { xdebug_str_addc(orig_value, ' ' as i32 as ::core::ffi::c_char); xdebug_str_add(orig_value, b"lazy-ghost\0" as *const u8 as *const ::core::ffi::c_char, 0 as ::core::ffi::c_int); } else { xdebug_xml_add_attribute_exl(node, b"facet\0" as *const u8 as *const ::core::ffi::c_char, strlen(b"facet\0" as *const u8 as *const ::core::ffi::c_char), b"lazy-ghost\0" as *const u8 as *const ::core::ffi::c_char, strlen(b"lazy-ghost\0" as *const u8 as *const ::core::ffi::c_char), 0 as ::core::ffi::c_int, 0 as ::core::ffi::c_int); } }
                    return;
                }
            }
            merged_hash = _emalloc_56() as *mut HashTable;
            _zend_hash_init(
                merged_hash,
                128 as uint32_t,
                Some(merged_hash_object_item_dtor),
                false,
            );
            xdebug_zend_hash_apply_protection_begin(&raw mut (*ce).properties_info);
            zend_class_init_statics(ce);
{
        let __ht: *const HashTable = &raw mut (*ce).properties_info;
        let mut _count: uint32_t = (*__ht).nNumUsed;
        let _size: size_t = (::core::mem::size_of::<zval>() as size_t).wrapping_add(
            ((!(*__ht).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t).wrapping_mul(
                (::core::mem::size_of::<Bucket>() as size_t)
                    .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                    .wrapping_div(HASH_FLAG_PACKED as size_t),
            ),
        );
        let mut _z: *mut zval = (*__ht).c2rust_unnamed.arPacked as *mut zval;
        while php_zend_type_core::value_is_positive(_count) {
            if !(php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int)) {
                zpi_val = (*_z).value.ptr as *mut zend_property_info;
                object_item_add_zend_prop_to_merged_hash(
                    zpi_val,
                    merged_hash,
                    XDEBUG_OBJECT_ITEM_TYPE_STATIC_PROPERTY,
                    (**struc).value.obj,
                    ce,
                );
            }
            _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize) as *mut zval;
            _count = _count.wrapping_sub(1);
        }
    }
            xdebug_zend_hash_apply_protection_end(&raw mut (*ce).properties_info);
            myht = xdebug_objdebug_pp(struc, XDEBUG_VAR_OBJDEBUG_DEFAULT);
            if php_zend_type_core::ptr_is_present(myht.is_null()) {
                xdebug_zend_hash_apply_protection_begin(myht);
{
        let __ht: *const HashTable = myht;
        let mut __h: zend_ulong = 0;
        let mut __key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        let mut _idx: uint32_t = 0 as uint32_t;
        let _size: size_t = (::core::mem::size_of::<zval>() as size_t).wrapping_add(
            ((!(*__ht).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t).wrapping_mul(
                (::core::mem::size_of::<Bucket>() as size_t)
                    .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                    .wrapping_div(HASH_FLAG_PACKED as size_t),
            ),
        );
        let mut __z: *mut zval = ((*__ht).c2rust_unnamed.arPacked
            as *mut ::core::ffi::c_char)
            .offset((_idx as size_t).wrapping_mul(_size) as isize) as *mut zval;
        let mut _count: uint32_t = (*__ht).nNumUsed.wrapping_sub(_idx);
        while php_zend_type_core::value_is_positive(_count) {
            let mut _z: *mut zval = __z;
            if php_zend_type_core::flags_any_set((*__ht).u.flags, HASH_FLAG_PACKED as uint32_t) {
                __z = __z.offset(1);
                __h = _idx as zend_ulong;
                _idx = _idx.wrapping_add(1);
            } else {
                let _p: *mut Bucket = __z as *mut Bucket;
                __z = &raw mut (*_p.offset(1 as ::core::ffi::c_int as isize)).val
                    as *mut zval;
                __h = (*_p).h;
                __key = (*_p).key as *mut zend_string;
                if 1 as ::core::ffi::c_int != 0
                    && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT
                {
                    _z = (*_z).value.zv as *mut zval;
                }
            }
            if !(php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int)) {
                num = __h;
                key = __key;
                let tmp_val: *mut zval = _z;
                let mut flags: ::core::ffi::c_int = XDEBUG_OBJECT_ITEM_TYPE_PROPERTY;
                let mut skip: bool = false;
                if (*ce).type_0 as ::core::ffi::c_int != ZEND_INTERNAL_CLASS
                    && php_zend_type_core::ptr_is_present(key.is_null())
                {
                    let mut cls_name: *const ::core::ffi::c_char =
                        ::core::ptr::null::<::core::ffi::c_char>();
                    let mut tmp_prop_name: *const ::core::ffi::c_char =
                        ::core::ptr::null::<::core::ffi::c_char>();
                    let mut tmp_prop_name_len: size_t = 0;
                    let unmangled: *mut zend_string;
                    let info: *mut zend_property_info;
                    zend_unmangle_property_name_ex(
                        key,
                        &raw mut cls_name,
                        &raw mut tmp_prop_name,
                        &raw mut tmp_prop_name_len,
                    );
                    unmangled = zend_string_init_interned
                        .expect("non-null function pointer")(
                        tmp_prop_name,
                        tmp_prop_name_len,
                        false,
                    );
                    info = zend_get_property_info(
                        (*(**struc).value.obj).ce,
                        unmangled,
                        1 as ::core::ffi::c_int,
                    );
                    zend_string_release(unmangled);
                    if php_zend_type_core::ptr_is_present(info.is_null()) && info != ZEND_WRONG_PROPERTY_INFO {
                        if php_zend_type_core::flags_any_set((*info).flags, ZEND_ACC_READONLY as uint32_t) {
                            flags |= XDEBUG_OBJECT_ITEM_TYPE_READONLY;
                        }
                        if php_zend_type_core::flags_any_set((*info).flags, ZEND_ACC_VIRTUAL as uint32_t) {
                            skip = true;
                        }
                    }
                }
                if !skip {
                    object_item_add_to_merged_hash(
                        tmp_val,
                        num,
                        key,
                        merged_hash,
                        flags,
                        (**struc).value.obj,
                    );
                }
            }
            _count = _count.wrapping_sub(1);
        }
    }
                xdebug_zend_hash_apply_protection_end(myht);
            }
xdebug_xml_add_attribute_exl(node, b"type\0" as *const u8 as *const ::core::ffi::c_char, strlen(b"type\0" as *const u8 as *const ::core::ffi::c_char), b"object\0" as *const u8 as *const ::core::ffi::c_char, strlen(b"object\0" as *const u8 as *const ::core::ffi::c_char), 0 as ::core::ffi::c_int, 0 as ::core::ffi::c_int);
            {
                let ce: *mut zend_class_entry = (*(**struc).value.obj).ce;
                if php_zend_type_core::flags_any_set((*ce).ce_flags, ZEND_ACC_ENUM as uint32_t) {
{ let orig_value: *mut xdebug_str = xdebug_xml_get_attribute_value(node, b"facet\0" as *const u8 as *const ::core::ffi::c_char); if php_zend_type_core::ptr_is_present(orig_value.is_null()) { xdebug_str_addc(orig_value, ' ' as i32 as ::core::ffi::c_char); xdebug_str_add(orig_value, b"enum\0" as *const u8 as *const ::core::ffi::c_char, 0 as ::core::ffi::c_int); } else { xdebug_xml_add_attribute_exl(node, b"facet\0" as *const u8 as *const ::core::ffi::c_char, strlen(b"facet\0" as *const u8 as *const ::core::ffi::c_char), b"enum\0" as *const u8 as *const ::core::ffi::c_char, strlen(b"enum\0" as *const u8 as *const ::core::ffi::c_char), 0 as ::core::ffi::c_int, 0 as ::core::ffi::c_int); } }
                }
            }
            if instanceof_function((*(**struc).value.obj).ce, zend_ce_closure) {
{ let orig_value: *mut xdebug_str = xdebug_xml_get_attribute_value(node, b"facet\0" as *const u8 as *const ::core::ffi::c_char); if php_zend_type_core::ptr_is_present(orig_value.is_null()) { xdebug_str_addc(orig_value, ' ' as i32 as ::core::ffi::c_char); xdebug_str_add(orig_value, b"closure\0" as *const u8 as *const ::core::ffi::c_char, 0 as ::core::ffi::c_int); } else { xdebug_xml_add_attribute_exl(node, b"facet\0" as *const u8 as *const ::core::ffi::c_char, strlen(b"facet\0" as *const u8 as *const ::core::ffi::c_char), b"closure\0" as *const u8 as *const ::core::ffi::c_char, strlen(b"closure\0" as *const u8 as *const ::core::ffi::c_char), 0 as ::core::ffi::c_int, 0 as ::core::ffi::c_int); } }
            }
            {
                let mut tmp_str: xdebug_str = xdebug_str {
                    l: (*class_name).len,
                    a: 0 as size_t,
                    d: &raw mut (*class_name).val as *mut ::core::ffi::c_char,
                    rc: 0 as size_t,
                    is_static: false,
                };
                add_xml_attribute_or_element(
                    options,
                    node,
                    b"classname\0" as *const u8 as *const ::core::ffi::c_char,
                    9 as ::core::ffi::c_int,
                    &raw mut tmp_str,
                );
            }
xdebug_xml_add_attribute_exl(node, b"children\0" as *const u8 as *const ::core::ffi::c_char, strlen(b"children\0" as *const u8 as *const ::core::ffi::c_char), if php_zend_type_core::value_is_nonzero((*merged_hash).nNumOfElements) || extra_children != 0 as ::core::ffi::c_int { b"1\0" as *const u8 as *const ::core::ffi::c_char } else { b"0\0" as *const u8 as *const ::core::ffi::c_char }, strlen(if php_zend_type_core::value_is_nonzero((*merged_hash).nNumOfElements) || extra_children != 0 as ::core::ffi::c_int { b"1\0" as *const u8 as *const ::core::ffi::c_char } else { b"0\0" as *const u8 as *const ::core::ffi::c_char }), 0 as ::core::ffi::c_int, 0 as ::core::ffi::c_int);
            if php_zend_type_core::ptr_is_absent(myht.is_null()) || !xdebug_zend_hash_is_recursive(myht) {
{ let tv: *const ::core::ffi::c_char = xdebug_sprintf(b"%d\0" as *const u8 as *const ::core::ffi::c_char, zend_hash_num_elements(merged_hash) as ::core::ffi::c_int + extra_children); xdebug_xml_add_attribute_exl(node, b"numchildren\0" as *const u8 as *const ::core::ffi::c_char, strlen(b"numchildren\0" as *const u8 as *const ::core::ffi::c_char), tv, strlen(tv), 0 as ::core::ffi::c_int, 1 as ::core::ffi::c_int); }
                if level < (*options).max_depth {
{ let tv: *const ::core::ffi::c_char = xdebug_sprintf(b"%d\0" as *const u8 as *const ::core::ffi::c_char, (*(*options).runtime.offset(level as isize)).page); xdebug_xml_add_attribute_exl(node, b"page\0" as *const u8 as *const ::core::ffi::c_char, strlen(b"page\0" as *const u8 as *const ::core::ffi::c_char), tv, strlen(tv), 0 as ::core::ffi::c_int, 1 as ::core::ffi::c_int); }
{ let tv: *const ::core::ffi::c_char = xdebug_sprintf(b"%d\0" as *const u8 as *const ::core::ffi::c_char, (*options).max_children); xdebug_xml_add_attribute_exl(node, b"pagesize\0" as *const u8 as *const ::core::ffi::c_char, strlen(b"pagesize\0" as *const u8 as *const ::core::ffi::c_char), tv, strlen(tv), 0 as ::core::ffi::c_int, 1 as ::core::ffi::c_int); }
                    (*(*options).runtime.offset(level as isize))
                        .current_element_nr = 0 as ::core::ffi::c_int;
                    if level == 0 as ::core::ffi::c_int {
                        (*(*options).runtime.offset(level as isize))
                            .start_element_nr = (*options).max_children
                            * (*(*options).runtime.offset(level as isize)).page;
                        (*(*options).runtime.offset(level as isize))
                            .end_element_nr = (*options).max_children
                            * ((*(*options).runtime.offset(level as isize)).page
                                + 1 as ::core::ffi::c_int);
                    } else {
                        (*(*options).runtime.offset(level as isize))
                            .start_element_nr = 0 as ::core::ffi::c_int;
                        (*(*options).runtime.offset(level as isize))
                            .end_element_nr = (*options).max_children;
                    }
                    xdebug_zend_hash_apply_protection_begin(merged_hash);
{
        let __ht: *const HashTable = merged_hash;
        let mut __h: zend_ulong = 0;
        let mut __key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        let mut _idx: uint32_t = 0 as uint32_t;
        let _size: size_t = (::core::mem::size_of::<zval>() as size_t).wrapping_add(
            ((!(*__ht).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t).wrapping_mul(
                (::core::mem::size_of::<Bucket>() as size_t)
                    .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                    .wrapping_div(HASH_FLAG_PACKED as size_t),
            ),
        );
        let mut __z: *mut zval = ((*__ht).c2rust_unnamed.arPacked
            as *mut ::core::ffi::c_char)
            .offset((_idx as size_t).wrapping_mul(_size) as isize) as *mut zval;
        let mut _count: uint32_t = (*__ht).nNumUsed.wrapping_sub(_idx);
        while php_zend_type_core::value_is_positive(_count) {
            let mut _z: *mut zval = __z;
            if php_zend_type_core::flags_any_set((*__ht).u.flags, HASH_FLAG_PACKED as uint32_t) {
                __z = __z.offset(1);
                __h = _idx as zend_ulong;
                _idx = _idx.wrapping_add(1);
            } else {
                let _p: *mut Bucket = __z as *mut Bucket;
                __z = &raw mut (*_p.offset(1 as ::core::ffi::c_int as isize)).val
                    as *mut zval;
                __h = (*_p).h;
                __key = (*_p).key as *mut zend_string;
                if 0 as ::core::ffi::c_int != 0
                    && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT
                {
                    _z = (*_z).value.zv as *mut zval;
                }
            }
            if !(php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int)) {
                num = __h;
                key = __key;
                xoi_val = (*_z).value.ptr as *mut xdebug_object_item;
                xdebug_object_element_export_xml_node(
                    xoi_val,
                    level,
                    node,
                    name,
                    options,
                    &raw mut (*class_name).val as *mut ::core::ffi::c_char,
                );
            }
            _count = _count.wrapping_sub(1);
        }
    }
                    xdebug_zend_hash_apply_protection_end(merged_hash);
                }
            }
            zend_hash_destroy(merged_hash);
            _efree_56(merged_hash as *mut ::core::ffi::c_void);
            if php_zend_type_core::ptr_is_present(myht.is_null()) {
                zend_array_release(myht as *mut zend_array);
            }
        }
        IS_RESOURCE => {
            let type_name: *mut ::core::ffi::c_char;
xdebug_xml_add_attribute_exl(node, b"type\0" as *const u8 as *const ::core::ffi::c_char, strlen(b"type\0" as *const u8 as *const ::core::ffi::c_char), b"resource\0" as *const u8 as *const ::core::ffi::c_char, strlen(b"resource\0" as *const u8 as *const ::core::ffi::c_char), 0 as ::core::ffi::c_int, 0 as ::core::ffi::c_int);
            type_name = zend_rsrc_list_get_rsrc_type((**struc).value.res)
                as *mut ::core::ffi::c_char;
            xdebug_xml_add_text(
                node,
                xdebug_sprintf(
                    b"resource id='%ld' type='%s'\0" as *const u8 as *const ::core::ffi::c_char,
                    (*(**struc).value.res).handle,
                    if php_zend_type_core::ptr_is_present(type_name.is_null()) {
                        type_name
                    } else {
                        b"Unknown\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char
                    },
                ),
            );
        }
        IS_UNDEF => {
xdebug_xml_add_attribute_exl(node, b"type\0" as *const u8 as *const ::core::ffi::c_char, strlen(b"type\0" as *const u8 as *const ::core::ffi::c_char), b"uninitialized\0" as *const u8 as *const ::core::ffi::c_char, strlen(b"uninitialized\0" as *const u8 as *const ::core::ffi::c_char), 0 as ::core::ffi::c_int, 0 as ::core::ffi::c_int);
        }
        _ => {
xdebug_xml_add_attribute_exl(node, b"type\0" as *const u8 as *const ::core::ffi::c_char, strlen(b"type\0" as *const u8 as *const ::core::ffi::c_char), b"null\0" as *const u8 as *const ::core::ffi::c_char, strlen(b"null\0" as *const u8 as *const ::core::ffi::c_char), 0 as ::core::ffi::c_int, 0 as ::core::ffi::c_int);
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_get_zval_value_xml_node_ex(
    mut name: *mut xdebug_str,
    mut val: *mut zval,
    mut var_type: ::core::ffi::c_int,
    mut options: *mut xdebug_var_export_options,
) -> *mut xdebug_xml_node {
    let mut node: *mut xdebug_xml_node = ::core::ptr::null_mut::<xdebug_xml_node>();
    let mut short_name: *mut xdebug_str = ::core::ptr::null_mut::<xdebug_str>();
    let mut full_name: *mut xdebug_str = ::core::ptr::null_mut::<xdebug_str>();
    node = xdebug_xml_node_init_ex(
        b"property\0" as *const u8 as *const ::core::ffi::c_char,
        0 as ::core::ffi::c_int,
    );
    (*options).encode_as_extended_property = 0 as ::core::ffi::c_int;
    if php_zend_type_core::ptr_is_present(name.is_null()) {
        match var_type {
            XDEBUG_VAR_TYPE_NORMAL => {
                short_name = prepare_variable_name(name);
                full_name = xdebug_str_copy(short_name);
            }
            XDEBUG_VAR_TYPE_STATIC => {
                let mut tmp_formatted_name: xdebug_str = xdebug_str {
                    l: 0 as size_t,
                    a: 0 as size_t,
                    d: ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    rc: 0 as size_t,
                    is_static: true_0 != 0,
                };
                xdebug_str_addl(
                    &raw mut tmp_formatted_name,
                    b"::\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as usize)
                        .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                    0 as ::core::ffi::c_int,
                );
                xdebug_str_add_str(&raw mut tmp_formatted_name, name);
                short_name = xdebug_str_clone(&raw mut tmp_formatted_name);
                full_name = xdebug_str_clone(&raw mut tmp_formatted_name);
                xdebug_str_destroy(&raw mut tmp_formatted_name);
            }
            XDEBUG_VAR_TYPE_CONSTANT => {
                short_name = xdebug_str_copy(name);
                full_name = xdebug_str_copy(name);
            }
            _ => {}
        }
        check_if_extended_properties_are_needed(options, short_name, full_name, val);
        add_xml_attribute_or_element(
            options,
            node,
            b"name\0" as *const u8 as *const ::core::ffi::c_char,
            4 as ::core::ffi::c_int,
            short_name,
        );
        add_xml_attribute_or_element(
            options,
            node,
            b"fullname\0" as *const u8 as *const ::core::ffi::c_char,
            8 as ::core::ffi::c_int,
            full_name,
        );
    }
    xdebug_var_export_xml_node(
        &raw mut val,
        if php_zend_type_core::ptr_is_present(full_name.is_null()) {
            full_name
        } else {
            ::core::ptr::null_mut::<xdebug_str>()
        },
        node,
        options,
        0 as ::core::ffi::c_int,
    );
    if php_zend_type_core::ptr_is_present(short_name.is_null()) {
        xdebug_str_free(short_name);
    }
    if php_zend_type_core::ptr_is_present(full_name.is_null()) {
        xdebug_str_free(full_name);
    }
    return node;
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
