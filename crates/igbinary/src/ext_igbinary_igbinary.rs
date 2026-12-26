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
pub struct _zend_encoding {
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
pub struct php_unserialize_data {
    _private: [u8; 0],
}
#[repr(C)]
pub struct php_serialize_data {
    _private: [u8; 0],
}
extern "C" {
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn memcmp(
        __s1: *const ::core::ffi::c_void,
        __s2: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn strcasecmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn zend_std_get_properties(object: *mut zend_object) -> *mut HashTable;
    fn zend_get_properties_for(
        obj: *mut zval,
        purpose: zend_prop_purpose,
    ) -> *mut HashTable;
    fn zend_error(type_0: ::core::ffi::c_int, format: *const ::core::ffi::c_char, ...);
    fn zend_throw_error(
        exception_ce: *mut zend_class_entry,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn zend_type_error(format: *const ::core::ffi::c_char, ...);
    fn zend_value_error(format: *const ::core::ffi::c_char, ...);
    fn zend_mangle_property_name(
        src1: *const ::core::ffi::c_char,
        src1_length: size_t,
        src2: *const ::core::ffi::c_char,
        src2_length: size_t,
        internal: bool,
    ) -> *mut zend_string;
    fn zend_unmangle_property_name_ex(
        name: *const zend_string,
        class_name: *mut *const ::core::ffi::c_char,
        prop_name: *mut *const ::core::ffi::c_char,
        prop_len: *mut size_t,
    ) -> zend_result;
    fn zend_lazy_object_get_property_info_for_slot(
        obj: *mut zend_object,
        slot: *mut zval,
    ) -> *mut zend_property_info;
    fn zend_register_ini_entries_ex(
        ini_entry: *const zend_ini_entry_def,
        module_number: ::core::ffi::c_int,
        module_type: ::core::ffi::c_int,
    ) -> zend_result;
    fn zend_unregister_ini_entries_ex(
        module_number: ::core::ffi::c_int,
        module_type: ::core::ffi::c_int,
    );
    fn display_ini_entries(module: *mut zend_module_entry);
    fn zend_ini_boolean_displayer_cb(
        ini_entry: *mut zend_ini_entry,
        type_0: ::core::ffi::c_int,
    );
    fn OnUpdateBool(
        entry: *mut zend_ini_entry,
        new_value: *mut zend_string,
        mh_arg1: *mut ::core::ffi::c_void,
        mh_arg2: *mut ::core::ffi::c_void,
        mh_arg3: *mut ::core::ffi::c_void,
        stage: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn OnUpdateLong(
        entry: *mut zend_ini_entry,
        new_value: *mut zend_string,
        mh_arg1: *mut ::core::ffi::c_void,
        mh_arg2: *mut ::core::ffi::c_void,
        mh_arg3: *mut ::core::ffi::c_void,
        stage: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn zend_parse_parameters(
        num_args: uint32_t,
        type_spec: *const ::core::ffi::c_char,
        ...
    ) -> zend_result;
    fn zend_zval_value_name(arg: *const zval) -> *const ::core::ffi::c_char;
    fn zend_separate_class_constants_table(
        class_type: *mut zend_class_entry,
    ) -> *mut HashTable;
    fn object_init_ex(arg: *mut zval, ce: *mut zend_class_entry) -> zend_result;
    fn _call_user_function_impl(
        object: *mut zval,
        function_name: *mut zval,
        retval_ptr: *mut zval,
        param_count: uint32_t,
        params: *mut zval,
        named_params: *mut HashTable,
    ) -> zend_result;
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
    fn _erealloc(
        ptr: *mut ::core::ffi::c_void,
        size: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree_80(_: *mut ::core::ffi::c_void);
    fn _efree_1792(_: *mut ::core::ffi::c_void);
    fn _efree_2048(_: *mut ::core::ffi::c_void);
    fn _efree_16(_: *mut ::core::ffi::c_void);
    fn _efree_24(_: *mut ::core::ffi::c_void);
    fn _efree_32(_: *mut ::core::ffi::c_void);
    fn _efree_40(_: *mut ::core::ffi::c_void);
    fn _efree_2560(_: *mut ::core::ffi::c_void);
    fn _efree_3072(_: *mut ::core::ffi::c_void);
    fn _efree_48(_: *mut ::core::ffi::c_void);
    fn _efree_224(_: *mut ::core::ffi::c_void);
    fn _efree_56(_: *mut ::core::ffi::c_void);
    fn _efree_64(_: *mut ::core::ffi::c_void);
    fn _efree_192(_: *mut ::core::ffi::c_void);
    fn _efree_96(_: *mut ::core::ffi::c_void);
    fn _efree_256(_: *mut ::core::ffi::c_void);
    fn _efree_320(_: *mut ::core::ffi::c_void);
    fn _efree_384(_: *mut ::core::ffi::c_void);
    fn _efree_448(_: *mut ::core::ffi::c_void);
    fn _efree_512(_: *mut ::core::ffi::c_void);
    fn _efree_640(_: *mut ::core::ffi::c_void);
    fn _efree_112(_: *mut ::core::ffi::c_void);
    fn _efree_128(_: *mut ::core::ffi::c_void);
    fn _efree_8(_: *mut ::core::ffi::c_void);
    fn _efree_768(_: *mut ::core::ffi::c_void);
    fn _efree_896(_: *mut ::core::ffi::c_void);
    fn _efree_1024(_: *mut ::core::ffi::c_void);
    fn _efree_1280(_: *mut ::core::ffi::c_void);
    fn _efree_160(_: *mut ::core::ffi::c_void);
    fn _efree_1536(_: *mut ::core::ffi::c_void);
    fn _efree_large(_: *mut ::core::ffi::c_void, size: size_t);
    fn _efree_huge(_: *mut ::core::ffi::c_void, size: size_t);
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    static mut zend_string_init_existing_interned: zend_string_init_existing_interned_func_t;
    static mut zend_empty_string: *mut zend_string;
    static zend_empty_array: HashTable;
    fn _zend_hash_init(
        ht: *mut HashTable,
        nSize: uint32_t,
        pDestructor: dtor_func_t,
        persistent: bool,
    );
    fn zend_hash_destroy(ht: *mut HashTable);
    fn zend_hash_extend(ht: *mut HashTable, nSize: uint32_t, packed: bool);
    fn zend_hash_add(
        ht: *mut HashTable,
        key: *mut zend_string,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_add_new(
        ht: *mut HashTable,
        key: *mut zend_string,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_index_update(
        ht: *mut HashTable,
        h: zend_ulong,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_index_fupdate(
        ht: *mut HashTable,
        h: zend_ulong,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_add_empty_element(
        ht: *mut HashTable,
        key: *mut zend_string,
    ) -> *mut zval;
    fn zend_hash_index_del(ht: *mut HashTable, h: zend_ulong) -> zend_result;
    fn zend_hash_find(ht: *const HashTable, key: *mut zend_string) -> *mut zval;
    fn zend_hash_str_find(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
    ) -> *mut zval;
    fn zend_hash_index_find(ht: *const HashTable, h: zend_ulong) -> *mut zval;
    fn zend_hash_lookup(ht: *mut HashTable, key: *mut zend_string) -> *mut zval;
    fn zend_hash_index_lookup(ht: *mut HashTable, h: zend_ulong) -> *mut zval;
    fn _zend_new_array_0() -> *mut HashTable;
    fn _zend_new_array(size: uint32_t) -> *mut HashTable;
    fn zend_array_destroy(ht: *mut HashTable);
    fn rc_dtor_func(p: *mut zend_refcounted);
    fn zval_copy_ctor_func(zvalue: *mut zval);
    fn zval_ptr_dtor(zval_ptr: *mut zval);
    fn gc_possible_root(ref_0: *mut zend_refcounted);
    fn zval_get_string_func(op: *mut zval) -> *mut zend_string;
    fn zval_try_get_string_func(op: *mut zval) -> *mut zend_string;
    fn zend_string_tolower_ex(
        str: *mut zend_string,
        persistent: bool,
    ) -> *mut zend_string;
    fn zend_long_to_str(num: zend_long) -> *mut zend_string;
    static mut compiler_globals: _zend_compiler_globals;
    static mut executor_globals: zend_executor_globals;
    fn zend_is_valid_class_name(name: *mut zend_string) -> bool;
    fn zend_lookup_class(name: *mut zend_string) -> *mut zend_class_entry;
    fn zend_verify_prop_assignable_by_ref(
        prop_info: *const zend_property_info,
        orig_val: *mut zval,
        strict: bool,
    ) -> bool;
    fn zend_ref_add_type_source(
        source_list: *mut zend_property_info_source_list,
        prop: *mut zend_property_info,
    );
    fn zend_ref_del_type_source(
        source_list: *mut zend_property_info_source_list,
        prop: *const zend_property_info,
    );
    fn zval_update_constant_ex(
        pp: *mut zval,
        scope: *mut zend_class_entry,
    ) -> zend_result;
    fn zend_objects_store_del(object: *mut zend_object);
    fn zend_get_property_info_for_slot_slow(
        obj: *mut zend_object,
        slot: *mut zval,
    ) -> *mut zend_property_info;
    fn zend_rsrc_list_get_rsrc_type(
        res: *mut zend_resource,
    ) -> *const ::core::ffi::c_char;
    fn zend_get_constant(name: *mut zend_string) -> *mut zval;
    fn php_error_docref(
        docref: *const ::core::ffi::c_char,
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn __ctype_b_loc() -> *mut *const ::core::ffi::c_ushort;
    static mut core_globals: _php_core_globals;
    fn zend_throw_exception_ex(
        exception_ce: *mut zend_class_entry,
        code: zend_long,
        format: *const ::core::ffi::c_char,
        ...
    ) -> *mut zend_object;
    fn php_info_print_table_row(num_cols: ::core::ffi::c_int, ...);
    fn php_info_print_table_start();
    fn php_info_print_table_end();
    static mut basic_globals: php_basic_globals;
    fn php_var_unserialize_init() -> php_unserialize_data_t;
    fn php_var_unserialize_destroy(d: php_unserialize_data_t);
    fn php_set_session_var(
        name: *mut zend_string,
        state_val: *mut zval,
        var_hash: *mut php_unserialize_data_t,
    ) -> *mut zval;
    fn php_session_register_serializer(
        name: *const ::core::ffi::c_char,
        encode: Option<unsafe extern "C" fn() -> *mut zend_string>,
        decode: Option<
            unsafe extern "C" fn(*const ::core::ffi::c_char, size_t) -> zend_result,
        >,
    ) -> zend_result;
    static mut ps_globals: zend_ps_globals;
    static mut php_ce_incomplete_class: *mut zend_class_entry;
    fn php_lookup_class_name(object: *mut zend_object) -> *mut zend_string;
    fn php_store_class_name(object: *mut zval, name: *mut zend_string);
    fn hash_si_init(h: *mut hash_si, size: uint32_t) -> ::core::ffi::c_int;
    fn hash_si_deinit(h: *mut hash_si);
    fn hash_si_find_or_insert(
        h: *mut hash_si,
        key: *mut zend_string,
        value: uint32_t,
    ) -> hash_si_result;
    fn hash_si_ptr_init(h: *mut hash_si_ptr, size: size_t) -> ::core::ffi::c_int;
    fn hash_si_ptr_deinit(h: *mut hash_si_ptr);
    fn hash_si_ptr_find_or_insert(
        h: *mut hash_si_ptr,
        key: uintptr_t,
        value: uint32_t,
    ) -> size_t;
    fn hash_si_ptr_find(h: *const hash_si_ptr, key: uintptr_t) -> size_t;
    fn hash_si_ptr_set(h: *mut hash_si_ptr, key: uintptr_t, value: uint32_t);
}
pub type __uint128_t = u128;
pub type size_t = usize;
pub type __uint8_t = u8;
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __uint64_t = u64;
pub type __dev_t = ::core::ffi::c_ulong;
pub type __uid_t = ::core::ffi::c_uint;
pub type __gid_t = ::core::ffi::c_uint;
pub type __ino_t = ::core::ffi::c_ulong;
pub type __mode_t = ::core::ffi::c_uint;
pub type __nlink_t = ::core::ffi::c_ulong;
pub type __off_t = ::core::ffi::c_long;
pub type __time_t = ::core::ffi::c_long;
pub type __blksize_t = ::core::ffi::c_long;
pub type __blkcnt_t = ::core::ffi::c_long;
pub type __syscall_slong_t = ::core::ffi::c_long;
pub type time_t = __time_t;
pub type int64_t = __int64_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __sigset_t {
    pub __val: [::core::ffi::c_ulong; 16],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct timespec {
    pub tv_sec: __time_t,
    pub tv_nsec: __syscall_slong_t,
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
pub type zend_uchar = ::core::ffi::c_uchar;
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
pub struct zend_get_gc_buffer {
    pub cur: *mut zval,
    pub end: *mut zval,
    pub start: *mut zval,
}
pub type zend_string_init_existing_interned_func_t = Option<
    unsafe extern "C" fn(*const ::core::ffi::c_char, size_t, bool) -> *mut zend_string,
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct stat {
    pub st_dev: __dev_t,
    pub st_ino: __ino_t,
    pub st_nlink: __nlink_t,
    pub st_mode: __mode_t,
    pub st_uid: __uid_t,
    pub st_gid: __gid_t,
    pub __pad0: ::core::ffi::c_int,
    pub st_rdev: __dev_t,
    pub st_size: __off_t,
    pub st_blksize: __blksize_t,
    pub st_blocks: __blkcnt_t,
    pub st_atim: timespec,
    pub st_mtim: timespec,
    pub st_ctim: timespec,
    pub __glibc_reserved: [__syscall_slong_t; 3],
}
pub type zend_stat_t = stat;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct smart_str {
    pub s: *mut zend_string,
    pub a: size_t,
}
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_class_constant {
    pub value: zval,
    pub doc_comment: *mut zend_string,
    pub attributes: *mut HashTable,
    pub ce: *mut zend_class_entry,
    pub type_0: zend_type,
}
pub type zend_class_constant = _zend_class_constant;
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
pub type zend_module_dep = _zend_module_dep;
pub type zend_function_entry = _zend_function_entry;
pub type C2RustUnnamed_15 = ::core::ffi::c_uint;
pub const _ISalnum: C2RustUnnamed_15 = 8;
pub const _ISpunct: C2RustUnnamed_15 = 4;
pub const _IScntrl: C2RustUnnamed_15 = 2;
pub const _ISblank: C2RustUnnamed_15 = 1;
pub const _ISgraph: C2RustUnnamed_15 = 32768;
pub const _ISprint: C2RustUnnamed_15 = 16384;
pub const _ISspace: C2RustUnnamed_15 = 8192;
pub const _ISxdigit: C2RustUnnamed_15 = 4096;
pub const _ISdigit: C2RustUnnamed_15 = 2048;
pub const _ISalpha: C2RustUnnamed_15 = 1024;
pub const _ISlower: C2RustUnnamed_15 = 512;
pub const _ISupper: C2RustUnnamed_15 = 256;
pub type php_stream_statbuf = _php_stream_statbuf;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_statbuf {
    pub sb: zend_stat_t,
}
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
pub struct url_adapt_state_ex_t {
    pub tag: smart_str,
    pub arg: smart_str,
    pub val: smart_str,
    pub buf: smart_str,
    pub result: smart_str,
    pub form_app: smart_str,
    pub url_app: smart_str,
    pub active: ::core::ffi::c_int,
    pub lookup_data: *mut ::core::ffi::c_char,
    pub state: ::core::ffi::c_int,
    pub type_0: ::core::ffi::c_int,
    pub attr_val: smart_str,
    pub tag_type: ::core::ffi::c_int,
    pub attr_type: ::core::ffi::c_int,
    pub tags: *mut HashTable,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_basic_globals {
    pub user_shutdown_function_names: *mut HashTable,
    pub putenv_ht: HashTable,
    pub strtok_string: *mut zend_string,
    pub ctype_string: *mut zend_string,
    pub locale_changed: bool,
    pub strtok_last: *mut ::core::ffi::c_char,
    pub strtok_table: [::core::ffi::c_char; 256],
    pub strtok_len: size_t,
    pub user_compare_fci: zend_fcall_info,
    pub user_compare_fci_cache: zend_fcall_info_cache,
    pub user_tick_functions: *mut zend_llist,
    pub active_ini_file_section: zval,
    pub last_http_headers: zval,
    pub page_uid: zend_long,
    pub page_gid: zend_long,
    pub page_inode: zend_long,
    pub page_mtime: time_t,
    pub CurrentStatFile: *mut zend_string,
    pub CurrentLStatFile: *mut zend_string,
    pub ssb: php_stream_statbuf,
    pub lssb: php_stream_statbuf,
    pub syslog_device: *mut ::core::ffi::c_char,
    pub serialize_lock: ::core::ffi::c_uint,
    pub serialize: C2RustUnnamed_17,
    pub unserialize: C2RustUnnamed_16,
    pub url_adapt_session_ex: url_adapt_state_ex_t,
    pub url_adapt_session_hosts_ht: HashTable,
    pub url_adapt_output_ex: url_adapt_state_ex_t,
    pub url_adapt_output_hosts_ht: HashTable,
    pub user_filter_map: *mut HashTable,
    pub umask: ::core::ffi::c_int,
    pub unserialize_max_depth: zend_long,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_16 {
    pub data: *mut php_unserialize_data,
    pub level: ::core::ffi::c_uint,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_17 {
    pub data: *mut php_serialize_data,
    pub level: ::core::ffi::c_uint,
}
pub type php_basic_globals = _php_basic_globals;
pub type php_unserialize_data_t = *mut php_unserialize_data;
pub type php_random_uint128_t = __uint128_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_random_status_state_pcgoneseq128xslrr64 {
    pub state: php_random_uint128_t,
}
pub type php_random_status_state_pcgoneseq128xslrr64 = _php_random_status_state_pcgoneseq128xslrr64;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_random_result {
    pub result: uint64_t,
    pub size: size_t,
}
pub type php_random_result = _php_random_result;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_random_algo {
    pub state_size: size_t,
    pub generate: Option<
        unsafe extern "C" fn(*mut ::core::ffi::c_void) -> php_random_result,
    >,
    pub range: Option<
        unsafe extern "C" fn(*mut ::core::ffi::c_void, zend_long, zend_long) -> zend_long,
    >,
    pub serialize: Option<
        unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut HashTable) -> bool,
    >,
    pub unserialize: Option<
        unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut HashTable) -> bool,
    >,
}
pub type php_random_algo = _php_random_algo;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_random_algo_with_state {
    pub algo: *const php_random_algo,
    pub state: *mut ::core::ffi::c_void,
}
pub type php_random_algo_with_state = _php_random_algo_with_state;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ps_module_struct {
    pub s_name: *const ::core::ffi::c_char,
    pub s_open: Option<
        unsafe extern "C" fn(
            *mut *mut ::core::ffi::c_void,
            *const ::core::ffi::c_char,
            *const ::core::ffi::c_char,
        ) -> zend_result,
    >,
    pub s_close: Option<
        unsafe extern "C" fn(*mut *mut ::core::ffi::c_void) -> zend_result,
    >,
    pub s_read: Option<
        unsafe extern "C" fn(
            *mut *mut ::core::ffi::c_void,
            *mut zend_string,
            *mut *mut zend_string,
            zend_long,
        ) -> zend_result,
    >,
    pub s_write: Option<
        unsafe extern "C" fn(
            *mut *mut ::core::ffi::c_void,
            *mut zend_string,
            *mut zend_string,
            zend_long,
        ) -> zend_result,
    >,
    pub s_destroy: Option<
        unsafe extern "C" fn(
            *mut *mut ::core::ffi::c_void,
            *mut zend_string,
        ) -> zend_result,
    >,
    pub s_gc: Option<
        unsafe extern "C" fn(
            *mut *mut ::core::ffi::c_void,
            zend_long,
            *mut zend_long,
        ) -> zend_long,
    >,
    pub s_create_sid: Option<
        unsafe extern "C" fn(*mut *mut ::core::ffi::c_void) -> *mut zend_string,
    >,
    pub s_validate_sid: Option<
        unsafe extern "C" fn(
            *mut *mut ::core::ffi::c_void,
            *mut zend_string,
        ) -> zend_result,
    >,
    pub s_update_timestamp: Option<
        unsafe extern "C" fn(
            *mut *mut ::core::ffi::c_void,
            *mut zend_string,
            *mut zend_string,
            zend_long,
        ) -> zend_result,
    >,
}
pub type ps_module = ps_module_struct;
pub type php_session_status = ::core::ffi::c_uint;
pub const php_session_active: php_session_status = 2;
pub const php_session_none: php_session_status = 1;
pub const php_session_disabled: php_session_status = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_session_rfc1867_progress {
    pub sid: zval,
    pub key: smart_str,
    pub update_step: zend_long,
    pub next_update: zend_long,
    pub next_update_time: ::core::ffi::c_double,
    pub cancel_upload: bool,
    pub apply_trans_sid: bool,
    pub content_length: size_t,
    pub data: zval,
    pub files: zval,
    pub post_bytes_processed: *mut zval,
    pub current_file_bytes_processed: *mut zval,
    pub current_file: zval,
}
pub type php_session_rfc1867_progress = _php_session_rfc1867_progress;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_ps_globals {
    pub save_path: *mut zend_string,
    pub session_name: *mut zend_string,
    pub id: *mut zend_string,
    pub extern_referer_chk: *mut ::core::ffi::c_char,
    pub cache_limiter: *mut zend_string,
    pub cookie_lifetime: zend_long,
    pub cookie_path: *mut zend_string,
    pub cookie_domain: *mut zend_string,
    pub cookie_samesite: *mut zend_string,
    pub cookie_secure: bool,
    pub cookie_httponly: bool,
    pub cookie_partitioned: bool,
    pub mod_0: *const ps_module,
    pub default_mod: *const ps_module,
    pub mod_data: *mut ::core::ffi::c_void,
    pub session_status: php_session_status,
    pub session_started_filename: *mut zend_string,
    pub session_started_lineno: uint32_t,
    pub module_number: ::core::ffi::c_int,
    pub random_state: php_random_status_state_pcgoneseq128xslrr64,
    pub random: php_random_algo_with_state,
    pub gc_probability: zend_long,
    pub gc_divisor: zend_long,
    pub gc_maxlifetime: zend_long,
    pub cache_expire: zend_long,
    pub mod_user_names: C2RustUnnamed_18,
    pub mod_user_class_name: *mut zend_string,
    pub mod_user_implemented: bool,
    pub mod_user_is_open: bool,
    pub auto_start: bool,
    pub use_cookies: bool,
    pub use_only_cookies: bool,
    pub use_trans_sid: bool,
    pub send_cookie: bool,
    pub define_sid: bool,
    pub serializer: *const ps_serializer_struct,
    pub http_session_vars: zval,
    pub sid_length: zend_long,
    pub sid_bits_per_character: zend_long,
    pub rfc1867_progress: *mut php_session_rfc1867_progress,
    pub rfc1867_prefix: *mut zend_string,
    pub rfc1867_name: *mut zend_string,
    pub rfc1867_freq: zend_long,
    pub rfc1867_min_freq: ::core::ffi::c_double,
    pub rfc1867_enabled: bool,
    pub rfc1867_cleanup: bool,
    pub use_strict_mode: bool,
    pub lazy_write: bool,
    pub in_save_handler: bool,
    pub set_handler: bool,
    pub random_seeded: bool,
    pub session_vars: *mut zend_string,
    pub in_rfc1867_update: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ps_serializer_struct {
    pub name: *const ::core::ffi::c_char,
    pub encode: Option<unsafe extern "C" fn() -> *mut zend_string>,
    pub decode: Option<
        unsafe extern "C" fn(*const ::core::ffi::c_char, size_t) -> zend_result,
    >,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_18 {
    pub ps_open: zval,
    pub ps_close: zval,
    pub ps_read: zval,
    pub ps_write: zval,
    pub ps_destroy: zval,
    pub ps_gc: zval,
    pub ps_create_sid: zval,
    pub ps_validate_sid: zval,
    pub ps_update_timestamp: zval,
}
pub type php_ps_globals = _php_ps_globals;
pub type zend_ps_globals = php_ps_globals;
pub type apc_serialize_t = Option<
    unsafe extern "C" fn(
        *mut *mut ::core::ffi::c_uchar,
        *mut size_t,
        *const zval,
        *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int,
>;
pub type apc_unserialize_t = Option<
    unsafe extern "C" fn(
        *mut zval,
        *mut ::core::ffi::c_uchar,
        size_t,
        *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int,
>;
pub type apc_register_serializer_t = Option<
    unsafe extern "C" fn(
        *const ::core::ffi::c_char,
        apc_serialize_t,
        apc_unserialize_t,
        *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int,
>;
pub type zend_igbinary_globals = _zend_igbinary_globals;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_igbinary_globals {
    pub compact_strings: zend_bool,
    pub unserialize_max_depth: zend_long,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct igbinary_unserialize_data {
    pub buffer: *const uint8_t,
    pub buffer_end: *const uint8_t,
    pub buffer_ptr: *const uint8_t,
    pub strings: *mut *mut zend_string,
    pub strings_count: size_t,
    pub strings_capacity: size_t,
    pub references: *mut igbinary_value_ref,
    pub references_count: size_t,
    pub references_capacity: size_t,
    pub deferred: *mut deferred_call,
    pub deferred_capacity: size_t,
    pub deferred_count: uint32_t,
    pub deferred_finished: zend_bool,
    pub deferred_dtor_tracker: deferred_dtor_tracker,
    pub ref_props: *mut HashTable,
    pub cur_depth: zend_long,
    pub max_depth: zend_long,
    pub allowed_classes: *mut HashTable,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct deferred_dtor_tracker {
    pub zvals: *mut zval,
    pub count: size_t,
    pub capacity: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct deferred_call {
    pub data: C2RustUnnamed_19,
    pub is_unserialize: zend_bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_19 {
    pub wakeup: *mut zend_object,
    pub unserialize: deferred_unserialize_call,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct deferred_unserialize_call {
    pub param: zval,
    pub object: *mut zend_object,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct igbinary_value_ref {
    pub reference: C2RustUnnamed_20,
    pub type_0: zval_ref_type,
}
pub type zval_ref_type = ::core::ffi::c_uint;
pub const IG_REF_IS_EMPTY_ARRAY: zval_ref_type = 3;
pub const IG_REF_IS_ARRAY: zval_ref_type = 2;
pub const IG_REF_IS_OBJECT: zval_ref_type = 1;
pub const IG_REF_IS_REFERENCE: zval_ref_type = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_20 {
    pub reference: *mut zend_reference,
    pub object: *mut zend_object,
    pub array: *mut zend_array,
}
pub type igbinary_type = ::core::ffi::c_uint;
pub const igbinary_type_enum_case: igbinary_type = 39;
pub const igbinary_type_string64: igbinary_type = 38;
pub const igbinary_type_ref: igbinary_type = 37;
pub const igbinary_type_objref32: igbinary_type = 36;
pub const igbinary_type_objref16: igbinary_type = 35;
pub const igbinary_type_objref8: igbinary_type = 34;
pub const igbinary_type_long64n: igbinary_type = 33;
pub const igbinary_type_long64p: igbinary_type = 32;
pub const igbinary_type_object_ser32: igbinary_type = 31;
pub const igbinary_type_object_ser16: igbinary_type = 30;
pub const igbinary_type_object_ser8: igbinary_type = 29;
pub const igbinary_type_object_id32: igbinary_type = 28;
pub const igbinary_type_object_id16: igbinary_type = 27;
pub const igbinary_type_object_id8: igbinary_type = 26;
pub const igbinary_type_object32: igbinary_type = 25;
pub const igbinary_type_object16: igbinary_type = 24;
pub const igbinary_type_object8: igbinary_type = 23;
pub const igbinary_type_array32: igbinary_type = 22;
pub const igbinary_type_array16: igbinary_type = 21;
pub const igbinary_type_array8: igbinary_type = 20;
pub const igbinary_type_string32: igbinary_type = 19;
pub const igbinary_type_string16: igbinary_type = 18;
pub const igbinary_type_string8: igbinary_type = 17;
pub const igbinary_type_string_id32: igbinary_type = 16;
pub const igbinary_type_string_id16: igbinary_type = 15;
pub const igbinary_type_string_id8: igbinary_type = 14;
pub const igbinary_type_string_empty: igbinary_type = 13;
pub const igbinary_type_double: igbinary_type = 12;
pub const igbinary_type_long32n: igbinary_type = 11;
pub const igbinary_type_long32p: igbinary_type = 10;
pub const igbinary_type_long16n: igbinary_type = 9;
pub const igbinary_type_long16p: igbinary_type = 8;
pub const igbinary_type_long8n: igbinary_type = 7;
pub const igbinary_type_long8p: igbinary_type = 6;
pub const igbinary_type_bool_true: igbinary_type = 5;
pub const igbinary_type_bool_false: igbinary_type = 4;
pub const igbinary_type_ref32: igbinary_type = 3;
pub const igbinary_type_ref16: igbinary_type = 2;
pub const igbinary_type_ref8: igbinary_type = 1;
pub const igbinary_type_null: igbinary_type = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_21 {
    pub d: ::core::ffi::c_double,
    pub u: uint64_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct igbinary_memory_manager {
    pub alloc: Option<
        unsafe extern "C" fn(
            size_t,
            *mut ::core::ffi::c_void,
        ) -> *mut ::core::ffi::c_void,
    >,
    pub realloc: Option<
        unsafe extern "C" fn(
            *mut ::core::ffi::c_void,
            size_t,
            *mut ::core::ffi::c_void,
        ) -> *mut ::core::ffi::c_void,
    >,
    pub free: Option<
        unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> (),
    >,
    pub context: *mut ::core::ffi::c_void,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct igbinary_serialize_data {
    pub buffer: *mut uint8_t,
    pub buffer_size: size_t,
    pub buffer_capacity: size_t,
    pub scalar: bool,
    pub compact_strings: bool,
    pub strings: hash_si,
    pub references: hash_si_ptr,
    pub references_id: uint32_t,
    pub string_count: uint32_t,
    pub has_objects_as_null: bool,
    pub deferred_dtor_tracker: deferred_dtor_tracker,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct hash_si_ptr {
    pub size: size_t,
    pub used: size_t,
    pub data: *mut hash_si_ptr_pair,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct hash_si_ptr_pair {
    pub key: uintptr_t,
    pub value: uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct hash_si {
    pub mask: size_t,
    pub used: size_t,
    pub data: *mut hash_si_pair,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct hash_si_pair {
    pub key_zstr: *mut zend_string,
    pub key_hash: uint32_t,
    pub value: uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_22 {
    pub d: ::core::ffi::c_double,
    pub u: uint64_t,
}
pub const hash_si_code_inserted: hash_si_code = 0;
pub type hash_si_code = ::core::ffi::c_uint;
pub const hash_si_code_exception: hash_si_code = 2;
pub const hash_si_code_exists: hash_si_code = 1;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct hash_si_result {
    pub code: hash_si_code,
    pub value: uint32_t,
}
pub const SIZE_MAX: ::core::ffi::c_ulong = 18446744073709551615 as ::core::ffi::c_ulong;
pub const _ZEND_TYPE_MASK: ::core::ffi::c_uint = ((1 as ::core::ffi::c_uint)
    << 25 as ::core::ffi::c_int)
    .wrapping_sub(1 as ::core::ffi::c_uint);
pub const IS_UNDEF: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_FALSE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const IS_TRUE: ::core::ffi::c_int = 3;
pub const IS_LONG: ::core::ffi::c_int = 4;
pub const IS_DOUBLE: ::core::ffi::c_int = 5;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const IS_OBJECT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const IS_RESOURCE: ::core::ffi::c_int = 9;
pub const IS_REFERENCE: ::core::ffi::c_int = 10;
pub const IS_CONSTANT_AST: ::core::ffi::c_int = 11 as ::core::ffi::c_int;
pub const IS_INDIRECT: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
pub const IS_PTR: ::core::ffi::c_int = 13 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_get_type(mut pz: *const zval) -> uint8_t {
    return (*pz).u1.v.type_0;
}
pub const Z_TYPE_FLAGS_MASK: ::core::ffi::c_int = 0xff00 as ::core::ffi::c_int;
pub const Z_TYPE_FLAGS_SHIFT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const GC_TYPE_MASK: ::core::ffi::c_int = 0xf as ::core::ffi::c_int;
pub const GC_FLAGS_MASK: ::core::ffi::c_int = 0x3f0 as ::core::ffi::c_int;
pub const GC_FLAGS_SHIFT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_gc_type(mut gc_type_info: uint32_t) -> uint8_t {
    return (gc_type_info & GC_TYPE_MASK as uint32_t) as uint8_t;
}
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
pub const GC_REFERENCE: ::core::ffi::c_int = IS_REFERENCE
    | GC_NOT_COLLECTABLE << GC_FLAGS_SHIFT;
pub const IS_TYPE_REFCOUNTED: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_int;
pub const IS_TYPE_COLLECTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_int;
pub const IS_INTERNED_STRING_EX: ::core::ffi::c_int = IS_STRING;
pub const IS_STRING_EX: ::core::ffi::c_int = IS_STRING
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT;
pub const IS_ARRAY_EX: ::core::ffi::c_int = IS_ARRAY
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT
    | IS_TYPE_COLLECTABLE << Z_TYPE_FLAGS_SHIFT;
pub const IS_OBJECT_EX: ::core::ffi::c_int = IS_OBJECT
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT
    | IS_TYPE_COLLECTABLE << Z_TYPE_FLAGS_SHIFT;
pub const IS_REFERENCE_EX: ::core::ffi::c_int = IS_REFERENCE
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT
    | IS_TYPE_COLLECTABLE << Z_TYPE_FLAGS_SHIFT;
pub const IS_STR_INTERNED: ::core::ffi::c_int = GC_IMMUTABLE;
pub const IS_STR_PERSISTENT: ::core::ffi::c_int = GC_PERSISTENT;
pub const IS_ARRAY_IMMUTABLE: ::core::ffi::c_int = GC_IMMUTABLE;
pub const IS_OBJ_LAZY_UNINITIALIZED: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 31 as ::core::ffi::c_int;
pub const IS_OBJ_LAZY_PROXY: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 30 as ::core::ffi::c_int;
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
unsafe extern "C" fn zval_addref_p(mut pz: *mut zval) -> uint32_t {
    return zend_gc_addref(&raw mut (*(*pz).value.counted).gc);
}
#[inline(always)]
unsafe extern "C" fn zval_delref_p(mut pz: *mut zval) -> uint32_t {
    return zend_gc_delref(&raw mut (*(*pz).value.counted).gc);
}
pub const ZEND_ACC_VIRTUAL: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 9 as ::core::ffi::c_int;
pub const ZEND_ACC_ENUM: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 28 as ::core::ffi::c_int;
pub const ZEND_ACC_HAS_AST_CONSTANTS: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 24 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_get_unmangled_property_name(
    mut mangled_prop: *const zend_string,
) -> *const ::core::ffi::c_char {
    let mut class_name: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut prop_name: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    zend_unmangle_property_name_ex(
        mangled_prop,
        &raw mut class_name,
        &raw mut prop_name,
        ::core::ptr::null_mut::<size_t>(),
    );
    return prop_name;
}
pub const ZEND_INTERNAL_CLASS: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_object_is_lazy(mut obj: *const zend_object) -> bool {
    return (*obj).extra_flags
        & (IS_OBJ_LAZY_UNINITIALIZED as uint32_t | IS_OBJ_LAZY_PROXY as uint32_t) != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_object_is_lazy_proxy(mut obj: *const zend_object) -> bool {
    return (*obj).extra_flags & IS_OBJ_LAZY_PROXY as uint32_t != 0;
}
pub const ZEND_MODULE_API_NO: ::core::ffi::c_int = 20250925 as ::core::ffi::c_int;
pub const USING_ZTS: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const MODULE_DEP_REQUIRED: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const MODULE_DEP_OPTIONAL: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_class_constants_table(
    mut ce: *mut zend_class_entry,
) -> *mut HashTable {
    if (*ce).ce_flags & ZEND_ACC_HAS_AST_CONSTANTS as uint32_t != 0
        && !(*ce).mutable_data__ptr.is_null()
    {
        let mut mutable_data: *mut zend_class_mutable_data = *((compiler_globals
            .map_ptr_base as *mut ::core::ffi::c_char)
            .offset((*ce).mutable_data__ptr as intptr_t as isize)
            as *mut *mut ::core::ffi::c_void) as *mut zend_class_mutable_data;
        if !mutable_data.is_null() && !(*mutable_data).constants_table.is_null() {
            return (*mutable_data).constants_table
        } else {
            return zend_separate_class_constants_table(ce)
        }
    } else {
        return &raw mut (*ce).constants_table
    };
}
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
unsafe extern "C" fn zend_call_known_instance_method_with_1_params(
    mut fn_0: *mut zend_function,
    mut object: *mut zend_object,
    mut retval_ptr: *mut zval,
    mut param: *mut zval,
) {
    zend_call_known_instance_method(fn_0, object, retval_ptr, 1 as uint32_t, param);
}
#[inline(always)]
unsafe extern "C" fn zend_string_addref(mut s: *mut zend_string) -> uint32_t {
    if zval_gc_flags((*s).gc.u.type_info) & IS_STR_INTERNED as uint32_t == 0 {
        return zend_gc_addref(&raw mut (*s).gc);
    }
    return 1 as uint32_t;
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
unsafe extern "C" fn zend_string_copy(mut s: *mut zend_string) -> *mut zend_string {
    if zval_gc_flags((*s).gc.u.type_info) & IS_STR_INTERNED as uint32_t == 0 {
        zend_gc_addref(&raw mut (*s).gc);
    }
    return s;
}
#[inline(always)]
unsafe extern "C" fn zend_string_release(mut s: *mut zend_string) {
    if zval_gc_flags((*s).gc.u.type_info) & IS_STR_INTERNED as uint32_t == 0 {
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
#[inline(always)]
unsafe extern "C" fn zend_string_release_ex(
    mut s: *mut zend_string,
    mut persistent: bool,
) {
    if zval_gc_flags((*s).gc.u.type_info) & IS_STR_INTERNED as uint32_t == 0 {
        if zend_gc_delref(&raw mut (*s).gc) == 0 as uint32_t {
            if persistent {
                free(s as *mut ::core::ffi::c_void);
            } else {
                _efree(s as *mut ::core::ffi::c_void);
            }
        }
    }
}
#[inline(always)]
unsafe extern "C" fn zend_string_equals_cstr(
    mut s1: *const zend_string,
    mut s2: *const ::core::ffi::c_char,
    mut s2_length: size_t,
) -> bool {
    return (*s1).len == s2_length
        && memcmp(
            &raw const (*s1).val as *const ::core::ffi::c_char
                as *const ::core::ffi::c_void,
            s2 as *const ::core::ffi::c_void,
            s2_length,
        ) == 0;
}
pub const HASH_FLAG_PACKED: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 2 as ::core::ffi::c_int;
pub const HASH_NOMEM: *mut zval = -(1 as ::core::ffi::c_int) as *mut zval;
#[inline(always)]
unsafe extern "C" fn zend_hash_exists(
    mut ht: *const HashTable,
    mut key: *mut zend_string,
) -> bool {
    return !zend_hash_find(ht, key).is_null();
}
#[inline(always)]
unsafe extern "C" fn zend_hash_str_exists(
    mut ht: *const HashTable,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
) -> bool {
    return !zend_hash_str_find(ht, str, len).is_null();
}
#[inline(always)]
unsafe extern "C" fn zend_hash_num_elements(mut ht: *const HashTable) -> uint32_t {
    return (*ht).nNumOfElements;
}
#[inline(always)]
unsafe extern "C" fn zend_array_release(mut array: *mut zend_array) {
    if zval_gc_flags((*array).gc.u.type_info) & IS_ARRAY_IMMUTABLE as uint32_t == 0 {
        if zend_gc_delref(&raw mut (*array).gc) == 0 as uint32_t {
            zend_array_destroy(array as *mut HashTable);
        }
    }
}
#[inline(always)]
unsafe extern "C" fn zend_hash_index_fupdate_ptr(
    mut ht: *mut HashTable,
    mut h: zend_ulong,
    mut pData: *mut ::core::ffi::c_void,
    mut fallible: bool,
) -> *mut ::core::ffi::c_void {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    tmp.value.ptr = pData;
    tmp.u1.type_info = IS_PTR as uint32_t;
    if fallible {
        zv = zend_hash_index_fupdate(ht, h, &raw mut tmp);
        if (zv == -(1 as ::core::ffi::c_int) as *mut zval) as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
        {
            return HASH_NOMEM as *mut ::core::ffi::c_void;
        }
    } else {
        zv = zend_hash_index_update(ht, h, &raw mut tmp);
    }
    return (*zv).value.ptr;
}
#[inline(always)]
unsafe extern "C" fn zend_hash_index_update_ptr(
    mut ht: *mut HashTable,
    mut h: zend_ulong,
    mut pData: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    return zend_hash_index_fupdate_ptr(ht, h, pData, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn zend_hash_find_ptr(
    mut ht: *const HashTable,
    mut key: *mut zend_string,
) -> *mut ::core::ffi::c_void {
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    zv = zend_hash_find(ht, key);
    if !zv.is_null() { return (*zv).value.ptr } else { return NULL };
}
#[inline(always)]
unsafe extern "C" fn zend_hash_str_find_ptr(
    mut ht: *const HashTable,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
) -> *mut ::core::ffi::c_void {
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    zv = zend_hash_str_find(ht, str, len);
    if !zv.is_null() { return (*zv).value.ptr } else { return NULL };
}
#[inline(always)]
unsafe extern "C" fn zend_hash_index_find_ptr(
    mut ht: *const HashTable,
    mut h: zend_ulong,
) -> *mut ::core::ffi::c_void {
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    zv = zend_hash_index_find(ht, h);
    if !zv.is_null() { return (*zv).value.ptr } else { return NULL };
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
unsafe extern "C" fn zval_ptr_dtor_str(mut zval_ptr: *mut zval) {
    if (*zval_ptr).u1.v.type_flags as ::core::ffi::c_int != 0 as ::core::ffi::c_int
        && zval_delref_p(zval_ptr) == 0
    {
        _efree((*zval_ptr).value.str_0 as *mut ::core::ffi::c_void);
    }
}
#[inline(always)]
unsafe extern "C" fn gc_check_possible_root(mut ref_0: *mut zend_refcounted) {
    if ((*ref_0).gc.u.type_info
        == (10 as ::core::ffi::c_int
            | ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
                << 0 as ::core::ffi::c_int) as uint32_t) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        let mut zv: *mut zval = &raw mut (*(ref_0 as *mut zend_reference)).val;
        if !((*zv).u1.v.type_flags as ::core::ffi::c_int & IS_TYPE_COLLECTABLE
            != 0 as ::core::ffi::c_int)
        {
            return;
        }
        ref_0 = (*zv).value.counted;
    }
    if ((*ref_0).gc.u.type_info
        & (0xfffffc00 as uint32_t
            | (((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
                << 0 as ::core::ffi::c_int) as uint32_t) == 0 as uint32_t)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        gc_possible_root(ref_0);
    }
}
#[inline(always)]
unsafe extern "C" fn zval_get_string(mut op: *mut zval) -> *mut zend_string {
    return if (zval_get_type(op) as ::core::ffi::c_int == 6 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        zend_string_copy((*op).value.str_0 as *mut zend_string) as *mut zend_string
    } else {
        zval_get_string_func(op)
    };
}
#[inline(always)]
unsafe extern "C" fn zval_try_get_string(mut op: *mut zval) -> *mut zend_string {
    if (zval_get_type(op) as ::core::ffi::c_int == 6 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        let mut ret: *mut zend_string = zend_string_copy(
            (*op).value.str_0 as *mut zend_string,
        ) as *mut zend_string;
        return ret;
    } else {
        return zval_try_get_string_func(op)
    };
}
#[inline(always)]
unsafe extern "C" fn zend_string_tolower(mut str: *mut zend_string) -> *mut zend_string {
    return zend_string_tolower_ex(str, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn zend_object_release(mut obj: *mut zend_object) {
    if zend_gc_delref(&raw mut (*obj).gc) == 0 as uint32_t {
        zend_objects_store_del(obj);
    } else if ((*(obj as *mut zend_refcounted)).gc.u.type_info
        & (0xfffffc00 as uint32_t
            | (((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
                << 0 as ::core::ffi::c_int) as uint32_t) == 0 as uint32_t)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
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
        return zend_lazy_object_get_property_info_for_slot(obj, slot as *mut zval)
            as *mut zend_property_info;
    }
    let mut table: *mut *mut zend_property_info = (*(*obj).ce).properties_info_table
        as *mut *mut zend_property_info;
    let mut prop_num: intptr_t = slot
        .offset_from(&raw mut (*obj).properties_table as *mut zval) as intptr_t;
    if !(*table.offset(prop_num as isize)).is_null() {
        return *table.offset(prop_num as isize)
    } else {
        return zend_get_property_info_for_slot_slow(obj, slot)
    };
}
#[inline]
unsafe extern "C" fn zend_get_typed_property_info_for_slot(
    mut obj: *mut zend_object,
    mut slot: *mut zval,
) -> *mut zend_property_info {
    let mut prop_info: *mut zend_property_info = zend_get_property_info_for_slot(
        obj,
        slot,
    );
    if !prop_info.is_null()
        && (*prop_info).type_0.type_mask & _ZEND_TYPE_MASK as uint32_t != 0 as uint32_t
    {
        return prop_info;
    }
    return ::core::ptr::null_mut::<zend_property_info>();
}
// `zend_call_stack_position` failed to translate (Unimplemented builtin
// `__builtin_frame_address`). Private stub, same as
// src/ext_json_encoder.rs: the address of a stack slot is a faithful
// stand-in (src/zend_hash.rs already defines the `pub` version; a
// second exported one would be a duplicate symbol). The caller is
// `zend_call_stack_overflowed` (igbinary's unserialize recursion
// guard, igbinary.c:2299).
unsafe extern "C" fn zend_call_stack_position() -> *mut ::core::ffi::c_void {
    let slot: u8 = 0;
    &slot as *const u8 as *mut ::core::ffi::c_void
}

#[inline(always)]
unsafe extern "C" fn zend_call_stack_overflowed(
    mut stack_limit: *mut ::core::ffi::c_void,
) -> bool {
    return zend_call_stack_position() as uintptr_t <= stack_limit as uintptr_t;
}
#[inline(always)]
unsafe extern "C" fn zend_enum_fetch_case_name(mut zobj: *mut zend_object) -> *mut zval {
    return (&raw mut (*zobj).properties_table as *mut zval)
        .offset(0 as ::core::ffi::c_int as isize) as *mut zval;
}
pub const INCOMPLETE_CLASS: [::core::ffi::c_char; 23] = unsafe {
    ::core::mem::transmute::<
        [u8; 23],
        [::core::ffi::c_char; 23],
    >(*b"__PHP_Incomplete_Class\0")
};
pub const APC_SERIALIZER_ABI: [::core::ffi::c_char; 2] = unsafe {
    ::core::mem::transmute::<[u8; 2], [::core::ffi::c_char; 2]>(*b"0\0")
};
unsafe extern "C" fn apc_register_serializer(
    mut name: *const ::core::ffi::c_char,
    mut serialize: apc_serialize_t,
    mut unserialize: apc_unserialize_t,
    mut config: *mut ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut retval: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut php_lookup: *mut zend_string = zend_string_init(
        b"\0apc_register_serializer-0\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 27]>() as size_t)
            .wrapping_sub(1 as size_t),
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    let mut magic: *mut zval = zend_get_constant(php_lookup);
    if !magic.is_null() {
        let mut register_func: apc_register_serializer_t = ::core::mem::transmute::<
            ::libc::intptr_t,
            apc_register_serializer_t,
        >((*magic).value.lval as ::libc::intptr_t);
        if register_func.is_some() {
            retval = register_func
                .expect(
                    "non-null function pointer",
                )(name, serialize, unserialize, NULL_0);
        }
    }
    zend_string_release(php_lookup as *mut zend_string);
    return retval;
}
#[inline(always)]
unsafe extern "C" fn HASH_OF_OBJECT(mut p: *mut zval) -> *mut HashTable {
    return (*(*(*p).value.obj).handlers)
        .get_properties
        .expect("non-null function pointer")((*p).value.obj as *mut zend_object);
}
pub const WANT_REF: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_int;
pub const IGBINARY_REFERENCE_TO_NULL: uint32_t = 0xfffffffe as ::core::ffi::c_uint
    as uint32_t;
pub const IGBINARY_SERIALIZED_AS_NULL: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const IGBINARY_SLEEP_E_LEVEL: ::core::ffi::c_int = E_WARNING;
static mut arginfo_igbinary_serialize: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_igbinary_unserialize: [zend_internal_arg_info; 3] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
#[no_mangle]
pub static mut igbinary_functions: [zend_function_entry; 3] = [_zend_function_entry {
    fname: ::core::ptr::null::<::core::ffi::c_char>(),
    handler: None,
    arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
    num_args: 0,
    flags: 0,
    frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
    doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
static mut igbinary_module_deps: [zend_module_dep; 4] = [
    _zend_module_dep {
        name: b"standard\0" as *const u8 as *const ::core::ffi::c_char,
        rel: ::core::ptr::null::<::core::ffi::c_char>(),
        version: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: MODULE_DEP_REQUIRED as ::core::ffi::c_uchar,
    },
    _zend_module_dep {
        name: b"session\0" as *const u8 as *const ::core::ffi::c_char,
        rel: ::core::ptr::null::<::core::ffi::c_char>(),
        version: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: MODULE_DEP_REQUIRED as ::core::ffi::c_uchar,
    },
    _zend_module_dep {
        name: b"apcu\0" as *const u8 as *const ::core::ffi::c_char,
        rel: ::core::ptr::null::<::core::ffi::c_char>(),
        version: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: MODULE_DEP_OPTIONAL as ::core::ffi::c_uchar,
    },
    _zend_module_dep {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        rel: ::core::ptr::null::<::core::ffi::c_char>(),
        version: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: 0 as ::core::ffi::c_uchar,
    },
];
#[no_mangle]
pub static mut igbinary_module_entry: zend_module_entry = unsafe {
    _zend_module_entry {
        size: ::core::mem::size_of::<zend_module_entry>() as ::core::ffi::c_ushort,
        zend_api: ZEND_MODULE_API_NO as ::core::ffi::c_uint,
        zend_debug: ZEND_DEBUG as ::core::ffi::c_uchar,
        zts: USING_ZTS as ::core::ffi::c_uchar,
        ini_entry: ::core::ptr::null::<_zend_ini_entry>(),
        deps: &raw const igbinary_module_deps as *const _zend_module_dep,
        name: b"igbinary\0" as *const u8 as *const ::core::ffi::c_char,
        functions: &raw const igbinary_functions as *mut zend_function_entry,
        module_startup_func: Some(
            zm_startup_igbinary
                as unsafe extern "C" fn(
                    ::core::ffi::c_int,
                    ::core::ffi::c_int,
                ) -> zend_result,
        ),
        module_shutdown_func: Some(
            zm_shutdown_igbinary
                as unsafe extern "C" fn(
                    ::core::ffi::c_int,
                    ::core::ffi::c_int,
                ) -> zend_result,
        ),
        request_startup_func: None,
        request_shutdown_func: None,
        info_func: Some(
            zm_info_igbinary as unsafe extern "C" fn(*mut zend_module_entry) -> (),
        ),
        version: PHP_IGBINARY_VERSION.as_ptr(),
        globals_size: 0 as size_t,
        globals_ptr: NULL_0,
        globals_ctor: None,
        globals_dtor: None,
        post_deactivate_func: None,
        module_started: 0 as ::core::ffi::c_int,
        type_0: 0 as ::core::ffi::c_uchar,
        handle: NULL_0,
        module_number: 0 as ::core::ffi::c_int,
        build_id: b"API20250925,NTS\0" as *const u8 as *const ::core::ffi::c_char,
    }
};
#[no_mangle]
pub static mut igbinary_globals: zend_igbinary_globals = _zend_igbinary_globals {
    compact_strings: false,
    unserialize_max_depth: 0,
};
pub static mut ini_entries: [zend_ini_entry_def; 3] = [_zend_ini_entry_def {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    on_modify: None,
    mh_arg1: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    mh_arg2: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    value: ::core::ptr::null::<::core::ffi::c_char>(),
    displayer: None,
    value_length: 0,
    name_length: 0,
    modifiable: 0,
}; 3];
pub unsafe extern "C" fn php_igbinary_init_globals(
    mut igbinary_globals_0: *mut zend_igbinary_globals,
) {
    (*igbinary_globals_0).compact_strings = 1 as ::core::ffi::c_int != 0;
    (*igbinary_globals_0).unserialize_max_depth = 4096 as zend_long;
}
#[no_mangle]
pub unsafe extern "C" fn zm_startup_igbinary(
    mut type_0: ::core::ffi::c_int,
    mut module_number: ::core::ffi::c_int,
) -> zend_result {
    // Round 622: globals + ini table registered Once in harness
    // INI_INIT (stripped here, apcu pattern); serializer
    // registries are append-only, guard against per-request
    // MINIT re-run.
    static SERIALIZERS_REGISTERED: ::std::sync::atomic::AtomicBool =
        ::std::sync::atomic::AtomicBool::new(false);
    if !SERIALIZERS_REGISTERED.swap(true, ::std::sync::atomic::Ordering::SeqCst) {
    php_session_register_serializer(
        b"igbinary\0" as *const u8 as *const ::core::ffi::c_char,
        Some(ps_srlzr_encode_igbinary as unsafe extern "C" fn() -> *mut zend_string),
        Some(
            ps_srlzr_decode_igbinary
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_char,
                    size_t,
                ) -> zend_result,
        ),
    );
    apc_register_serializer(
        b"igbinary\0" as *const u8 as *const ::core::ffi::c_char,
        Some(
            igbinary_apc_serializer
                as unsafe extern "C" fn(
                    *mut *mut ::core::ffi::c_uchar,
                    *mut size_t,
                    *const zval,
                    *mut ::core::ffi::c_void,
                ) -> ::core::ffi::c_int,
        ),
        Some(
            igbinary_apc_unserializer
                as unsafe extern "C" fn(
                    *mut zval,
                    *mut ::core::ffi::c_uchar,
                    size_t,
                    *mut ::core::ffi::c_void,
                ) -> ::core::ffi::c_int,
        ),
        NULL_0,
    );
    }
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn zm_shutdown_igbinary(
    mut type_0: ::core::ffi::c_int,
    mut module_number: ::core::ffi::c_int,
) -> zend_result {
    zend_unregister_ini_entries_ex(module_number, type_0);
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn zm_info_igbinary(mut zend_module: *mut zend_module_entry) {
    php_info_print_table_start();
    php_info_print_table_row(
        2 as ::core::ffi::c_int,
        b"igbinary support\0" as *const u8 as *const ::core::ffi::c_char,
        b"enabled\0" as *const u8 as *const ::core::ffi::c_char,
    );
    php_info_print_table_row(
        2 as ::core::ffi::c_int,
        b"igbinary version\0" as *const u8 as *const ::core::ffi::c_char,
        PHP_IGBINARY_VERSION.as_ptr(),
    );
    php_info_print_table_row(
        2 as ::core::ffi::c_int,
        b"igbinary APCu serializer ABI\0" as *const u8 as *const ::core::ffi::c_char,
        APC_SERIALIZER_ABI.as_ptr(),
    );
    php_info_print_table_row(
        2 as ::core::ffi::c_int,
        b"igbinary session support\0" as *const u8 as *const ::core::ffi::c_char,
        b"yes\0" as *const u8 as *const ::core::ffi::c_char,
    );
    php_info_print_table_end();
    display_ini_entries(zend_module);
}
#[inline(always)]
unsafe extern "C" fn igsd_append_ref(
    mut igsd: *mut igbinary_unserialize_data,
    mut v: igbinary_value_ref,
) -> size_t {
    let mut ref_n: size_t = 0;
    if (*igsd).references_count.wrapping_add(1 as size_t) >= (*igsd).references_capacity
    {
        (*igsd).references_capacity = (*igsd)
            .references_capacity
            .wrapping_mul(2 as size_t);
        let mut new_references: *mut igbinary_value_ref = _erealloc(
            (*igsd).references as *mut ::core::ffi::c_void,
            (::core::mem::size_of::<igbinary_value_ref>() as size_t)
                .wrapping_mul((*igsd).references_capacity),
        ) as *mut igbinary_value_ref;
        if new_references.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            return SIZE_MAX as size_t;
        }
        (*igsd).references = new_references;
    }
    let fresh4 = (*igsd).references_count;
    (*igsd).references_count = (*igsd).references_count.wrapping_add(1);
    ref_n = fresh4;
    *(*igsd).references.offset(ref_n as isize) = v;
    return ref_n;
}
#[inline(always)]
unsafe extern "C" fn igsd_ensure_defer_capacity(
    mut igsd: *mut igbinary_unserialize_data,
) -> ::core::ffi::c_int {
    if (*igsd).deferred_count as size_t >= (*igsd).deferred_capacity {
        if (*igsd).deferred_capacity == 0 as size_t {
            (*igsd).deferred_capacity = 2 as size_t;
            (*igsd).deferred = (if 0 != 0 {
                if (::core::mem::size_of::<deferred_call>() as usize)
                    .wrapping_mul((*igsd).deferred_capacity as usize) <= 8 as usize
                {
                    _emalloc_8()
                } else if (::core::mem::size_of::<deferred_call>() as usize)
                    .wrapping_mul((*igsd).deferred_capacity as usize) <= 16 as usize
                {
                    _emalloc_16()
                } else if (::core::mem::size_of::<deferred_call>() as usize)
                    .wrapping_mul((*igsd).deferred_capacity as usize) <= 24 as usize
                {
                    _emalloc_24()
                } else if (::core::mem::size_of::<deferred_call>() as usize)
                    .wrapping_mul((*igsd).deferred_capacity as usize) <= 32 as usize
                {
                    _emalloc_32()
                } else if (::core::mem::size_of::<deferred_call>() as usize)
                    .wrapping_mul((*igsd).deferred_capacity as usize) <= 40 as usize
                {
                    _emalloc_40()
                } else if (::core::mem::size_of::<deferred_call>() as usize)
                    .wrapping_mul((*igsd).deferred_capacity as usize) <= 48 as usize
                {
                    _emalloc_48()
                } else if (::core::mem::size_of::<deferred_call>() as usize)
                    .wrapping_mul((*igsd).deferred_capacity as usize) <= 56 as usize
                {
                    _emalloc_56()
                } else if (::core::mem::size_of::<deferred_call>() as usize)
                    .wrapping_mul((*igsd).deferred_capacity as usize) <= 64 as usize
                {
                    _emalloc_64()
                } else if (::core::mem::size_of::<deferred_call>() as usize)
                    .wrapping_mul((*igsd).deferred_capacity as usize) <= 80 as usize
                {
                    _emalloc_80()
                } else if (::core::mem::size_of::<deferred_call>() as usize)
                    .wrapping_mul((*igsd).deferred_capacity as usize) <= 96 as usize
                {
                    _emalloc_96()
                } else if (::core::mem::size_of::<deferred_call>() as usize)
                    .wrapping_mul((*igsd).deferred_capacity as usize) <= 112 as usize
                {
                    _emalloc_112()
                } else if (::core::mem::size_of::<deferred_call>() as usize)
                    .wrapping_mul((*igsd).deferred_capacity as usize) <= 128 as usize
                {
                    _emalloc_128()
                } else if (::core::mem::size_of::<deferred_call>() as usize)
                    .wrapping_mul((*igsd).deferred_capacity as usize) <= 160 as usize
                {
                    _emalloc_160()
                } else if (::core::mem::size_of::<deferred_call>() as usize)
                    .wrapping_mul((*igsd).deferred_capacity as usize) <= 192 as usize
                {
                    _emalloc_192()
                } else if (::core::mem::size_of::<deferred_call>() as usize)
                    .wrapping_mul((*igsd).deferred_capacity as usize) <= 224 as usize
                {
                    _emalloc_224()
                } else if (::core::mem::size_of::<deferred_call>() as usize)
                    .wrapping_mul((*igsd).deferred_capacity as usize) <= 256 as usize
                {
                    _emalloc_256()
                } else if (::core::mem::size_of::<deferred_call>() as usize)
                    .wrapping_mul((*igsd).deferred_capacity as usize) <= 320 as usize
                {
                    _emalloc_320()
                } else if (::core::mem::size_of::<deferred_call>() as usize)
                    .wrapping_mul((*igsd).deferred_capacity as usize) <= 384 as usize
                {
                    _emalloc_384()
                } else if (::core::mem::size_of::<deferred_call>() as usize)
                    .wrapping_mul((*igsd).deferred_capacity as usize) <= 448 as usize
                {
                    _emalloc_448()
                } else if (::core::mem::size_of::<deferred_call>() as usize)
                    .wrapping_mul((*igsd).deferred_capacity as usize) <= 512 as usize
                {
                    _emalloc_512()
                } else if (::core::mem::size_of::<deferred_call>() as usize)
                    .wrapping_mul((*igsd).deferred_capacity as usize) <= 640 as usize
                {
                    _emalloc_640()
                } else if (::core::mem::size_of::<deferred_call>() as usize)
                    .wrapping_mul((*igsd).deferred_capacity as usize) <= 768 as usize
                {
                    _emalloc_768()
                } else if (::core::mem::size_of::<deferred_call>() as usize)
                    .wrapping_mul((*igsd).deferred_capacity as usize) <= 896 as usize
                {
                    _emalloc_896()
                } else if (::core::mem::size_of::<deferred_call>() as usize)
                    .wrapping_mul((*igsd).deferred_capacity as usize) <= 1024 as usize
                {
                    _emalloc_1024()
                } else if (::core::mem::size_of::<deferred_call>() as usize)
                    .wrapping_mul((*igsd).deferred_capacity as usize) <= 1280 as usize
                {
                    _emalloc_1280()
                } else if (::core::mem::size_of::<deferred_call>() as usize)
                    .wrapping_mul((*igsd).deferred_capacity as usize) <= 1536 as usize
                {
                    _emalloc_1536()
                } else if (::core::mem::size_of::<deferred_call>() as usize)
                    .wrapping_mul((*igsd).deferred_capacity as usize) <= 1792 as usize
                {
                    _emalloc_1792()
                } else if (::core::mem::size_of::<deferred_call>() as usize)
                    .wrapping_mul((*igsd).deferred_capacity as usize) <= 2048 as usize
                {
                    _emalloc_2048()
                } else if (::core::mem::size_of::<deferred_call>() as usize)
                    .wrapping_mul((*igsd).deferred_capacity as usize) <= 2560 as usize
                {
                    _emalloc_2560()
                } else if (::core::mem::size_of::<deferred_call>() as usize)
                    .wrapping_mul((*igsd).deferred_capacity as usize) <= 3072 as usize
                {
                    _emalloc_3072()
                } else if (::core::mem::size_of::<deferred_call>() as usize)
                    .wrapping_mul((*igsd).deferred_capacity as usize)
                    <= ZEND_MM_MAX_LARGE_SIZE
                {
                    _emalloc_large(
                        (::core::mem::size_of::<deferred_call>() as size_t)
                            .wrapping_mul((*igsd).deferred_capacity),
                    )
                } else {
                    _emalloc_huge(
                        (::core::mem::size_of::<deferred_call>() as size_t)
                            .wrapping_mul((*igsd).deferred_capacity),
                    )
                }
            } else {
                _emalloc(
                    (::core::mem::size_of::<deferred_call>() as size_t)
                        .wrapping_mul((*igsd).deferred_capacity),
                )
            }) as *mut deferred_call;
        } else {
            (*igsd).deferred_capacity = (*igsd)
                .deferred_capacity
                .wrapping_mul(2 as size_t);
            let mut old_deferred: *mut deferred_call = (*igsd).deferred;
            (*igsd).deferred = _erealloc(
                old_deferred as *mut ::core::ffi::c_void,
                (::core::mem::size_of::<deferred_call>() as size_t)
                    .wrapping_mul((*igsd).deferred_capacity),
            ) as *mut deferred_call;
            if (*igsd).deferred.is_null() as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                (*igsd).deferred = old_deferred;
                return 1 as ::core::ffi::c_int;
            }
        }
    }
    return 0 as ::core::ffi::c_int;
}
#[inline]
unsafe extern "C" fn igsd_defer_wakeup(
    mut igsd: *mut igbinary_unserialize_data,
    mut object: *mut zend_object,
) -> ::core::ffi::c_int {
    if (igsd_ensure_defer_capacity(igsd) != 0 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return 1 as ::core::ffi::c_int;
    }
    let fresh5 = (*igsd).deferred_count;
    (*igsd).deferred_count = (*igsd).deferred_count.wrapping_add(1);
    let mut c: *mut deferred_call = (*igsd).deferred.offset(fresh5 as isize)
        as *mut deferred_call;
    zend_gc_addref(&raw mut (*object).gc);
    (*c).data.wakeup = object;
    (*c).is_unserialize = 0 as ::core::ffi::c_int != 0;
    return 0 as ::core::ffi::c_int;
}
#[inline]
unsafe extern "C" fn igsd_defer_unserialize(
    mut igsd: *mut igbinary_unserialize_data,
    mut object: *mut zend_object,
    mut param: zval,
) -> ::core::ffi::c_int {
    if (igsd_ensure_defer_capacity(igsd) != 0 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return 1 as ::core::ffi::c_int;
    }
    let fresh6 = (*igsd).deferred_count;
    (*igsd).deferred_count = (*igsd).deferred_count.wrapping_add(1);
    let mut c: *mut deferred_call = (*igsd).deferred.offset(fresh6 as isize)
        as *mut deferred_call;
    let mut call: *mut deferred_unserialize_call = &raw mut (*c).data.unserialize;
    zend_gc_addref(&raw mut (*object).gc);
    (*call).object = object;
    (*call).param = param;
    (*c).is_unserialize = 1 as ::core::ffi::c_int != 0;
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn igbinary_finish_deferred_calls(
    mut igsd: *mut igbinary_unserialize_data,
) -> ::core::ffi::c_int {
    let mut wakeup_name: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut i: uint32_t = 0;
    let mut deferred_arr: *mut deferred_call = ::core::ptr::null_mut::<deferred_call>();
    let mut deferred_count: uint32_t = (*igsd).deferred_count;
    let mut delayed_call_failed: zend_bool = 0 as ::core::ffi::c_int != 0;
    (*igsd).deferred_finished = 1 as ::core::ffi::c_int != 0;
    if deferred_count == 0 as uint32_t {
        return 0 as ::core::ffi::c_int;
    }
    deferred_arr = (*igsd).deferred;
    let mut __z: *mut zval = &raw mut wakeup_name;
    let mut __s: *mut zend_string = zend_string_init(
        b"__wakeup\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
            .wrapping_sub(1 as size_t),
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    i = 0 as uint32_t;
    while i < deferred_count {
        let mut deferred: *mut deferred_call = deferred_arr.offset(i as isize)
            as *mut deferred_call;
        if (*deferred).is_unserialize {
            let mut unserialize_call: *mut deferred_unserialize_call = &raw mut (*deferred)
                .data
                .unserialize;
            let obj: *mut zend_object = (*unserialize_call).object;
            if !delayed_call_failed {
                basic_globals.serialize_lock = basic_globals
                    .serialize_lock
                    .wrapping_add(1);
                zend_call_known_instance_method_with_1_params(
                    (*(*obj).ce).__unserialize as *mut zend_function,
                    obj,
                    ::core::ptr::null_mut::<zval>(),
                    &raw mut (*unserialize_call).param,
                );
                if !executor_globals.exception.is_null() {
                    delayed_call_failed = 1 as ::core::ffi::c_int != 0;
                    (*obj).gc.u.type_info
                        |= (((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
                            << GC_FLAGS_SHIFT) as uint32_t;
                }
                basic_globals.serialize_lock = basic_globals
                    .serialize_lock
                    .wrapping_sub(1);
            } else {
                (*obj).gc.u.type_info
                    |= (((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
                        << GC_FLAGS_SHIFT) as uint32_t;
            }
            zval_ptr_dtor(&raw mut (*unserialize_call).param);
            zend_object_release(obj);
        } else {
            let mut obj_0: *mut zend_object = (*deferred).data.wakeup;
            if !delayed_call_failed {
                let mut retval: zval = _zval_struct {
                    value: _zend_value { lval: 0 },
                    u1: C2RustUnnamed_0 { type_info: 0 },
                    u2: C2RustUnnamed { next: 0 },
                };
                let mut rval: zval = _zval_struct {
                    value: _zend_value { lval: 0 },
                    u1: C2RustUnnamed_0 { type_info: 0 },
                    u2: C2RustUnnamed { next: 0 },
                };
                let mut call_result: ::core::ffi::c_int = 0;
                let mut __z_0: *mut zval = &raw mut rval;
                (*__z_0).value.obj = obj_0 as *mut zend_object;
                (*__z_0).u1.type_info = IS_OBJECT_EX as uint32_t;
                basic_globals.serialize_lock = basic_globals
                    .serialize_lock
                    .wrapping_add(1);
                call_result = _call_user_function_impl(
                    &raw mut rval,
                    &raw mut wakeup_name,
                    &raw mut retval,
                    0 as uint32_t,
                    ::core::ptr::null_mut::<zval>(),
                    ::core::ptr::null_mut::<HashTable>(),
                ) as ::core::ffi::c_int;
                basic_globals.serialize_lock = basic_globals
                    .serialize_lock
                    .wrapping_sub(1);
                if (call_result == FAILURE as ::core::ffi::c_int
                    || zval_get_type(&raw mut retval) as ::core::ffi::c_int
                        == 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
                {
                    delayed_call_failed = 1 as ::core::ffi::c_int != 0;
                    (*obj_0).gc.u.type_info
                        |= (((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
                            << GC_FLAGS_SHIFT) as uint32_t;
                }
                zval_ptr_dtor(&raw mut retval);
            } else {
                (*obj_0).gc.u.type_info
                    |= (((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
                        << GC_FLAGS_SHIFT) as uint32_t;
            }
            zend_object_release(obj_0);
        }
        i = i.wrapping_add(1);
    }
    zval_ptr_dtor_str(&raw mut wakeup_name);
    return delayed_call_failed as ::core::ffi::c_int;
}
#[inline]
unsafe extern "C" fn igsd_ensure_deferred_dtor_capacity(
    mut tracker: *mut deferred_dtor_tracker,
) -> ::core::ffi::c_int {
    if (*tracker).count >= (*tracker).capacity {
        if (*tracker).capacity == 0 as size_t {
            (*tracker).capacity = 2 as size_t;
            (*tracker).zvals = (if 0 != 0 {
                if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*tracker).capacity as usize) <= 8 as usize
                {
                    _emalloc_8()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*tracker).capacity as usize) <= 16 as usize
                {
                    _emalloc_16()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*tracker).capacity as usize) <= 24 as usize
                {
                    _emalloc_24()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*tracker).capacity as usize) <= 32 as usize
                {
                    _emalloc_32()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*tracker).capacity as usize) <= 40 as usize
                {
                    _emalloc_40()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*tracker).capacity as usize) <= 48 as usize
                {
                    _emalloc_48()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*tracker).capacity as usize) <= 56 as usize
                {
                    _emalloc_56()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*tracker).capacity as usize) <= 64 as usize
                {
                    _emalloc_64()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*tracker).capacity as usize) <= 80 as usize
                {
                    _emalloc_80()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*tracker).capacity as usize) <= 96 as usize
                {
                    _emalloc_96()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*tracker).capacity as usize) <= 112 as usize
                {
                    _emalloc_112()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*tracker).capacity as usize) <= 128 as usize
                {
                    _emalloc_128()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*tracker).capacity as usize) <= 160 as usize
                {
                    _emalloc_160()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*tracker).capacity as usize) <= 192 as usize
                {
                    _emalloc_192()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*tracker).capacity as usize) <= 224 as usize
                {
                    _emalloc_224()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*tracker).capacity as usize) <= 256 as usize
                {
                    _emalloc_256()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*tracker).capacity as usize) <= 320 as usize
                {
                    _emalloc_320()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*tracker).capacity as usize) <= 384 as usize
                {
                    _emalloc_384()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*tracker).capacity as usize) <= 448 as usize
                {
                    _emalloc_448()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*tracker).capacity as usize) <= 512 as usize
                {
                    _emalloc_512()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*tracker).capacity as usize) <= 640 as usize
                {
                    _emalloc_640()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*tracker).capacity as usize) <= 768 as usize
                {
                    _emalloc_768()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*tracker).capacity as usize) <= 896 as usize
                {
                    _emalloc_896()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*tracker).capacity as usize) <= 1024 as usize
                {
                    _emalloc_1024()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*tracker).capacity as usize) <= 1280 as usize
                {
                    _emalloc_1280()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*tracker).capacity as usize) <= 1536 as usize
                {
                    _emalloc_1536()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*tracker).capacity as usize) <= 1792 as usize
                {
                    _emalloc_1792()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*tracker).capacity as usize) <= 2048 as usize
                {
                    _emalloc_2048()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*tracker).capacity as usize) <= 2560 as usize
                {
                    _emalloc_2560()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*tracker).capacity as usize) <= 3072 as usize
                {
                    _emalloc_3072()
                } else if (::core::mem::size_of::<zval>() as usize)
                    .wrapping_mul((*tracker).capacity as usize) <= ZEND_MM_MAX_LARGE_SIZE
                {
                    _emalloc_large(
                        (::core::mem::size_of::<zval>() as size_t)
                            .wrapping_mul((*tracker).capacity),
                    )
                } else {
                    _emalloc_huge(
                        (::core::mem::size_of::<zval>() as size_t)
                            .wrapping_mul((*tracker).capacity),
                    )
                }
            } else {
                _emalloc(
                    (::core::mem::size_of::<zval>() as size_t)
                        .wrapping_mul((*tracker).capacity),
                )
            }) as *mut zval;
        } else {
            (*tracker).capacity = (*tracker).capacity.wrapping_mul(2 as size_t);
            let mut old_deferred_dtor: *mut zval = (*tracker).zvals;
            (*tracker).zvals = _erealloc(
                old_deferred_dtor as *mut ::core::ffi::c_void,
                (::core::mem::size_of::<zval>() as size_t)
                    .wrapping_mul((*tracker).capacity),
            ) as *mut zval;
            if (*tracker).zvals.is_null() as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                (*tracker).zvals = old_deferred_dtor;
                return 1 as ::core::ffi::c_int;
            }
        }
    }
    return 0 as ::core::ffi::c_int;
}
#[inline(always)]
unsafe extern "C" fn free_deferred_dtors(mut tracker: *mut deferred_dtor_tracker) {
    let zvals: *mut zval = (*tracker).zvals;
    if !zvals.is_null() {
        let n: size_t = (*tracker).count;
        let mut i: size_t = 0;
        i = 0 as size_t;
        while i < n {
            zval_ptr_dtor(zvals.offset(i as isize) as *mut zval);
            i = i.wrapping_add(1);
        }
        _efree(zvals as *mut ::core::ffi::c_void);
    }
}
#[inline(always)]
unsafe extern "C" fn igsd_addref_and_defer_dtor(
    mut tracker: *mut deferred_dtor_tracker,
    mut z: *mut zval,
) -> ::core::ffi::c_int {
    if !((*z).u1.v.type_flags as ::core::ffi::c_int != 0 as ::core::ffi::c_int) {
        return 0 as ::core::ffi::c_int;
    }
    if (igsd_ensure_deferred_dtor_capacity(tracker) != 0) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        return 1 as ::core::ffi::c_int;
    }
    let fresh10 = (*tracker).count;
    (*tracker).count = (*tracker).count.wrapping_add(1);
    let mut _z1: *mut zval = (*tracker).zvals.offset(fresh10 as isize) as *mut zval;
    let mut _z2: *const zval = z;
    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
    let mut _t: uint32_t = (*_z2).u1.type_info;
    (*_z1).value.counted = _gc;
    (*_z1).u1.type_info = _t;
    if _t & Z_TYPE_FLAGS_MASK as uint32_t != 0 as uint32_t {
        zend_gc_addref(&raw mut (*_gc).gc);
    }
    return 0 as ::core::ffi::c_int;
}
#[inline]
unsafe extern "C" fn igsd_defer_dtor(
    mut tracker: *mut deferred_dtor_tracker,
    mut z: *mut zval,
) -> ::core::ffi::c_int {
    if !((*z).u1.v.type_flags as ::core::ffi::c_int != 0 as ::core::ffi::c_int) {
        return 0 as ::core::ffi::c_int;
    }
    if igsd_ensure_deferred_dtor_capacity(tracker) != 0 {
        return 1 as ::core::ffi::c_int;
    }
    let fresh3 = (*tracker).count;
    (*tracker).count = (*tracker).count.wrapping_add(1);
    let mut _z1: *mut zval = (*tracker).zvals.offset(fresh3 as isize) as *mut zval;
    let mut _z2: *const zval = z;
    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
    let mut _t: uint32_t = (*_z2).u1.type_info;
    (*_z1).value.counted = _gc;
    (*_z1).u1.type_info = _t;
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn igbinary_serialize(
    mut ret: *mut *mut uint8_t,
    mut ret_len: *mut size_t,
    mut z: *mut zval,
) -> ::core::ffi::c_int {
    return igbinary_serialize_ex(
        ret,
        ret_len,
        z,
        ::core::ptr::null_mut::<igbinary_memory_manager>(),
    );
}
#[no_mangle]
pub unsafe extern "C" fn igbinary_serialize_ex(
    mut ret: *mut *mut uint8_t,
    mut ret_len: *mut size_t,
    mut z: *mut zval,
    mut memory_manager: *mut igbinary_memory_manager,
) -> ::core::ffi::c_int {
    let mut igsd: igbinary_serialize_data = igbinary_serialize_data {
        buffer: ::core::ptr::null_mut::<uint8_t>(),
        buffer_size: 0,
        buffer_capacity: 0,
        scalar: false,
        compact_strings: false,
        strings: hash_si {
            mask: 0,
            used: 0,
            data: ::core::ptr::null_mut::<hash_si_pair>(),
        },
        references: hash_si_ptr {
            size: 0,
            used: 0,
            data: ::core::ptr::null_mut::<hash_si_ptr_pair>(),
        },
        references_id: 0,
        string_count: 0,
        has_objects_as_null: false,
        deferred_dtor_tracker: deferred_dtor_tracker {
            zvals: ::core::ptr::null_mut::<zval>(),
            count: 0,
            capacity: 0,
        },
    };
    let mut tmpbuf: *mut uint8_t = ::core::ptr::null_mut::<uint8_t>();
    let mut return_code: ::core::ffi::c_int = 0;
    if (zval_get_type(z) as ::core::ffi::c_int == 12 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        z = (*z).value.zv as *mut zval;
    }
    if (zval_get_type(z) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        z = &raw mut (*(*z).value.ref_0).val as *mut zval;
    }
    if (igbinary_serialize_data_init(
        &raw mut igsd,
        zval_get_type(z) as ::core::ffi::c_int != 8 as ::core::ffi::c_int
            && zval_get_type(z) as ::core::ffi::c_int != 7 as ::core::ffi::c_int,
    ) != 0) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        zend_error(
            E_WARNING,
            b"igbinary_serialize: cannot init igsd\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return 1 as ::core::ffi::c_int;
    }
    igbinary_serialize_header(&raw mut igsd);
    return_code = 0 as ::core::ffi::c_int;
    if (igbinary_serialize_zval(&raw mut igsd, z) != 0 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return_code = 1 as ::core::ffi::c_int;
    } else if (igbinary_serialize8(&raw mut igsd, 0 as uint8_t)
        != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return_code = 1 as ::core::ffi::c_int;
    } else if !memory_manager.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        tmpbuf = (*memory_manager)
            .alloc
            .expect(
                "non-null function pointer",
            )(igsd.buffer_size, (*memory_manager).context) as *mut uint8_t;
        if !tmpbuf.is_null() {
            memcpy(
                tmpbuf as *mut ::core::ffi::c_void,
                igsd.buffer as *const ::core::ffi::c_void,
                igsd.buffer_size,
            );
        }
        if tmpbuf.is_null() {
            return_code = 1 as ::core::ffi::c_int;
        } else {
            *ret = tmpbuf;
            *ret_len = igsd.buffer_size.wrapping_sub(1 as size_t);
        }
    } else {
        *ret_len = igsd.buffer_size.wrapping_sub(1 as size_t);
        *ret = igsd.buffer;
        igsd.buffer = ::core::ptr::null_mut::<uint8_t>();
    }
    igbinary_serialize_data_deinit(&raw mut igsd);
    return return_code;
}
#[no_mangle]
pub unsafe extern "C" fn igbinary_unserialize(
    mut buf: *const uint8_t,
    mut buf_len: size_t,
    mut z: *mut zval,
) -> ::core::ffi::c_int {
    return igbinary_unserialize_with_options(
        buf,
        buf_len,
        z,
        ::core::ptr::null_mut::<HashTable>(),
        -(1 as ::core::ffi::c_int) as zend_long,
    );
}
unsafe extern "C" fn igbinary_unserialize_with_options(
    mut buf: *const uint8_t,
    mut buf_len: size_t,
    mut z: *mut zval,
    mut allowed_classes: *mut HashTable,
    mut max_depth: zend_long,
) -> ::core::ffi::c_int {
    let mut igsd: igbinary_unserialize_data = igbinary_unserialize_data {
        buffer: ::core::ptr::null::<uint8_t>(),
        buffer_end: ::core::ptr::null::<uint8_t>(),
        buffer_ptr: ::core::ptr::null::<uint8_t>(),
        strings: ::core::ptr::null_mut::<*mut zend_string>(),
        strings_count: 0,
        strings_capacity: 0,
        references: ::core::ptr::null_mut::<igbinary_value_ref>(),
        references_count: 0,
        references_capacity: 0,
        deferred: ::core::ptr::null_mut::<deferred_call>(),
        deferred_capacity: 0,
        deferred_count: 0,
        deferred_finished: false,
        deferred_dtor_tracker: deferred_dtor_tracker {
            zvals: ::core::ptr::null_mut::<zval>(),
            count: 0,
            capacity: 0,
        },
        ref_props: ::core::ptr::null_mut::<HashTable>(),
        cur_depth: 0,
        max_depth: 0,
        allowed_classes: ::core::ptr::null_mut::<HashTable>(),
    };
    let mut ret: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    (*z).u1.type_info = IS_NULL as uint32_t;
    if (igbinary_unserialize_data_init(&raw mut igsd) != 0 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return 1 as ::core::ffi::c_int;
    }
    igsd.allowed_classes = allowed_classes;
    if max_depth >= 0 as zend_long {
        igsd.max_depth = max_depth;
    }
    igsd.buffer = buf;
    igsd.buffer_ptr = buf;
    igsd.buffer_end = buf.offset(buf_len as isize);
    if (igbinary_unserialize_header(&raw mut igsd) != 0) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        ret = 1 as ::core::ffi::c_int;
    } else if (igbinary_unserialize_zval(&raw mut igsd, z, 0 as ::core::ffi::c_int) != 0)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        ret = 1 as ::core::ffi::c_int;
    } else {
        if (*z).u1.v.type_flags as ::core::ffi::c_int != 0 as ::core::ffi::c_int {
            let mut ref_0: *mut zend_refcounted = (*z).value.counted;
            gc_check_possible_root(ref_0);
        }
        if (igsd.buffer_ptr < igsd.buffer_end) as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
        {
            zend_error(
                E_WARNING,
                b"igbinary_unserialize: received more data to unserialize than expected\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            ret = 1 as ::core::ffi::c_int;
        } else if (igbinary_finish_deferred_calls(&raw mut igsd) != 0)
            as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            ret = 1 as ::core::ffi::c_int;
        }
    }
    igbinary_unserialize_data_deinit(&raw mut igsd);
    if (ret != 0) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zval_ptr_dtor(z as *mut zval);
        (*z).u1.type_info = IS_NULL as uint32_t;
    }
    return ret;
}
unsafe extern "C" fn igbinary_parse_unserialize_options(
    mut options: *mut HashTable,
    mut allowed_classes: *mut *mut HashTable,
    mut max_depth: *mut zend_long,
) -> ::core::ffi::c_int {
    let mut current_block: u64;
    let mut class_hash: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut classes: *mut zval = zend_hash_str_find(
        options,
        b"allowed_classes\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) as *mut zval;
    let mut depth: *mut zval = zend_hash_str_find(
        options,
        b"max_depth\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) as *mut zval;
    if !classes.is_null() {
        if (zval_get_type(classes) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            classes = &raw mut (*(*classes).value.ref_0).val as *mut zval;
        }
        if zval_get_type(classes) as ::core::ffi::c_int != IS_ARRAY
            && zval_get_type(classes) as ::core::ffi::c_int != IS_TRUE
            && zval_get_type(classes) as ::core::ffi::c_int != IS_FALSE
        {
            zend_type_error(
                b"igbinary_unserialize(): Option \"allowed_classes\" must be of type array|bool, %s given\0"
                    as *const u8 as *const ::core::ffi::c_char,
                zend_zval_value_name(classes),
            );
            return FAILURE as ::core::ffi::c_int;
        }
        if zval_get_type(classes) as ::core::ffi::c_int != IS_TRUE {
            class_hash = (if 0 != 0 {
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
                } else if ::core::mem::size_of::<HashTable>() as usize
                    <= ZEND_MM_MAX_LARGE_SIZE
                {
                    _emalloc_large(::core::mem::size_of::<HashTable>() as size_t)
                } else {
                    _emalloc_huge(::core::mem::size_of::<HashTable>() as size_t)
                }
            } else {
                _emalloc(::core::mem::size_of::<HashTable>() as size_t)
            }) as *mut HashTable;
            _zend_hash_init(
                class_hash,
                if zval_get_type(classes) as ::core::ffi::c_int
                    == 7 as ::core::ffi::c_int
                {
                    zend_hash_num_elements((*classes).value.arr)
                } else {
                    0 as uint32_t
                },
                None,
                0 as ::core::ffi::c_int != 0,
            );
        }
        if zval_get_type(classes) as ::core::ffi::c_int == IS_ARRAY {
            let mut entry: *mut zval = ::core::ptr::null_mut::<zval>();
            let mut __ht: *const HashTable = (*classes).value.arr;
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
            loop {
                if !(_count > 0 as uint32_t) {
                    current_block = 2604890879466389055;
                    break;
                }
                if !((zval_get_type(_z) as ::core::ffi::c_int == 0 as ::core::ffi::c_int)
                    as ::core::ffi::c_int as ::core::ffi::c_long != 0)
                {
                    entry = _z;
                    let mut name: *mut zend_string = ::core::ptr::null_mut::<
                        zend_string,
                    >();
                    let mut lcname: *mut zend_string = ::core::ptr::null_mut::<
                        zend_string,
                    >();
                    if (zval_get_type(entry) as ::core::ffi::c_int
                        == 10 as ::core::ffi::c_int) as ::core::ffi::c_int
                        as ::core::ffi::c_long != 0
                    {
                        entry = &raw mut (*(*entry).value.ref_0).val as *mut zval;
                    }
                    if (zval_get_type(entry) as ::core::ffi::c_int
                        != 6 as ::core::ffi::c_int
                        && zval_get_type(entry) as ::core::ffi::c_int
                            != 8 as ::core::ffi::c_int) as ::core::ffi::c_int
                        as ::core::ffi::c_long != 0
                    {
                        zend_type_error(
                            b"igbinary_unserialize(): Option \"allowed_classes\" must be an array of class names, %s given\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            zend_zval_value_name(entry),
                        );
                        current_block = 17241540199549841051;
                        break;
                    } else {
                        name = zval_try_get_string(entry as *mut zval);
                        if name.is_null() as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                        {
                            current_block = 17241540199549841051;
                            break;
                        }
                        if !zend_is_valid_class_name(name) as ::core::ffi::c_int
                            as ::core::ffi::c_long != 0
                        {
                            zend_value_error(
                                b"igbinary_unserialize(): Option \"allowed_classes\" must be an array of class names, \"%s\" given\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                &raw mut (*name).val as *mut ::core::ffi::c_char,
                            );
                            zend_string_release(name as *mut zend_string);
                            current_block = 17241540199549841051;
                            break;
                        } else {
                            lcname = zend_string_tolower(name);
                            zend_hash_add_empty_element(
                                class_hash,
                                lcname as *mut zend_string,
                            );
                            zend_string_release(lcname as *mut zend_string);
                            zend_string_release(name as *mut zend_string);
                        }
                    }
                }
                _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize)
                    as *mut zval;
                _count = _count.wrapping_sub(1);
            }
        } else {
            current_block = 2604890879466389055;
        }
    } else {
        current_block = 2604890879466389055;
    }
    match current_block {
        2604890879466389055 => {
            if !depth.is_null() {
                if (zval_get_type(depth) as ::core::ffi::c_int
                    == 10 as ::core::ffi::c_int) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
                {
                    depth = &raw mut (*(*depth).value.ref_0).val as *mut zval;
                }
                if zval_get_type(depth) as ::core::ffi::c_int != IS_LONG {
                    zend_type_error(
                        b"igbinary_unserialize(): Option \"max_depth\" must be of type int, %s given\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        zend_zval_value_name(depth),
                    );
                    current_block = 17241540199549841051;
                } else if (*depth).value.lval < 0 as zend_long {
                    zend_value_error(
                        b"igbinary_unserialize(): Option \"max_depth\" must be greater than or equal to 0\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    current_block = 17241540199549841051;
                } else {
                    *max_depth = (*depth).value.lval;
                    current_block = 1434579379687443766;
                }
            } else {
                current_block = 1434579379687443766;
            }
            match current_block {
                17241540199549841051 => {}
                _ => {
                    *allowed_classes = class_hash;
                    return SUCCESS as ::core::ffi::c_int;
                }
            }
        }
        _ => {}
    }
    if !class_hash.is_null() {
        zend_hash_destroy(class_hash);
        if 0 != 0 {
            if ::core::mem::size_of::<HashTable>() as usize <= 8 as usize {
                _efree_8(class_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 16 as usize {
                _efree_16(class_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 24 as usize {
                _efree_24(class_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 32 as usize {
                _efree_32(class_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 40 as usize {
                _efree_40(class_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 48 as usize {
                _efree_48(class_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 56 as usize {
                _efree_56(class_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 64 as usize {
                _efree_64(class_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 80 as usize {
                _efree_80(class_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 96 as usize {
                _efree_96(class_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 112 as usize {
                _efree_112(class_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 128 as usize {
                _efree_128(class_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 160 as usize {
                _efree_160(class_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 192 as usize {
                _efree_192(class_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 224 as usize {
                _efree_224(class_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 256 as usize {
                _efree_256(class_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 320 as usize {
                _efree_320(class_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 384 as usize {
                _efree_384(class_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 448 as usize {
                _efree_448(class_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 512 as usize {
                _efree_512(class_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 640 as usize {
                _efree_640(class_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 768 as usize {
                _efree_768(class_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 896 as usize {
                _efree_896(class_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1024 as usize {
                _efree_1024(class_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1280 as usize {
                _efree_1280(class_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1536 as usize {
                _efree_1536(class_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1792 as usize {
                _efree_1792(class_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 2048 as usize {
                _efree_2048(class_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 2560 as usize {
                _efree_2560(class_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 3072 as usize {
                _efree_3072(class_hash as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _efree_large(
                    class_hash as *mut ::core::ffi::c_void,
                    ::core::mem::size_of::<HashTable>() as size_t,
                );
            } else {
                _efree_huge(
                    class_hash as *mut ::core::ffi::c_void,
                    ::core::mem::size_of::<HashTable>() as size_t,
                );
            }
        } else {
            _efree(class_hash as *mut ::core::ffi::c_void);
        }
    }
    return FAILURE as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn zif_igbinary_unserialize(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut string: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut string_len: size_t = 0;
    let mut options: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut allowed_classes: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut max_depth: zend_long = -(1 as ::core::ffi::c_int) as zend_long;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"s|h\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut string,
        &raw mut string_len,
        &raw mut options,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        (*return_value).u1.type_info = IS_NULL as uint32_t;
        return;
    }
    if !options.is_null()
        && igbinary_parse_unserialize_options(
            options,
            &raw mut allowed_classes,
            &raw mut max_depth,
        ) == FAILURE as ::core::ffi::c_int
    {
        (*return_value).u1.type_info = IS_NULL as uint32_t;
        return;
    }
    if string_len <= 0 as size_t {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
    } else {
        igbinary_unserialize_with_options(
            string as *mut uint8_t,
            string_len,
            return_value,
            allowed_classes,
            max_depth,
        );
    }
    if !allowed_classes.is_null() {
        zend_hash_destroy(allowed_classes);
        if 0 != 0 {
            if ::core::mem::size_of::<HashTable>() as usize <= 8 as usize {
                _efree_8(allowed_classes as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 16 as usize {
                _efree_16(allowed_classes as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 24 as usize {
                _efree_24(allowed_classes as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 32 as usize {
                _efree_32(allowed_classes as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 40 as usize {
                _efree_40(allowed_classes as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 48 as usize {
                _efree_48(allowed_classes as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 56 as usize {
                _efree_56(allowed_classes as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 64 as usize {
                _efree_64(allowed_classes as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 80 as usize {
                _efree_80(allowed_classes as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 96 as usize {
                _efree_96(allowed_classes as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 112 as usize {
                _efree_112(allowed_classes as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 128 as usize {
                _efree_128(allowed_classes as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 160 as usize {
                _efree_160(allowed_classes as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 192 as usize {
                _efree_192(allowed_classes as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 224 as usize {
                _efree_224(allowed_classes as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 256 as usize {
                _efree_256(allowed_classes as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 320 as usize {
                _efree_320(allowed_classes as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 384 as usize {
                _efree_384(allowed_classes as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 448 as usize {
                _efree_448(allowed_classes as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 512 as usize {
                _efree_512(allowed_classes as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 640 as usize {
                _efree_640(allowed_classes as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 768 as usize {
                _efree_768(allowed_classes as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 896 as usize {
                _efree_896(allowed_classes as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1024 as usize {
                _efree_1024(allowed_classes as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1280 as usize {
                _efree_1280(allowed_classes as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1536 as usize {
                _efree_1536(allowed_classes as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1792 as usize {
                _efree_1792(allowed_classes as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 2048 as usize {
                _efree_2048(allowed_classes as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 2560 as usize {
                _efree_2560(allowed_classes as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 3072 as usize {
                _efree_3072(allowed_classes as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _efree_large(
                    allowed_classes as *mut ::core::ffi::c_void,
                    ::core::mem::size_of::<HashTable>() as size_t,
                );
            } else {
                _efree_huge(
                    allowed_classes as *mut ::core::ffi::c_void,
                    ::core::mem::size_of::<HashTable>() as size_t,
                );
            }
        } else {
            _efree(allowed_classes as *mut ::core::ffi::c_void);
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn zif_igbinary_serialize(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut z: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut string: *mut uint8_t = ::core::ptr::null_mut::<uint8_t>();
    let mut string_len: size_t = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"z\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut z,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        (*return_value).u1.type_info = IS_NULL as uint32_t;
        return;
    }
    if igbinary_serialize(&raw mut string, &raw mut string_len, z)
        != 0 as ::core::ffi::c_int
    {
        (*return_value).u1.type_info = IS_NULL as uint32_t;
        return;
    }
    let mut __z: *mut zval = return_value;
    let mut __s: *mut zend_string = zend_string_init(
        string as *mut ::core::ffi::c_char,
        string_len,
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    _efree(string as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn ps_srlzr_encode_igbinary() -> *mut zend_string {
    let mut session_vars: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut result: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut igsd: igbinary_serialize_data = igbinary_serialize_data {
        buffer: ::core::ptr::null_mut::<uint8_t>(),
        buffer_size: 0,
        buffer_capacity: 0,
        scalar: false,
        compact_strings: false,
        strings: hash_si {
            mask: 0,
            used: 0,
            data: ::core::ptr::null_mut::<hash_si_pair>(),
        },
        references: hash_si_ptr {
            size: 0,
            used: 0,
            data: ::core::ptr::null_mut::<hash_si_ptr_pair>(),
        },
        references_id: 0,
        string_count: 0,
        has_objects_as_null: false,
        deferred_dtor_tracker: deferred_dtor_tracker {
            zvals: ::core::ptr::null_mut::<zval>(),
            count: 0,
            capacity: 0,
        },
    };
    session_vars = &raw mut ps_globals.http_session_vars;
    if zval_get_type(session_vars) as ::core::ffi::c_int == IS_REFERENCE {
        session_vars = &raw mut (*(*session_vars).value.ref_0).val as *mut zval;
    }
    if igbinary_serialize_data_init(&raw mut igsd, false_0 != 0) != 0 {
        zend_error(
            E_WARNING,
            b"igbinary_serialize: cannot init igsd\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return zend_empty_string as *mut zend_string;
    }
    igbinary_serialize_header(&raw mut igsd);
    if igbinary_serialize_array(
        &raw mut igsd,
        session_vars,
        false_0 != 0,
        false_0 != 0,
        true_0 != 0,
    ) != 0 as ::core::ffi::c_int
    {
        zend_error(
            E_WARNING,
            b"igbinary_serialize: cannot serialize session variables\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        result = zend_empty_string as *mut zend_string;
    } else {
        result = zend_string_init(
            igsd.buffer as *const ::core::ffi::c_char,
            igsd.buffer_size,
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
    }
    igbinary_serialize_data_deinit(&raw mut igsd);
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn ps_srlzr_decode_igbinary(
    mut val: *const ::core::ffi::c_char,
    mut vallen: size_t,
) -> zend_result {
    let mut tmp_hash: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut z: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut d: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if val.is_null() || vallen == 0 as size_t {
        return SUCCESS;
    }
    z.u1.type_info = IS_UNDEF as uint32_t;
    if (igbinary_unserialize(val as *const uint8_t, vallen, &raw mut z) != 0)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        zval_ptr_dtor(&raw mut z);
        return FAILURE;
    }
    if zval_get_type(&raw mut z) as ::core::ffi::c_int != IS_ARRAY {
        zval_ptr_dtor(&raw mut z);
        return FAILURE;
    }
    tmp_hash = z.value.arr as *mut HashTable;
    if tmp_hash.is_null() {
        zval_ptr_dtor(&raw mut z);
        return FAILURE;
    }
    let mut __ht: *const HashTable = tmp_hash;
    let mut __h: zend_ulong = 0;
    let mut __key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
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
        .offset((_idx as size_t).wrapping_mul(_size) as isize) as *mut zval;
    let mut _count: uint32_t = (*__ht).nNumUsed.wrapping_sub(_idx);
    while _count > 0 as uint32_t {
        let mut _z: *mut zval = __z;
        if (*__ht).u.flags & HASH_FLAG_PACKED as uint32_t != 0 as uint32_t {
            __z = __z.offset(1);
            __h = _idx as zend_ulong;
            _idx = _idx.wrapping_add(1);
        } else {
            let mut _p: *mut Bucket = __z as *mut Bucket;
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
        if !((zval_get_type(_z) as ::core::ffi::c_int == 0 as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_long != 0)
        {
            key = __key;
            d = _z;
            if !key.is_null() {
                if !php_set_session_var(
                        key,
                        d,
                        ::core::ptr::null_mut::<php_unserialize_data_t>(),
                    )
                    .is_null()
                {
                    let mut _pz: *mut zval = d;
                    if (*_pz).u1.v.type_flags as ::core::ffi::c_int
                        != 0 as ::core::ffi::c_int
                    {
                        zval_addref_p(_pz as *mut zval);
                    }
                }
            }
        }
        _count = _count.wrapping_sub(1);
    }
    zval_ptr_dtor(&raw mut z);
    return SUCCESS;
}
unsafe extern "C" fn igbinary_apc_serializer(
    mut buf: *mut *mut ::core::ffi::c_uchar,
    mut buf_len: *mut size_t,
    mut value: *const zval,
    mut config: *mut ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    if igbinary_serialize(buf as *mut *mut uint8_t, buf_len, value as *mut zval)
        == 0 as ::core::ffi::c_int
    {
        return 1 as ::core::ffi::c_int;
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn igbinary_apc_unserializer(
    mut value: *mut zval,
    mut buf: *mut ::core::ffi::c_uchar,
    mut buf_len: size_t,
    mut config: *mut ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    if igbinary_unserialize(buf, buf_len, value) == 0 as ::core::ffi::c_int {
        return 1 as ::core::ffi::c_int;
    }
    zval_ptr_dtor(value as *mut zval);
    (*value).u1.type_info = IS_NULL as uint32_t;
    return 0 as ::core::ffi::c_int;
}
#[inline(always)]
unsafe extern "C" fn igbinary_serialize_data_init(
    mut igsd: *mut igbinary_serialize_data,
    mut scalar: bool,
) -> ::core::ffi::c_int {
    let mut buffer: *mut ::core::ffi::c_void = if 0 != 0 {
        if 32 as ::core::ffi::c_int <= 8 as ::core::ffi::c_int {
            _emalloc_8()
        } else if 32 as ::core::ffi::c_int <= 16 as ::core::ffi::c_int {
            _emalloc_16()
        } else if 32 as ::core::ffi::c_int <= 24 as ::core::ffi::c_int {
            _emalloc_24()
        } else if 32 as ::core::ffi::c_int <= 32 as ::core::ffi::c_int {
            _emalloc_32()
        } else if 32 as ::core::ffi::c_int <= 40 as ::core::ffi::c_int {
            _emalloc_40()
        } else if 32 as ::core::ffi::c_int <= 48 as ::core::ffi::c_int {
            _emalloc_48()
        } else if 32 as ::core::ffi::c_int <= 56 as ::core::ffi::c_int {
            _emalloc_56()
        } else if 32 as ::core::ffi::c_int <= 64 as ::core::ffi::c_int {
            _emalloc_64()
        } else if 32 as ::core::ffi::c_int <= 80 as ::core::ffi::c_int {
            _emalloc_80()
        } else if 32 as ::core::ffi::c_int <= 96 as ::core::ffi::c_int {
            _emalloc_96()
        } else if 32 as ::core::ffi::c_int <= 112 as ::core::ffi::c_int {
            _emalloc_112()
        } else if 32 as ::core::ffi::c_int <= 128 as ::core::ffi::c_int {
            _emalloc_128()
        } else if 32 as ::core::ffi::c_int <= 160 as ::core::ffi::c_int {
            _emalloc_160()
        } else if 32 as ::core::ffi::c_int <= 192 as ::core::ffi::c_int {
            _emalloc_192()
        } else if 32 as ::core::ffi::c_int <= 224 as ::core::ffi::c_int {
            _emalloc_224()
        } else if 32 as ::core::ffi::c_int <= 256 as ::core::ffi::c_int {
            _emalloc_256()
        } else if 32 as ::core::ffi::c_int <= 320 as ::core::ffi::c_int {
            _emalloc_320()
        } else if 32 as ::core::ffi::c_int <= 384 as ::core::ffi::c_int {
            _emalloc_384()
        } else if 32 as ::core::ffi::c_int <= 448 as ::core::ffi::c_int {
            _emalloc_448()
        } else if 32 as ::core::ffi::c_int <= 512 as ::core::ffi::c_int {
            _emalloc_512()
        } else if 32 as ::core::ffi::c_int <= 640 as ::core::ffi::c_int {
            _emalloc_640()
        } else if 32 as ::core::ffi::c_int <= 768 as ::core::ffi::c_int {
            _emalloc_768()
        } else if 32 as ::core::ffi::c_int <= 896 as ::core::ffi::c_int {
            _emalloc_896()
        } else if 32 as ::core::ffi::c_int <= 1024 as ::core::ffi::c_int {
            _emalloc_1024()
        } else if 32 as ::core::ffi::c_int <= 1280 as ::core::ffi::c_int {
            _emalloc_1280()
        } else if 32 as ::core::ffi::c_int <= 1536 as ::core::ffi::c_int {
            _emalloc_1536()
        } else if 32 as ::core::ffi::c_int <= 1792 as ::core::ffi::c_int {
            _emalloc_1792()
        } else if 32 as ::core::ffi::c_int <= 2048 as ::core::ffi::c_int {
            _emalloc_2048()
        } else if 32 as ::core::ffi::c_int <= 2560 as ::core::ffi::c_int {
            _emalloc_2560()
        } else if 32 as ::core::ffi::c_int <= 3072 as ::core::ffi::c_int {
            _emalloc_3072()
        } else if 32 as size_t <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large(32 as size_t)
        } else {
            _emalloc_huge(32 as size_t)
        }
    } else {
        _emalloc(32 as size_t)
    };
    if buffer.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return 1 as ::core::ffi::c_int;
    }
    (*igsd).buffer_size = 0 as size_t;
    (*igsd).buffer_capacity = 32 as size_t;
    (*igsd).string_count = 0 as uint32_t;
    (*igsd).buffer = buffer as *mut uint8_t;
    (*igsd).scalar = scalar;
    (*igsd).has_objects_as_null = false_0 != 0;
    if scalar {
        (*igsd).compact_strings = 0 as ::core::ffi::c_int != 0;
    } else {
        hash_si_init(&raw mut (*igsd).strings, 16 as uint32_t);
        hash_si_ptr_init(&raw mut (*igsd).references, 16 as size_t);
        (*igsd).references_id = 0 as uint32_t;
        (*igsd).compact_strings = igbinary_globals.compact_strings;
        (*igsd).deferred_dtor_tracker.zvals = ::core::ptr::null_mut::<zval>();
        (*igsd).deferred_dtor_tracker.count = 0 as size_t;
        (*igsd).deferred_dtor_tracker.capacity = 0 as size_t;
    }
    return 0 as ::core::ffi::c_int;
}
#[inline(always)]
unsafe extern "C" fn igbinary_serialize_data_deinit(
    mut igsd: *mut igbinary_serialize_data,
) {
    let mut scalar: bool = (*igsd).scalar;
    if !(*igsd).buffer.is_null() {
        _efree((*igsd).buffer as *mut ::core::ffi::c_void);
    }
    if !scalar {
        hash_si_deinit(&raw mut (*igsd).strings);
        hash_si_ptr_deinit(&raw mut (*igsd).references);
        free_deferred_dtors(&raw mut (*igsd).deferred_dtor_tracker);
    }
}
#[inline(always)]
unsafe extern "C" fn igbinary_serialize_header(mut igsd: *mut igbinary_serialize_data) {
    let mut append_buffer: *mut uint8_t = (*igsd).buffer;
    *append_buffer.offset(0 as ::core::ffi::c_int as isize) = 0 as uint8_t;
    *append_buffer.offset(1 as ::core::ffi::c_int as isize) = 0 as uint8_t;
    *append_buffer.offset(2 as ::core::ffi::c_int as isize) = 0 as uint8_t;
    *append_buffer.offset(3 as ::core::ffi::c_int as isize) = IGBINARY_FORMAT_VERSION
        as uint8_t;
    (*igsd).buffer_size = 4 as size_t;
}
unsafe extern "C" fn igbinary_raise_capacity(
    mut igsd: *mut igbinary_serialize_data,
    mut size: size_t,
) -> ::core::ffi::c_int {
    loop {
        (*igsd).buffer_capacity = (*igsd).buffer_capacity.wrapping_mul(2 as size_t);
        if !((*igsd).buffer_size.wrapping_add(size) >= (*igsd).buffer_capacity) {
            break;
        }
    }
    let old_buffer: *mut uint8_t = (*igsd).buffer;
    (*igsd).buffer = _erealloc(
        old_buffer as *mut ::core::ffi::c_void,
        (*igsd).buffer_capacity,
    ) as *mut uint8_t;
    if (*igsd).buffer.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        _efree(old_buffer as *mut ::core::ffi::c_void);
        return 1 as ::core::ffi::c_int;
    }
    return 0 as ::core::ffi::c_int;
}
#[inline(always)]
unsafe extern "C" fn igbinary_serialize_resize(
    mut igsd: *mut igbinary_serialize_data,
    mut size: size_t,
) -> ::core::ffi::c_int {
    if (*igsd).buffer_size.wrapping_add(size) < (*igsd).buffer_capacity {
        return 0 as ::core::ffi::c_int;
    }
    return igbinary_raise_capacity(igsd, size);
}
#[inline(always)]
unsafe extern "C" fn igbinary_serialize8(
    mut igsd: *mut igbinary_serialize_data,
    mut i: uint8_t,
) -> ::core::ffi::c_int {
    if (igbinary_serialize_resize(igsd, 1 as size_t) != 0 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return 1 as ::core::ffi::c_int;
    }
    let fresh9 = (*igsd).buffer_size;
    (*igsd).buffer_size = (*igsd).buffer_size.wrapping_add(1);
    *(*igsd).buffer.offset(fresh9 as isize) = i;
    return 0 as ::core::ffi::c_int;
}
#[inline(always)]
unsafe extern "C" fn igbinary_serialize8_and_8(
    mut igsd: *mut igbinary_serialize_data,
    mut i: uint8_t,
    mut v: uint8_t,
) -> ::core::ffi::c_int {
    let mut append_buffer: *mut uint8_t = ::core::ptr::null_mut::<uint8_t>();
    if (igbinary_serialize_resize(igsd, 2 as size_t) != 0 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return 1 as ::core::ffi::c_int;
    }
    append_buffer = (*igsd).buffer.offset((*igsd).buffer_size as isize) as *mut uint8_t;
    *append_buffer.offset(0 as ::core::ffi::c_int as isize) = i;
    *append_buffer.offset(1 as ::core::ffi::c_int as isize) = v;
    (*igsd).buffer_size = (*igsd).buffer_size.wrapping_add(2 as size_t);
    return 0 as ::core::ffi::c_int;
}
#[inline(always)]
unsafe extern "C" fn igbinary_serialize8_and_16(
    mut igsd: *mut igbinary_serialize_data,
    mut i: uint8_t,
    mut v: uint16_t,
) -> ::core::ffi::c_int {
    let mut append_buffer: *mut uint8_t = ::core::ptr::null_mut::<uint8_t>();
    if (igbinary_serialize_resize(igsd, 3 as size_t) != 0 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return 1 as ::core::ffi::c_int;
    }
    append_buffer = (*igsd).buffer.offset((*igsd).buffer_size as isize) as *mut uint8_t;
    *append_buffer.offset(0 as ::core::ffi::c_int as isize) = i;
    *append_buffer.offset(1 as ::core::ffi::c_int as isize) = (v as ::core::ffi::c_int
        >> 8 as ::core::ffi::c_int & 0xff as ::core::ffi::c_int) as uint8_t;
    *append_buffer.offset(2 as ::core::ffi::c_int as isize) = (v as ::core::ffi::c_int
        & 0xff as ::core::ffi::c_int) as uint8_t;
    (*igsd).buffer_size = (*igsd).buffer_size.wrapping_add(3 as size_t);
    return 0 as ::core::ffi::c_int;
}
#[inline(always)]
unsafe extern "C" fn igbinary_serialize8_and_32(
    mut igsd: *mut igbinary_serialize_data,
    mut i: uint8_t,
    mut v: uint32_t,
) -> ::core::ffi::c_int {
    let mut append_buffer: *mut uint8_t = ::core::ptr::null_mut::<uint8_t>();
    if (igbinary_serialize_resize(igsd, 5 as size_t) != 0 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return 1 as ::core::ffi::c_int;
    }
    append_buffer = (*igsd).buffer.offset((*igsd).buffer_size as isize) as *mut uint8_t;
    *append_buffer.offset(0 as ::core::ffi::c_int as isize) = i;
    *append_buffer.offset(1 as ::core::ffi::c_int as isize) = (v
        >> 24 as ::core::ffi::c_int & 0xff as uint32_t) as uint8_t;
    *append_buffer.offset(2 as ::core::ffi::c_int as isize) = (v
        >> 16 as ::core::ffi::c_int & 0xff as uint32_t) as uint8_t;
    *append_buffer.offset(3 as ::core::ffi::c_int as isize) = (v
        >> 8 as ::core::ffi::c_int & 0xff as uint32_t) as uint8_t;
    *append_buffer.offset(4 as ::core::ffi::c_int as isize) = (v & 0xff as uint32_t)
        as uint8_t;
    (*igsd).buffer_size = (*igsd).buffer_size.wrapping_add(5 as size_t);
    return 0 as ::core::ffi::c_int;
}
#[inline]
unsafe extern "C" fn igbinary_serialize8_and_64(
    mut igsd: *mut igbinary_serialize_data,
    mut i: uint8_t,
    mut v: uint64_t,
) -> ::core::ffi::c_int {
    let mut append_buffer: *mut uint8_t = ::core::ptr::null_mut::<uint8_t>();
    if (igbinary_serialize_resize(igsd, 9 as size_t) != 0 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return 1 as ::core::ffi::c_int;
    }
    append_buffer = (*igsd).buffer.offset((*igsd).buffer_size as isize) as *mut uint8_t;
    *append_buffer.offset(0 as ::core::ffi::c_int as isize) = i;
    *append_buffer.offset(1 as ::core::ffi::c_int as isize) = (v
        >> 56 as ::core::ffi::c_int & 0xff as uint64_t) as uint8_t;
    *append_buffer.offset(2 as ::core::ffi::c_int as isize) = (v
        >> 48 as ::core::ffi::c_int & 0xff as uint64_t) as uint8_t;
    *append_buffer.offset(3 as ::core::ffi::c_int as isize) = (v
        >> 40 as ::core::ffi::c_int & 0xff as uint64_t) as uint8_t;
    *append_buffer.offset(4 as ::core::ffi::c_int as isize) = (v
        >> 32 as ::core::ffi::c_int & 0xff as uint64_t) as uint8_t;
    *append_buffer.offset(5 as ::core::ffi::c_int as isize) = (v
        >> 24 as ::core::ffi::c_int & 0xff as uint64_t) as uint8_t;
    *append_buffer.offset(6 as ::core::ffi::c_int as isize) = (v
        >> 16 as ::core::ffi::c_int & 0xff as uint64_t) as uint8_t;
    *append_buffer.offset(7 as ::core::ffi::c_int as isize) = (v
        >> 8 as ::core::ffi::c_int & 0xff as uint64_t) as uint8_t;
    *append_buffer.offset(8 as ::core::ffi::c_int as isize) = (v & 0xff as uint64_t)
        as uint8_t;
    (*igsd).buffer_size = (*igsd).buffer_size.wrapping_add(9 as size_t);
    return 0 as ::core::ffi::c_int;
}
#[inline(always)]
unsafe extern "C" fn igbinary_serialize_null(
    mut igsd: *mut igbinary_serialize_data,
) -> ::core::ffi::c_int {
    return igbinary_serialize8(
        igsd,
        igbinary_type_null as ::core::ffi::c_int as uint8_t,
    );
}
#[inline(always)]
unsafe extern "C" fn igbinary_serialize_bool(
    mut igsd: *mut igbinary_serialize_data,
    mut b: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    return igbinary_serialize8(
        igsd,
        (if b != 0 {
            igbinary_type_bool_true as ::core::ffi::c_int
        } else {
            igbinary_type_bool_false as ::core::ffi::c_int
        }) as uint8_t,
    );
}
#[inline(always)]
unsafe extern "C" fn igbinary_serialize_long(
    mut igsd: *mut igbinary_serialize_data,
    mut l: zend_long,
) -> ::core::ffi::c_int {
    let p: bool = l >= 0 as zend_long;
    let k: zend_ulong = if p as ::core::ffi::c_int != 0 {
        l as zend_ulong
    } else {
        (l as zend_ulong).wrapping_neg()
    };
    if k <= 0xff as zend_ulong {
        if (igbinary_serialize8_and_8(
            igsd,
            (if p as ::core::ffi::c_int != 0 {
                igbinary_type_long8p as ::core::ffi::c_int
            } else {
                igbinary_type_long8n as ::core::ffi::c_int
            }) as uint8_t,
            k as uint8_t,
        ) != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            return 1 as ::core::ffi::c_int;
        }
    } else if k <= 0xffff as zend_ulong {
        if (igbinary_serialize8_and_16(
            igsd,
            (if p as ::core::ffi::c_int != 0 {
                igbinary_type_long16p as ::core::ffi::c_int
            } else {
                igbinary_type_long16n as ::core::ffi::c_int
            }) as uint8_t,
            k as uint16_t,
        ) != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            return 1 as ::core::ffi::c_int;
        }
    } else if k <= 0xffffffff as zend_ulong {
        if (igbinary_serialize8_and_32(
            igsd,
            (if p as ::core::ffi::c_int != 0 {
                igbinary_type_long32p as ::core::ffi::c_int
            } else {
                igbinary_type_long32n as ::core::ffi::c_int
            }) as uint8_t,
            k as uint32_t,
        ) != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            return 1 as ::core::ffi::c_int;
        }
    } else if (igbinary_serialize8_and_64(
        igsd,
        (if p as ::core::ffi::c_int != 0 {
            igbinary_type_long64p as ::core::ffi::c_int
        } else {
            igbinary_type_long64n as ::core::ffi::c_int
        }) as uint8_t,
        k,
    ) != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return 1 as ::core::ffi::c_int
    }
    return 0 as ::core::ffi::c_int;
}
#[inline(always)]
unsafe extern "C" fn igbinary_serialize_double(
    mut igsd: *mut igbinary_serialize_data,
    mut d: ::core::ffi::c_double,
) -> ::core::ffi::c_int {
    let mut u: C2RustUnnamed_22 = C2RustUnnamed_22 { d: 0. };
    u.d = d;
    return igbinary_serialize8_and_64(
        igsd,
        igbinary_type_double as ::core::ffi::c_int as uint8_t,
        u.u,
    );
}
#[inline(always)]
unsafe extern "C" fn igbinary_serialize_string(
    mut igsd: *mut igbinary_serialize_data,
    mut s: *mut zend_string,
) -> ::core::ffi::c_int {
    let len: size_t = (*s).len;
    if len == 0 as size_t {
        return igbinary_serialize8(
            igsd,
            igbinary_type_string_empty as ::core::ffi::c_int as uint8_t,
        );
    }
    if !(*igsd).scalar && (*igsd).compact_strings as ::core::ffi::c_int != 0 {
        let mut result: hash_si_result = hash_si_find_or_insert(
            &raw mut (*igsd).strings,
            s,
            (*igsd).string_count,
        );
        if result.code as ::core::ffi::c_uint
            == hash_si_code_exists as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            let mut value: uint32_t = result.value;
            if value <= 0xff as uint32_t {
                if (igbinary_serialize8_and_8(
                    igsd,
                    igbinary_type_string_id8 as ::core::ffi::c_int as uint8_t,
                    value as uint8_t,
                ) != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
                {
                    return 1 as ::core::ffi::c_int;
                }
            } else if value <= 0xffff as uint32_t {
                if (igbinary_serialize8_and_16(
                    igsd,
                    igbinary_type_string_id16 as ::core::ffi::c_int as uint8_t,
                    value as uint16_t,
                ) != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
                {
                    return 1 as ::core::ffi::c_int;
                }
            } else if (igbinary_serialize8_and_32(
                igsd,
                igbinary_type_string_id32 as ::core::ffi::c_int as uint8_t,
                value,
            ) != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                return 1 as ::core::ffi::c_int
            }
            return 0 as ::core::ffi::c_int;
        } else if (result.code as ::core::ffi::c_uint
            == hash_si_code_inserted as ::core::ffi::c_int as ::core::ffi::c_uint)
            as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {} else {
            return 1 as ::core::ffi::c_int
        }
    }
    (*igsd).string_count = (*igsd).string_count.wrapping_add(1);
    if ((*igsd).string_count == 0 as uint32_t) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        zend_error(
            E_WARNING,
            b"igbinary_serialize: Saw too many strings\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return 1 as ::core::ffi::c_int;
    }
    return igbinary_serialize_chararray(
        igsd,
        &raw mut (*s).val as *mut ::core::ffi::c_char,
        len,
    );
}
#[inline(never)]
unsafe extern "C" fn igbinary_serialize_extremely_long_chararray(
    mut igsd: *mut igbinary_serialize_data,
    mut s: *const ::core::ffi::c_char,
    mut len: size_t,
) -> ::core::ffi::c_int {
    if (igbinary_serialize_resize(igsd, len.wrapping_add(9 as size_t))
        != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return 1 as ::core::ffi::c_int;
    }
    let mut append_buffer: *mut uint8_t = (*igsd)
        .buffer
        .offset((*igsd).buffer_size as isize) as *mut uint8_t;
    *append_buffer.offset(0 as ::core::ffi::c_int as isize) = igbinary_type_string64
        as ::core::ffi::c_int as uint8_t;
    *append_buffer.offset(1 as ::core::ffi::c_int as isize) = (len
        >> 56 as ::core::ffi::c_int & 0xff as size_t) as uint8_t;
    *append_buffer.offset(2 as ::core::ffi::c_int as isize) = (len
        >> 48 as ::core::ffi::c_int & 0xff as size_t) as uint8_t;
    *append_buffer.offset(3 as ::core::ffi::c_int as isize) = (len
        >> 40 as ::core::ffi::c_int & 0xff as size_t) as uint8_t;
    *append_buffer.offset(4 as ::core::ffi::c_int as isize) = (len
        >> 32 as ::core::ffi::c_int & 0xff as size_t) as uint8_t;
    *append_buffer.offset(5 as ::core::ffi::c_int as isize) = (len
        >> 24 as ::core::ffi::c_int & 0xff as size_t) as uint8_t;
    *append_buffer.offset(6 as ::core::ffi::c_int as isize) = (len
        >> 16 as ::core::ffi::c_int & 0xff as size_t) as uint8_t;
    *append_buffer.offset(7 as ::core::ffi::c_int as isize) = (len
        >> 8 as ::core::ffi::c_int & 0xff as size_t) as uint8_t;
    *append_buffer.offset(8 as ::core::ffi::c_int as isize) = (len & 0xff as size_t)
        as uint8_t;
    memcpy(
        append_buffer.offset(9 as ::core::ffi::c_int as isize)
            as *mut ::core::ffi::c_void,
        s as *const ::core::ffi::c_void,
        len,
    );
    (*igsd).buffer_size = (*igsd)
        .buffer_size
        .wrapping_add((9 as size_t).wrapping_add(len));
    return 0 as ::core::ffi::c_int;
}
#[inline(always)]
unsafe extern "C" fn igbinary_serialize_chararray(
    mut igsd: *mut igbinary_serialize_data,
    mut s: *const ::core::ffi::c_char,
    mut len: size_t,
) -> ::core::ffi::c_int {
    let mut append_buffer: *mut uint8_t = ::core::ptr::null_mut::<uint8_t>();
    let mut offset: ::core::ffi::c_int = 0;
    if len <= 0xff as size_t {
        if (igbinary_serialize_resize(igsd, len.wrapping_add(2 as size_t))
            != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            return 1 as ::core::ffi::c_int;
        }
        append_buffer = (*igsd).buffer.offset((*igsd).buffer_size as isize)
            as *mut uint8_t;
        *append_buffer.offset(0 as ::core::ffi::c_int as isize) = igbinary_type_string8
            as ::core::ffi::c_int as uint8_t;
        *append_buffer.offset(1 as ::core::ffi::c_int as isize) = len as uint8_t;
        offset = 2 as ::core::ffi::c_int;
    } else if len <= 0xffff as size_t {
        if (igbinary_serialize_resize(igsd, len.wrapping_add(3 as size_t))
            != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            return 1 as ::core::ffi::c_int;
        }
        append_buffer = (*igsd).buffer.offset((*igsd).buffer_size as isize)
            as *mut uint8_t;
        *append_buffer.offset(0 as ::core::ffi::c_int as isize) = igbinary_type_string16
            as ::core::ffi::c_int as uint8_t;
        *append_buffer.offset(1 as ::core::ffi::c_int as isize) = (len
            >> 8 as ::core::ffi::c_int & 0xff as size_t) as uint8_t;
        *append_buffer.offset(2 as ::core::ffi::c_int as isize) = (len & 0xff as size_t)
            as uint8_t;
        offset = 3 as ::core::ffi::c_int;
    } else {
        if (len > 0xffffffff as ::core::ffi::c_uint as size_t) as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
        {
            return igbinary_serialize_extremely_long_chararray(igsd, s, len);
        }
        if (igbinary_serialize_resize(igsd, len.wrapping_add(5 as size_t))
            != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            return 1 as ::core::ffi::c_int;
        }
        append_buffer = (*igsd).buffer.offset((*igsd).buffer_size as isize)
            as *mut uint8_t;
        *append_buffer.offset(0 as ::core::ffi::c_int as isize) = igbinary_type_string32
            as ::core::ffi::c_int as uint8_t;
        *append_buffer.offset(1 as ::core::ffi::c_int as isize) = (len
            >> 24 as ::core::ffi::c_int & 0xff as size_t) as uint8_t;
        *append_buffer.offset(2 as ::core::ffi::c_int as isize) = (len
            >> 16 as ::core::ffi::c_int & 0xff as size_t) as uint8_t;
        *append_buffer.offset(3 as ::core::ffi::c_int as isize) = (len
            >> 8 as ::core::ffi::c_int & 0xff as size_t) as uint8_t;
        *append_buffer.offset(4 as ::core::ffi::c_int as isize) = (len & 0xff as size_t)
            as uint8_t;
        offset = 5 as ::core::ffi::c_int;
    }
    memcpy(
        append_buffer.offset(offset as isize) as *mut ::core::ffi::c_void,
        s as *const ::core::ffi::c_void,
        len,
    );
    (*igsd).buffer_size = (*igsd)
        .buffer_size
        .wrapping_add((offset as size_t).wrapping_add(len));
    return 0 as ::core::ffi::c_int;
}
#[inline(always)]
unsafe extern "C" fn igbinary_serialize_scalar_or_zval(
    mut igsd: *mut igbinary_serialize_data,
    mut z: *mut zval,
) -> ::core::ffi::c_int {
    match zval_get_type(z) as ::core::ffi::c_int {
        IS_STRING => {
            return igbinary_serialize_string(igsd, (*z).value.str_0 as *mut zend_string);
        }
        IS_LONG => return igbinary_serialize_long(igsd, (*z).value.lval),
        IS_DOUBLE => return igbinary_serialize_double(igsd, (*z).value.dval),
        IS_TRUE => return igbinary_serialize_bool(igsd, 1 as ::core::ffi::c_int),
        IS_FALSE => return igbinary_serialize_bool(igsd, 0 as ::core::ffi::c_int),
        IS_NULL => return igbinary_serialize_null(igsd),
        _ => return igbinary_serialize_zval(igsd, z),
    };
}
#[inline(always)]
unsafe extern "C" fn igbinary_serialize_array(
    mut igsd: *mut igbinary_serialize_data,
    mut z: *mut zval,
    mut object: bool,
    mut incomplete_class: bool,
    mut serialize_props: bool,
) -> ::core::ffi::c_int {
    let mut current_block: u64;
    let mut h: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut n: uint32_t = 0;
    let mut d: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut z_original: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut h_held: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut key_index: zend_long = 0;
    z_original = z;
    if (zval_get_type(z) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        z = &raw mut (*(*z).value.ref_0).val as *mut zval;
    }
    if object {
        h = zend_get_properties_for(z as *mut zval, ZEND_PROP_PURPOSE_SERIALIZE);
        n = if !h.is_null() { zend_hash_num_elements(h) } else { 0 as uint32_t };
        if incomplete_class as ::core::ffi::c_int != 0 && n > 0 as uint32_t {
            n = n.wrapping_sub(1);
        }
    } else {
        h = (*z).value.arr as *mut HashTable;
        n = zend_hash_num_elements(h);
        if serialize_props {
            let mut ref_ser: ::core::ffi::c_int = igbinary_serialize_array_ref(
                igsd,
                z_original,
                false_0 != 0,
            );
            if ref_ser != 2 as ::core::ffi::c_int {
                return ref_ser;
            }
        }
    }
    if n <= 0xff as uint32_t {
        if (igbinary_serialize8_and_8(
            igsd,
            igbinary_type_array8 as ::core::ffi::c_int as uint8_t,
            n as uint8_t,
        ) != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            current_block = 4557451431886035398;
        } else {
            if n == 0 as uint32_t {
                if object {
                    if !h.is_null() {
                        zend_array_release(h as *mut zend_array);
                    }
                }
                return 0 as ::core::ffi::c_int;
            }
            current_block = 4090602189656566074;
        }
    } else if n <= 0xffff as uint32_t {
        if (igbinary_serialize8_and_16(
            igsd,
            igbinary_type_array16 as ::core::ffi::c_int as uint8_t,
            n as uint16_t,
        ) != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            current_block = 4557451431886035398;
        } else {
            current_block = 4090602189656566074;
        }
    } else if (igbinary_serialize8_and_32(
        igsd,
        igbinary_type_array32 as ::core::ffi::c_int as uint8_t,
        n,
    ) != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        current_block = 4557451431886035398;
    } else {
        current_block = 4090602189656566074;
    }
    match current_block {
        4090602189656566074 => {
            if !object
                && (*z).u1.v.type_flags as ::core::ffi::c_int != 0 as ::core::ffi::c_int
            {
                h_held = h;
                zend_gc_addref(&raw mut (*h_held).gc);
            }
            let mut __ht: *const HashTable = h;
            let mut __h: zend_ulong = 0;
            let mut __key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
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
                .offset((_idx as size_t).wrapping_mul(_size) as isize) as *mut zval;
            let mut _count: uint32_t = (*__ht).nNumUsed.wrapping_sub(_idx);
            loop {
                if !(_count > 0 as uint32_t) {
                    current_block = 10778260831612459202;
                    break;
                }
                let mut _z: *mut zval = __z;
                if (*__ht).u.flags & HASH_FLAG_PACKED as uint32_t != 0 as uint32_t {
                    __z = __z.offset(1);
                    __h = _idx as zend_ulong;
                    _idx = _idx.wrapping_add(1);
                } else {
                    let mut _p: *mut Bucket = __z as *mut Bucket;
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
                if !((zval_get_type(_z) as ::core::ffi::c_int == 0 as ::core::ffi::c_int)
                    as ::core::ffi::c_int as ::core::ffi::c_long != 0)
                {
                    key_index = __h as zend_long;
                    key = __key;
                    d = _z;
                    if !(incomplete_class as ::core::ffi::c_int != 0
                        && zend_string_equals_cstr(
                            key,
                            b"__PHP_Incomplete_Class_Name\0" as *const u8
                                as *const ::core::ffi::c_char,
                            (::core::mem::size_of::<[::core::ffi::c_char; 28]>()
                                as size_t)
                                .wrapping_sub(1 as size_t),
                        ) as ::core::ffi::c_int != 0)
                    {
                        if zval_get_type(d) as ::core::ffi::c_int == IS_INDIRECT {
                            d = (*d).value.zv as *mut zval;
                        }
                        if zval_get_type(d) as ::core::ffi::c_int == IS_UNDEF {
                            if (igbinary_serialize_null(igsd) != 0 as ::core::ffi::c_int)
                                as ::core::ffi::c_int as ::core::ffi::c_long != 0
                            {
                                current_block = 4557451431886035398;
                                break;
                            }
                        } else {
                            if key.is_null() {
                                if (igbinary_serialize_long(igsd, key_index)
                                    != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                                    as ::core::ffi::c_long != 0
                                {
                                    current_block = 4557451431886035398;
                                    break;
                                }
                            } else if (igbinary_serialize_string(igsd, key)
                                != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                                as ::core::ffi::c_long != 0
                            {
                                current_block = 4557451431886035398;
                                break;
                            }
                            if (igbinary_serialize_scalar_or_zval(igsd, d)
                                != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                                as ::core::ffi::c_long != 0
                            {
                                current_block = 4557451431886035398;
                                break;
                            }
                        }
                    }
                }
                _count = _count.wrapping_sub(1);
            }
            match current_block {
                4557451431886035398 => {}
                _ => {
                    if object {
                        if !h.is_null() {
                            zend_array_release(h as *mut zend_array);
                        }
                    } else if !h_held.is_null()
                        && zend_gc_delref(&raw mut (*h_held).gc) == 0 as uint32_t
                    {
                        zend_array_destroy(h_held);
                    }
                    return 0 as ::core::ffi::c_int;
                }
            }
        }
        _ => {}
    }
    if object {
        if !h.is_null() {
            zend_array_release(h as *mut zend_array);
        }
    } else if !h_held.is_null() && zend_gc_delref(&raw mut (*h_held).gc) == 0 as uint32_t
    {
        zend_array_destroy(h_held);
    }
    return 1 as ::core::ffi::c_int;
}
#[inline(always)]
unsafe extern "C" fn igbinary_serialize_array_ref(
    mut igsd: *mut igbinary_serialize_data,
    z: *mut zval,
    mut object: bool,
) -> ::core::ffi::c_int {
    let mut t: size_t = 0;
    let mut key: uintptr_t = 0;
    static mut INVALID_KEY: ::core::ffi::c_int = 0;
    if (*igsd).references_id == 0 as uint32_t && !object {
        key = &raw mut INVALID_KEY as uintptr_t;
    } else {
        key = (*z).value.ptr as uintptr_t;
    }
    t = hash_si_ptr_find_or_insert(
        &raw mut (*igsd).references,
        key,
        (*igsd).references_id,
    );
    if t == SIZE_MAX as size_t {
        (*igsd).references_id = (*igsd).references_id.wrapping_add(1);
        if ((*igsd).references_id >= 0xfffffffe as ::core::ffi::c_uint as uint32_t)
            as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            zend_error(
                E_WARNING,
                b"igbinary_serialize: Saw too many references\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return 1 as ::core::ffi::c_int;
        }
        igsd_addref_and_defer_dtor(&raw mut (*igsd).deferred_dtor_tracker, z);
        return 2 as ::core::ffi::c_int;
    }
    if (t == 0xfffffffe as ::core::ffi::c_uint as uint32_t as size_t)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return igbinary_serialize_null(igsd);
    }
    let mut type_0: igbinary_type = igbinary_type_null;
    if t <= 0xff as size_t {
        type_0 = (if object as ::core::ffi::c_int != 0 {
            igbinary_type_objref8 as ::core::ffi::c_int
        } else {
            igbinary_type_ref8 as ::core::ffi::c_int
        }) as igbinary_type;
        if (igbinary_serialize8_and_8(igsd, type_0 as uint8_t, t as uint8_t)
            != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            return 1 as ::core::ffi::c_int;
        }
    } else if t <= 0xffff as size_t {
        type_0 = (if object as ::core::ffi::c_int != 0 {
            igbinary_type_objref16 as ::core::ffi::c_int
        } else {
            igbinary_type_ref16 as ::core::ffi::c_int
        }) as igbinary_type;
        if (igbinary_serialize8_and_16(igsd, type_0 as uint8_t, t as uint16_t)
            != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            return 1 as ::core::ffi::c_int;
        }
    } else {
        type_0 = (if object as ::core::ffi::c_int != 0 {
            igbinary_type_objref32 as ::core::ffi::c_int
        } else {
            igbinary_type_ref32 as ::core::ffi::c_int
        }) as igbinary_type;
        if (igbinary_serialize8_and_32(igsd, type_0 as uint8_t, t as uint32_t)
            != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            return 1 as ::core::ffi::c_int;
        }
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn igbinary_serialize_try_add_sleep_prop(
    mut ht: *mut HashTable,
    mut props: *mut HashTable,
    mut name: *mut zend_string,
    mut error_name: *mut zend_string,
    mut z: *mut zval,
) -> ::core::ffi::c_int {
    let mut val: *mut zval = zend_hash_find(props, name as *mut zend_string)
        as *mut zval;
    if val.is_null() {
        return FAILURE as ::core::ffi::c_int;
    }
    if zval_get_type(val) as ::core::ffi::c_int == IS_INDIRECT {
        val = (*val).value.zv as *mut zval;
        if zval_get_type(val) as ::core::ffi::c_int == IS_UNDEF {
            if !zend_get_typed_property_info_for_slot(
                    (*z).value.obj as *mut zend_object,
                    val,
                )
                .is_null()
            {
                return SUCCESS as ::core::ffi::c_int;
            }
            return FAILURE as ::core::ffi::c_int;
        }
    }
    if zval_get_type(val) as ::core::ffi::c_int == IS_REFERENCE
        && zval_refcount_p(val) == 1 as uint32_t
    {
        val = &raw mut (*(*val).value.ref_0).val as *mut zval;
    }
    if zend_hash_add(ht, name as *mut zend_string, val as *mut zval).is_null() {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            IGBINARY_SLEEP_E_LEVEL,
            b"\"%s\" is returned from __sleep() multiple times\0" as *const u8
                as *const ::core::ffi::c_char,
            &raw mut (*error_name).val as *mut ::core::ffi::c_char,
        );
        return SUCCESS as ::core::ffi::c_int;
    }
    let mut _pz: *mut zval = val;
    if (*_pz).u1.v.type_flags as ::core::ffi::c_int != 0 as ::core::ffi::c_int {
        zval_addref_p(_pz as *mut zval);
    }
    return SUCCESS as ::core::ffi::c_int;
}
unsafe extern "C" fn igbinary_serialize_try_add_mangled_sleep_prop(
    mut ht: *mut HashTable,
    mut props: *mut HashTable,
    mut scope: *const ::core::ffi::c_char,
    mut scope_len: size_t,
    mut name: *mut zend_string,
    mut z: *mut zval,
    mut ce: *mut zend_class_entry,
) -> ::core::ffi::c_int {
    let mut mangled_name: *mut zend_string = zend_mangle_property_name(
        scope,
        scope_len,
        &raw mut (*name).val as *mut ::core::ffi::c_char,
        (*name).len,
        (*ce).type_0 as ::core::ffi::c_int == ZEND_INTERNAL_CLASS,
    );
    let mut r: ::core::ffi::c_int = igbinary_serialize_try_add_sleep_prop(
        ht,
        props,
        mangled_name,
        name,
        z,
    );
    zend_string_release(mangled_name as *mut zend_string);
    return r;
}
unsafe extern "C" fn igbinary_serialize_get_sleep_props(
    mut ht: *mut HashTable,
    mut z: *mut zval,
    mut ce: *mut zend_class_entry,
    mut sleep_retval: *mut HashTable,
) -> ::core::ffi::c_int {
    let mut props: *mut HashTable = zend_get_properties_for(
        z as *mut zval,
        ZEND_PROP_PURPOSE_SERIALIZE,
    );
    let mut name_val: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut retval: ::core::ffi::c_int = SUCCESS as ::core::ffi::c_int;
    let mut __ht: *const HashTable = sleep_retval;
    let mut __h: zend_ulong = 0;
    let mut __key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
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
        .offset((_idx as size_t).wrapping_mul(_size) as isize) as *mut zval;
    let mut _count: uint32_t = (*__ht).nNumUsed.wrapping_sub(_idx);
    while _count > 0 as uint32_t {
        let mut _z: *mut zval = __z;
        if (*__ht).u.flags & HASH_FLAG_PACKED as uint32_t != 0 as uint32_t {
            __z = __z.offset(1);
            __h = _idx as zend_ulong;
            _idx = _idx.wrapping_add(1);
        } else {
            let mut _p: *mut Bucket = __z as *mut Bucket;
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
        if !((zval_get_type(_z) as ::core::ffi::c_int == 0 as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_long != 0)
        {
            name_val = _z;
            let mut name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
            if (zval_get_type(name_val) as ::core::ffi::c_int
                == 10 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                name_val = &raw mut (*(*name_val).value.ref_0).val as *mut zval;
            }
            if zval_get_type(name_val) as ::core::ffi::c_int != IS_STRING {
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    IGBINARY_SLEEP_E_LEVEL,
                    b"%s::__sleep() should return an array only containing the names of instance-variables to serialize\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
                );
            }
            name = zval_get_string(name_val as *mut zval);
            if props.is_null()
                || igbinary_serialize_try_add_sleep_prop(ht, props, name, name, z)
                    == FAILURE as ::core::ffi::c_int
                    && igbinary_serialize_try_add_mangled_sleep_prop(
                        ht,
                        props,
                        &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
                        (*(*ce).name).len,
                        name,
                        z,
                        ce,
                    ) == FAILURE as ::core::ffi::c_int
                    && igbinary_serialize_try_add_mangled_sleep_prop(
                        ht,
                        props,
                        b"*\0" as *const u8 as *const ::core::ffi::c_char,
                        1 as size_t,
                        name,
                        z,
                        ce,
                    ) == FAILURE as ::core::ffi::c_int
            {
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    IGBINARY_SLEEP_E_LEVEL,
                    b"\"%s\" returned as member variable from __sleep() but does not exist\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    &raw mut (*name).val as *mut ::core::ffi::c_char,
                );
            }
            zend_string_release(name as *mut zend_string);
            if !executor_globals.exception.is_null() as ::core::ffi::c_int
                as ::core::ffi::c_long != 0
            {
                retval = FAILURE as ::core::ffi::c_int;
                break;
            }
        }
        _count = _count.wrapping_sub(1);
    }
    if !props.is_null() {
        zend_array_release(props as *mut zend_array);
    }
    return retval;
}
#[inline(always)]
unsafe extern "C" fn igbinary_serialize_object_name(
    mut igsd: *mut igbinary_serialize_data,
    mut class_name: *mut zend_string,
) -> ::core::ffi::c_int {
    let mut result: hash_si_result = hash_si_find_or_insert(
        &raw mut (*igsd).strings,
        class_name,
        (*igsd).string_count,
    );
    if result.code as ::core::ffi::c_uint
        == hash_si_code_inserted as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        let name_len: size_t = (*class_name).len;
        (*igsd).string_count = (*igsd).string_count.wrapping_add(1 as uint32_t);
        if ((*igsd).string_count == 0 as uint32_t) as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
        {
            zend_error(
                E_WARNING,
                b"igbinary_serialize: Saw too many strings\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return 1 as ::core::ffi::c_int;
        }
        if name_len <= 0xff as size_t {
            if (igbinary_serialize8_and_8(
                igsd,
                igbinary_type_object8 as ::core::ffi::c_int as uint8_t,
                name_len as uint8_t,
            ) != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                return 1 as ::core::ffi::c_int;
            }
        } else if (name_len <= 0xffff as size_t) as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
        {
            if (igbinary_serialize8_and_16(
                igsd,
                igbinary_type_object16 as ::core::ffi::c_int as uint8_t,
                name_len as uint16_t,
            ) != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                return 1 as ::core::ffi::c_int;
            }
        } else {
            if (name_len > 0xffffffff as ::core::ffi::c_uint as size_t)
                as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                zend_error(
                    E_WARNING,
                    b"igbinary_serialize_object_name: class name does not fit in 32 bits\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
                return 1 as ::core::ffi::c_int;
            }
            if (igbinary_serialize8_and_32(
                igsd,
                igbinary_type_object32 as ::core::ffi::c_int as uint8_t,
                name_len as uint32_t,
            ) != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                return 1 as ::core::ffi::c_int;
            }
        }
        if (igbinary_serialize_resize(igsd, name_len) != 0 as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            return 1 as ::core::ffi::c_int;
        }
        memcpy(
            (*igsd).buffer.offset((*igsd).buffer_size as isize)
                as *mut ::core::ffi::c_void,
            &raw mut (*class_name).val as *mut ::core::ffi::c_char
                as *const ::core::ffi::c_void,
            name_len,
        );
        (*igsd).buffer_size = (*igsd).buffer_size.wrapping_add(name_len);
    } else if (result.code as ::core::ffi::c_uint
        == hash_si_code_exists as ::core::ffi::c_int as ::core::ffi::c_uint)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        let mut value: uint32_t = result.value;
        if value <= 0xff as uint32_t {
            if (igbinary_serialize8_and_8(
                igsd,
                igbinary_type_object_id8 as ::core::ffi::c_int as uint8_t,
                value as uint8_t,
            ) != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                return 1 as ::core::ffi::c_int;
            }
        } else if value <= 0xffff as uint32_t {
            if (igbinary_serialize8_and_16(
                igsd,
                igbinary_type_object_id16 as ::core::ffi::c_int as uint8_t,
                value as uint16_t,
            ) != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                return 1 as ::core::ffi::c_int;
            }
        } else if (igbinary_serialize8_and_32(
            igsd,
            igbinary_type_object_id32 as ::core::ffi::c_int as uint8_t,
            value,
        ) != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            return 1 as ::core::ffi::c_int
        }
    } else {
        return 1 as ::core::ffi::c_int
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn igbinary_serialize_object_as_null(
    mut igsd: *mut igbinary_serialize_data,
    mut z: *mut zval,
) -> ::core::ffi::c_int {
    (*igsd).references_id = (*igsd).references_id.wrapping_sub(1);
    hash_si_ptr_set(
        &raw mut (*igsd).references,
        (*z).value.obj as uintptr_t,
        IGBINARY_REFERENCE_TO_NULL,
    );
    (*igsd).has_objects_as_null = true_0 != 0;
    if (igbinary_serialize_null(igsd) != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        return 1 as ::core::ffi::c_int;
    }
    return IGBINARY_SERIALIZED_AS_NULL;
}
unsafe extern "C" fn igbinary_serialize_object_old_serializer_class(
    mut igsd: *mut igbinary_serialize_data,
    mut z: *mut zval,
    mut ce: *mut zend_class_entry,
) -> ::core::ffi::c_int {
    let mut current_block: u64;
    let mut serialized_data: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<
        ::core::ffi::c_uchar,
    >();
    let mut serialized_len: size_t = 0;
    let mut r: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    if (*ce)
        .serialize
        .expect(
            "non-null function pointer",
        )(
        z as *mut zval,
        &raw mut serialized_data,
        &raw mut serialized_len,
        NULL_0 as *mut zend_serialize_data,
    ) == SUCCESS as ::core::ffi::c_int && executor_globals.exception.is_null()
    {
        if (igbinary_serialize_object_name(igsd, (*ce).name) != 0 as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            current_block = 4141648987625289644;
        } else {
            if serialized_len <= 0xff as size_t {
                if (igbinary_serialize8_and_8(
                    igsd,
                    igbinary_type_object_ser8 as ::core::ffi::c_int as uint8_t,
                    serialized_len as uint8_t,
                ) != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
                {
                    current_block = 4141648987625289644;
                } else {
                    current_block = 13586036798005543211;
                }
            } else if serialized_len <= 0xffff as size_t {
                if (igbinary_serialize8_and_16(
                    igsd,
                    igbinary_type_object_ser16 as ::core::ffi::c_int as uint8_t,
                    serialized_len as uint16_t,
                ) != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
                {
                    current_block = 4141648987625289644;
                } else {
                    current_block = 13586036798005543211;
                }
            } else if (serialized_len > 0xffffffff as ::core::ffi::c_uint as size_t)
                as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                zend_error(
                    E_WARNING,
                    b"igbinary_serialize_object_old_serializer_class: serialize() data 4GB or larger is not supported\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
                current_block = 4141648987625289644;
            } else if (igbinary_serialize8_and_32(
                igsd,
                igbinary_type_object_ser32 as ::core::ffi::c_int as uint8_t,
                serialized_len as uint32_t,
            ) != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                current_block = 4141648987625289644;
            } else {
                current_block = 13586036798005543211;
            }
            match current_block {
                4141648987625289644 => {}
                _ => {
                    if (igbinary_serialize_resize(igsd, serialized_len) != 0)
                        as ::core::ffi::c_int as ::core::ffi::c_long != 0
                    {
                        current_block = 4141648987625289644;
                    } else {
                        memcpy(
                            (*igsd).buffer.offset((*igsd).buffer_size as isize)
                                as *mut ::core::ffi::c_void,
                            serialized_data as *const ::core::ffi::c_void,
                            serialized_len,
                        );
                        (*igsd).buffer_size = (*igsd)
                            .buffer_size
                            .wrapping_add(serialized_len);
                        current_block = 11584701595673473500;
                    }
                }
            }
        }
    } else if !executor_globals.exception.is_null() {
        current_block = 4141648987625289644;
    } else {
        r = igbinary_serialize_object_as_null(igsd, z);
        current_block = 11584701595673473500;
    }
    match current_block {
        4141648987625289644 => {
            r = 1 as ::core::ffi::c_int;
        }
        _ => {}
    }
    if !serialized_data.is_null() {
        _efree(serialized_data as *mut ::core::ffi::c_void);
    }
    return r;
}
#[inline]
unsafe extern "C" fn igbinary_var_serialize_call_magic_serialize(
    mut retval: *mut zval,
    mut obj: *mut zval,
) -> ::core::ffi::c_int {
    basic_globals.serialize_lock = basic_globals.serialize_lock.wrapping_add(1);
    zend_call_known_instance_method_with_0_params(
        (*(*(*obj).value.obj).ce).__serialize as *mut zend_function,
        (*obj).value.obj as *mut zend_object,
        retval,
    );
    basic_globals.serialize_lock = basic_globals.serialize_lock.wrapping_sub(1);
    if !executor_globals.exception.is_null() {
        zval_ptr_dtor(retval as *mut zval);
        return 1 as ::core::ffi::c_int;
    }
    if zval_get_type(retval) as ::core::ffi::c_int != IS_ARRAY {
        zval_ptr_dtor(retval as *mut zval);
        zend_type_error(
            b"%s::__serialize() must return an array\0" as *const u8
                as *const ::core::ffi::c_char,
            &raw mut (*(*(*(*obj).value.obj).ce).name).val as *mut ::core::ffi::c_char,
        );
        return 1 as ::core::ffi::c_int;
    }
    return 0 as ::core::ffi::c_int;
}
#[inline]
unsafe extern "C" fn igbinary_serialize_object_new_serializer(
    mut igsd: *mut igbinary_serialize_data,
    mut z: *mut zval,
    mut ce: *mut zend_class_entry,
) -> ::core::ffi::c_int {
    let mut retval: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut r: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    if igbinary_var_serialize_call_magic_serialize(&raw mut retval, z) != 0 {
        if executor_globals.exception.is_null() {
            return igbinary_serialize_object_as_null(igsd, z);
        }
        return 1 as ::core::ffi::c_int;
    }
    if (igbinary_serialize_object_name(igsd, (*ce).name) != 0 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        zval_ptr_dtor(&raw mut retval);
        return 1 as ::core::ffi::c_int;
    }
    r = igbinary_serialize_array(
        igsd,
        &raw mut retval,
        false_0 != 0,
        false_0 != 0,
        false_0 != 0,
    );
    zval_ptr_dtor(&raw mut retval);
    if (r != 0) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return 1 as ::core::ffi::c_int;
    }
    return (executor_globals.exception != NULL_0 as *mut zend_object)
        as ::core::ffi::c_int;
}
#[inline]
unsafe extern "C" fn igbinary_serialize_object_enum_case(
    mut igsd: *mut igbinary_serialize_data,
    mut obj: *mut zend_object,
    mut ce: *mut zend_class_entry,
) -> ::core::ffi::c_int {
    if (igbinary_serialize_object_name(igsd, (*ce).name) != 0 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return 1 as ::core::ffi::c_int;
    }
    if (igbinary_serialize8(
        igsd,
        igbinary_type_enum_case as ::core::ffi::c_int as uint8_t,
    ) != 0) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return 1 as ::core::ffi::c_int;
    }
    let mut case_name: *mut zval = zend_enum_fetch_case_name(obj);
    return igbinary_serialize_string(igsd, (*case_name).value.str_0 as *mut zend_string);
}
unsafe extern "C" fn igbinary_serialize_object_declared_properties(
    mut igsd: *mut igbinary_serialize_data,
    mut obj: *mut zend_object,
) -> ::core::ffi::c_int {
    let mut ce: *mut zend_class_entry = (*obj).ce as *mut zend_class_entry;
    let mut count: uint32_t = 0 as uint32_t;
    let mut remaining: uint32_t = 0;
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i < (*ce).default_properties_count {
        let mut prop_info: *mut zend_property_info = *(*ce)
            .properties_info_table
            .offset(i as isize) as *mut zend_property_info;
        if !prop_info.is_null()
            && zval_get_type(
                (obj as *mut ::core::ffi::c_char).offset((*prop_info).offset as isize)
                    as *mut zval,
            ) as ::core::ffi::c_int != IS_UNDEF
        {
            count = count.wrapping_add(1);
        }
        i += 1;
    }
    if count <= 0xff as uint32_t {
        if (igbinary_serialize8_and_8(
            igsd,
            igbinary_type_array8 as ::core::ffi::c_int as uint8_t,
            count as uint8_t,
        ) != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            return 1 as ::core::ffi::c_int;
        }
    } else if count <= 0xffff as uint32_t {
        if (igbinary_serialize8_and_16(
            igsd,
            igbinary_type_array16 as ::core::ffi::c_int as uint8_t,
            count as uint16_t,
        ) != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            return 1 as ::core::ffi::c_int;
        }
    } else if (igbinary_serialize8_and_32(
        igsd,
        igbinary_type_array32 as ::core::ffi::c_int as uint8_t,
        count,
    ) != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return 1 as ::core::ffi::c_int
    }
    remaining = count;
    i = 0 as ::core::ffi::c_int;
    while remaining > 0 as uint32_t && i < (*ce).default_properties_count {
        let mut prop_info_0: *mut zend_property_info = *(*ce)
            .properties_info_table
            .offset(i as isize) as *mut zend_property_info;
        let mut prop: *mut zval = ::core::ptr::null_mut::<zval>();
        if !prop_info_0.is_null() {
            prop = (obj as *mut ::core::ffi::c_char)
                .offset((*prop_info_0).offset as isize) as *mut zval;
            if !(zval_get_type(prop) as ::core::ffi::c_int == IS_UNDEF) {
                if (igbinary_serialize_string(igsd, (*prop_info_0).name)
                    != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
                {
                    return 1 as ::core::ffi::c_int;
                }
                if (igbinary_serialize_scalar_or_zval(igsd, prop)
                    != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
                {
                    return 1 as ::core::ffi::c_int;
                }
                remaining = remaining.wrapping_sub(1);
            }
        }
        i += 1;
    }
    while remaining > 0 as uint32_t {
        if (igbinary_serialize_null(igsd) != 0 as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            return 1 as ::core::ffi::c_int;
        }
        remaining = remaining.wrapping_sub(1);
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn igbinary_serialize_object_sleep(
    mut igsd: *mut igbinary_serialize_data,
    mut z: *mut zval,
    mut ce: *mut zend_class_entry,
    mut sleep_fn: *mut zend_function,
) -> ::core::ffi::c_int {
    let mut retval: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut props: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut sleep_retval: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut r: ::core::ffi::c_int = 0;
    basic_globals.serialize_lock = basic_globals.serialize_lock.wrapping_add(1);
    zend_call_known_instance_method(
        sleep_fn,
        (*z).value.obj as *mut zend_object,
        &raw mut retval,
        0 as uint32_t,
        ::core::ptr::null_mut::<zval>(),
    );
    basic_globals.serialize_lock = basic_globals.serialize_lock.wrapping_sub(1);
    if !executor_globals.exception.is_null() as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        zval_ptr_dtor(&raw mut retval);
        return 1 as ::core::ffi::c_int;
    }
    if (zval_get_type(&raw mut retval) as ::core::ffi::c_int == 0 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return igbinary_serialize_object_as_null(igsd, z);
    }
    sleep_retval = (if zval_get_type(&raw mut retval) as ::core::ffi::c_int == IS_ARRAY {
        retval.value.arr
    } else {
        ::core::ptr::null_mut::<zend_array>()
    }) as *mut HashTable;
    if sleep_retval.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zval_ptr_dtor(&raw mut retval);
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            IGBINARY_SLEEP_E_LEVEL,
            b"%s::__sleep() should return an array only containing the names of instance-variables to serialize\0"
                as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
        );
        if !executor_globals.exception.is_null() {
            return 1 as ::core::ffi::c_int;
        }
        return igbinary_serialize_object_as_null(igsd, z);
    }
    let mut __arr: *mut zend_array = if 0 != 0 {
        if zend_hash_num_elements(sleep_retval) <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(zend_hash_num_elements(sleep_retval)) as *mut zend_array
        }
    } else {
        _zend_new_array(zend_hash_num_elements(sleep_retval)) as *mut zend_array
    };
    let mut __z: *mut zval = &raw mut props;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    r = igbinary_serialize_get_sleep_props(
        props.value.arr as *mut HashTable,
        z,
        ce,
        sleep_retval,
    );
    zval_ptr_dtor(&raw mut retval);
    if r == SUCCESS as ::core::ffi::c_int {
        r = igbinary_serialize_object_name(igsd, (*ce).name);
        if r == 0 as ::core::ffi::c_int {
            r = igbinary_serialize_array(
                igsd,
                &raw mut props,
                false_0 != 0,
                false_0 != 0,
                false_0 != 0,
            );
        }
    } else {
        r = 1 as ::core::ffi::c_int;
    }
    zval_ptr_dtor(&raw mut props);
    return r;
}
#[inline(always)]
unsafe extern "C" fn igbinary_serialize_object(
    mut igsd: *mut igbinary_serialize_data,
    mut z: *mut zval,
) -> ::core::ffi::c_int {
    let mut class_name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut incomplete_class: bool = 0 as ::core::ffi::c_int != 0;
    let mut ce: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
    let mut r: ::core::ffi::c_int = 0;
    let mut ref_ser: ::core::ffi::c_int = igbinary_serialize_array_ref(
        igsd,
        z,
        true_0 != 0,
    );
    if ref_ser != 2 as ::core::ffi::c_int {
        return ref_ser;
    }
    ce = (*(*z).value.obj).ce as *mut zend_class_entry;
    if ((*ce).ce_flags
        & ((1 as ::core::ffi::c_int) << 29 as ::core::ffi::c_int
            | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint32_t != 0)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        zend_throw_exception_ex(
            ::core::ptr::null_mut::<zend_class_entry>(),
            0 as zend_long,
            b"Serialization of '%s' is not allowed\0" as *const u8
                as *const ::core::ffi::c_char,
            &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
        );
        return 1 as ::core::ffi::c_int;
    }
    if (*ce).ce_flags & ZEND_ACC_ENUM as uint32_t != 0 {
        return igbinary_serialize_object_enum_case(
            igsd,
            (*z).value.obj as *mut zend_object,
            ce,
        );
    }
    if !(*ce).__serialize.is_null() {
        return igbinary_serialize_object_new_serializer(igsd, z, ce);
    }
    if (*ce).serialize.is_some() {
        return igbinary_serialize_object_old_serializer_class(igsd, z, ce);
    }
    if ce != php_ce_incomplete_class {
        let mut sleep_fn: *mut zend_function = zend_hash_str_find_ptr(
            &raw mut (*ce).function_table,
            b"__sleep\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as *mut zend_function;
        if !sleep_fn.is_null() {
            return igbinary_serialize_object_sleep(igsd, z, ce, sleep_fn);
        }
    }
    if (*(*z).value.obj).ce == php_ce_incomplete_class {
        class_name = php_lookup_class_name((*z).value.obj as *mut zend_object);
        if class_name.is_null() {
            class_name = zend_string_init(
                INCOMPLETE_CLASS.as_ptr(),
                (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as size_t)
                    .wrapping_sub(1 as size_t),
                0 as ::core::ffi::c_int != 0,
            ) as *mut zend_string;
        }
        incomplete_class = 1 as ::core::ffi::c_int != 0;
    } else {
        class_name = zend_string_copy((*(*(*z).value.obj).ce).name as *mut zend_string)
            as *mut zend_string;
    }
    r = igbinary_serialize_object_name(igsd, class_name);
    zend_string_release_ex(class_name as *mut zend_string, 0 as ::core::ffi::c_int != 0);
    if (r != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return 1 as ::core::ffi::c_int;
    }
    if (*(*z).value.obj).properties.is_null()
        && (*(*(*z).value.obj).handlers).get_properties_for.is_none()
        && (*(*(*z).value.obj).handlers).get_properties
            == Some(
                zend_std_get_properties
                    as unsafe extern "C" fn(*mut zend_object) -> *mut HashTable,
            ) && !zend_object_is_lazy((*z).value.obj)
    {
        return igbinary_serialize_object_declared_properties(
            igsd,
            (*z).value.obj as *mut zend_object,
        );
    }
    return igbinary_serialize_array(
        igsd,
        z,
        true_0 != 0,
        incomplete_class,
        false_0 != 0,
    );
}
unsafe extern "C" fn igbinary_warn_serialize_resource(
    mut z: *mut zval,
) -> ::core::ffi::c_int {
    let mut resource_type: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    resource_type = zend_rsrc_list_get_rsrc_type((*z).value.res);
    if resource_type.is_null() {
        resource_type = b"Unknown\0" as *const u8 as *const ::core::ffi::c_char;
    }
    php_error_docref(
        ::core::ptr::null::<::core::ffi::c_char>(),
        E_DEPRECATED,
        b"Cannot serialize resource(%s) and resources may be converted to objects that cannot be serialized in future php releases. Serializing the value as null instead\0"
            as *const u8 as *const ::core::ffi::c_char,
        resource_type,
    );
    return (executor_globals.exception != NULL_0 as *mut zend_object)
        as ::core::ffi::c_int;
}
#[inline(always)]
unsafe extern "C" fn igbinary_serialize_check_stack_limit() -> bool {
    if zend_call_stack_overflowed(executor_globals.stack_limit) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Maximum call stack size reached. Infinite recursion?\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return true_0 != 0;
    }
    return false_0 != 0;
}
unsafe extern "C" fn igbinary_serialize_zval(
    mut igsd: *mut igbinary_serialize_data,
    mut z: *mut zval,
) -> ::core::ffi::c_int {
    if igbinary_serialize_check_stack_limit() as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        return 1 as ::core::ffi::c_int;
    }
    if zval_get_type(z) as ::core::ffi::c_int == IS_REFERENCE {
        if zval_refcount_p(z) >= 2 as uint32_t {
            if (igbinary_serialize8(
                igsd,
                igbinary_type_ref as ::core::ffi::c_int as uint8_t,
            ) != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                return 1 as ::core::ffi::c_int;
            }
            match zval_get_type(&raw mut (*(*z).value.ref_0).val) as ::core::ffi::c_int {
                IS_ARRAY => {
                    return igbinary_serialize_array(
                        igsd,
                        z,
                        false_0 != 0,
                        false_0 != 0,
                        true_0 != 0,
                    );
                }
                IS_OBJECT => {
                    if !(*igsd).has_objects_as_null as ::core::ffi::c_int
                        as ::core::ffi::c_long != 0
                        || hash_si_ptr_find(
                            &raw mut (*igsd).references,
                            (*(*z).value.ref_0).val.value.obj as uintptr_t,
                        ) != IGBINARY_REFERENCE_TO_NULL as size_t
                    {
                        let mut r: ::core::ffi::c_int = igbinary_serialize_object(
                            igsd,
                            &raw mut (*(*z).value.ref_0).val,
                        );
                        if (r != 2 as ::core::ffi::c_int) as ::core::ffi::c_int
                            as ::core::ffi::c_long != 0
                        {
                            return r;
                        }
                        r = igbinary_serialize_array_ref(igsd, z, false_0 != 0);
                        return if r == 2 as ::core::ffi::c_int {
                            0 as ::core::ffi::c_int
                        } else {
                            1 as ::core::ffi::c_int
                        };
                    }
                }
                _ => {}
            }
            let mut ref_ser: ::core::ffi::c_int = igbinary_serialize_array_ref(
                igsd,
                z,
                false_0 != 0,
            );
            if ref_ser != 2 as ::core::ffi::c_int {
                return ref_ser;
            }
        }
        z = &raw mut (*(*z).value.ref_0).val as *mut zval;
    }
    match zval_get_type(z) as ::core::ffi::c_int {
        IS_RESOURCE => {
            if igbinary_warn_serialize_resource(z) != 0 {
                return 1 as ::core::ffi::c_int;
            }
            return igbinary_serialize_null(igsd);
        }
        IS_OBJECT => {
            let mut r_0: ::core::ffi::c_int = igbinary_serialize_object(igsd, z);
            return if r_0 == IGBINARY_SERIALIZED_AS_NULL {
                0 as ::core::ffi::c_int
            } else {
                r_0
            };
        }
        IS_ARRAY => {
            return igbinary_serialize_array(
                igsd,
                z,
                false_0 != 0,
                false_0 != 0,
                true_0 != 0,
            );
        }
        IS_STRING => {
            return igbinary_serialize_string(igsd, (*z).value.str_0 as *mut zend_string);
        }
        IS_LONG => return igbinary_serialize_long(igsd, (*z).value.lval),
        IS_UNDEF | IS_NULL => return igbinary_serialize_null(igsd),
        IS_TRUE => return igbinary_serialize_bool(igsd, 1 as ::core::ffi::c_int),
        IS_FALSE => return igbinary_serialize_bool(igsd, 0 as ::core::ffi::c_int),
        IS_DOUBLE => return igbinary_serialize_double(igsd, (*z).value.dval),
        _ => {
            zend_error(
                E_ERROR,
                b"igbinary_serialize_zval: zval has unknown type %d\0" as *const u8
                    as *const ::core::ffi::c_char,
                zval_get_type(z) as ::core::ffi::c_int,
            );
            return 1 as ::core::ffi::c_int;
        }
    };
}
#[inline(always)]
unsafe extern "C" fn igbinary_unserialize_data_init(
    mut igsd: *mut igbinary_unserialize_data,
) -> ::core::ffi::c_int {
    let mut references: *mut igbinary_value_ref = ::core::ptr::null_mut::<
        igbinary_value_ref,
    >();
    let mut strings: *mut *mut zend_string = ::core::ptr::null_mut::<*mut zend_string>();
    (*igsd).cur_depth = 0 as zend_long;
    (*igsd).max_depth = igbinary_globals.unserialize_max_depth;
    references = (if 0 != 0 {
        if (::core::mem::size_of::<igbinary_value_ref>() as usize)
            .wrapping_mul(4 as usize) <= 8 as usize
        {
            _emalloc_8()
        } else if (::core::mem::size_of::<igbinary_value_ref>() as usize)
            .wrapping_mul(4 as usize) <= 16 as usize
        {
            _emalloc_16()
        } else if (::core::mem::size_of::<igbinary_value_ref>() as usize)
            .wrapping_mul(4 as usize) <= 24 as usize
        {
            _emalloc_24()
        } else if (::core::mem::size_of::<igbinary_value_ref>() as usize)
            .wrapping_mul(4 as usize) <= 32 as usize
        {
            _emalloc_32()
        } else if (::core::mem::size_of::<igbinary_value_ref>() as usize)
            .wrapping_mul(4 as usize) <= 40 as usize
        {
            _emalloc_40()
        } else if (::core::mem::size_of::<igbinary_value_ref>() as usize)
            .wrapping_mul(4 as usize) <= 48 as usize
        {
            _emalloc_48()
        } else if (::core::mem::size_of::<igbinary_value_ref>() as usize)
            .wrapping_mul(4 as usize) <= 56 as usize
        {
            _emalloc_56()
        } else if (::core::mem::size_of::<igbinary_value_ref>() as usize)
            .wrapping_mul(4 as usize) <= 64 as usize
        {
            _emalloc_64()
        } else if (::core::mem::size_of::<igbinary_value_ref>() as usize)
            .wrapping_mul(4 as usize) <= 80 as usize
        {
            _emalloc_80()
        } else if (::core::mem::size_of::<igbinary_value_ref>() as usize)
            .wrapping_mul(4 as usize) <= 96 as usize
        {
            _emalloc_96()
        } else if (::core::mem::size_of::<igbinary_value_ref>() as usize)
            .wrapping_mul(4 as usize) <= 112 as usize
        {
            _emalloc_112()
        } else if (::core::mem::size_of::<igbinary_value_ref>() as usize)
            .wrapping_mul(4 as usize) <= 128 as usize
        {
            _emalloc_128()
        } else if (::core::mem::size_of::<igbinary_value_ref>() as usize)
            .wrapping_mul(4 as usize) <= 160 as usize
        {
            _emalloc_160()
        } else if (::core::mem::size_of::<igbinary_value_ref>() as usize)
            .wrapping_mul(4 as usize) <= 192 as usize
        {
            _emalloc_192()
        } else if (::core::mem::size_of::<igbinary_value_ref>() as usize)
            .wrapping_mul(4 as usize) <= 224 as usize
        {
            _emalloc_224()
        } else if (::core::mem::size_of::<igbinary_value_ref>() as usize)
            .wrapping_mul(4 as usize) <= 256 as usize
        {
            _emalloc_256()
        } else if (::core::mem::size_of::<igbinary_value_ref>() as usize)
            .wrapping_mul(4 as usize) <= 320 as usize
        {
            _emalloc_320()
        } else if (::core::mem::size_of::<igbinary_value_ref>() as usize)
            .wrapping_mul(4 as usize) <= 384 as usize
        {
            _emalloc_384()
        } else if (::core::mem::size_of::<igbinary_value_ref>() as usize)
            .wrapping_mul(4 as usize) <= 448 as usize
        {
            _emalloc_448()
        } else if (::core::mem::size_of::<igbinary_value_ref>() as usize)
            .wrapping_mul(4 as usize) <= 512 as usize
        {
            _emalloc_512()
        } else if (::core::mem::size_of::<igbinary_value_ref>() as usize)
            .wrapping_mul(4 as usize) <= 640 as usize
        {
            _emalloc_640()
        } else if (::core::mem::size_of::<igbinary_value_ref>() as usize)
            .wrapping_mul(4 as usize) <= 768 as usize
        {
            _emalloc_768()
        } else if (::core::mem::size_of::<igbinary_value_ref>() as usize)
            .wrapping_mul(4 as usize) <= 896 as usize
        {
            _emalloc_896()
        } else if (::core::mem::size_of::<igbinary_value_ref>() as usize)
            .wrapping_mul(4 as usize) <= 1024 as usize
        {
            _emalloc_1024()
        } else if (::core::mem::size_of::<igbinary_value_ref>() as usize)
            .wrapping_mul(4 as usize) <= 1280 as usize
        {
            _emalloc_1280()
        } else if (::core::mem::size_of::<igbinary_value_ref>() as usize)
            .wrapping_mul(4 as usize) <= 1536 as usize
        {
            _emalloc_1536()
        } else if (::core::mem::size_of::<igbinary_value_ref>() as usize)
            .wrapping_mul(4 as usize) <= 1792 as usize
        {
            _emalloc_1792()
        } else if (::core::mem::size_of::<igbinary_value_ref>() as usize)
            .wrapping_mul(4 as usize) <= 2048 as usize
        {
            _emalloc_2048()
        } else if (::core::mem::size_of::<igbinary_value_ref>() as usize)
            .wrapping_mul(4 as usize) <= 2560 as usize
        {
            _emalloc_2560()
        } else if (::core::mem::size_of::<igbinary_value_ref>() as usize)
            .wrapping_mul(4 as usize) <= 3072 as usize
        {
            _emalloc_3072()
        } else if (::core::mem::size_of::<igbinary_value_ref>() as usize)
            .wrapping_mul(4 as usize) <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(
                (::core::mem::size_of::<igbinary_value_ref>() as size_t)
                    .wrapping_mul(4 as size_t),
            )
        } else {
            _emalloc_huge(
                (::core::mem::size_of::<igbinary_value_ref>() as size_t)
                    .wrapping_mul(4 as size_t),
            )
        }
    } else {
        _emalloc(
            (::core::mem::size_of::<igbinary_value_ref>() as size_t)
                .wrapping_mul(4 as size_t),
        )
    }) as *mut igbinary_value_ref;
    if references.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return 1 as ::core::ffi::c_int;
    }
    strings = (if 0 != 0 {
        if (::core::mem::size_of::<*mut zend_string>() as usize).wrapping_mul(4 as usize)
            <= 8 as usize
        {
            _emalloc_8()
        } else if (::core::mem::size_of::<*mut zend_string>() as usize)
            .wrapping_mul(4 as usize) <= 16 as usize
        {
            _emalloc_16()
        } else if (::core::mem::size_of::<*mut zend_string>() as usize)
            .wrapping_mul(4 as usize) <= 24 as usize
        {
            _emalloc_24()
        } else if (::core::mem::size_of::<*mut zend_string>() as usize)
            .wrapping_mul(4 as usize) <= 32 as usize
        {
            _emalloc_32()
        } else if (::core::mem::size_of::<*mut zend_string>() as usize)
            .wrapping_mul(4 as usize) <= 40 as usize
        {
            _emalloc_40()
        } else if (::core::mem::size_of::<*mut zend_string>() as usize)
            .wrapping_mul(4 as usize) <= 48 as usize
        {
            _emalloc_48()
        } else if (::core::mem::size_of::<*mut zend_string>() as usize)
            .wrapping_mul(4 as usize) <= 56 as usize
        {
            _emalloc_56()
        } else if (::core::mem::size_of::<*mut zend_string>() as usize)
            .wrapping_mul(4 as usize) <= 64 as usize
        {
            _emalloc_64()
        } else if (::core::mem::size_of::<*mut zend_string>() as usize)
            .wrapping_mul(4 as usize) <= 80 as usize
        {
            _emalloc_80()
        } else if (::core::mem::size_of::<*mut zend_string>() as usize)
            .wrapping_mul(4 as usize) <= 96 as usize
        {
            _emalloc_96()
        } else if (::core::mem::size_of::<*mut zend_string>() as usize)
            .wrapping_mul(4 as usize) <= 112 as usize
        {
            _emalloc_112()
        } else if (::core::mem::size_of::<*mut zend_string>() as usize)
            .wrapping_mul(4 as usize) <= 128 as usize
        {
            _emalloc_128()
        } else if (::core::mem::size_of::<*mut zend_string>() as usize)
            .wrapping_mul(4 as usize) <= 160 as usize
        {
            _emalloc_160()
        } else if (::core::mem::size_of::<*mut zend_string>() as usize)
            .wrapping_mul(4 as usize) <= 192 as usize
        {
            _emalloc_192()
        } else if (::core::mem::size_of::<*mut zend_string>() as usize)
            .wrapping_mul(4 as usize) <= 224 as usize
        {
            _emalloc_224()
        } else if (::core::mem::size_of::<*mut zend_string>() as usize)
            .wrapping_mul(4 as usize) <= 256 as usize
        {
            _emalloc_256()
        } else if (::core::mem::size_of::<*mut zend_string>() as usize)
            .wrapping_mul(4 as usize) <= 320 as usize
        {
            _emalloc_320()
        } else if (::core::mem::size_of::<*mut zend_string>() as usize)
            .wrapping_mul(4 as usize) <= 384 as usize
        {
            _emalloc_384()
        } else if (::core::mem::size_of::<*mut zend_string>() as usize)
            .wrapping_mul(4 as usize) <= 448 as usize
        {
            _emalloc_448()
        } else if (::core::mem::size_of::<*mut zend_string>() as usize)
            .wrapping_mul(4 as usize) <= 512 as usize
        {
            _emalloc_512()
        } else if (::core::mem::size_of::<*mut zend_string>() as usize)
            .wrapping_mul(4 as usize) <= 640 as usize
        {
            _emalloc_640()
        } else if (::core::mem::size_of::<*mut zend_string>() as usize)
            .wrapping_mul(4 as usize) <= 768 as usize
        {
            _emalloc_768()
        } else if (::core::mem::size_of::<*mut zend_string>() as usize)
            .wrapping_mul(4 as usize) <= 896 as usize
        {
            _emalloc_896()
        } else if (::core::mem::size_of::<*mut zend_string>() as usize)
            .wrapping_mul(4 as usize) <= 1024 as usize
        {
            _emalloc_1024()
        } else if (::core::mem::size_of::<*mut zend_string>() as usize)
            .wrapping_mul(4 as usize) <= 1280 as usize
        {
            _emalloc_1280()
        } else if (::core::mem::size_of::<*mut zend_string>() as usize)
            .wrapping_mul(4 as usize) <= 1536 as usize
        {
            _emalloc_1536()
        } else if (::core::mem::size_of::<*mut zend_string>() as usize)
            .wrapping_mul(4 as usize) <= 1792 as usize
        {
            _emalloc_1792()
        } else if (::core::mem::size_of::<*mut zend_string>() as usize)
            .wrapping_mul(4 as usize) <= 2048 as usize
        {
            _emalloc_2048()
        } else if (::core::mem::size_of::<*mut zend_string>() as usize)
            .wrapping_mul(4 as usize) <= 2560 as usize
        {
            _emalloc_2560()
        } else if (::core::mem::size_of::<*mut zend_string>() as usize)
            .wrapping_mul(4 as usize) <= 3072 as usize
        {
            _emalloc_3072()
        } else if (::core::mem::size_of::<*mut zend_string>() as usize)
            .wrapping_mul(4 as usize) <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(
                (::core::mem::size_of::<*mut zend_string>() as size_t)
                    .wrapping_mul(4 as size_t),
            )
        } else {
            _emalloc_huge(
                (::core::mem::size_of::<*mut zend_string>() as size_t)
                    .wrapping_mul(4 as size_t),
            )
        }
    } else {
        _emalloc(
            (::core::mem::size_of::<*mut zend_string>() as size_t)
                .wrapping_mul(4 as size_t),
        )
    }) as *mut *mut zend_string;
    if strings.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        _efree(references as *mut ::core::ffi::c_void);
        return 1 as ::core::ffi::c_int;
    }
    (*igsd).buffer = ::core::ptr::null::<uint8_t>();
    (*igsd).buffer_end = ::core::ptr::null::<uint8_t>();
    (*igsd).buffer_ptr = ::core::ptr::null::<uint8_t>();
    (*igsd).strings = ::core::ptr::null_mut::<*mut zend_string>();
    (*igsd).strings_count = 0 as size_t;
    (*igsd).strings_capacity = 4 as size_t;
    (*igsd).references = references;
    (*igsd).references_count = 0 as size_t;
    (*igsd).references_capacity = 4 as size_t;
    (*igsd).strings = strings;
    (*igsd).deferred = ::core::ptr::null_mut::<deferred_call>();
    (*igsd).deferred_count = 0 as uint32_t;
    (*igsd).deferred_capacity = 0 as size_t;
    (*igsd).deferred_finished = 0 as ::core::ffi::c_int != 0;
    (*igsd).deferred_dtor_tracker.zvals = ::core::ptr::null_mut::<zval>();
    (*igsd).deferred_dtor_tracker.count = 0 as size_t;
    (*igsd).deferred_dtor_tracker.capacity = 0 as size_t;
    (*igsd).ref_props = ::core::ptr::null_mut::<HashTable>();
    (*igsd).allowed_classes = ::core::ptr::null_mut::<HashTable>();
    return 0 as ::core::ffi::c_int;
}
#[inline(always)]
unsafe extern "C" fn igbinary_unserialize_data_deinit(
    mut igsd: *mut igbinary_unserialize_data,
) {
    if !(*igsd).strings.is_null() {
        let mut i: size_t = 0;
        let mut strings_count: size_t = (*igsd).strings_count;
        let mut strings: *mut *mut zend_string = (*igsd).strings;
        i = 0 as size_t;
        while i < strings_count {
            let mut s: *mut zend_string = *strings.offset(i as isize);
            zend_string_release_ex(s as *mut zend_string, 0 as ::core::ffi::c_int != 0);
            i = i.wrapping_add(1);
        }
        _efree(strings as *mut ::core::ffi::c_void);
    }
    if !(*igsd).references.is_null() {
        _efree((*igsd).references as *mut ::core::ffi::c_void);
    }
    if !(*igsd).deferred.is_null() {
        let mut calls: *mut deferred_call = (*igsd).deferred;
        if !(*igsd).deferred_finished {
            let mut i_0: uint32_t = 0;
            let mut n: uint32_t = (*igsd).deferred_count;
            i_0 = 0 as uint32_t;
            while i_0 < n {
                let mut call: *mut deferred_call = calls.offset(i_0 as isize)
                    as *mut deferred_call;
                if (*call).is_unserialize {
                    let mut unserialize_call: *mut deferred_unserialize_call = &raw mut (*call)
                        .data
                        .unserialize;
                    (*(*unserialize_call).object).gc.u.type_info
                        |= (((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
                            << GC_FLAGS_SHIFT) as uint32_t;
                    zval_ptr_dtor(&raw mut (*unserialize_call).param);
                    zend_object_release((*unserialize_call).object);
                } else {
                    (*(*call).data.wakeup).gc.u.type_info
                        |= (((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
                            << GC_FLAGS_SHIFT) as uint32_t;
                    zend_object_release((*call).data.wakeup);
                }
                i_0 = i_0.wrapping_add(1);
            }
        }
        _efree(calls as *mut ::core::ffi::c_void);
    }
    free_deferred_dtors(&raw mut (*igsd).deferred_dtor_tracker);
    if !(*igsd).ref_props.is_null() {
        zend_hash_destroy((*igsd).ref_props);
        if 0 != 0 {
            if ::core::mem::size_of::<HashTable>() as usize <= 8 as usize {
                _efree_8((*igsd).ref_props as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 16 as usize {
                _efree_16((*igsd).ref_props as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 24 as usize {
                _efree_24((*igsd).ref_props as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 32 as usize {
                _efree_32((*igsd).ref_props as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 40 as usize {
                _efree_40((*igsd).ref_props as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 48 as usize {
                _efree_48((*igsd).ref_props as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 56 as usize {
                _efree_56((*igsd).ref_props as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 64 as usize {
                _efree_64((*igsd).ref_props as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 80 as usize {
                _efree_80((*igsd).ref_props as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 96 as usize {
                _efree_96((*igsd).ref_props as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 112 as usize {
                _efree_112((*igsd).ref_props as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 128 as usize {
                _efree_128((*igsd).ref_props as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 160 as usize {
                _efree_160((*igsd).ref_props as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 192 as usize {
                _efree_192((*igsd).ref_props as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 224 as usize {
                _efree_224((*igsd).ref_props as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 256 as usize {
                _efree_256((*igsd).ref_props as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 320 as usize {
                _efree_320((*igsd).ref_props as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 384 as usize {
                _efree_384((*igsd).ref_props as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 448 as usize {
                _efree_448((*igsd).ref_props as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 512 as usize {
                _efree_512((*igsd).ref_props as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 640 as usize {
                _efree_640((*igsd).ref_props as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 768 as usize {
                _efree_768((*igsd).ref_props as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 896 as usize {
                _efree_896((*igsd).ref_props as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1024 as usize {
                _efree_1024((*igsd).ref_props as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1280 as usize {
                _efree_1280((*igsd).ref_props as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1536 as usize {
                _efree_1536((*igsd).ref_props as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1792 as usize {
                _efree_1792((*igsd).ref_props as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 2048 as usize {
                _efree_2048((*igsd).ref_props as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 2560 as usize {
                _efree_2560((*igsd).ref_props as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 3072 as usize {
                _efree_3072((*igsd).ref_props as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _efree_large(
                    (*igsd).ref_props as *mut ::core::ffi::c_void,
                    ::core::mem::size_of::<HashTable>() as size_t,
                );
            } else {
                _efree_huge(
                    (*igsd).ref_props as *mut ::core::ffi::c_void,
                    ::core::mem::size_of::<HashTable>() as size_t,
                );
            }
        } else {
            _efree((*igsd).ref_props as *mut ::core::ffi::c_void);
        }
    }
}
unsafe extern "C" fn igbinary_unserialize_header_emit_warning(
    mut igsd: *mut igbinary_unserialize_data,
    mut version: ::core::ffi::c_int,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut buf: [::core::ffi::c_char; 9] = [0; 9];
    let mut it: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    i = 0 as ::core::ffi::c_int;
    while i < 4 as ::core::ffi::c_int {
        if *(*__ctype_b_loc())
            .offset(*(*igsd).buffer.offset(i as isize) as ::core::ffi::c_int as isize)
            as ::core::ffi::c_int
            & _ISprint as ::core::ffi::c_int as ::core::ffi::c_ushort
                as ::core::ffi::c_int == 0
        {
            if version != 0 as ::core::ffi::c_int
                && version as ::core::ffi::c_uint & 0xff000000 as ::core::ffi::c_uint
                    == version as ::core::ffi::c_uint
            {
                zend_error(
                    E_WARNING,
                    b"igbinary_unserialize_header: unsupported version: %u, should be %u or %u (wrong endianness?)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    version as ::core::ffi::c_uint,
                    0x1 as ::core::ffi::c_int,
                    IGBINARY_FORMAT_VERSION as ::core::ffi::c_uint,
                );
                return;
            }
            zend_error(
                E_WARNING,
                b"igbinary_unserialize_header: unsupported version: %u, should be %u or %u\0"
                    as *const u8 as *const ::core::ffi::c_char,
                version as ::core::ffi::c_uint,
                0x1 as ::core::ffi::c_int,
                IGBINARY_FORMAT_VERSION as ::core::ffi::c_uint,
            );
            return;
        }
        i += 1;
    }
    it = &raw mut buf as *mut ::core::ffi::c_char;
    i = 0 as ::core::ffi::c_int;
    while i < 4 as ::core::ffi::c_int {
        let mut c: ::core::ffi::c_char = *(*igsd).buffer.offset(i as isize)
            as ::core::ffi::c_char;
        if c as ::core::ffi::c_int == '"' as i32
            || c as ::core::ffi::c_int == '\\' as i32
        {
            let fresh7 = it;
            it = it.offset(1);
            *fresh7 = '\\' as i32 as ::core::ffi::c_char;
        }
        let fresh8 = it;
        it = it.offset(1);
        *fresh8 = c;
        i += 1;
    }
    *it = '\0' as i32 as ::core::ffi::c_char;
    zend_error(
        E_WARNING,
        b"igbinary_unserialize_header: unsupported version: \"%s\"..., should begin with a binary version header of \"\\x00\\x00\\x00\\x01\" or \"\\x00\\x00\\x00\\x%02x\"\0"
            as *const u8 as *const ::core::ffi::c_char,
        &raw mut buf as *mut ::core::ffi::c_char,
        IGBINARY_FORMAT_VERSION,
    );
}
#[inline(always)]
unsafe extern "C" fn igbinary_unserialize_header(
    mut igsd: *mut igbinary_unserialize_data,
) -> ::core::ffi::c_int {
    let mut version: uint32_t = 0;
    if (((*igsd).buffer_end.offset_from((*igsd).buffer_ptr) as ::core::ffi::c_long
        as size_t) < 5 as size_t) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        zend_error(
            E_WARNING,
            b"igbinary_unserialize_header: expected at least 5 bytes of data, got %u byte(s)\0"
                as *const u8 as *const ::core::ffi::c_char,
            (*igsd).buffer_end.offset_from((*igsd).buffer_ptr) as ::core::ffi::c_long
                as ::core::ffi::c_uint,
        );
        return 1 as ::core::ffi::c_int;
    }
    version = igbinary_unserialize32(igsd);
    if (version == 0x2 as uint32_t || version == 0x1 as uint32_t) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        return 0 as ::core::ffi::c_int
    } else {
        igbinary_unserialize_header_emit_warning(igsd, version as ::core::ffi::c_int);
        return 1 as ::core::ffi::c_int;
    };
}
#[inline(always)]
unsafe extern "C" fn igbinary_unserialize8(
    mut igsd: *mut igbinary_unserialize_data,
) -> uint8_t {
    let fresh0 = (*igsd).buffer_ptr;
    (*igsd).buffer_ptr = (*igsd).buffer_ptr.offset(1);
    return *fresh0;
}
#[inline(always)]
unsafe extern "C" fn igbinary_unserialize16(
    mut igsd: *mut igbinary_unserialize_data,
) -> uint16_t {
    let mut ret: uint16_t = ((*(*igsd)
        .buffer_ptr
        .offset(0 as ::core::ffi::c_int as isize) as uint16_t as ::core::ffi::c_int)
        << 8 as ::core::ffi::c_int
        | *(*igsd).buffer_ptr.offset(1 as ::core::ffi::c_int as isize) as uint16_t
            as ::core::ffi::c_int) as uint16_t;
    (*igsd).buffer_ptr = (*igsd).buffer_ptr.offset(2 as ::core::ffi::c_int as isize);
    return ret;
}
#[inline(always)]
unsafe extern "C" fn igbinary_unserialize32(
    mut igsd: *mut igbinary_unserialize_data,
) -> uint32_t {
    let mut ret: uint32_t = (*(*igsd).buffer_ptr.offset(0 as ::core::ffi::c_int as isize)
        as uint32_t) << 24 as ::core::ffi::c_int
        | (*(*igsd).buffer_ptr.offset(1 as ::core::ffi::c_int as isize) as uint32_t)
            << 16 as ::core::ffi::c_int
        | (*(*igsd).buffer_ptr.offset(2 as ::core::ffi::c_int as isize) as uint32_t)
            << 8 as ::core::ffi::c_int
        | *(*igsd).buffer_ptr.offset(3 as ::core::ffi::c_int as isize) as uint32_t;
    (*igsd).buffer_ptr = (*igsd).buffer_ptr.offset(4 as ::core::ffi::c_int as isize);
    return ret;
}
#[inline(always)]
unsafe extern "C" fn igbinary_unserialize64(
    mut igsd: *mut igbinary_unserialize_data,
) -> uint64_t {
    let mut ret: uint64_t = (*(*igsd).buffer_ptr.offset(0 as ::core::ffi::c_int as isize)
        as uint64_t) << 56 as ::core::ffi::c_int
        | (*(*igsd).buffer_ptr.offset(1 as ::core::ffi::c_int as isize) as uint64_t)
            << 48 as ::core::ffi::c_int
        | (*(*igsd).buffer_ptr.offset(2 as ::core::ffi::c_int as isize) as uint64_t)
            << 40 as ::core::ffi::c_int
        | (*(*igsd).buffer_ptr.offset(3 as ::core::ffi::c_int as isize) as uint64_t)
            << 32 as ::core::ffi::c_int
        | (*(*igsd).buffer_ptr.offset(4 as ::core::ffi::c_int as isize) as uint64_t)
            << 24 as ::core::ffi::c_int
        | (*(*igsd).buffer_ptr.offset(5 as ::core::ffi::c_int as isize) as uint64_t)
            << 16 as ::core::ffi::c_int
        | (*(*igsd).buffer_ptr.offset(6 as ::core::ffi::c_int as isize) as uint64_t)
            << 8 as ::core::ffi::c_int
        | (*(*igsd).buffer_ptr.offset(7 as ::core::ffi::c_int as isize) as uint64_t)
            << 0 as ::core::ffi::c_int;
    (*igsd).buffer_ptr = (*igsd).buffer_ptr.offset(8 as ::core::ffi::c_int as isize);
    return ret;
}
#[inline(always)]
unsafe extern "C" fn igbinary_unserialize_long(
    mut igsd: *mut igbinary_unserialize_data,
    mut t: igbinary_type,
    mut ret: *mut zend_long,
) -> ::core::ffi::c_int {
    let mut tmp32: uint32_t = 0;
    let mut tmp64: uint64_t = 0;
    if t as ::core::ffi::c_uint
        == igbinary_type_long8p as ::core::ffi::c_int as ::core::ffi::c_uint
        || t as ::core::ffi::c_uint
            == igbinary_type_long8n as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if (((*igsd).buffer_end.offset_from((*igsd).buffer_ptr) as ::core::ffi::c_long
            as size_t) < 1 as size_t) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            zend_error(
                E_WARNING,
                b"igbinary_unserialize_long: end-of-data\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return 1 as ::core::ffi::c_int;
        }
        *ret = (if t as ::core::ffi::c_uint
            == igbinary_type_long8n as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            -(1 as ::core::ffi::c_int)
        } else {
            1 as ::core::ffi::c_int
        }) as zend_long * igbinary_unserialize8(igsd) as zend_long;
    } else if t as ::core::ffi::c_uint
        == igbinary_type_long16p as ::core::ffi::c_int as ::core::ffi::c_uint
        || t as ::core::ffi::c_uint
            == igbinary_type_long16n as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if (((*igsd).buffer_end.offset_from((*igsd).buffer_ptr) as ::core::ffi::c_long
            as size_t) < 2 as size_t) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            zend_error(
                E_WARNING,
                b"igbinary_unserialize_long: end-of-data\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return 1 as ::core::ffi::c_int;
        }
        *ret = (if t as ::core::ffi::c_uint
            == igbinary_type_long16n as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            -(1 as ::core::ffi::c_int)
        } else {
            1 as ::core::ffi::c_int
        }) as zend_long * igbinary_unserialize16(igsd) as zend_long;
    } else if t as ::core::ffi::c_uint
        == igbinary_type_long32p as ::core::ffi::c_int as ::core::ffi::c_uint
        || t as ::core::ffi::c_uint
            == igbinary_type_long32n as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if (((*igsd).buffer_end.offset_from((*igsd).buffer_ptr) as ::core::ffi::c_long
            as size_t) < 4 as size_t) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            zend_error(
                E_WARNING,
                b"igbinary_unserialize_long: end-of-data\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return 1 as ::core::ffi::c_int;
        }
        tmp32 = igbinary_unserialize32(igsd);
        *ret = (if t as ::core::ffi::c_uint
            == igbinary_type_long32n as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            -(1 as ::core::ffi::c_int)
        } else {
            1 as ::core::ffi::c_int
        }) as zend_long * tmp32 as zend_long;
    } else {
        if (((*igsd).buffer_end.offset_from((*igsd).buffer_ptr) as ::core::ffi::c_long
            as size_t) < 8 as size_t) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            zend_error(
                E_WARNING,
                b"igbinary_unserialize_long: end-of-data\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return 1 as ::core::ffi::c_int;
        }
        tmp64 = igbinary_unserialize64(igsd);
        if (tmp64 >= 0x8000000000000000 as uint64_t
            && (tmp64 > 0x8000000000000000 as uint64_t
                || t as ::core::ffi::c_uint
                    == igbinary_type_long64p as ::core::ffi::c_int
                        as ::core::ffi::c_uint)) as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
        {
            zend_error(
                E_WARNING,
                b"igbinary_unserialize_long: too big 64bit long.\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            tmp64 = 0 as uint64_t;
        }
        *ret = ((if t as ::core::ffi::c_uint
            == igbinary_type_long64n as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            -(1 as ::core::ffi::c_int)
        } else {
            1 as ::core::ffi::c_int
        }) as zend_long as uint64_t)
            .wrapping_mul(tmp64) as zend_long;
    }
    return 0 as ::core::ffi::c_int;
}
#[inline(always)]
unsafe extern "C" fn igbinary_unserialize_double(
    mut igsd: *mut igbinary_unserialize_data,
    mut ret: *mut ::core::ffi::c_double,
) -> ::core::ffi::c_int {
    let mut u: C2RustUnnamed_21 = C2RustUnnamed_21 { d: 0. };
    if (((*igsd).buffer_end.offset_from((*igsd).buffer_ptr) as ::core::ffi::c_long
        as size_t) < 8 as size_t) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        zend_error(
            E_WARNING,
            b"igbinary_unserialize_double: end-of-data\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return 1 as ::core::ffi::c_int;
    }
    u.u = igbinary_unserialize64(igsd);
    *ret = u.d;
    return 0 as ::core::ffi::c_int;
}
#[inline(always)]
unsafe extern "C" fn igbinary_unserialize_string(
    mut igsd: *mut igbinary_unserialize_data,
    mut t: igbinary_type,
) -> *mut zend_string {
    let mut i: size_t = 0;
    let mut zstr: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if t as ::core::ffi::c_uint
        == igbinary_type_string_id8 as ::core::ffi::c_int as ::core::ffi::c_uint
        || t as ::core::ffi::c_uint
            == igbinary_type_object_id8 as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if (((*igsd).buffer_end.offset_from((*igsd).buffer_ptr) as ::core::ffi::c_long
            as size_t) < 1 as size_t) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            zend_error(
                E_WARNING,
                b"igbinary_unserialize_string: end-of-data\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return ::core::ptr::null_mut::<zend_string>();
        }
        i = igbinary_unserialize8(igsd) as size_t;
    } else if t as ::core::ffi::c_uint
        == igbinary_type_string_id16 as ::core::ffi::c_int as ::core::ffi::c_uint
        || t as ::core::ffi::c_uint
            == igbinary_type_object_id16 as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if (((*igsd).buffer_end.offset_from((*igsd).buffer_ptr) as ::core::ffi::c_long
            as size_t) < 2 as size_t) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            zend_error(
                E_WARNING,
                b"igbinary_unserialize_string: end-of-data\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return ::core::ptr::null_mut::<zend_string>();
        }
        i = igbinary_unserialize16(igsd) as size_t;
    } else if t as ::core::ffi::c_uint
        == igbinary_type_string_id32 as ::core::ffi::c_int as ::core::ffi::c_uint
        || t as ::core::ffi::c_uint
            == igbinary_type_object_id32 as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if (((*igsd).buffer_end.offset_from((*igsd).buffer_ptr) as ::core::ffi::c_long
            as size_t) < 4 as size_t) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            zend_error(
                E_WARNING,
                b"igbinary_unserialize_string: end-of-data\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return ::core::ptr::null_mut::<zend_string>();
        }
        i = igbinary_unserialize32(igsd) as size_t;
    } else {
        zend_error(
            E_WARNING,
            b"igbinary_unserialize_string: unknown type '%02x', position %zu\0"
                as *const u8 as *const ::core::ffi::c_char,
            t as ::core::ffi::c_uint,
            (*igsd).buffer_ptr.offset_from((*igsd).buffer) as ::core::ffi::c_long
                as ::core::ffi::c_uint as size_t,
        );
        return ::core::ptr::null_mut::<zend_string>();
    }
    if i >= (*igsd).strings_count {
        zend_error(
            E_WARNING,
            b"igbinary_unserialize_string: string index is out-of-bounds\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return ::core::ptr::null_mut::<zend_string>();
    }
    zstr = *(*igsd).strings.offset(i as isize);
    zend_string_addref(zstr as *mut zend_string);
    return zstr;
}
#[inline(never)]
unsafe extern "C" fn igbinary_unserialize_extremely_long_chararray(
    mut igsd: *mut igbinary_unserialize_data,
) -> *mut zend_string {
    if (((*igsd).buffer_end.offset_from((*igsd).buffer_ptr) as ::core::ffi::c_long
        as size_t) < 8 as size_t) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        zend_error(
            E_WARNING,
            b"igbinary_unserialize_chararray: end-of-data\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return ::core::ptr::null_mut::<zend_string>();
    }
    let mut l: size_t = igbinary_unserialize64(igsd) as size_t;
    if (((*igsd).buffer_end.offset_from((*igsd).buffer_ptr) as ::core::ffi::c_long
        as size_t) < l) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        zend_error(
            E_WARNING,
            b"igbinary_unserialize_chararray: end-of-data\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return ::core::ptr::null_mut::<zend_string>();
    }
    if (*igsd).strings_count.wrapping_add(1 as size_t) > (*igsd).strings_capacity {
        let mut new_strings: *mut *mut zend_string = ::core::ptr::null_mut::<
            *mut zend_string,
        >();
        (*igsd).strings_capacity = (*igsd).strings_capacity.wrapping_mul(2 as size_t);
        new_strings = _erealloc(
            (*igsd).strings as *mut ::core::ffi::c_void,
            (::core::mem::size_of::<*mut zend_string>() as size_t)
                .wrapping_mul((*igsd).strings_capacity),
        ) as *mut *mut zend_string;
        if new_strings.is_null() {
            return ::core::ptr::null_mut::<zend_string>();
        }
        (*igsd).strings = new_strings;
    }
    let mut zstr: *mut zend_string = zend_string_init(
        (*igsd).buffer_ptr as *const ::core::ffi::c_char,
        l,
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*igsd).buffer_ptr = (*igsd).buffer_ptr.offset(l as isize);
    zend_gc_addref(&raw mut (*zstr).gc);
    let ref mut fresh2 = *(*igsd).strings.offset((*igsd).strings_count as isize);
    *fresh2 = zstr;
    (*igsd).strings_count = (*igsd).strings_count.wrapping_add(1 as size_t);
    return zstr;
}
#[inline(always)]
unsafe extern "C" fn igbinary_unserialize_chararray(
    mut igsd: *mut igbinary_unserialize_data,
    mut t: igbinary_type,
    mut check_interned: zend_bool,
) -> *mut zend_string {
    let mut l: size_t = 0;
    let mut zstr: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if t as ::core::ffi::c_uint
        == igbinary_type_string8 as ::core::ffi::c_int as ::core::ffi::c_uint
        || t as ::core::ffi::c_uint
            == igbinary_type_object8 as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if (((*igsd).buffer_end.offset_from((*igsd).buffer_ptr) as ::core::ffi::c_long
            as size_t) < 1 as size_t) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            zend_error(
                E_WARNING,
                b"igbinary_unserialize_chararray: end-of-data\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return ::core::ptr::null_mut::<zend_string>();
        }
        l = igbinary_unserialize8(igsd) as size_t;
    } else if t as ::core::ffi::c_uint
        == igbinary_type_string16 as ::core::ffi::c_int as ::core::ffi::c_uint
        || t as ::core::ffi::c_uint
            == igbinary_type_object16 as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if (((*igsd).buffer_end.offset_from((*igsd).buffer_ptr) as ::core::ffi::c_long
            as size_t) < 2 as size_t) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            zend_error(
                E_WARNING,
                b"igbinary_unserialize_chararray: end-of-data\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return ::core::ptr::null_mut::<zend_string>();
        }
        l = igbinary_unserialize16(igsd) as size_t;
    } else if (t as ::core::ffi::c_uint
        == igbinary_type_string32 as ::core::ffi::c_int as ::core::ffi::c_uint
        || t as ::core::ffi::c_uint
            == igbinary_type_object32 as ::core::ffi::c_int as ::core::ffi::c_uint)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if (((*igsd).buffer_end.offset_from((*igsd).buffer_ptr) as ::core::ffi::c_long
            as size_t) < 4 as size_t) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            zend_error(
                E_WARNING,
                b"igbinary_unserialize_chararray: end-of-data\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return ::core::ptr::null_mut::<zend_string>();
        }
        l = igbinary_unserialize32(igsd) as size_t;
    } else if t as ::core::ffi::c_uint
        == igbinary_type_string64 as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return igbinary_unserialize_extremely_long_chararray(igsd)
    } else {
        zend_error(
            E_WARNING,
            b"igbinary_unserialize_chararray: unknown type '%02x', position %zu\0"
                as *const u8 as *const ::core::ffi::c_char,
            t as ::core::ffi::c_uint,
            (*igsd).buffer_ptr.offset_from((*igsd).buffer) as ::core::ffi::c_long
                as ::core::ffi::c_uint as size_t,
        );
        return ::core::ptr::null_mut::<zend_string>();
    }
    if (((*igsd).buffer_end.offset_from((*igsd).buffer_ptr) as ::core::ffi::c_long
        as size_t) < l) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        zend_error(
            E_WARNING,
            b"igbinary_unserialize_chararray: end-of-data\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return ::core::ptr::null_mut::<zend_string>();
    }
    if (*igsd).strings_count.wrapping_add(1 as size_t) > (*igsd).strings_capacity {
        let mut new_strings: *mut *mut zend_string = ::core::ptr::null_mut::<
            *mut zend_string,
        >();
        (*igsd).strings_capacity = (*igsd).strings_capacity.wrapping_mul(2 as size_t);
        new_strings = _erealloc(
            (*igsd).strings as *mut ::core::ffi::c_void,
            (::core::mem::size_of::<*mut zend_string>() as size_t)
                .wrapping_mul((*igsd).strings_capacity),
        ) as *mut *mut zend_string;
        if new_strings.is_null() {
            return ::core::ptr::null_mut::<zend_string>();
        }
        (*igsd).strings = new_strings;
    }
    if check_interned as ::core::ffi::c_int != 0 && l < 100 as size_t {
        zstr = zend_string_init_existing_interned
            .expect(
                "non-null function pointer",
            )(
            (*igsd).buffer_ptr as *const ::core::ffi::c_char,
            l,
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        zend_string_addref(zstr as *mut zend_string);
    } else {
        zstr = zend_string_init(
            (*igsd).buffer_ptr as *const ::core::ffi::c_char,
            l,
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        zend_gc_addref(&raw mut (*zstr).gc);
    }
    (*igsd).buffer_ptr = (*igsd).buffer_ptr.offset(l as isize);
    let ref mut fresh1 = *(*igsd).strings.offset((*igsd).strings_count as isize);
    *fresh1 = zstr;
    (*igsd).strings_count = (*igsd).strings_count.wrapping_add(1 as size_t);
    return zstr;
}
#[inline(always)]
unsafe extern "C" fn igbinary_unserialize_zval_fast(
    mut igsd: *mut igbinary_unserialize_data,
    z: *mut zval,
    mut flags: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut t: igbinary_type = igbinary_type_null;
    if (((*igsd).buffer_end.offset_from((*igsd).buffer_ptr) as ::core::ffi::c_long
        as size_t) < 1 as size_t) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return igbinary_unserialize_zval(igsd, z, flags);
    }
    t = *(*igsd).buffer_ptr.offset(0 as ::core::ffi::c_int as isize) as igbinary_type;
    match t as ::core::ffi::c_uint {
        0 => {
            (*igsd).buffer_ptr = (*igsd).buffer_ptr.offset(1);
            (*z).u1.type_info = IS_NULL as uint32_t;
            return 0 as ::core::ffi::c_int;
        }
        4 => {
            (*igsd).buffer_ptr = (*igsd).buffer_ptr.offset(1);
            (*z).u1.type_info = IS_FALSE as uint32_t;
            return 0 as ::core::ffi::c_int;
        }
        5 => {
            (*igsd).buffer_ptr = (*igsd).buffer_ptr.offset(1);
            (*z).u1.type_info = IS_TRUE as uint32_t;
            return 0 as ::core::ffi::c_int;
        }
        6 => {
            if ((((*igsd).buffer_end.offset_from((*igsd).buffer_ptr)
                as ::core::ffi::c_long as size_t) < 2 as size_t) as ::core::ffi::c_int
                as ::core::ffi::c_long != 0) as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                return igbinary_unserialize_zval(igsd, z, flags);
            }
            (*igsd).buffer_ptr = (*igsd).buffer_ptr.offset(1);
            let mut __z: *mut zval = z;
            (*__z).value.lval = igbinary_unserialize8(igsd) as zend_long;
            (*__z).u1.type_info = IS_LONG as uint32_t;
            return 0 as ::core::ffi::c_int;
        }
        8 => {
            if ((((*igsd).buffer_end.offset_from((*igsd).buffer_ptr)
                as ::core::ffi::c_long as size_t) < 3 as size_t) as ::core::ffi::c_int
                as ::core::ffi::c_long != 0) as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                return igbinary_unserialize_zval(igsd, z, flags);
            }
            (*igsd).buffer_ptr = (*igsd).buffer_ptr.offset(1);
            let mut __z_0: *mut zval = z;
            (*__z_0).value.lval = igbinary_unserialize16(igsd) as zend_long;
            (*__z_0).u1.type_info = IS_LONG as uint32_t;
            return 0 as ::core::ffi::c_int;
        }
        7 | 9 | 10 | 11 | 32 | 33 => {
            let mut tmp_long: zend_long = 0;
            (*igsd).buffer_ptr = (*igsd).buffer_ptr.offset(1);
            if (igbinary_unserialize_long(igsd, t, &raw mut tmp_long) != 0)
                as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                return 1 as ::core::ffi::c_int;
            }
            let mut __z_1: *mut zval = z;
            (*__z_1).value.lval = tmp_long;
            (*__z_1).u1.type_info = IS_LONG as uint32_t;
            return 0 as ::core::ffi::c_int;
        }
        12 => {
            let mut tmp_double: ::core::ffi::c_double = 0.;
            (*igsd).buffer_ptr = (*igsd).buffer_ptr.offset(1);
            if (igbinary_unserialize_double(igsd, &raw mut tmp_double) != 0)
                as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                return 1 as ::core::ffi::c_int;
            }
            let mut __z_2: *mut zval = z;
            (*__z_2).value.dval = tmp_double;
            (*__z_2).u1.type_info = IS_DOUBLE as uint32_t;
            return 0 as ::core::ffi::c_int;
        }
        13 => {
            (*igsd).buffer_ptr = (*igsd).buffer_ptr.offset(1);
            let mut __z_3: *mut zval = z;
            let mut __s: *mut zend_string = zend_empty_string as *mut zend_string;
            (*__z_3).value.str_0 = __s as *mut zend_string;
            (*__z_3).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
            return 0 as ::core::ffi::c_int;
        }
        14 | 15 | 16 => {
            let mut tmp_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
            (*igsd).buffer_ptr = (*igsd).buffer_ptr.offset(1);
            tmp_str = igbinary_unserialize_string(igsd, t);
            if tmp_str.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                return 1 as ::core::ffi::c_int;
            }
            let mut __z_4: *mut zval = z;
            let mut __s_0: *mut zend_string = tmp_str;
            (*__z_4).value.str_0 = __s_0 as *mut zend_string;
            (*__z_4).u1.type_info = (if zval_gc_flags((*__s_0).gc.u.type_info)
                & IS_STR_INTERNED as uint32_t != 0
            {
                IS_INTERNED_STRING_EX
            } else {
                IS_STRING_EX
            }) as uint32_t;
            return 0 as ::core::ffi::c_int;
        }
        17 | 18 | 19 | 38 => {
            let mut tmp_str_0: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
            (*igsd).buffer_ptr = (*igsd).buffer_ptr.offset(1);
            tmp_str_0 = igbinary_unserialize_chararray(
                igsd,
                t,
                0 as ::core::ffi::c_int != 0,
            );
            if tmp_str_0.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                return 1 as ::core::ffi::c_int;
            }
            let mut __z_5: *mut zval = z;
            let mut __s_1: *mut zend_string = tmp_str_0;
            (*__z_5).value.str_0 = __s_1 as *mut zend_string;
            (*__z_5).u1.type_info = (if zval_gc_flags((*__s_1).gc.u.type_info)
                & IS_STR_INTERNED as uint32_t != 0
            {
                IS_INTERNED_STRING_EX
            } else {
                IS_STRING_EX
            }) as uint32_t;
            return 0 as ::core::ffi::c_int;
        }
        _ => return igbinary_unserialize_zval(igsd, z, flags),
    };
}
#[inline(always)]
unsafe extern "C" fn igbinary_unserialize_enter_nested(
    mut igsd: *mut igbinary_unserialize_data,
) -> ::core::ffi::c_int {
    if ((*igsd).max_depth > 0 as zend_long && (*igsd).cur_depth >= (*igsd).max_depth)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Maximum depth of %ld exceeded. The depth limit can be changed using the max_depth igbinary_unserialize() option or the igbinary.unserialize_max_depth ini setting\0"
                as *const u8 as *const ::core::ffi::c_char,
            (*igsd).max_depth,
        );
        return 1 as ::core::ffi::c_int;
    }
    (*igsd).cur_depth += 1;
    return 0 as ::core::ffi::c_int;
}
#[inline(always)]
unsafe extern "C" fn igbinary_unserialize_array(
    mut igsd: *mut igbinary_unserialize_data,
    mut t: igbinary_type,
    z: *mut zval,
    mut flags: ::core::ffi::c_int,
    mut create_ref: zend_bool,
) -> ::core::ffi::c_int {
    let mut current_block: u64;
    let mut n: uint32_t = 0;
    let mut i: uint32_t = 0;
    let mut key_type: igbinary_type = igbinary_type_null;
    let mut h: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    if t as ::core::ffi::c_uint
        == igbinary_type_array8 as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if (((*igsd).buffer_end.offset_from((*igsd).buffer_ptr) as ::core::ffi::c_long
            as size_t) < 1 as size_t) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            zend_error(
                E_WARNING,
                b"igbinary_unserialize_array: end-of-data\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return 1 as ::core::ffi::c_int;
        }
        n = igbinary_unserialize8(igsd) as uint32_t;
        if n == 0 as uint32_t {
            if create_ref {
                let mut __z: *mut zval = z;
                (*__z).value.arr = &raw const zend_empty_array as *mut zend_array
                    as *mut zend_array;
                (*__z).u1.type_info = IS_ARRAY as uint32_t;
                let mut ref_0: igbinary_value_ref = igbinary_value_ref {
                    reference: C2RustUnnamed_20 {
                        reference: ::core::ptr::null_mut::<zend_reference>(),
                    },
                    type_0: IG_REF_IS_REFERENCE,
                };
                if flags & WANT_REF != 0 {
                    let mut _ref: *mut zend_reference = (if 0 != 0 {
                        if ::core::mem::size_of::<zend_reference>() as usize
                            <= 8 as usize
                        {
                            _emalloc_8()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 16 as usize
                        {
                            _emalloc_16()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 24 as usize
                        {
                            _emalloc_24()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 32 as usize
                        {
                            _emalloc_32()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 40 as usize
                        {
                            _emalloc_40()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 48 as usize
                        {
                            _emalloc_48()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 56 as usize
                        {
                            _emalloc_56()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 64 as usize
                        {
                            _emalloc_64()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 80 as usize
                        {
                            _emalloc_80()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 96 as usize
                        {
                            _emalloc_96()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 112 as usize
                        {
                            _emalloc_112()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 128 as usize
                        {
                            _emalloc_128()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 160 as usize
                        {
                            _emalloc_160()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 192 as usize
                        {
                            _emalloc_192()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 224 as usize
                        {
                            _emalloc_224()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 256 as usize
                        {
                            _emalloc_256()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 320 as usize
                        {
                            _emalloc_320()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 384 as usize
                        {
                            _emalloc_384()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 448 as usize
                        {
                            _emalloc_448()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 512 as usize
                        {
                            _emalloc_512()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 640 as usize
                        {
                            _emalloc_640()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 768 as usize
                        {
                            _emalloc_768()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 896 as usize
                        {
                            _emalloc_896()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 1024 as usize
                        {
                            _emalloc_1024()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 1280 as usize
                        {
                            _emalloc_1280()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 1536 as usize
                        {
                            _emalloc_1536()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 1792 as usize
                        {
                            _emalloc_1792()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 2048 as usize
                        {
                            _emalloc_2048()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 2560 as usize
                        {
                            _emalloc_2560()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 3072 as usize
                        {
                            _emalloc_3072()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= ZEND_MM_MAX_LARGE_SIZE
                        {
                            _emalloc_large(
                                ::core::mem::size_of::<zend_reference>() as size_t,
                            )
                        } else {
                            _emalloc_huge(
                                ::core::mem::size_of::<zend_reference>() as size_t,
                            )
                        }
                    } else {
                        _emalloc(::core::mem::size_of::<zend_reference>() as size_t)
                    }) as *mut zend_reference;
                    zend_gc_set_refcount(&raw mut (*_ref).gc, 1 as uint32_t);
                    (*_ref).gc.u.type_info = GC_REFERENCE as uint32_t;
                    let mut _z1: *mut zval = &raw mut (*_ref).val;
                    let mut _z2: *const zval = z;
                    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
                    let mut _t: uint32_t = (*_z2).u1.type_info;
                    (*_z1).value.counted = _gc;
                    (*_z1).u1.type_info = _t;
                    (*_ref).sources.ptr = ::core::ptr::null_mut::<_zend_property_info>();
                    (*z).value.ref_0 = _ref;
                    (*z).u1.type_info = IS_REFERENCE_EX as uint32_t;
                    ref_0.reference.reference = (*z).value.ref_0;
                    ref_0.type_0 = IG_REF_IS_REFERENCE;
                } else {
                    ref_0.type_0 = IG_REF_IS_EMPTY_ARRAY;
                }
                if ((igsd_append_ref(igsd, ref_0) == 18446744073709551615 as size_t)
                    as ::core::ffi::c_int != 0 as ::core::ffi::c_int)
                    as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    return 1 as ::core::ffi::c_int;
                }
            } else {
                let mut __z_0: *mut zval = z;
                (*__z_0).value.arr = &raw const zend_empty_array as *mut zend_array
                    as *mut zend_array;
                (*__z_0).u1.type_info = IS_ARRAY as uint32_t;
            }
            return 0 as ::core::ffi::c_int;
        }
    } else if t as ::core::ffi::c_uint
        == igbinary_type_array16 as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if (((*igsd).buffer_end.offset_from((*igsd).buffer_ptr) as ::core::ffi::c_long
            as size_t) < 2 as size_t) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            zend_error(
                E_WARNING,
                b"igbinary_unserialize_array: end-of-data\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return 1 as ::core::ffi::c_int;
        }
        n = igbinary_unserialize16(igsd) as uint32_t;
    } else if t as ::core::ffi::c_uint
        == igbinary_type_array32 as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if (((*igsd).buffer_end.offset_from((*igsd).buffer_ptr) as ::core::ffi::c_long
            as size_t) < 4 as size_t) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            zend_error(
                E_WARNING,
                b"igbinary_unserialize_array: end-of-data\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return 1 as ::core::ffi::c_int;
        }
        n = igbinary_unserialize32(igsd);
    } else {
        zend_error(
            E_WARNING,
            b"igbinary_unserialize_array: unknown type '%02x', position %zu\0"
                as *const u8 as *const ::core::ffi::c_char,
            t as ::core::ffi::c_uint,
            (*igsd).buffer_ptr.offset_from((*igsd).buffer) as ::core::ffi::c_long
                as ::core::ffi::c_uint as size_t,
        );
        return 1 as ::core::ffi::c_int;
    }
    if (((*igsd).buffer_end.offset_from((*igsd).buffer_ptr) as ::core::ffi::c_long
        as size_t) < n as size_t) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        zend_error(
            E_WARNING,
            b"igbinary_unserialize_array: data size %zu smaller that requested array length %zu.\0"
                as *const u8 as *const ::core::ffi::c_char,
            (*igsd).buffer_end.offset_from((*igsd).buffer_ptr) as ::core::ffi::c_long
                as ::core::ffi::c_uint as size_t,
            n as size_t,
        );
        return 1 as ::core::ffi::c_int;
    }
    if create_ref {
        if (igbinary_unserialize_enter_nested(igsd) != 0 as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            return 1 as ::core::ffi::c_int;
        }
    }
    let mut z_deref: *mut zval = z;
    if flags & WANT_REF != 0 {
        if !(zval_get_type(z) as ::core::ffi::c_int == IS_REFERENCE) {
            let mut _ref_0: *mut zend_reference = (if 0 != 0 {
                if ::core::mem::size_of::<zend_reference>() as usize <= 8 as usize {
                    _emalloc_8()
                } else if ::core::mem::size_of::<zend_reference>() as usize
                    <= 16 as usize
                {
                    _emalloc_16()
                } else if ::core::mem::size_of::<zend_reference>() as usize
                    <= 24 as usize
                {
                    _emalloc_24()
                } else if ::core::mem::size_of::<zend_reference>() as usize
                    <= 32 as usize
                {
                    _emalloc_32()
                } else if ::core::mem::size_of::<zend_reference>() as usize
                    <= 40 as usize
                {
                    _emalloc_40()
                } else if ::core::mem::size_of::<zend_reference>() as usize
                    <= 48 as usize
                {
                    _emalloc_48()
                } else if ::core::mem::size_of::<zend_reference>() as usize
                    <= 56 as usize
                {
                    _emalloc_56()
                } else if ::core::mem::size_of::<zend_reference>() as usize
                    <= 64 as usize
                {
                    _emalloc_64()
                } else if ::core::mem::size_of::<zend_reference>() as usize
                    <= 80 as usize
                {
                    _emalloc_80()
                } else if ::core::mem::size_of::<zend_reference>() as usize
                    <= 96 as usize
                {
                    _emalloc_96()
                } else if ::core::mem::size_of::<zend_reference>() as usize
                    <= 112 as usize
                {
                    _emalloc_112()
                } else if ::core::mem::size_of::<zend_reference>() as usize
                    <= 128 as usize
                {
                    _emalloc_128()
                } else if ::core::mem::size_of::<zend_reference>() as usize
                    <= 160 as usize
                {
                    _emalloc_160()
                } else if ::core::mem::size_of::<zend_reference>() as usize
                    <= 192 as usize
                {
                    _emalloc_192()
                } else if ::core::mem::size_of::<zend_reference>() as usize
                    <= 224 as usize
                {
                    _emalloc_224()
                } else if ::core::mem::size_of::<zend_reference>() as usize
                    <= 256 as usize
                {
                    _emalloc_256()
                } else if ::core::mem::size_of::<zend_reference>() as usize
                    <= 320 as usize
                {
                    _emalloc_320()
                } else if ::core::mem::size_of::<zend_reference>() as usize
                    <= 384 as usize
                {
                    _emalloc_384()
                } else if ::core::mem::size_of::<zend_reference>() as usize
                    <= 448 as usize
                {
                    _emalloc_448()
                } else if ::core::mem::size_of::<zend_reference>() as usize
                    <= 512 as usize
                {
                    _emalloc_512()
                } else if ::core::mem::size_of::<zend_reference>() as usize
                    <= 640 as usize
                {
                    _emalloc_640()
                } else if ::core::mem::size_of::<zend_reference>() as usize
                    <= 768 as usize
                {
                    _emalloc_768()
                } else if ::core::mem::size_of::<zend_reference>() as usize
                    <= 896 as usize
                {
                    _emalloc_896()
                } else if ::core::mem::size_of::<zend_reference>() as usize
                    <= 1024 as usize
                {
                    _emalloc_1024()
                } else if ::core::mem::size_of::<zend_reference>() as usize
                    <= 1280 as usize
                {
                    _emalloc_1280()
                } else if ::core::mem::size_of::<zend_reference>() as usize
                    <= 1536 as usize
                {
                    _emalloc_1536()
                } else if ::core::mem::size_of::<zend_reference>() as usize
                    <= 1792 as usize
                {
                    _emalloc_1792()
                } else if ::core::mem::size_of::<zend_reference>() as usize
                    <= 2048 as usize
                {
                    _emalloc_2048()
                } else if ::core::mem::size_of::<zend_reference>() as usize
                    <= 2560 as usize
                {
                    _emalloc_2560()
                } else if ::core::mem::size_of::<zend_reference>() as usize
                    <= 3072 as usize
                {
                    _emalloc_3072()
                } else if ::core::mem::size_of::<zend_reference>() as usize
                    <= ZEND_MM_MAX_LARGE_SIZE
                {
                    _emalloc_large(::core::mem::size_of::<zend_reference>() as size_t)
                } else {
                    _emalloc_huge(::core::mem::size_of::<zend_reference>() as size_t)
                }
            } else {
                _emalloc(::core::mem::size_of::<zend_reference>() as size_t)
            }) as *mut zend_reference;
            zend_gc_set_refcount(&raw mut (*_ref_0).gc, 1 as uint32_t);
            (*_ref_0).gc.u.type_info = GC_REFERENCE as uint32_t;
            let mut _z1_0: *mut zval = &raw mut (*_ref_0).val;
            let mut _z2_0: *const zval = z;
            let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
            let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
            (*_z1_0).value.counted = _gc_0;
            (*_z1_0).u1.type_info = _t_0;
            (*_ref_0).sources.ptr = ::core::ptr::null_mut::<_zend_property_info>();
            (*z).value.ref_0 = _ref_0;
            (*z).u1.type_info = IS_REFERENCE_EX as uint32_t;
            z_deref = &raw mut (*(*z).value.ref_0).val as *mut zval;
        }
    }
    let mut __arr: *mut zend_array = if 0 != 0 {
        if n <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(n) as *mut zend_array
        }
    } else {
        _zend_new_array(n) as *mut zend_array
    };
    let mut __z_1: *mut zval = z_deref;
    (*__z_1).value.arr = __arr as *mut zend_array;
    (*__z_1).u1.type_info = IS_ARRAY_EX as uint32_t;
    h = (*z_deref).value.arr as *mut HashTable;
    if create_ref {
        let mut ref_1: igbinary_value_ref = igbinary_value_ref {
            reference: C2RustUnnamed_20 {
                reference: ::core::ptr::null_mut::<zend_reference>(),
            },
            type_0: IG_REF_IS_REFERENCE,
        };
        if flags & WANT_REF != 0 {
            ref_1.reference.reference = (*z).value.ref_0;
            ref_1.type_0 = IG_REF_IS_REFERENCE;
        } else {
            ref_1.reference.array = (*z_deref).value.arr as *mut zend_array;
            ref_1.type_0 = IG_REF_IS_ARRAY;
        }
        if ((igsd_append_ref(igsd, ref_1) == 18446744073709551615 as size_t)
            as ::core::ffi::c_int != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
        {
            return 1 as ::core::ffi::c_int;
        }
    }
    i = 0 as uint32_t;
    while i < n {
        let mut vp: *mut zval = ::core::ptr::null_mut::<zval>();
        let mut key_index: zend_long = 0 as zend_long;
        let mut key_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        if (((*igsd).buffer_end.offset_from((*igsd).buffer_ptr) as ::core::ffi::c_long
            as size_t) < 1 as size_t) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            zend_error(
                E_WARNING,
                b"igbinary_unserialize_array: end-of-data\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        } else {
            key_type = igbinary_unserialize8(igsd) as igbinary_type;
            match key_type as ::core::ffi::c_uint {
                6 => {
                    if (((*igsd).buffer_end.offset_from((*igsd).buffer_ptr)
                        as ::core::ffi::c_long as size_t) < 1 as size_t)
                        as ::core::ffi::c_int as ::core::ffi::c_long != 0
                    {
                        zend_error(
                            E_WARNING,
                            b"igbinary_unserialize_long: end-of-data\0" as *const u8
                                as *const ::core::ffi::c_char,
                        );
                        current_block = 11665208075061864656;
                    } else {
                        key_index = igbinary_unserialize8(igsd) as zend_long;
                        current_block = 14027225908442187354;
                    }
                }
                8 => {
                    if (((*igsd).buffer_end.offset_from((*igsd).buffer_ptr)
                        as ::core::ffi::c_long as size_t) < 2 as size_t)
                        as ::core::ffi::c_int as ::core::ffi::c_long != 0
                    {
                        zend_error(
                            E_WARNING,
                            b"igbinary_unserialize_long: end-of-data\0" as *const u8
                                as *const ::core::ffi::c_char,
                        );
                        current_block = 11665208075061864656;
                    } else {
                        key_index = igbinary_unserialize16(igsd) as zend_long;
                        current_block = 14027225908442187354;
                    }
                }
                7 | 9 | 10 | 11 | 32 | 33 => {
                    if (igbinary_unserialize_long(igsd, key_type, &raw mut key_index)
                        != 0) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                    {
                        current_block = 11665208075061864656;
                    } else {
                        current_block = 14027225908442187354;
                    }
                }
                14 | 15 | 16 => {
                    key_str = igbinary_unserialize_string(igsd, key_type);
                    if key_str.is_null() as ::core::ffi::c_int as ::core::ffi::c_long
                        != 0
                    {
                        current_block = 11665208075061864656;
                    } else {
                        current_block = 14027225908442187354;
                    }
                }
                17 | 18 | 19 | 38 => {
                    key_str = igbinary_unserialize_chararray(
                        igsd,
                        key_type,
                        1 as ::core::ffi::c_int != 0,
                    );
                    if key_str.is_null() as ::core::ffi::c_int as ::core::ffi::c_long
                        != 0
                    {
                        current_block = 11665208075061864656;
                    } else {
                        current_block = 14027225908442187354;
                    }
                }
                13 => {
                    key_str = zend_empty_string as *mut zend_string;
                    current_block = 14027225908442187354;
                }
                0 => {
                    current_block = 9505035279996566320;
                }
                _ => {
                    zend_error(
                        E_WARNING,
                        b"igbinary_unserialize_array: unknown key type '%02x', position %zu\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        key_type as ::core::ffi::c_uint,
                        (*igsd).buffer_ptr.offset_from((*igsd).buffer)
                            as ::core::ffi::c_long as ::core::ffi::c_uint as size_t,
                    );
                    current_block = 11665208075061864656;
                }
            }
            match current_block {
                11665208075061864656 => {}
                _ => {
                    match current_block {
                        14027225908442187354 => {
                            if !key_str.is_null() {
                                vp = igbinary_zend_hash_add_or_find(h, key_str);
                                zend_string_release(key_str as *mut zend_string);
                            } else {
                                vp = igbinary_zend_hash_index_add_or_find(h, key_index);
                            }
                            if zval_get_type(vp) as ::core::ffi::c_int == IS_INDIRECT {
                                vp = (*vp).value.zv as *mut zval;
                            }
                            if ((*vp).u1.v.type_flags as ::core::ffi::c_int
                                != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                                as ::core::ffi::c_long != 0
                            {
                                if (igsd_defer_dtor(
                                    &raw mut (*igsd).deferred_dtor_tracker,
                                    vp,
                                ) != 0) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                                {
                                    return 1 as ::core::ffi::c_int;
                                }
                                (*vp).u1.type_info = IS_NULL as uint32_t;
                            }
                            if (igbinary_unserialize_zval_fast(
                                igsd,
                                vp,
                                0 as ::core::ffi::c_int,
                            ) != 0) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                            {
                                return 1 as ::core::ffi::c_int;
                            }
                        }
                        _ => {}
                    }
                    i = i.wrapping_add(1);
                    continue;
                }
            }
        }
        return 1 as ::core::ffi::c_int;
    }
    if create_ref {
        (*igsd).cur_depth -= 1;
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn igbinary_unserialize_restore_prop_default(
    mut igsd: *mut igbinary_unserialize_data,
    mut obj: *mut zend_object,
    mut info: *mut zend_property_info,
    mut data: *mut zval,
) {
    let mut default_value: *mut zval = (*(*obj).ce)
        .default_properties_table
        .offset(
            ((*info)
                .offset
                .wrapping_sub(
                    (40 as usize)
                        .wrapping_add(
                            (::core::mem::size_of::<zval>() as usize)
                                .wrapping_mul(0 as usize),
                        ) as uint32_t,
                ) as usize)
                .wrapping_div(::core::mem::size_of::<zval>() as usize) as isize,
        ) as *mut zval;
    igsd_defer_dtor(&raw mut (*igsd).deferred_dtor_tracker, data);
    let mut _z1: *mut zval = data;
    let mut _z2: *const zval = default_value;
    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
    let mut _t: uint32_t = (*_z2).u1.type_info;
    (*_z1).value.counted = _gc;
    (*_z1).u1.type_info = _t;
    if _t & Z_TYPE_FLAGS_MASK as uint32_t != 0 as uint32_t {
        if (zval_gc_flags((*_gc).gc.u.type_info)
            & ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int) as uint32_t == 0
            || zval_gc_type((*_gc).gc.u.type_info) as ::core::ffi::c_int
                == 8 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            zend_gc_addref(&raw mut (*_gc).gc);
        } else {
            zval_copy_ctor_func(_z1 as *mut zval);
        }
    }
    (*data).u2.extra = (*default_value).u2.extra;
}
#[inline]
unsafe extern "C" fn igbinary_unserialize_object_properties(
    mut igsd: *mut igbinary_unserialize_data,
    mut t: igbinary_type,
    z: *mut zval,
    mut ce: *const zend_class_entry,
) -> ::core::ffi::c_int {
    let mut n: uint32_t = 0;
    let mut v: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut z_deref: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut h: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut did_extend: zend_bool = false;
    if t as ::core::ffi::c_uint
        == igbinary_type_array8 as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if (((*igsd).buffer_end.offset_from((*igsd).buffer_ptr) as ::core::ffi::c_long
            as size_t) < 1 as size_t) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            zend_error(
                E_WARNING,
                b"igbinary_unserialize_object_properties: end-of-data\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return 1 as ::core::ffi::c_int;
        }
        n = igbinary_unserialize8(igsd) as uint32_t;
    } else if t as ::core::ffi::c_uint
        == igbinary_type_array16 as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if (((*igsd).buffer_end.offset_from((*igsd).buffer_ptr) as ::core::ffi::c_long
            as size_t) < 2 as size_t) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            zend_error(
                E_WARNING,
                b"igbinary_unserialize_object_properties: end-of-data\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return 1 as ::core::ffi::c_int;
        }
        n = igbinary_unserialize16(igsd) as uint32_t;
    } else if t as ::core::ffi::c_uint
        == igbinary_type_array32 as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if (((*igsd).buffer_end.offset_from((*igsd).buffer_ptr) as ::core::ffi::c_long
            as size_t) < 4 as size_t) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            zend_error(
                E_WARNING,
                b"igbinary_unserialize_object_properties: end-of-data\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return 1 as ::core::ffi::c_int;
        }
        n = igbinary_unserialize32(igsd);
    } else {
        zend_error(
            E_WARNING,
            b"igbinary_unserialize_object_properties: unknown type '%02x', position %zu\0"
                as *const u8 as *const ::core::ffi::c_char,
            t as ::core::ffi::c_uint,
            (*igsd).buffer_ptr.offset_from((*igsd).buffer) as ::core::ffi::c_long
                as ::core::ffi::c_uint as size_t,
        );
        return 1 as ::core::ffi::c_int;
    }
    if (((*igsd).buffer_end.offset_from((*igsd).buffer_ptr) as ::core::ffi::c_long
        as size_t) < n as size_t) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        zend_error(
            E_WARNING,
            b"%s: data size %zu smaller that requested array length %zu.\0" as *const u8
                as *const ::core::ffi::c_char,
            b"igbinary_unserialize_object_properties\0" as *const u8
                as *const ::core::ffi::c_char,
            (*igsd).buffer_end.offset_from((*igsd).buffer_ptr) as ::core::ffi::c_long
                as ::core::ffi::c_uint as size_t,
            n as size_t,
        );
        return 1 as ::core::ffi::c_int;
    }
    z_deref = z;
    if (zval_get_type(z_deref) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        z_deref = &raw mut (*(*z_deref).value.ref_0).val as *mut zval;
    }
    if n == 0 as uint32_t {
        return 0 as ::core::ffi::c_int;
    }
    h = HASH_OF_OBJECT(z_deref);
    did_extend = 0 as ::core::ffi::c_int != 0;
    let mut current_block_153: u64;
    loop {
        n = n.wrapping_sub(1);
        let mut vp: *mut zval = ::core::ptr::null_mut::<zval>();
        let mut key_type: igbinary_type = igbinary_type_null;
        let mut key_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        if (((*igsd).buffer_end.offset_from((*igsd).buffer_ptr) as ::core::ffi::c_long
            as size_t) < 1 as size_t) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            zend_error(
                E_WARNING,
                b"igbinary_unserialize_object_properties: end-of-data\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return 1 as ::core::ffi::c_int;
        }
        key_type = igbinary_unserialize8(igsd) as igbinary_type;
        match key_type as ::core::ffi::c_uint {
            6 | 7 | 8 | 9 | 10 | 11 | 32 | 33 => {
                let mut key_index: zend_long = 0 as zend_long;
                if (igbinary_unserialize_long(igsd, key_type, &raw mut key_index) != 0)
                    as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    return 1 as ::core::ffi::c_int;
                }
                key_str = zend_long_to_str(key_index);
                if key_str.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                    return 1 as ::core::ffi::c_int;
                }
                current_block_153 = 10380409671385728102;
            }
            14 | 15 | 16 => {
                key_str = igbinary_unserialize_string(igsd, key_type);
                if key_str.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                    return 1 as ::core::ffi::c_int;
                }
                current_block_153 = 10380409671385728102;
            }
            17 | 18 | 19 | 38 => {
                key_str = igbinary_unserialize_chararray(
                    igsd,
                    key_type,
                    1 as ::core::ffi::c_int != 0,
                );
                if key_str.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                    return 1 as ::core::ffi::c_int;
                }
                current_block_153 = 10380409671385728102;
            }
            13 => {
                key_str = zend_empty_string as *mut zend_string;
                current_block_153 = 10380409671385728102;
            }
            0 => {
                current_block_153 = 11932355480408055363;
            }
            _ => {
                zend_error(
                    E_WARNING,
                    b"igbinary_unserialize_object_properties: unknown key type '%02x', position %zu\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    key_type as ::core::ffi::c_uint,
                    (*igsd).buffer_ptr.offset_from((*igsd).buffer) as ::core::ffi::c_long
                        as ::core::ffi::c_uint as size_t,
                );
                return 1 as ::core::ffi::c_int;
            }
        }
        match current_block_153 {
            10380409671385728102 => {
                v.u1.type_info = IS_NULL as uint32_t;
                let mut prototype_value: *mut zval = zend_hash_find(
                    h,
                    key_str as *mut zend_string,
                ) as *mut zval;
                if prototype_value.is_null() {
                    let mut fallback_info: *mut zend_property_info = ::core::ptr::null_mut::<
                        zend_property_info,
                    >();
                    let mut unmangled_class: *const ::core::ffi::c_char = ::core::ptr::null::<
                        ::core::ffi::c_char,
                    >();
                    let mut unmangled_prop: *const ::core::ffi::c_char = ::core::ptr::null::<
                        ::core::ffi::c_char,
                    >();
                    let mut unmangled_prop_len: size_t = 0;
                    if (zend_unmangle_property_name_ex(
                        key_str,
                        &raw mut unmangled_class,
                        &raw mut unmangled_prop,
                        &raw mut unmangled_prop_len,
                    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int)
                        as ::core::ffi::c_int as ::core::ffi::c_long != 0
                    {
                        zend_string_release(key_str as *mut zend_string);
                        return 1 as ::core::ffi::c_int;
                    }
                    if unmangled_class.is_null() {
                        fallback_info = zend_hash_find_ptr(
                            &raw const (*ce).properties_info,
                            key_str as *mut zend_string,
                        ) as *mut zend_property_info;
                    } else if strcmp(
                        unmangled_class,
                        b"*\0" as *const u8 as *const ::core::ffi::c_char,
                    ) == 0
                        || strcasecmp(
                            unmangled_class,
                            &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
                        ) == 0
                    {
                        fallback_info = zend_hash_str_find_ptr(
                            &raw const (*ce).properties_info,
                            unmangled_prop,
                            unmangled_prop_len,
                        ) as *mut zend_property_info;
                    }
                    if !fallback_info.is_null() {
                        if (*fallback_info).flags & ZEND_ACC_VIRTUAL as uint32_t != 0 {
                            php_error_docref(
                                ::core::ptr::null::<::core::ffi::c_char>(),
                                E_WARNING,
                                b"Cannot unserialize value for virtual property %s::$%s\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                &raw mut (*(*(*fallback_info).ce).name).val
                                    as *mut ::core::ffi::c_char,
                                unmangled_prop,
                            );
                            zend_string_release(key_str as *mut zend_string);
                            return 1 as ::core::ffi::c_int;
                        }
                        zend_string_release(key_str as *mut zend_string);
                        key_str = zend_string_copy(
                            (*fallback_info).name as *mut zend_string,
                        ) as *mut zend_string;
                        prototype_value = zend_hash_find(h, key_str as *mut zend_string)
                            as *mut zval;
                    }
                }
                let mut info: *mut zend_property_info = ::core::ptr::null_mut::<
                    zend_property_info,
                >();
                if !prototype_value.is_null() {
                    if zval_get_type(prototype_value) as ::core::ffi::c_int
                        == IS_INDIRECT
                    {
                        prototype_value = (*prototype_value).value.zv as *mut zval;
                        info = zend_get_typed_property_info_for_slot(
                            (*z_deref).value.obj as *mut zend_object,
                            prototype_value,
                        );
                        if !info.is_null() {
                            if zval_get_type(prototype_value) as ::core::ffi::c_int
                                == IS_REFERENCE
                            {
                                zend_ref_del_type_source(
                                    &raw mut (*(*prototype_value).value.ref_0).sources,
                                    info,
                                );
                            }
                            if !(*igsd).ref_props.is_null() {
                                zend_hash_index_del(
                                    (*igsd).ref_props,
                                    prototype_value as zend_ulong >> ZEND_MM_ALIGNMENT_LOG2,
                                );
                            }
                        }
                    }
                    if (igsd_defer_dtor(
                        &raw mut (*igsd).deferred_dtor_tracker,
                        prototype_value,
                    ) != 0) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                    {
                        zend_string_release(key_str as *mut zend_string);
                        return 1 as ::core::ffi::c_int;
                    }
                    let mut _z1: *mut zval = prototype_value;
                    let mut _z2: *const zval = &raw mut v;
                    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
                    let mut _t: uint32_t = (*_z2).u1.type_info;
                    (*_z1).value.counted = _gc;
                    (*_z1).u1.type_info = _t;
                    vp = prototype_value;
                } else {
                    if ((*ce).ce_flags
                        & ((1 as ::core::ffi::c_int) << 13 as ::core::ffi::c_int)
                            as uint32_t != 0) as ::core::ffi::c_int
                        as ::core::ffi::c_long != 0
                    {
                        zend_throw_error(
                            ::core::ptr::null_mut::<zend_class_entry>(),
                            b"Cannot create dynamic property %s::$%s in igbinary_unserialize\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
                            zend_get_unmangled_property_name(key_str),
                        );
                        zend_string_release(key_str as *mut zend_string);
                        return 1 as ::core::ffi::c_int;
                    }
                    if ((*ce).ce_flags
                        & ((1 as ::core::ffi::c_int) << 15 as ::core::ffi::c_int)
                            as uint32_t == 0) as ::core::ffi::c_int
                        as ::core::ffi::c_long != 0
                    {
                        php_error_docref(
                            ::core::ptr::null::<::core::ffi::c_char>(),
                            E_DEPRECATED,
                            b"Creation of dynamic property %s::$%s is deprecated\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
                            zend_get_unmangled_property_name(key_str),
                        );
                        if !executor_globals.exception.is_null() as ::core::ffi::c_int
                            as ::core::ffi::c_long != 0
                        {
                            zend_string_release(key_str as *mut zend_string);
                            return 1 as ::core::ffi::c_int;
                        }
                    }
                    if !did_extend {
                        let mut remaining_elements: uint32_t = n
                            .wrapping_add(1 as uint32_t);
                        zend_hash_extend(
                            h,
                            zend_hash_num_elements(h).wrapping_add(remaining_elements),
                            (*h).u.flags & HASH_FLAG_PACKED as uint32_t != 0,
                        );
                        did_extend = 1 as ::core::ffi::c_int != 0;
                    }
                    vp = zend_hash_add_new(h, key_str as *mut zend_string, &raw mut v)
                        as *mut zval;
                }
                zend_string_release(key_str as *mut zend_string);
                if (igbinary_unserialize_zval_fast(igsd, vp, 0 as ::core::ffi::c_int)
                    != 0) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    if !info.is_null() {
                        igbinary_unserialize_restore_prop_default(
                            igsd,
                            (*z_deref).value.obj as *mut zend_object,
                            info,
                            vp,
                        );
                    }
                    return 1 as ::core::ffi::c_int;
                }
                if !info.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                    if !zend_verify_prop_assignable_by_ref(
                        info,
                        vp,
                        1 as ::core::ffi::c_int != 0,
                    ) {
                        igbinary_unserialize_restore_prop_default(
                            igsd,
                            (*z_deref).value.obj as *mut zend_object,
                            info,
                            vp,
                        );
                        return 1 as ::core::ffi::c_int;
                    }
                    if zval_get_type(vp) as ::core::ffi::c_int == IS_REFERENCE {
                        zend_ref_add_type_source(
                            &raw mut (*(*vp).value.ref_0).sources,
                            info,
                        );
                    } else {
                        if (*igsd).ref_props.is_null() {
                            (*igsd).ref_props = (if 0 != 0 {
                                if ::core::mem::size_of::<HashTable>() as usize
                                    <= 8 as usize
                                {
                                    _emalloc_8()
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 16 as usize
                                {
                                    _emalloc_16()
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 24 as usize
                                {
                                    _emalloc_24()
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 32 as usize
                                {
                                    _emalloc_32()
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 40 as usize
                                {
                                    _emalloc_40()
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 48 as usize
                                {
                                    _emalloc_48()
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 56 as usize
                                {
                                    _emalloc_56()
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 64 as usize
                                {
                                    _emalloc_64()
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 80 as usize
                                {
                                    _emalloc_80()
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 96 as usize
                                {
                                    _emalloc_96()
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 112 as usize
                                {
                                    _emalloc_112()
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 128 as usize
                                {
                                    _emalloc_128()
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 160 as usize
                                {
                                    _emalloc_160()
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 192 as usize
                                {
                                    _emalloc_192()
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 224 as usize
                                {
                                    _emalloc_224()
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 256 as usize
                                {
                                    _emalloc_256()
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 320 as usize
                                {
                                    _emalloc_320()
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 384 as usize
                                {
                                    _emalloc_384()
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 448 as usize
                                {
                                    _emalloc_448()
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 512 as usize
                                {
                                    _emalloc_512()
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 640 as usize
                                {
                                    _emalloc_640()
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 768 as usize
                                {
                                    _emalloc_768()
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 896 as usize
                                {
                                    _emalloc_896()
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 1024 as usize
                                {
                                    _emalloc_1024()
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 1280 as usize
                                {
                                    _emalloc_1280()
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 1536 as usize
                                {
                                    _emalloc_1536()
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 1792 as usize
                                {
                                    _emalloc_1792()
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 2048 as usize
                                {
                                    _emalloc_2048()
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 2560 as usize
                                {
                                    _emalloc_2560()
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= 3072 as usize
                                {
                                    _emalloc_3072()
                                } else if ::core::mem::size_of::<HashTable>() as usize
                                    <= ZEND_MM_MAX_LARGE_SIZE
                                {
                                    _emalloc_large(
                                        ::core::mem::size_of::<HashTable>() as size_t,
                                    )
                                } else {
                                    _emalloc_huge(::core::mem::size_of::<HashTable>() as size_t)
                                }
                            } else {
                                _emalloc(::core::mem::size_of::<HashTable>() as size_t)
                            }) as *mut HashTable;
                            _zend_hash_init(
                                (*igsd).ref_props,
                                8 as uint32_t,
                                None,
                                0 as ::core::ffi::c_int != 0,
                            );
                        }
                        zend_hash_index_update_ptr(
                            (*igsd).ref_props,
                            vp as zend_ulong >> ZEND_MM_ALIGNMENT_LOG2,
                            info as *mut ::core::ffi::c_void,
                        );
                    }
                }
            }
            _ => {}
        }
        if !(n > 0 as uint32_t) {
            break;
        }
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn igbinary_unserialize_object_ser(
    mut igsd: *mut igbinary_unserialize_data,
    mut t: igbinary_type,
    z: *mut zval,
    mut ce: *mut zend_class_entry,
) -> ::core::ffi::c_int {
    let mut n: size_t = 0;
    let mut ret: ::core::ffi::c_int = 0;
    let mut var_hash: php_unserialize_data_t = ::core::ptr::null_mut::<
        php_unserialize_data,
    >();
    if ((*ce).ce_flags
        & ((1 as ::core::ffi::c_int) << 29 as ::core::ffi::c_int
            | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint32_t != 0)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        zend_throw_exception_ex(
            ::core::ptr::null_mut::<zend_class_entry>(),
            0 as zend_long,
            b"Unserialization of '%s' is not allowed\0" as *const u8
                as *const ::core::ffi::c_char,
            &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
        );
        return 1 as ::core::ffi::c_int;
    }
    if t as ::core::ffi::c_uint
        == igbinary_type_object_ser8 as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if (((*igsd).buffer_end.offset_from((*igsd).buffer_ptr) as ::core::ffi::c_long
            as size_t) < 1 as size_t) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            zend_error(
                E_WARNING,
                b"igbinary_unserialize_object_ser: end-of-data\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return 1 as ::core::ffi::c_int;
        }
        n = igbinary_unserialize8(igsd) as size_t;
    } else if t as ::core::ffi::c_uint
        == igbinary_type_object_ser16 as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if (((*igsd).buffer_end.offset_from((*igsd).buffer_ptr) as ::core::ffi::c_long
            as size_t) < 2 as size_t) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            zend_error(
                E_WARNING,
                b"igbinary_unserialize_object_ser: end-of-data\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return 1 as ::core::ffi::c_int;
        }
        n = igbinary_unserialize16(igsd) as size_t;
    } else if t as ::core::ffi::c_uint
        == igbinary_type_object_ser32 as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if (((*igsd).buffer_end.offset_from((*igsd).buffer_ptr) as ::core::ffi::c_long
            as size_t) < 4 as size_t) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            zend_error(
                E_WARNING,
                b"igbinary_unserialize_object_ser: end-of-data\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return 1 as ::core::ffi::c_int;
        }
        n = igbinary_unserialize32(igsd) as size_t;
    } else {
        zend_error(
            E_WARNING,
            b"igbinary_unserialize_object_ser: unknown type '%02x', position %zu\0"
                as *const u8 as *const ::core::ffi::c_char,
            t as ::core::ffi::c_uint,
            (*igsd).buffer_ptr.offset_from((*igsd).buffer) as ::core::ffi::c_long
                as ::core::ffi::c_uint as size_t,
        );
        return 1 as ::core::ffi::c_int;
    }
    if (((*igsd).buffer_end.offset_from((*igsd).buffer_ptr) as ::core::ffi::c_long
        as size_t) < n) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        zend_error(
            E_WARNING,
            b"igbinary_unserialize_object_ser: end-of-data\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return 1 as ::core::ffi::c_int;
    }
    if (*ce).unserialize.is_none() {
        zend_error(
            E_WARNING,
            b"Class %s has no unserializer\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
        );
        if ce != php_ce_incomplete_class {
            return 1 as ::core::ffi::c_int;
        }
        if (object_init_ex(z, ce) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            return 1 as ::core::ffi::c_int;
        }
        (*igsd).buffer_ptr = (*igsd).buffer_ptr.offset(n as isize);
        return 0 as ::core::ffi::c_int;
    }
    var_hash = php_var_unserialize_init();
    ret = (*ce)
        .unserialize
        .expect(
            "non-null function pointer",
        )(
        z as *mut zval,
        ce as *mut zend_class_entry,
        (*igsd).buffer_ptr as *const ::core::ffi::c_uchar,
        n,
        &raw mut var_hash as *mut zend_unserialize_data,
    );
    php_var_unserialize_destroy(var_hash);
    if ret != SUCCESS as ::core::ffi::c_int || !executor_globals.exception.is_null() {
        return 1 as ::core::ffi::c_int;
    }
    (*igsd).buffer_ptr = (*igsd).buffer_ptr.offset(n as isize);
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn igbinary_unserialize_object_enum_case(
    mut igsd: *mut igbinary_unserialize_data,
    z: *mut zval,
    mut ce: *mut zend_class_entry,
) -> ::core::ffi::c_int {
    if ((*ce).ce_flags
        & ((1 as ::core::ffi::c_int) << 28 as ::core::ffi::c_int) as uint32_t == 0)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        zend_error(
            E_WARNING,
            b"igbinary_unserialize_object_enum_case: Class '%s' is not an enum\0"
                as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
        );
        return 1 as ::core::ffi::c_int;
    }
    if (((*igsd).buffer_end.offset_from((*igsd).buffer_ptr) as ::core::ffi::c_long
        as size_t) < 1 as size_t) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        zend_error(
            E_WARNING,
            b"igbinary_unserialize_object_enum_case: end-of-data\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return 1 as ::core::ffi::c_int;
    }
    let mut t: igbinary_type = igbinary_unserialize8(igsd) as igbinary_type;
    let mut case_name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    match t as ::core::ffi::c_uint {
        17 | 18 | 19 | 38 => {
            case_name = igbinary_unserialize_chararray(
                igsd,
                t,
                1 as ::core::ffi::c_int != 0,
            );
        }
        _ => {
            case_name = igbinary_unserialize_string(igsd, t);
        }
    }
    if case_name.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return 1 as ::core::ffi::c_int;
    }
    let mut zv: *mut zval = zend_hash_find(
        zend_class_constants_table(ce),
        case_name as *mut zend_string,
    ) as *mut zval;
    if zv.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_error(
            E_WARNING,
            b"igbinary_unserialize_object_enum_case: Undefined constant %s::%s\0"
                as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
            &raw mut (*case_name).val as *mut ::core::ffi::c_char,
        );
        zend_string_release(case_name as *mut zend_string);
        return 1 as ::core::ffi::c_int;
    }
    let mut c: *mut zend_class_constant = (*zv).value.ptr as *mut zend_class_constant;
    if ((*c).value.u2.constant_flags
        & ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t == 0)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        zend_error(
            E_WARNING,
            b"igbinary_unserialize_object_enum_case: %s::%s is not an enum case\0"
                as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
            &raw mut (*case_name).val as *mut ::core::ffi::c_char,
        );
        zend_string_release(case_name as *mut zend_string);
        return 1 as ::core::ffi::c_int;
    }
    zend_string_release(case_name as *mut zend_string);
    let mut value: *mut zval = &raw mut (*c).value;
    if zval_get_type(value) as ::core::ffi::c_int == IS_CONSTANT_AST {
        zval_update_constant_ex(value, (*c).ce);
        if !executor_globals.exception.is_null() as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
        {
            return 1 as ::core::ffi::c_int;
        }
    }
    let mut _z1: *mut zval = z;
    let mut _z2: *const zval = value;
    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
    let mut _t: uint32_t = (*_z2).u1.type_info;
    (*_z1).value.counted = _gc;
    (*_z1).u1.type_info = _t;
    if _t & Z_TYPE_FLAGS_MASK as uint32_t != 0 as uint32_t {
        zend_gc_addref(&raw mut (*_gc).gc);
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn igbinary_unserialize_allowed_class(
    mut igsd: *mut igbinary_unserialize_data,
    mut class_name: *mut zend_string,
) -> bool {
    let mut lcname: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut allowed: bool = false;
    if zend_hash_num_elements((*igsd).allowed_classes) == 0 as uint32_t {
        return false_0 != 0;
    }
    lcname = zend_string_tolower(class_name);
    allowed = zend_hash_exists((*igsd).allowed_classes, lcname as *mut zend_string);
    zend_string_release(lcname as *mut zend_string);
    return allowed;
}
unsafe extern "C" fn igbinary_unserialize_invalid_class_name(
    mut igsd: *mut igbinary_unserialize_data,
    mut class_name: *mut zend_string,
) -> ::core::ffi::c_int {
    zend_error(
        E_WARNING,
        b"igbinary_unserialize_object: invalid class name, position %zu\0" as *const u8
            as *const ::core::ffi::c_char,
        (*igsd).buffer_ptr.offset_from((*igsd).buffer) as ::core::ffi::c_long
            as ::core::ffi::c_uint as size_t,
    );
    zend_string_release(class_name as *mut zend_string);
    return 1 as ::core::ffi::c_int;
}
#[inline(always)]
unsafe extern "C" fn igbinary_unserialize_object(
    mut igsd: *mut igbinary_unserialize_data,
    mut t: igbinary_type,
    mut z: *mut zval,
    mut flags: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut ce: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
    let mut ref_n: size_t = 0;
    let mut class_name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut r: ::core::ffi::c_int = 0;
    let mut incomplete_class: bool = false_0 != 0;
    let mut is_from_serialized_data: bool = false_0 != 0;
    if t as ::core::ffi::c_uint
        == igbinary_type_object8 as ::core::ffi::c_int as ::core::ffi::c_uint
        || t as ::core::ffi::c_uint
            == igbinary_type_object16 as ::core::ffi::c_int as ::core::ffi::c_uint
        || t as ::core::ffi::c_uint
            == igbinary_type_object32 as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        class_name = igbinary_unserialize_chararray(
            igsd,
            t,
            1 as ::core::ffi::c_int != 0,
        );
    } else if t as ::core::ffi::c_uint
        == igbinary_type_object_id8 as ::core::ffi::c_int as ::core::ffi::c_uint
        || t as ::core::ffi::c_uint
            == igbinary_type_object_id16 as ::core::ffi::c_int as ::core::ffi::c_uint
        || t as ::core::ffi::c_uint
            == igbinary_type_object_id32 as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        class_name = igbinary_unserialize_string(igsd, t);
    } else {
        zend_error(
            E_WARNING,
            b"igbinary_unserialize_object: unknown object type '%02x', position %zu\0"
                as *const u8 as *const ::core::ffi::c_char,
            t as ::core::ffi::c_uint,
            (*igsd).buffer_ptr.offset_from((*igsd).buffer) as ::core::ffi::c_long
                as ::core::ffi::c_uint as size_t,
        );
        return 1 as ::core::ffi::c_int;
    }
    if class_name.is_null() {
        return 1 as ::core::ffi::c_int;
    }
    if ((*class_name).len == 0 as size_t
        || *(&raw mut (*class_name).val as *mut ::core::ffi::c_char)
            .offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == '\0' as i32
        || *(&raw mut (*class_name).val as *mut ::core::ffi::c_char)
            .offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == '\\' as i32) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return igbinary_unserialize_invalid_class_name(igsd, class_name);
    }
    let mut user_func: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut retval: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut args: [zval; 1] = [_zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    }; 1];
    let mut user_func_name: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    if !(*igsd).allowed_classes.is_null() as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
        && ((((*igsd).buffer_end.offset_from((*igsd).buffer_ptr) as ::core::ffi::c_long
            as size_t) < 1 as size_t) as ::core::ffi::c_int as ::core::ffi::c_long != 0
            || *(*igsd).buffer_ptr.offset(0 as ::core::ffi::c_int as isize)
                as ::core::ffi::c_int != igbinary_type_enum_case as ::core::ffi::c_int)
        && !igbinary_unserialize_allowed_class(igsd, class_name)
    {
        if !zend_is_valid_class_name(class_name) as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
        {
            return igbinary_unserialize_invalid_class_name(igsd, class_name);
        }
        incomplete_class = 1 as ::core::ffi::c_int != 0;
        ce = php_ce_incomplete_class;
    } else {
        basic_globals.serialize_lock = basic_globals.serialize_lock.wrapping_add(1);
        ce = zend_lookup_class(class_name);
        basic_globals.serialize_lock = basic_globals.serialize_lock.wrapping_sub(1);
        if !(!ce.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0) {
            if !executor_globals.exception.is_null() as ::core::ffi::c_int
                as ::core::ffi::c_long != 0
            {
                zend_string_release(class_name as *mut zend_string);
                return 1 as ::core::ffi::c_int;
            }
            if !zend_is_valid_class_name(class_name) as ::core::ffi::c_int
                as ::core::ffi::c_long != 0
            {
                return igbinary_unserialize_invalid_class_name(igsd, class_name);
            }
            user_func_name = core_globals.unserialize_callback_func;
            if user_func_name.is_null()
                || *user_func_name.offset(0 as ::core::ffi::c_int as isize)
                    as ::core::ffi::c_int == '\0' as i32
            {
                incomplete_class = 1 as ::core::ffi::c_int != 0;
                ce = php_ce_incomplete_class;
            } else {
                let mut _s: *const ::core::ffi::c_char = user_func_name;
                let mut __z: *mut zval = &raw mut user_func;
                let mut __s: *mut zend_string = zend_string_init(
                    _s,
                    strlen(_s),
                    0 as ::core::ffi::c_int != 0,
                ) as *mut zend_string;
                (*__z).value.str_0 = __s as *mut zend_string;
                (*__z).u1.type_info = IS_STRING_EX as uint32_t;
                let mut __z_0: *mut zval = (&raw mut args as *mut zval)
                    .offset(0 as ::core::ffi::c_int as isize) as *mut zval;
                let mut __s_0: *mut zend_string = class_name;
                (*__z_0).value.str_0 = __s_0 as *mut zend_string;
                (*__z_0).u1.type_info = (if zval_gc_flags((*__s_0).gc.u.type_info)
                    & IS_STR_INTERNED as uint32_t != 0
                {
                    IS_INTERNED_STRING_EX
                } else {
                    IS_STRING_EX
                }) as uint32_t;
                basic_globals.serialize_lock = basic_globals
                    .serialize_lock
                    .wrapping_add(1);
                r = _call_user_function_impl(
                    ::core::ptr::null_mut::<zval>(),
                    &raw mut user_func,
                    &raw mut retval,
                    1 as uint32_t,
                    &raw mut args as *mut zval,
                    ::core::ptr::null_mut::<HashTable>(),
                ) as ::core::ffi::c_int;
                basic_globals.serialize_lock = basic_globals
                    .serialize_lock
                    .wrapping_sub(1);
                if r != SUCCESS as ::core::ffi::c_int {
                    php_error_docref(
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        E_WARNING,
                        b"defined (%s) but not found\0" as *const u8
                            as *const ::core::ffi::c_char,
                        &raw mut (*user_func.value.str_0).val as *mut ::core::ffi::c_char,
                    );
                    incomplete_class = 1 as ::core::ffi::c_int != 0;
                    ce = php_ce_incomplete_class;
                    zval_ptr_dtor_nogc(&raw mut user_func);
                } else {
                    zval_ptr_dtor(&raw mut retval);
                    if !executor_globals.exception.is_null() {
                        zend_string_release_ex(
                            class_name as *mut zend_string,
                            0 as ::core::ffi::c_int != 0,
                        );
                        zval_ptr_dtor_str(&raw mut user_func);
                        return 1 as ::core::ffi::c_int;
                    }
                    basic_globals.serialize_lock = basic_globals
                        .serialize_lock
                        .wrapping_add(1);
                    ce = zend_lookup_class(class_name);
                    basic_globals.serialize_lock = basic_globals
                        .serialize_lock
                        .wrapping_sub(1);
                    if ce.is_null() {
                        php_error_docref(
                            ::core::ptr::null::<::core::ffi::c_char>(),
                            E_WARNING,
                            b"Function %s() hasn't defined the class it was called for\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            &raw mut (*user_func.value.str_0).val
                                as *mut ::core::ffi::c_char,
                        );
                        incomplete_class = true_0 != 0;
                        ce = php_ce_incomplete_class;
                    }
                    zval_ptr_dtor_str(&raw mut user_func);
                }
            }
        }
    }
    if ((*ce).ce_flags
        & ((1 as ::core::ffi::c_int) << 29 as ::core::ffi::c_int
            | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint32_t != 0)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        zend_throw_exception_ex(
            ::core::ptr::null_mut::<zend_class_entry>(),
            0 as zend_long,
            b"Unserialization of '%s' is not allowed\0" as *const u8
                as *const ::core::ffi::c_char,
            &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
        );
        zend_string_release(class_name as *mut zend_string);
        return 1 as ::core::ffi::c_int;
    }
    if (((*igsd).buffer_end.offset_from((*igsd).buffer_ptr) as ::core::ffi::c_long
        as size_t) < 1 as size_t) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        zend_error(
            E_WARNING,
            b"igbinary_unserialize_object: end-of-data\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        zend_string_release(class_name as *mut zend_string);
        return 1 as ::core::ffi::c_int;
    }
    let mut ref_0: igbinary_value_ref = igbinary_value_ref {
        reference: C2RustUnnamed_20 {
            reference: ::core::ptr::null_mut::<zend_reference>(),
        },
        type_0: IG_REF_IS_REFERENCE,
    };
    ref_n = igsd_append_ref(igsd, ref_0);
    if (ref_n == 18446744073709551615 as size_t) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        zend_string_release(class_name as *mut zend_string);
        return 1 as ::core::ffi::c_int;
    }
    t = igbinary_unserialize8(igsd) as igbinary_type;
    let mut ref_4: *mut igbinary_value_ref = ::core::ptr::null_mut::<
        igbinary_value_ref,
    >();
    match t as ::core::ffi::c_uint {
        20 | 21 | 22 => {
            if ((*ce).serialize.is_some() && (*ce).__unserialize.is_null())
                as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                zend_error(
                    E_WARNING,
                    b"Erroneous data format for unserializing '%s'\0" as *const u8
                        as *const ::core::ffi::c_char,
                    &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
                );
                r = 1 as ::core::ffi::c_int;
            } else if (igbinary_unserialize_enter_nested(igsd) != 0)
                as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                r = 1 as ::core::ffi::c_int;
            } else if (object_init_ex(z, ce) as ::core::ffi::c_int
                != SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
                as ::core::ffi::c_long != 0
            {
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_NOTICE,
                    b"igbinary unable to create object for class entry\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                r = 1 as ::core::ffi::c_int;
            } else {
                if incomplete_class {
                    php_store_class_name(z, class_name);
                } else if !(*ce).__unserialize.is_null() {
                    let mut ref_1: *mut igbinary_value_ref = (*igsd)
                        .references
                        .offset(ref_n as isize) as *mut igbinary_value_ref;
                    if flags & WANT_REF != 0 as ::core::ffi::c_int {
                        let mut __zv: *mut zval = z;
                        if !(zval_get_type(__zv) as ::core::ffi::c_int == IS_REFERENCE) {
                            let mut _ref: *mut zend_reference = (if 0 != 0 {
                                if ::core::mem::size_of::<zend_reference>() as usize
                                    <= 8 as usize
                                {
                                    _emalloc_8()
                                } else if ::core::mem::size_of::<zend_reference>() as usize
                                    <= 16 as usize
                                {
                                    _emalloc_16()
                                } else if ::core::mem::size_of::<zend_reference>() as usize
                                    <= 24 as usize
                                {
                                    _emalloc_24()
                                } else if ::core::mem::size_of::<zend_reference>() as usize
                                    <= 32 as usize
                                {
                                    _emalloc_32()
                                } else if ::core::mem::size_of::<zend_reference>() as usize
                                    <= 40 as usize
                                {
                                    _emalloc_40()
                                } else if ::core::mem::size_of::<zend_reference>() as usize
                                    <= 48 as usize
                                {
                                    _emalloc_48()
                                } else if ::core::mem::size_of::<zend_reference>() as usize
                                    <= 56 as usize
                                {
                                    _emalloc_56()
                                } else if ::core::mem::size_of::<zend_reference>() as usize
                                    <= 64 as usize
                                {
                                    _emalloc_64()
                                } else if ::core::mem::size_of::<zend_reference>() as usize
                                    <= 80 as usize
                                {
                                    _emalloc_80()
                                } else if ::core::mem::size_of::<zend_reference>() as usize
                                    <= 96 as usize
                                {
                                    _emalloc_96()
                                } else if ::core::mem::size_of::<zend_reference>() as usize
                                    <= 112 as usize
                                {
                                    _emalloc_112()
                                } else if ::core::mem::size_of::<zend_reference>() as usize
                                    <= 128 as usize
                                {
                                    _emalloc_128()
                                } else if ::core::mem::size_of::<zend_reference>() as usize
                                    <= 160 as usize
                                {
                                    _emalloc_160()
                                } else if ::core::mem::size_of::<zend_reference>() as usize
                                    <= 192 as usize
                                {
                                    _emalloc_192()
                                } else if ::core::mem::size_of::<zend_reference>() as usize
                                    <= 224 as usize
                                {
                                    _emalloc_224()
                                } else if ::core::mem::size_of::<zend_reference>() as usize
                                    <= 256 as usize
                                {
                                    _emalloc_256()
                                } else if ::core::mem::size_of::<zend_reference>() as usize
                                    <= 320 as usize
                                {
                                    _emalloc_320()
                                } else if ::core::mem::size_of::<zend_reference>() as usize
                                    <= 384 as usize
                                {
                                    _emalloc_384()
                                } else if ::core::mem::size_of::<zend_reference>() as usize
                                    <= 448 as usize
                                {
                                    _emalloc_448()
                                } else if ::core::mem::size_of::<zend_reference>() as usize
                                    <= 512 as usize
                                {
                                    _emalloc_512()
                                } else if ::core::mem::size_of::<zend_reference>() as usize
                                    <= 640 as usize
                                {
                                    _emalloc_640()
                                } else if ::core::mem::size_of::<zend_reference>() as usize
                                    <= 768 as usize
                                {
                                    _emalloc_768()
                                } else if ::core::mem::size_of::<zend_reference>() as usize
                                    <= 896 as usize
                                {
                                    _emalloc_896()
                                } else if ::core::mem::size_of::<zend_reference>() as usize
                                    <= 1024 as usize
                                {
                                    _emalloc_1024()
                                } else if ::core::mem::size_of::<zend_reference>() as usize
                                    <= 1280 as usize
                                {
                                    _emalloc_1280()
                                } else if ::core::mem::size_of::<zend_reference>() as usize
                                    <= 1536 as usize
                                {
                                    _emalloc_1536()
                                } else if ::core::mem::size_of::<zend_reference>() as usize
                                    <= 1792 as usize
                                {
                                    _emalloc_1792()
                                } else if ::core::mem::size_of::<zend_reference>() as usize
                                    <= 2048 as usize
                                {
                                    _emalloc_2048()
                                } else if ::core::mem::size_of::<zend_reference>() as usize
                                    <= 2560 as usize
                                {
                                    _emalloc_2560()
                                } else if ::core::mem::size_of::<zend_reference>() as usize
                                    <= 3072 as usize
                                {
                                    _emalloc_3072()
                                } else if ::core::mem::size_of::<zend_reference>() as usize
                                    <= ZEND_MM_MAX_LARGE_SIZE
                                {
                                    _emalloc_large(
                                        ::core::mem::size_of::<zend_reference>() as size_t,
                                    )
                                } else {
                                    _emalloc_huge(
                                        ::core::mem::size_of::<zend_reference>() as size_t,
                                    )
                                }
                            } else {
                                _emalloc(::core::mem::size_of::<zend_reference>() as size_t)
                            }) as *mut zend_reference;
                            zend_gc_set_refcount(&raw mut (*_ref).gc, 1 as uint32_t);
                            (*_ref).gc.u.type_info = GC_REFERENCE as uint32_t;
                            let mut _z1: *mut zval = &raw mut (*_ref).val;
                            let mut _z2: *const zval = __zv;
                            let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
                            let mut _t: uint32_t = (*_z2).u1.type_info;
                            (*_z1).value.counted = _gc;
                            (*_z1).u1.type_info = _t;
                            (*_ref).sources.ptr = ::core::ptr::null_mut::<
                                _zend_property_info,
                            >();
                            (*__zv).value.ref_0 = _ref;
                            (*__zv).u1.type_info = IS_REFERENCE_EX as uint32_t;
                        }
                        (*ref_1).reference.reference = (*z).value.ref_0;
                        (*ref_1).type_0 = IG_REF_IS_REFERENCE;
                    } else {
                        (*ref_1).reference.object = (*z).value.obj as *mut zend_object;
                        (*ref_1).type_0 = IG_REF_IS_OBJECT;
                    }
                    let mut param: zval = _zval_struct {
                        value: _zend_value { lval: 0 },
                        u1: C2RustUnnamed_0 { type_info: 0 },
                        u2: C2RustUnnamed { next: 0 },
                    };
                    zend_string_release(class_name as *mut zend_string);
                    param.u1.type_info = IS_UNDEF as uint32_t;
                    r = igbinary_unserialize_array(
                        igsd,
                        t,
                        &raw mut param,
                        0 as ::core::ffi::c_int,
                        false_0 != 0,
                    );
                    if (zval_get_type(z) as ::core::ffi::c_int
                        == 10 as ::core::ffi::c_int) as ::core::ffi::c_int
                        as ::core::ffi::c_long != 0
                    {
                        z = &raw mut (*(*z).value.ref_0).val as *mut zval;
                    }
                    if (r != 0) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                        (*(*z).value.obj).gc.u.type_info
                            |= (((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
                                << GC_FLAGS_SHIFT) as uint32_t;
                        igsd_defer_dtor(
                            &raw mut (*igsd).deferred_dtor_tracker,
                            &raw mut param,
                        );
                        return 1 as ::core::ffi::c_int;
                    }
                    igsd_defer_unserialize(
                        igsd,
                        (*z).value.obj as *mut zend_object,
                        param,
                    );
                    (*igsd).cur_depth -= 1;
                    return 0 as ::core::ffi::c_int;
                }
                let mut ref_2: *mut igbinary_value_ref = (*igsd)
                    .references
                    .offset(ref_n as isize) as *mut igbinary_value_ref;
                if flags & WANT_REF != 0 as ::core::ffi::c_int {
                    let mut __zv_0: *mut zval = z;
                    if !(zval_get_type(__zv_0) as ::core::ffi::c_int == IS_REFERENCE) {
                        let mut _ref_0: *mut zend_reference = (if 0 != 0 {
                            if ::core::mem::size_of::<zend_reference>() as usize
                                <= 8 as usize
                            {
                                _emalloc_8()
                            } else if ::core::mem::size_of::<zend_reference>() as usize
                                <= 16 as usize
                            {
                                _emalloc_16()
                            } else if ::core::mem::size_of::<zend_reference>() as usize
                                <= 24 as usize
                            {
                                _emalloc_24()
                            } else if ::core::mem::size_of::<zend_reference>() as usize
                                <= 32 as usize
                            {
                                _emalloc_32()
                            } else if ::core::mem::size_of::<zend_reference>() as usize
                                <= 40 as usize
                            {
                                _emalloc_40()
                            } else if ::core::mem::size_of::<zend_reference>() as usize
                                <= 48 as usize
                            {
                                _emalloc_48()
                            } else if ::core::mem::size_of::<zend_reference>() as usize
                                <= 56 as usize
                            {
                                _emalloc_56()
                            } else if ::core::mem::size_of::<zend_reference>() as usize
                                <= 64 as usize
                            {
                                _emalloc_64()
                            } else if ::core::mem::size_of::<zend_reference>() as usize
                                <= 80 as usize
                            {
                                _emalloc_80()
                            } else if ::core::mem::size_of::<zend_reference>() as usize
                                <= 96 as usize
                            {
                                _emalloc_96()
                            } else if ::core::mem::size_of::<zend_reference>() as usize
                                <= 112 as usize
                            {
                                _emalloc_112()
                            } else if ::core::mem::size_of::<zend_reference>() as usize
                                <= 128 as usize
                            {
                                _emalloc_128()
                            } else if ::core::mem::size_of::<zend_reference>() as usize
                                <= 160 as usize
                            {
                                _emalloc_160()
                            } else if ::core::mem::size_of::<zend_reference>() as usize
                                <= 192 as usize
                            {
                                _emalloc_192()
                            } else if ::core::mem::size_of::<zend_reference>() as usize
                                <= 224 as usize
                            {
                                _emalloc_224()
                            } else if ::core::mem::size_of::<zend_reference>() as usize
                                <= 256 as usize
                            {
                                _emalloc_256()
                            } else if ::core::mem::size_of::<zend_reference>() as usize
                                <= 320 as usize
                            {
                                _emalloc_320()
                            } else if ::core::mem::size_of::<zend_reference>() as usize
                                <= 384 as usize
                            {
                                _emalloc_384()
                            } else if ::core::mem::size_of::<zend_reference>() as usize
                                <= 448 as usize
                            {
                                _emalloc_448()
                            } else if ::core::mem::size_of::<zend_reference>() as usize
                                <= 512 as usize
                            {
                                _emalloc_512()
                            } else if ::core::mem::size_of::<zend_reference>() as usize
                                <= 640 as usize
                            {
                                _emalloc_640()
                            } else if ::core::mem::size_of::<zend_reference>() as usize
                                <= 768 as usize
                            {
                                _emalloc_768()
                            } else if ::core::mem::size_of::<zend_reference>() as usize
                                <= 896 as usize
                            {
                                _emalloc_896()
                            } else if ::core::mem::size_of::<zend_reference>() as usize
                                <= 1024 as usize
                            {
                                _emalloc_1024()
                            } else if ::core::mem::size_of::<zend_reference>() as usize
                                <= 1280 as usize
                            {
                                _emalloc_1280()
                            } else if ::core::mem::size_of::<zend_reference>() as usize
                                <= 1536 as usize
                            {
                                _emalloc_1536()
                            } else if ::core::mem::size_of::<zend_reference>() as usize
                                <= 1792 as usize
                            {
                                _emalloc_1792()
                            } else if ::core::mem::size_of::<zend_reference>() as usize
                                <= 2048 as usize
                            {
                                _emalloc_2048()
                            } else if ::core::mem::size_of::<zend_reference>() as usize
                                <= 2560 as usize
                            {
                                _emalloc_2560()
                            } else if ::core::mem::size_of::<zend_reference>() as usize
                                <= 3072 as usize
                            {
                                _emalloc_3072()
                            } else if ::core::mem::size_of::<zend_reference>() as usize
                                <= ZEND_MM_MAX_LARGE_SIZE
                            {
                                _emalloc_large(
                                    ::core::mem::size_of::<zend_reference>() as size_t,
                                )
                            } else {
                                _emalloc_huge(
                                    ::core::mem::size_of::<zend_reference>() as size_t,
                                )
                            }
                        } else {
                            _emalloc(::core::mem::size_of::<zend_reference>() as size_t)
                        }) as *mut zend_reference;
                        zend_gc_set_refcount(&raw mut (*_ref_0).gc, 1 as uint32_t);
                        (*_ref_0).gc.u.type_info = GC_REFERENCE as uint32_t;
                        let mut _z1_0: *mut zval = &raw mut (*_ref_0).val;
                        let mut _z2_0: *const zval = __zv_0;
                        let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
                        let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
                        (*_z1_0).value.counted = _gc_0;
                        (*_z1_0).u1.type_info = _t_0;
                        (*_ref_0).sources.ptr = ::core::ptr::null_mut::<
                            _zend_property_info,
                        >();
                        (*__zv_0).value.ref_0 = _ref_0;
                        (*__zv_0).u1.type_info = IS_REFERENCE_EX as uint32_t;
                    }
                    (*ref_2).reference.reference = (*z).value.ref_0;
                    (*ref_2).type_0 = IG_REF_IS_REFERENCE;
                } else {
                    (*ref_2).reference.object = (*z).value.obj as *mut zend_object;
                    (*ref_2).type_0 = IG_REF_IS_OBJECT;
                }
                r = igbinary_unserialize_object_properties(igsd, t, z, ce);
                if (r != 0) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                    && !incomplete_class
                    && zend_hash_str_exists(
                        &raw mut (*ce).function_table,
                        b"__wakeup\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    ) as ::core::ffi::c_int != 0
                {
                    let mut z_deref: *mut zval = z;
                    if (zval_get_type(z_deref) as ::core::ffi::c_int
                        == 10 as ::core::ffi::c_int) as ::core::ffi::c_int
                        as ::core::ffi::c_long != 0
                    {
                        z_deref = &raw mut (*(*z_deref).value.ref_0).val as *mut zval;
                    }
                    (*(*z_deref).value.obj).gc.u.type_info
                        |= (((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
                            << GC_FLAGS_SHIFT) as uint32_t;
                }
                (*igsd).cur_depth -= 1;
            }
        }
        29 | 30 | 31 => {
            is_from_serialized_data = true_0 != 0;
            r = igbinary_unserialize_object_ser(igsd, t, z, ce);
            if !(r != 0 as ::core::ffi::c_int) {
                if incomplete_class {
                    php_store_class_name(z, class_name);
                }
                let mut ref_3: *mut igbinary_value_ref = (*igsd)
                    .references
                    .offset(ref_n as isize) as *mut igbinary_value_ref;
                if flags & WANT_REF != 0 as ::core::ffi::c_int {
                    let mut __zv_1: *mut zval = z;
                    if !(zval_get_type(__zv_1) as ::core::ffi::c_int == IS_REFERENCE) {
                        let mut _ref_1: *mut zend_reference = (if 0 != 0 {
                            if ::core::mem::size_of::<zend_reference>() as usize
                                <= 8 as usize
                            {
                                _emalloc_8()
                            } else if ::core::mem::size_of::<zend_reference>() as usize
                                <= 16 as usize
                            {
                                _emalloc_16()
                            } else if ::core::mem::size_of::<zend_reference>() as usize
                                <= 24 as usize
                            {
                                _emalloc_24()
                            } else if ::core::mem::size_of::<zend_reference>() as usize
                                <= 32 as usize
                            {
                                _emalloc_32()
                            } else if ::core::mem::size_of::<zend_reference>() as usize
                                <= 40 as usize
                            {
                                _emalloc_40()
                            } else if ::core::mem::size_of::<zend_reference>() as usize
                                <= 48 as usize
                            {
                                _emalloc_48()
                            } else if ::core::mem::size_of::<zend_reference>() as usize
                                <= 56 as usize
                            {
                                _emalloc_56()
                            } else if ::core::mem::size_of::<zend_reference>() as usize
                                <= 64 as usize
                            {
                                _emalloc_64()
                            } else if ::core::mem::size_of::<zend_reference>() as usize
                                <= 80 as usize
                            {
                                _emalloc_80()
                            } else if ::core::mem::size_of::<zend_reference>() as usize
                                <= 96 as usize
                            {
                                _emalloc_96()
                            } else if ::core::mem::size_of::<zend_reference>() as usize
                                <= 112 as usize
                            {
                                _emalloc_112()
                            } else if ::core::mem::size_of::<zend_reference>() as usize
                                <= 128 as usize
                            {
                                _emalloc_128()
                            } else if ::core::mem::size_of::<zend_reference>() as usize
                                <= 160 as usize
                            {
                                _emalloc_160()
                            } else if ::core::mem::size_of::<zend_reference>() as usize
                                <= 192 as usize
                            {
                                _emalloc_192()
                            } else if ::core::mem::size_of::<zend_reference>() as usize
                                <= 224 as usize
                            {
                                _emalloc_224()
                            } else if ::core::mem::size_of::<zend_reference>() as usize
                                <= 256 as usize
                            {
                                _emalloc_256()
                            } else if ::core::mem::size_of::<zend_reference>() as usize
                                <= 320 as usize
                            {
                                _emalloc_320()
                            } else if ::core::mem::size_of::<zend_reference>() as usize
                                <= 384 as usize
                            {
                                _emalloc_384()
                            } else if ::core::mem::size_of::<zend_reference>() as usize
                                <= 448 as usize
                            {
                                _emalloc_448()
                            } else if ::core::mem::size_of::<zend_reference>() as usize
                                <= 512 as usize
                            {
                                _emalloc_512()
                            } else if ::core::mem::size_of::<zend_reference>() as usize
                                <= 640 as usize
                            {
                                _emalloc_640()
                            } else if ::core::mem::size_of::<zend_reference>() as usize
                                <= 768 as usize
                            {
                                _emalloc_768()
                            } else if ::core::mem::size_of::<zend_reference>() as usize
                                <= 896 as usize
                            {
                                _emalloc_896()
                            } else if ::core::mem::size_of::<zend_reference>() as usize
                                <= 1024 as usize
                            {
                                _emalloc_1024()
                            } else if ::core::mem::size_of::<zend_reference>() as usize
                                <= 1280 as usize
                            {
                                _emalloc_1280()
                            } else if ::core::mem::size_of::<zend_reference>() as usize
                                <= 1536 as usize
                            {
                                _emalloc_1536()
                            } else if ::core::mem::size_of::<zend_reference>() as usize
                                <= 1792 as usize
                            {
                                _emalloc_1792()
                            } else if ::core::mem::size_of::<zend_reference>() as usize
                                <= 2048 as usize
                            {
                                _emalloc_2048()
                            } else if ::core::mem::size_of::<zend_reference>() as usize
                                <= 2560 as usize
                            {
                                _emalloc_2560()
                            } else if ::core::mem::size_of::<zend_reference>() as usize
                                <= 3072 as usize
                            {
                                _emalloc_3072()
                            } else if ::core::mem::size_of::<zend_reference>() as usize
                                <= ZEND_MM_MAX_LARGE_SIZE
                            {
                                _emalloc_large(
                                    ::core::mem::size_of::<zend_reference>() as size_t,
                                )
                            } else {
                                _emalloc_huge(
                                    ::core::mem::size_of::<zend_reference>() as size_t,
                                )
                            }
                        } else {
                            _emalloc(::core::mem::size_of::<zend_reference>() as size_t)
                        }) as *mut zend_reference;
                        zend_gc_set_refcount(&raw mut (*_ref_1).gc, 1 as uint32_t);
                        (*_ref_1).gc.u.type_info = GC_REFERENCE as uint32_t;
                        let mut _z1_1: *mut zval = &raw mut (*_ref_1).val;
                        let mut _z2_1: *const zval = __zv_1;
                        let mut _gc_1: *mut zend_refcounted = (*_z2_1).value.counted;
                        let mut _t_1: uint32_t = (*_z2_1).u1.type_info;
                        (*_z1_1).value.counted = _gc_1;
                        (*_z1_1).u1.type_info = _t_1;
                        (*_ref_1).sources.ptr = ::core::ptr::null_mut::<
                            _zend_property_info,
                        >();
                        (*__zv_1).value.ref_0 = _ref_1;
                        (*__zv_1).u1.type_info = IS_REFERENCE_EX as uint32_t;
                    }
                    (*ref_3).reference.reference = (*z).value.ref_0;
                    (*ref_3).type_0 = IG_REF_IS_REFERENCE;
                } else {
                    (*ref_3).reference.object = (*z).value.obj as *mut zend_object;
                    (*ref_3).type_0 = IG_REF_IS_OBJECT;
                }
            }
        }
        39 => {
            if incomplete_class as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                zend_error(
                    E_WARNING,
                    b"igbinary_unserialize_object_enum_case: Class '%s' does not exist\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    &raw mut (*class_name).val as *mut ::core::ffi::c_char,
                );
                zend_string_release(class_name as *mut zend_string);
                return 1 as ::core::ffi::c_int;
            }
            zend_string_release(class_name as *mut zend_string);
            r = igbinary_unserialize_object_enum_case(igsd, z, ce);
            if r != 0 {
                return r;
            }
            ref_4 = (*igsd).references.offset(ref_n as isize) as *mut igbinary_value_ref;
            if flags & WANT_REF != 0 as ::core::ffi::c_int {
                let mut __zv_2: *mut zval = z;
                if !(zval_get_type(__zv_2) as ::core::ffi::c_int == IS_REFERENCE) {
                    let mut _ref_2: *mut zend_reference = (if 0 != 0 {
                        if ::core::mem::size_of::<zend_reference>() as usize
                            <= 8 as usize
                        {
                            _emalloc_8()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 16 as usize
                        {
                            _emalloc_16()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 24 as usize
                        {
                            _emalloc_24()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 32 as usize
                        {
                            _emalloc_32()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 40 as usize
                        {
                            _emalloc_40()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 48 as usize
                        {
                            _emalloc_48()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 56 as usize
                        {
                            _emalloc_56()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 64 as usize
                        {
                            _emalloc_64()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 80 as usize
                        {
                            _emalloc_80()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 96 as usize
                        {
                            _emalloc_96()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 112 as usize
                        {
                            _emalloc_112()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 128 as usize
                        {
                            _emalloc_128()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 160 as usize
                        {
                            _emalloc_160()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 192 as usize
                        {
                            _emalloc_192()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 224 as usize
                        {
                            _emalloc_224()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 256 as usize
                        {
                            _emalloc_256()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 320 as usize
                        {
                            _emalloc_320()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 384 as usize
                        {
                            _emalloc_384()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 448 as usize
                        {
                            _emalloc_448()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 512 as usize
                        {
                            _emalloc_512()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 640 as usize
                        {
                            _emalloc_640()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 768 as usize
                        {
                            _emalloc_768()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 896 as usize
                        {
                            _emalloc_896()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 1024 as usize
                        {
                            _emalloc_1024()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 1280 as usize
                        {
                            _emalloc_1280()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 1536 as usize
                        {
                            _emalloc_1536()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 1792 as usize
                        {
                            _emalloc_1792()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 2048 as usize
                        {
                            _emalloc_2048()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 2560 as usize
                        {
                            _emalloc_2560()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 3072 as usize
                        {
                            _emalloc_3072()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= ZEND_MM_MAX_LARGE_SIZE
                        {
                            _emalloc_large(
                                ::core::mem::size_of::<zend_reference>() as size_t,
                            )
                        } else {
                            _emalloc_huge(
                                ::core::mem::size_of::<zend_reference>() as size_t,
                            )
                        }
                    } else {
                        _emalloc(::core::mem::size_of::<zend_reference>() as size_t)
                    }) as *mut zend_reference;
                    zend_gc_set_refcount(&raw mut (*_ref_2).gc, 1 as uint32_t);
                    (*_ref_2).gc.u.type_info = GC_REFERENCE as uint32_t;
                    let mut _z1_2: *mut zval = &raw mut (*_ref_2).val;
                    let mut _z2_2: *const zval = __zv_2;
                    let mut _gc_2: *mut zend_refcounted = (*_z2_2).value.counted;
                    let mut _t_2: uint32_t = (*_z2_2).u1.type_info;
                    (*_z1_2).value.counted = _gc_2;
                    (*_z1_2).u1.type_info = _t_2;
                    (*_ref_2).sources.ptr = ::core::ptr::null_mut::<
                        _zend_property_info,
                    >();
                    (*__zv_2).value.ref_0 = _ref_2;
                    (*__zv_2).u1.type_info = IS_REFERENCE_EX as uint32_t;
                }
                (*ref_4).reference.reference = (*z).value.ref_0;
                (*ref_4).type_0 = IG_REF_IS_REFERENCE;
            } else {
                (*ref_4).reference.object = (*z).value.obj as *mut zend_object;
                (*ref_4).type_0 = IG_REF_IS_OBJECT;
            }
            return 0 as ::core::ffi::c_int;
        }
        _ => {
            zend_error(
                E_WARNING,
                b"igbinary_unserialize_object: unknown object inner type '%02x', position %zu\0"
                    as *const u8 as *const ::core::ffi::c_char,
                t as ::core::ffi::c_uint,
                (*igsd).buffer_ptr.offset_from((*igsd).buffer) as ::core::ffi::c_long
                    as ::core::ffi::c_uint as size_t,
            );
            r = 1 as ::core::ffi::c_int;
        }
    }
    zend_string_release(class_name as *mut zend_string);
    class_name = ::core::ptr::null_mut::<zend_string>();
    if r == 0 as ::core::ffi::c_int && !is_from_serialized_data {
        let ref_5: *mut igbinary_value_ref = (*igsd).references.offset(ref_n as isize)
            as *mut igbinary_value_ref;
        let mut object: *mut zend_object = ::core::ptr::null_mut::<zend_object>();
        if (*ref_5).type_0 as ::core::ffi::c_uint
            == IG_REF_IS_OBJECT as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            object = (*ref_5).reference.object;
        } else if ((*ref_5).type_0 as ::core::ffi::c_uint
            == IG_REF_IS_REFERENCE as ::core::ffi::c_int as ::core::ffi::c_uint)
            as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            let mut ztemp: zval = (*(*ref_5).reference.reference).val as zval;
            if (zval_get_type(&raw mut ztemp) as ::core::ffi::c_int
                != 8 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                zend_error(
                    E_WARNING,
                    b"igbinary_unserialize_object preparing to __wakeup/__unserialize: got reference to non-object somehow (inner type '%02x', position %zu)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    t as ::core::ffi::c_uint,
                    (*igsd).buffer_ptr.offset_from((*igsd).buffer) as ::core::ffi::c_long
                        as ::core::ffi::c_uint as size_t,
                );
                return 1 as ::core::ffi::c_int;
            }
            object = ztemp.value.obj as *mut zend_object;
        } else {
            zend_error(
                E_WARNING,
                b"igbinary_unserialize_object preparing to __wakeup/__unserialize: created non-object somehow (inner type '%02x', position %zu)\0"
                    as *const u8 as *const ::core::ffi::c_char,
                t as ::core::ffi::c_uint,
                (*igsd).buffer_ptr.offset_from((*igsd).buffer) as ::core::ffi::c_long
                    as ::core::ffi::c_uint as size_t,
            );
            return 1 as ::core::ffi::c_int;
        }
        if (*object).ce != php_ce_incomplete_class {
            if zend_hash_str_exists(
                &raw mut (*(*object).ce).function_table,
                b"__wakeup\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) {
                if (igsd_defer_wakeup(igsd, object) != 0) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
                {
                    return 1 as ::core::ffi::c_int;
                }
            }
        }
    }
    return r;
}
#[inline(always)]
unsafe extern "C" fn igbinary_unserialize_ref(
    mut igsd: *mut igbinary_unserialize_data,
    mut t: igbinary_type,
    z: *mut zval,
    mut flags: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut n: size_t = 0;
    if t as ::core::ffi::c_uint
        == igbinary_type_ref8 as ::core::ffi::c_int as ::core::ffi::c_uint
        || t as ::core::ffi::c_uint
            == igbinary_type_objref8 as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if (((*igsd).buffer_end.offset_from((*igsd).buffer_ptr) as ::core::ffi::c_long
            as size_t) < 1 as size_t) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            zend_error(
                E_WARNING,
                b"igbinary_unserialize_ref: end-of-data\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return 1 as ::core::ffi::c_int;
        }
        n = igbinary_unserialize8(igsd) as size_t;
    } else if t as ::core::ffi::c_uint
        == igbinary_type_ref16 as ::core::ffi::c_int as ::core::ffi::c_uint
        || t as ::core::ffi::c_uint
            == igbinary_type_objref16 as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if (((*igsd).buffer_end.offset_from((*igsd).buffer_ptr) as ::core::ffi::c_long
            as size_t) < 2 as size_t) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            zend_error(
                E_WARNING,
                b"igbinary_unserialize_ref: end-of-data\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return 1 as ::core::ffi::c_int;
        }
        n = igbinary_unserialize16(igsd) as size_t;
    } else if t as ::core::ffi::c_uint
        == igbinary_type_ref32 as ::core::ffi::c_int as ::core::ffi::c_uint
        || t as ::core::ffi::c_uint
            == igbinary_type_objref32 as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if (((*igsd).buffer_end.offset_from((*igsd).buffer_ptr) as ::core::ffi::c_long
            as size_t) < 4 as size_t) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            zend_error(
                E_WARNING,
                b"igbinary_unserialize_ref: end-of-data\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return 1 as ::core::ffi::c_int;
        }
        n = igbinary_unserialize32(igsd) as size_t;
    } else {
        zend_error(
            E_WARNING,
            b"igbinary_unserialize_ref: unknown type '%02x', position %zu\0" as *const u8
                as *const ::core::ffi::c_char,
            t as ::core::ffi::c_uint,
            (*igsd).buffer_ptr.offset_from((*igsd).buffer) as ::core::ffi::c_long
                as ::core::ffi::c_uint as size_t,
        );
        return 1 as ::core::ffi::c_int;
    }
    if n >= (*igsd).references_count {
        zend_error(
            E_WARNING,
            b"igbinary_unserialize_ref: invalid reference %zu >= %zu\0" as *const u8
                as *const ::core::ffi::c_char,
            n,
            (*igsd).references_count,
        );
        return 1 as ::core::ffi::c_int;
    }
    if !z.is_null() {
        zval_ptr_dtor(z as *mut zval);
        (*z).u1.type_info = IS_UNDEF as uint32_t;
    }
    let mut ref_ptr: *mut igbinary_value_ref = (*igsd).references.offset(n as isize)
        as *mut igbinary_value_ref;
    let mut ref_0: igbinary_value_ref = *ref_ptr;
    if flags & WANT_REF != 0 as ::core::ffi::c_int {
        match ref_0.type_0 as ::core::ffi::c_uint {
            1 => {
                let mut __z: *mut zval = z;
                (*__z).value.obj = ref_0.reference.object as *mut zend_object;
                (*__z).u1.type_info = IS_OBJECT_EX as uint32_t;
                zval_addref_p(z as *mut zval);
                let mut __zv: *mut zval = z;
                if !(zval_get_type(__zv) as ::core::ffi::c_int == IS_REFERENCE) {
                    let mut _ref: *mut zend_reference = (if 0 != 0 {
                        if ::core::mem::size_of::<zend_reference>() as usize
                            <= 8 as usize
                        {
                            _emalloc_8()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 16 as usize
                        {
                            _emalloc_16()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 24 as usize
                        {
                            _emalloc_24()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 32 as usize
                        {
                            _emalloc_32()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 40 as usize
                        {
                            _emalloc_40()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 48 as usize
                        {
                            _emalloc_48()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 56 as usize
                        {
                            _emalloc_56()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 64 as usize
                        {
                            _emalloc_64()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 80 as usize
                        {
                            _emalloc_80()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 96 as usize
                        {
                            _emalloc_96()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 112 as usize
                        {
                            _emalloc_112()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 128 as usize
                        {
                            _emalloc_128()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 160 as usize
                        {
                            _emalloc_160()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 192 as usize
                        {
                            _emalloc_192()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 224 as usize
                        {
                            _emalloc_224()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 256 as usize
                        {
                            _emalloc_256()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 320 as usize
                        {
                            _emalloc_320()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 384 as usize
                        {
                            _emalloc_384()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 448 as usize
                        {
                            _emalloc_448()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 512 as usize
                        {
                            _emalloc_512()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 640 as usize
                        {
                            _emalloc_640()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 768 as usize
                        {
                            _emalloc_768()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 896 as usize
                        {
                            _emalloc_896()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 1024 as usize
                        {
                            _emalloc_1024()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 1280 as usize
                        {
                            _emalloc_1280()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 1536 as usize
                        {
                            _emalloc_1536()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 1792 as usize
                        {
                            _emalloc_1792()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 2048 as usize
                        {
                            _emalloc_2048()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 2560 as usize
                        {
                            _emalloc_2560()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 3072 as usize
                        {
                            _emalloc_3072()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= ZEND_MM_MAX_LARGE_SIZE
                        {
                            _emalloc_large(
                                ::core::mem::size_of::<zend_reference>() as size_t,
                            )
                        } else {
                            _emalloc_huge(
                                ::core::mem::size_of::<zend_reference>() as size_t,
                            )
                        }
                    } else {
                        _emalloc(::core::mem::size_of::<zend_reference>() as size_t)
                    }) as *mut zend_reference;
                    zend_gc_set_refcount(&raw mut (*_ref).gc, 1 as uint32_t);
                    (*_ref).gc.u.type_info = GC_REFERENCE as uint32_t;
                    let mut _z1: *mut zval = &raw mut (*_ref).val;
                    let mut _z2: *const zval = __zv;
                    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
                    let mut _t: uint32_t = (*_z2).u1.type_info;
                    (*_z1).value.counted = _gc;
                    (*_z1).u1.type_info = _t;
                    (*_ref).sources.ptr = ::core::ptr::null_mut::<_zend_property_info>();
                    (*__zv).value.ref_0 = _ref;
                    (*__zv).u1.type_info = IS_REFERENCE_EX as uint32_t;
                }
                (*ref_ptr).reference.reference = (*z).value.ref_0;
                (*ref_ptr).type_0 = IG_REF_IS_REFERENCE;
            }
            2 => {
                let mut __arr: *mut zend_array = ref_0.reference.array;
                let mut __z_0: *mut zval = z;
                (*__z_0).value.arr = __arr as *mut zend_array;
                (*__z_0).u1.type_info = IS_ARRAY_EX as uint32_t;
                zval_addref_p(z as *mut zval);
                let mut __zv_0: *mut zval = z;
                if !(zval_get_type(__zv_0) as ::core::ffi::c_int == IS_REFERENCE) {
                    let mut _ref_0: *mut zend_reference = (if 0 != 0 {
                        if ::core::mem::size_of::<zend_reference>() as usize
                            <= 8 as usize
                        {
                            _emalloc_8()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 16 as usize
                        {
                            _emalloc_16()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 24 as usize
                        {
                            _emalloc_24()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 32 as usize
                        {
                            _emalloc_32()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 40 as usize
                        {
                            _emalloc_40()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 48 as usize
                        {
                            _emalloc_48()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 56 as usize
                        {
                            _emalloc_56()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 64 as usize
                        {
                            _emalloc_64()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 80 as usize
                        {
                            _emalloc_80()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 96 as usize
                        {
                            _emalloc_96()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 112 as usize
                        {
                            _emalloc_112()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 128 as usize
                        {
                            _emalloc_128()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 160 as usize
                        {
                            _emalloc_160()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 192 as usize
                        {
                            _emalloc_192()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 224 as usize
                        {
                            _emalloc_224()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 256 as usize
                        {
                            _emalloc_256()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 320 as usize
                        {
                            _emalloc_320()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 384 as usize
                        {
                            _emalloc_384()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 448 as usize
                        {
                            _emalloc_448()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 512 as usize
                        {
                            _emalloc_512()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 640 as usize
                        {
                            _emalloc_640()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 768 as usize
                        {
                            _emalloc_768()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 896 as usize
                        {
                            _emalloc_896()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 1024 as usize
                        {
                            _emalloc_1024()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 1280 as usize
                        {
                            _emalloc_1280()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 1536 as usize
                        {
                            _emalloc_1536()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 1792 as usize
                        {
                            _emalloc_1792()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 2048 as usize
                        {
                            _emalloc_2048()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 2560 as usize
                        {
                            _emalloc_2560()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 3072 as usize
                        {
                            _emalloc_3072()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= ZEND_MM_MAX_LARGE_SIZE
                        {
                            _emalloc_large(
                                ::core::mem::size_of::<zend_reference>() as size_t,
                            )
                        } else {
                            _emalloc_huge(
                                ::core::mem::size_of::<zend_reference>() as size_t,
                            )
                        }
                    } else {
                        _emalloc(::core::mem::size_of::<zend_reference>() as size_t)
                    }) as *mut zend_reference;
                    zend_gc_set_refcount(&raw mut (*_ref_0).gc, 1 as uint32_t);
                    (*_ref_0).gc.u.type_info = GC_REFERENCE as uint32_t;
                    let mut _z1_0: *mut zval = &raw mut (*_ref_0).val;
                    let mut _z2_0: *const zval = __zv_0;
                    let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
                    let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
                    (*_z1_0).value.counted = _gc_0;
                    (*_z1_0).u1.type_info = _t_0;
                    (*_ref_0).sources.ptr = ::core::ptr::null_mut::<
                        _zend_property_info,
                    >();
                    (*__zv_0).value.ref_0 = _ref_0;
                    (*__zv_0).u1.type_info = IS_REFERENCE_EX as uint32_t;
                }
                (*ref_ptr).reference.reference = (*z).value.ref_0;
                (*ref_ptr).type_0 = IG_REF_IS_REFERENCE;
            }
            3 => {
                let mut __z_1: *mut zval = z;
                (*__z_1).value.arr = &raw const zend_empty_array as *mut zend_array
                    as *mut zend_array;
                (*__z_1).u1.type_info = IS_ARRAY as uint32_t;
                let mut __zv_1: *mut zval = z;
                if !(zval_get_type(__zv_1) as ::core::ffi::c_int == IS_REFERENCE) {
                    let mut _ref_1: *mut zend_reference = (if 0 != 0 {
                        if ::core::mem::size_of::<zend_reference>() as usize
                            <= 8 as usize
                        {
                            _emalloc_8()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 16 as usize
                        {
                            _emalloc_16()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 24 as usize
                        {
                            _emalloc_24()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 32 as usize
                        {
                            _emalloc_32()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 40 as usize
                        {
                            _emalloc_40()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 48 as usize
                        {
                            _emalloc_48()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 56 as usize
                        {
                            _emalloc_56()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 64 as usize
                        {
                            _emalloc_64()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 80 as usize
                        {
                            _emalloc_80()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 96 as usize
                        {
                            _emalloc_96()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 112 as usize
                        {
                            _emalloc_112()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 128 as usize
                        {
                            _emalloc_128()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 160 as usize
                        {
                            _emalloc_160()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 192 as usize
                        {
                            _emalloc_192()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 224 as usize
                        {
                            _emalloc_224()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 256 as usize
                        {
                            _emalloc_256()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 320 as usize
                        {
                            _emalloc_320()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 384 as usize
                        {
                            _emalloc_384()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 448 as usize
                        {
                            _emalloc_448()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 512 as usize
                        {
                            _emalloc_512()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 640 as usize
                        {
                            _emalloc_640()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 768 as usize
                        {
                            _emalloc_768()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 896 as usize
                        {
                            _emalloc_896()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 1024 as usize
                        {
                            _emalloc_1024()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 1280 as usize
                        {
                            _emalloc_1280()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 1536 as usize
                        {
                            _emalloc_1536()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 1792 as usize
                        {
                            _emalloc_1792()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 2048 as usize
                        {
                            _emalloc_2048()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 2560 as usize
                        {
                            _emalloc_2560()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 3072 as usize
                        {
                            _emalloc_3072()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= ZEND_MM_MAX_LARGE_SIZE
                        {
                            _emalloc_large(
                                ::core::mem::size_of::<zend_reference>() as size_t,
                            )
                        } else {
                            _emalloc_huge(
                                ::core::mem::size_of::<zend_reference>() as size_t,
                            )
                        }
                    } else {
                        _emalloc(::core::mem::size_of::<zend_reference>() as size_t)
                    }) as *mut zend_reference;
                    zend_gc_set_refcount(&raw mut (*_ref_1).gc, 1 as uint32_t);
                    (*_ref_1).gc.u.type_info = GC_REFERENCE as uint32_t;
                    let mut _z1_1: *mut zval = &raw mut (*_ref_1).val;
                    let mut _z2_1: *const zval = __zv_1;
                    let mut _gc_1: *mut zend_refcounted = (*_z2_1).value.counted;
                    let mut _t_1: uint32_t = (*_z2_1).u1.type_info;
                    (*_z1_1).value.counted = _gc_1;
                    (*_z1_1).u1.type_info = _t_1;
                    (*_ref_1).sources.ptr = ::core::ptr::null_mut::<
                        _zend_property_info,
                    >();
                    (*__zv_1).value.ref_0 = _ref_1;
                    (*__zv_1).u1.type_info = IS_REFERENCE_EX as uint32_t;
                }
                (*ref_ptr).reference.reference = (*z).value.ref_0;
                (*ref_ptr).type_0 = IG_REF_IS_REFERENCE;
            }
            0 => {
                let mut __z_2: *mut zval = z;
                (*__z_2).value.ref_0 = ref_0.reference.reference;
                (*__z_2).u1.type_info = IS_REFERENCE_EX as uint32_t;
                zval_addref_p(z as *mut zval);
            }
            _ => {}
        }
    } else {
        match ref_0.type_0 as ::core::ffi::c_uint {
            1 => {
                let mut __z_3: *mut zval = z;
                (*__z_3).value.obj = ref_0.reference.object as *mut zend_object;
                (*__z_3).u1.type_info = IS_OBJECT_EX as uint32_t;
                zval_addref_p(z as *mut zval);
            }
            2 => {
                let mut __arr_0: *mut zend_array = ref_0.reference.array;
                let mut __z_4: *mut zval = z;
                (*__z_4).value.arr = __arr_0 as *mut zend_array;
                (*__z_4).u1.type_info = IS_ARRAY_EX as uint32_t;
                zval_addref_p(z as *mut zval);
            }
            3 => {
                let mut __z_5: *mut zval = z;
                (*__z_5).value.arr = &raw const zend_empty_array as *mut zend_array
                    as *mut zend_array;
                (*__z_5).u1.type_info = IS_ARRAY as uint32_t;
            }
            0 => {
                let mut _z1_2: *mut zval = z;
                let mut _z2_2: *const zval = &raw mut (*ref_0.reference.reference).val;
                let mut _gc_2: *mut zend_refcounted = (*_z2_2).value.counted;
                let mut _t_2: uint32_t = (*_z2_2).u1.type_info;
                (*_z1_2).value.counted = _gc_2;
                (*_z1_2).u1.type_info = _t_2;
                if _t_2 & Z_TYPE_FLAGS_MASK as uint32_t != 0 as uint32_t {
                    zend_gc_addref(&raw mut (*_gc_2).gc);
                }
            }
            _ => {}
        }
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn igbinary_unserialize_zval(
    mut igsd: *mut igbinary_unserialize_data,
    z: *mut zval,
    mut flags: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut t: igbinary_type = igbinary_type_null;
    let mut tmp_long: zend_long = 0;
    let mut tmp_double: ::core::ffi::c_double = 0.;
    let mut tmp_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if (((*igsd).buffer_end.offset_from((*igsd).buffer_ptr) as ::core::ffi::c_long
        as size_t) < 1 as size_t) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        zend_error(
            E_WARNING,
            b"igbinary_unserialize_zval: end-of-data\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return 1 as ::core::ffi::c_int;
    }
    t = igbinary_unserialize8(igsd) as igbinary_type;
    let mut type_0: zend_uchar = 0;
    match t as ::core::ffi::c_uint {
        37 => {
            if ((((*igsd).buffer_end.offset_from((*igsd).buffer_ptr)
                as ::core::ffi::c_long as size_t) < 1 as size_t) as ::core::ffi::c_int
                as ::core::ffi::c_long == 0
                && *(*igsd).buffer_ptr.offset(0 as ::core::ffi::c_int as isize)
                    as ::core::ffi::c_int == igbinary_type_ref as ::core::ffi::c_int)
                as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                zend_error(
                    E_WARNING,
                    b"igbinary_unserialize_zval: unexpected reference to a reference, position %zu\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    (*igsd).buffer_ptr.offset_from((*igsd).buffer) as ::core::ffi::c_long
                        as ::core::ffi::c_uint as size_t,
                );
                return 1 as ::core::ffi::c_int;
            }
            if (igbinary_unserialize_zval(
                igsd,
                z,
                (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int,
            ) != 0) as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                return 1 as ::core::ffi::c_int;
            }
            if !(zval_get_type(z) as ::core::ffi::c_int == IS_REFERENCE) {
                type_0 = zval_get_type(z) as zend_uchar;
                if !(zval_get_type(z) as ::core::ffi::c_int == IS_REFERENCE) {
                    let mut info: *mut zend_property_info = ::core::ptr::null_mut::<
                        zend_property_info,
                    >();
                    if !(*igsd).ref_props.is_null() {
                        info = zend_hash_index_find_ptr(
                            (*igsd).ref_props,
                            z as zend_ulong >> ZEND_MM_ALIGNMENT_LOG2,
                        ) as *mut zend_property_info;
                    }
                    let mut _ref: *mut zend_reference = (if 0 != 0 {
                        if ::core::mem::size_of::<zend_reference>() as usize
                            <= 8 as usize
                        {
                            _emalloc_8()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 16 as usize
                        {
                            _emalloc_16()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 24 as usize
                        {
                            _emalloc_24()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 32 as usize
                        {
                            _emalloc_32()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 40 as usize
                        {
                            _emalloc_40()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 48 as usize
                        {
                            _emalloc_48()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 56 as usize
                        {
                            _emalloc_56()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 64 as usize
                        {
                            _emalloc_64()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 80 as usize
                        {
                            _emalloc_80()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 96 as usize
                        {
                            _emalloc_96()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 112 as usize
                        {
                            _emalloc_112()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 128 as usize
                        {
                            _emalloc_128()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 160 as usize
                        {
                            _emalloc_160()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 192 as usize
                        {
                            _emalloc_192()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 224 as usize
                        {
                            _emalloc_224()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 256 as usize
                        {
                            _emalloc_256()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 320 as usize
                        {
                            _emalloc_320()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 384 as usize
                        {
                            _emalloc_384()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 448 as usize
                        {
                            _emalloc_448()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 512 as usize
                        {
                            _emalloc_512()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 640 as usize
                        {
                            _emalloc_640()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 768 as usize
                        {
                            _emalloc_768()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 896 as usize
                        {
                            _emalloc_896()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 1024 as usize
                        {
                            _emalloc_1024()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 1280 as usize
                        {
                            _emalloc_1280()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 1536 as usize
                        {
                            _emalloc_1536()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 1792 as usize
                        {
                            _emalloc_1792()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 2048 as usize
                        {
                            _emalloc_2048()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 2560 as usize
                        {
                            _emalloc_2560()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= 3072 as usize
                        {
                            _emalloc_3072()
                        } else if ::core::mem::size_of::<zend_reference>() as usize
                            <= ZEND_MM_MAX_LARGE_SIZE
                        {
                            _emalloc_large(
                                ::core::mem::size_of::<zend_reference>() as size_t,
                            )
                        } else {
                            _emalloc_huge(
                                ::core::mem::size_of::<zend_reference>() as size_t,
                            )
                        }
                    } else {
                        _emalloc(::core::mem::size_of::<zend_reference>() as size_t)
                    }) as *mut zend_reference;
                    zend_gc_set_refcount(&raw mut (*_ref).gc, 1 as uint32_t);
                    (*_ref).gc.u.type_info = GC_REFERENCE as uint32_t;
                    let mut _z1: *mut zval = &raw mut (*_ref).val;
                    let mut _z2: *const zval = z;
                    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
                    let mut _t: uint32_t = (*_z2).u1.type_info;
                    (*_z1).value.counted = _gc;
                    (*_z1).u1.type_info = _t;
                    (*_ref).sources.ptr = ::core::ptr::null_mut::<_zend_property_info>();
                    (*z).value.ref_0 = _ref;
                    (*z).u1.type_info = IS_REFERENCE_EX as uint32_t;
                    if !info.is_null() {
                        zend_ref_add_type_source(
                            &raw mut (*(*z).value.ref_0).sources,
                            info,
                        );
                    }
                }
                match type_0 as ::core::ffi::c_int {
                    IS_STRING | IS_LONG | IS_NULL | IS_DOUBLE | IS_FALSE | IS_TRUE => {
                        let mut ref_0: igbinary_value_ref = igbinary_value_ref {
                            reference: C2RustUnnamed_20 {
                                reference: ::core::ptr::null_mut::<zend_reference>(),
                            },
                            type_0: IG_REF_IS_REFERENCE,
                        };
                        ref_0.reference.reference = (*z).value.ref_0;
                        ref_0.type_0 = IG_REF_IS_REFERENCE;
                        if ((igsd_append_ref(igsd, ref_0)
                            == 18446744073709551615 as size_t) as ::core::ffi::c_int
                            != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                            as ::core::ffi::c_long != 0
                        {
                            return 1 as ::core::ffi::c_int;
                        }
                    }
                    _ => {}
                }
            }
        }
        34 | 35 | 36 | 1 | 2 | 3 => {
            if (igbinary_unserialize_ref(igsd, t, z, flags) != 0) as ::core::ffi::c_int
                as ::core::ffi::c_long != 0
            {
                return 1 as ::core::ffi::c_int;
            }
        }
        23 | 24 | 25 | 26 | 27 | 28 => {
            if (igbinary_unserialize_object(igsd, t, z, flags) != 0)
                as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                return 1 as ::core::ffi::c_int;
            }
        }
        20 | 21 | 22 => {
            if (igbinary_unserialize_array(
                igsd,
                t,
                z,
                flags,
                1 as ::core::ffi::c_int != 0,
            ) != 0) as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                return 1 as ::core::ffi::c_int;
            }
        }
        13 => {
            let mut __z: *mut zval = z;
            let mut __s: *mut zend_string = zend_empty_string as *mut zend_string;
            (*__z).value.str_0 = __s as *mut zend_string;
            (*__z).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
        }
        14 | 15 | 16 => {
            tmp_str = igbinary_unserialize_string(igsd, t);
            if tmp_str.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                return 1 as ::core::ffi::c_int;
            }
            let mut __z_0: *mut zval = z;
            let mut __s_0: *mut zend_string = tmp_str;
            (*__z_0).value.str_0 = __s_0 as *mut zend_string;
            (*__z_0).u1.type_info = (if zval_gc_flags((*__s_0).gc.u.type_info)
                & IS_STR_INTERNED as uint32_t != 0
            {
                IS_INTERNED_STRING_EX
            } else {
                IS_STRING_EX
            }) as uint32_t;
        }
        17 | 18 | 19 | 38 => {
            tmp_str = igbinary_unserialize_chararray(
                igsd,
                t,
                0 as ::core::ffi::c_int != 0,
            );
            if tmp_str.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                return 1 as ::core::ffi::c_int;
            }
            let mut __z_1: *mut zval = z;
            let mut __s_1: *mut zend_string = tmp_str;
            (*__z_1).value.str_0 = __s_1 as *mut zend_string;
            (*__z_1).u1.type_info = (if zval_gc_flags((*__s_1).gc.u.type_info)
                & IS_STR_INTERNED as uint32_t != 0
            {
                IS_INTERNED_STRING_EX
            } else {
                IS_STRING_EX
            }) as uint32_t;
        }
        6 => {
            if (((*igsd).buffer_end.offset_from((*igsd).buffer_ptr)
                as ::core::ffi::c_long as size_t) < 1 as size_t) as ::core::ffi::c_int
                as ::core::ffi::c_long != 0
            {
                zend_error(
                    E_WARNING,
                    b"igbinary_unserialize_long: end-of-data\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                return 1 as ::core::ffi::c_int;
            }
            let mut __z_2: *mut zval = z;
            (*__z_2).value.lval = igbinary_unserialize8(igsd) as zend_long;
            (*__z_2).u1.type_info = IS_LONG as uint32_t;
        }
        8 => {
            if (((*igsd).buffer_end.offset_from((*igsd).buffer_ptr)
                as ::core::ffi::c_long as size_t) < 2 as size_t) as ::core::ffi::c_int
                as ::core::ffi::c_long != 0
            {
                zend_error(
                    E_WARNING,
                    b"igbinary_unserialize_long: end-of-data\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                return 1 as ::core::ffi::c_int;
            }
            let mut __z_3: *mut zval = z;
            (*__z_3).value.lval = igbinary_unserialize16(igsd) as zend_long;
            (*__z_3).u1.type_info = IS_LONG as uint32_t;
        }
        7 | 9 | 10 | 11 | 32 | 33 => {
            if (igbinary_unserialize_long(igsd, t, &raw mut tmp_long) != 0)
                as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                return 1 as ::core::ffi::c_int;
            }
            let mut __z_4: *mut zval = z;
            (*__z_4).value.lval = tmp_long;
            (*__z_4).u1.type_info = IS_LONG as uint32_t;
        }
        0 => {
            (*z).u1.type_info = IS_NULL as uint32_t;
        }
        4 => {
            (*z).u1.type_info = (if 0 as ::core::ffi::c_int != 0 {
                IS_TRUE
            } else {
                IS_FALSE
            }) as uint32_t;
        }
        5 => {
            (*z).u1.type_info = (if 1 as ::core::ffi::c_int != 0 {
                IS_TRUE
            } else {
                IS_FALSE
            }) as uint32_t;
        }
        12 => {
            if (igbinary_unserialize_double(igsd, &raw mut tmp_double) != 0)
                as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                return 1 as ::core::ffi::c_int;
            }
            let mut __z_5: *mut zval = z;
            (*__z_5).value.dval = tmp_double;
            (*__z_5).u1.type_info = IS_DOUBLE as uint32_t;
        }
        _ => {
            zend_error(
                E_WARNING,
                b"igbinary_unserialize_zval: unknown type '%02x', position %zu\0"
                    as *const u8 as *const ::core::ffi::c_char,
                t as ::core::ffi::c_uint,
                (*igsd).buffer_ptr.offset_from((*igsd).buffer) as ::core::ffi::c_long
                    as ::core::ffi::c_uint as size_t,
            );
            return 1 as ::core::ffi::c_int;
        }
    }
    return 0 as ::core::ffi::c_int;
}
pub const IGBINARY_FORMAT_VERSION: ::core::ffi::c_int = 0x2 as ::core::ffi::c_int;
pub const PHP_IGBINARY_VERSION: [::core::ffi::c_char; 11] = unsafe {
    ::core::mem::transmute::<[u8; 11], [::core::ffi::c_char; 11]>(*b"3.2.18-dev\0")
};
#[inline(always)]
unsafe extern "C" fn igbinary_zend_hash_add_or_find(
    mut ht: *mut HashTable,
    mut key: *mut zend_string,
) -> *mut zval {
    return zend_hash_lookup(ht, key as *mut zend_string) as *mut zval;
}
#[inline(always)]
unsafe extern "C" fn igbinary_zend_hash_index_add_or_find(
    mut ht: *mut HashTable,
    mut key: zend_long,
) -> *mut zval {
    return zend_hash_index_lookup(ht, key as zend_ulong) as *mut zval;
}
pub const ZEND_DEBUG: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZEND_MM_ALIGNMENT_LOG2: size_t = 3 as ::core::ffi::c_int as size_t;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const E_ERROR: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_long;
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_long;
pub const E_NOTICE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 3 as ::core::ffi::c_long;
pub const E_DEPRECATED: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 13 as ::core::ffi::c_long;
pub const ZEND_MM_CHUNK_SIZE: size_t = (2 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int = 4 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t = ZEND_MM_CHUNK_SIZE
    .wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
unsafe extern "C" fn run_static_initializers() {
    ini_entries = [
        _zend_ini_entry_def {
            name: b"igbinary.compact_strings\0" as *const u8
                as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateBool
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            mh_arg2: &raw mut igbinary_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"1\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: Some(
                zend_ini_boolean_displayer_cb
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        ::core::ffi::c_int,
                    ) -> (),
            ),
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"igbinary.unserialize_max_depth\0" as *const u8
                as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateLong
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 8 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut igbinary_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"4096\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 31]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            on_modify: None,
            mh_arg1: NULL_0,
            mh_arg2: NULL_0,
            mh_arg3: NULL_0,
            value: ::core::ptr::null::<::core::ffi::c_char>(),
            displayer: None,
            value_length: 0 as uint32_t,
            name_length: 0 as uint16_t,
            modifiable: 0 as uint8_t,
        },
    ];
    igbinary_functions = [
        _zend_function_entry {
            fname: b"igbinary_serialize\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_igbinary_serialize
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_igbinary_serialize
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"igbinary_unserialize\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_igbinary_unserialize
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_igbinary_unserialize
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 3]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: ::core::ptr::null::<::core::ffi::c_char>(),
            handler: None,
            arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
            num_args: 0 as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_igbinary_unserialize = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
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
            name: b"str\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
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
            name: b"options\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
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
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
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
            default_value: b"[]\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_igbinary_serialize = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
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
            name: b"value\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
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
    ];
}
#[used]
#[cfg_attr(target_os = "linux", link_section = ".init_array")]
#[cfg_attr(target_os = "windows", link_section = ".CRT$XIB")]
#[cfg_attr(target_os = "macos", link_section = "__DATA,__mod_init_func")]
static INIT_ARRAY: [unsafe extern "C" fn(); 1] = [run_static_initializers];
