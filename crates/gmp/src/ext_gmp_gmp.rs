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
pub struct php_unserialize_data {
    _private: [u8; 0],
}
#[repr(C)]
pub struct php_serialize_data {
    _private: [u8; 0],
}
extern "C" {
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn abs(__x: ::core::ffi::c_int) -> ::core::ffi::c_int;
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
    fn zend_std_get_properties(object: *mut zend_object) -> *mut HashTable;
    fn zend_throw_error(
        exception_ce: *mut zend_class_entry,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn zend_type_error(format: *const ::core::ffi::c_char, ...);
    fn zend_value_error(format: *const ::core::ffi::c_char, ...);
    fn zend_parse_parameters(
        num_args: uint32_t,
        type_spec: *const ::core::ffi::c_char,
        ...
    ) -> zend_result;
    fn zend_zval_type_name(arg: *const zval) -> *const ::core::ffi::c_char;
    fn zend_zval_value_name(arg: *const zval) -> *const ::core::ffi::c_char;
    fn zend_register_internal_class_with_flags(
        class_entry: *mut zend_class_entry,
        parent_ce: *mut zend_class_entry,
        flags: uint32_t,
    ) -> *mut zend_class_entry;
    fn object_properties_init(
        object: *mut zend_object,
        class_type: *mut zend_class_entry,
    );
    fn object_properties_load(object: *mut zend_object, properties: *mut HashTable);
    fn add_assoc_zval_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
        value: *mut zval,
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
    fn zend_argument_error(
        error_ce: *mut zend_class_entry,
        arg_num: uint32_t,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn zend_argument_type_error(
        arg_num: uint32_t,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn zend_argument_value_error(
        arg_num: uint32_t,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn zend_parse_arg_long_slow(
        arg: *const zval,
        dest: *mut zend_long,
        arg_num: uint32_t,
    ) -> bool;
    fn zend_parse_arg_long_weak(
        arg: *const zval,
        dest: *mut zend_long,
        arg_num: uint32_t,
    ) -> bool;
    fn zend_parse_arg_str_or_long_slow(
        arg: *mut zval,
        dest_str: *mut *mut zend_string,
        dest_long: *mut zend_long,
        arg_num: uint32_t,
    ) -> bool;
    fn zend_flf_parse_arg_long_slow(
        arg: *const zval,
        dest: *mut zend_long,
        arg_num: uint32_t,
    ) -> bool;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_emalloc(
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _safe_malloc(
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _estrndup(
        s: *const ::core::ffi::c_char,
        length: size_t,
    ) -> *mut ::core::ffi::c_char;
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_femalloc(
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    static mut zend_string_init_interned: zend_string_init_interned_func_t;
    static mut zend_empty_string: *mut zend_string;
    fn zend_hash_str_update(
        ht: *mut HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_next_index_insert(ht: *mut HashTable, pData: *mut zval) -> *mut zval;
    fn zend_hash_index_find(ht: *const HashTable, h: zend_ulong) -> *mut zval;
    fn zend_hash_copy(
        target: *mut HashTable,
        source: *const HashTable,
        pCopyConstructor: copy_ctor_func_t,
    );
    fn _zend_new_array_0() -> *mut HashTable;
    fn _zend_new_array(size: uint32_t) -> *mut HashTable;
    fn zend_new_pair(val1: *const zval, val2: *const zval) -> *mut HashTable;
    fn zend_array_dup(source: *const HashTable) -> *mut HashTable;
    fn zend_proptable_to_symtable(
        ht: *mut HashTable,
        always_duplicate: bool,
    ) -> *mut HashTable;
    fn zval_ptr_dtor(zval_ptr: *mut zval);
    fn zval_add_ref(p: *mut zval);
    fn is_numeric_str_function(
        str: *const zend_string,
        lval: *mut zend_long,
        dval: *mut ::core::ffi::c_double,
    ) -> uint8_t;
    fn zval_get_long_func(op: *const zval, is_strict: bool) -> zend_long;
    static mut executor_globals: zend_executor_globals;
    fn zend_object_std_init(object: *mut zend_object, ce: *mut zend_class_entry);
    fn zend_objects_clone_members(
        new_object: *mut zend_object,
        old_object: *mut zend_object,
    );
    fn zend_object_std_dtor(object: *mut zend_object);
    fn zend_register_long_constant(
        name: *const ::core::ffi::c_char,
        name_len: size_t,
        lval: zend_long,
        flags: ::core::ffi::c_int,
        module_number: ::core::ffi::c_int,
    ) -> *mut zend_constant;
    fn zend_register_string_constant(
        name: *const ::core::ffi::c_char,
        name_len: size_t,
        strval: *const ::core::ffi::c_char,
        flags: ::core::ffi::c_int,
        module_number: ::core::ffi::c_int,
    ) -> *mut zend_constant;
    fn __ctype_b_loc() -> *mut *const ::core::ffi::c_ushort;
    static __gmp_version: *const ::core::ffi::c_char;
    fn __gmp_randinit_mt(_: gmp_randstate_ptr);
    fn __gmp_randseed(_: gmp_randstate_ptr, _: mpz_srcptr);
    fn __gmp_randseed_ui(_: gmp_randstate_ptr, _: ::core::ffi::c_ulong);
    fn __gmp_randclear(_: gmp_randstate_ptr);
    fn __gmpz_add(_: mpz_ptr, _: mpz_srcptr, _: mpz_srcptr);
    fn __gmpz_add_ui(_: mpz_ptr, _: mpz_srcptr, _: ::core::ffi::c_ulong);
    fn __gmpz_and(_: mpz_ptr, _: mpz_srcptr, _: mpz_srcptr);
    fn __gmpz_bin_ui(_: mpz_ptr, _: mpz_srcptr, _: ::core::ffi::c_ulong);
    fn __gmpz_cdiv_q(_: mpz_ptr, _: mpz_srcptr, _: mpz_srcptr);
    fn __gmpz_cdiv_qr(_: mpz_ptr, _: mpz_ptr, _: mpz_srcptr, _: mpz_srcptr);
    fn __gmpz_cdiv_r(_: mpz_ptr, _: mpz_srcptr, _: mpz_srcptr);
    fn __gmpz_clear(_: mpz_ptr);
    fn __gmpz_clrbit(_: mpz_ptr, _: mp_bitcnt_t);
    fn __gmpz_cmp(_: mpz_srcptr, _: mpz_srcptr) -> ::core::ffi::c_int;
    fn __gmpz_cmp_ui(_: mpz_srcptr, _: ::core::ffi::c_ulong) -> ::core::ffi::c_int;
    fn __gmpz_com(_: mpz_ptr, _: mpz_srcptr);
    fn __gmpz_divexact(_: mpz_ptr, _: mpz_srcptr, _: mpz_srcptr);
    fn __gmpz_export(
        _: *mut ::core::ffi::c_void,
        _: *mut size_t,
        _: ::core::ffi::c_int,
        _: size_t,
        _: ::core::ffi::c_int,
        _: size_t,
        _: mpz_srcptr,
    ) -> *mut ::core::ffi::c_void;
    fn __gmpz_fac_ui(_: mpz_ptr, _: ::core::ffi::c_ulong);
    fn __gmpz_fdiv_q(_: mpz_ptr, _: mpz_srcptr, _: mpz_srcptr);
    fn __gmpz_fdiv_q_2exp(_: mpz_ptr, _: mpz_srcptr, _: mp_bitcnt_t);
    fn __gmpz_fdiv_qr(_: mpz_ptr, _: mpz_ptr, _: mpz_srcptr, _: mpz_srcptr);
    fn __gmpz_fdiv_r(_: mpz_ptr, _: mpz_srcptr, _: mpz_srcptr);
    fn __gmpz_fits_slong_p(_: mpz_srcptr) -> ::core::ffi::c_int;
    fn __gmpz_gcd(_: mpz_ptr, _: mpz_srcptr, _: mpz_srcptr);
    fn __gmpz_gcdext(_: mpz_ptr, _: mpz_ptr, _: mpz_ptr, _: mpz_srcptr, _: mpz_srcptr);
    fn __gmpz_get_d(_: mpz_srcptr) -> ::core::ffi::c_double;
    fn __gmpz_get_si(_: mpz_srcptr) -> ::core::ffi::c_long;
    fn __gmpz_get_str(
        _: *mut ::core::ffi::c_char,
        _: ::core::ffi::c_int,
        _: mpz_srcptr,
    ) -> *mut ::core::ffi::c_char;
    fn __gmpz_hamdist(_: mpz_srcptr, _: mpz_srcptr) -> mp_bitcnt_t;
    fn __gmpz_import(
        _: mpz_ptr,
        _: size_t,
        _: ::core::ffi::c_int,
        _: size_t,
        _: ::core::ffi::c_int,
        _: size_t,
        _: *const ::core::ffi::c_void,
    );
    fn __gmpz_init(_: mpz_ptr);
    fn __gmpz_invert(_: mpz_ptr, _: mpz_srcptr, _: mpz_srcptr) -> ::core::ffi::c_int;
    fn __gmpz_ior(_: mpz_ptr, _: mpz_srcptr, _: mpz_srcptr);
    fn __gmpz_jacobi(_: mpz_srcptr, _: mpz_srcptr) -> ::core::ffi::c_int;
    fn __gmpz_lcm(_: mpz_ptr, _: mpz_srcptr, _: mpz_srcptr);
    fn __gmpz_mod(_: mpz_ptr, _: mpz_srcptr, _: mpz_srcptr);
    fn __gmpz_mul(_: mpz_ptr, _: mpz_srcptr, _: mpz_srcptr);
    fn __gmpz_mul_2exp(_: mpz_ptr, _: mpz_srcptr, _: mp_bitcnt_t);
    fn __gmpz_nextprime(_: mpz_ptr, _: mpz_srcptr);
    fn __gmpz_perfect_power_p(_: mpz_srcptr) -> ::core::ffi::c_int;
    fn __gmpz_pow_ui(_: mpz_ptr, _: mpz_srcptr, _: ::core::ffi::c_ulong);
    fn __gmpz_powm(_: mpz_ptr, _: mpz_srcptr, _: mpz_srcptr, _: mpz_srcptr);
    fn __gmpz_probab_prime_p(_: mpz_srcptr, _: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn __gmpz_root(
        _: mpz_ptr,
        _: mpz_srcptr,
        _: ::core::ffi::c_ulong,
    ) -> ::core::ffi::c_int;
    fn __gmpz_rootrem(_: mpz_ptr, _: mpz_ptr, _: mpz_srcptr, _: ::core::ffi::c_ulong);
    fn __gmpz_scan0(_: mpz_srcptr, _: mp_bitcnt_t) -> mp_bitcnt_t;
    fn __gmpz_scan1(_: mpz_srcptr, _: mp_bitcnt_t) -> mp_bitcnt_t;
    fn __gmpz_set(_: mpz_ptr, _: mpz_srcptr);
    fn __gmpz_set_si(_: mpz_ptr, _: ::core::ffi::c_long);
    fn __gmpz_set_str(
        _: mpz_ptr,
        _: *const ::core::ffi::c_char,
        _: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn __gmpz_setbit(_: mpz_ptr, _: mp_bitcnt_t);
    fn __gmpz_sizeinbase(_: mpz_srcptr, _: ::core::ffi::c_int) -> size_t;
    fn __gmpz_sqrt(_: mpz_ptr, _: mpz_srcptr);
    fn __gmpz_sqrtrem(_: mpz_ptr, _: mpz_ptr, _: mpz_srcptr);
    fn __gmpz_sub(_: mpz_ptr, _: mpz_srcptr, _: mpz_srcptr);
    fn __gmpz_tdiv_q(_: mpz_ptr, _: mpz_srcptr, _: mpz_srcptr);
    fn __gmpz_tdiv_qr(_: mpz_ptr, _: mpz_ptr, _: mpz_srcptr, _: mpz_srcptr);
    fn __gmpz_tdiv_r(_: mpz_ptr, _: mpz_srcptr, _: mpz_srcptr);
    fn __gmpz_tstbit(_: mpz_srcptr, _: mp_bitcnt_t) -> ::core::ffi::c_int;
    fn __gmpz_urandomb(_: mpz_ptr, _: gmp_randstate_ptr, _: mp_bitcnt_t);
    fn __gmpz_urandomm(_: mpz_ptr, _: gmp_randstate_ptr, _: mpz_srcptr);
    fn __gmpz_xor(_: mpz_ptr, _: mpz_srcptr, _: mpz_srcptr);
    fn __gmpn_perfect_square_p(_: mp_srcptr, _: mp_size_t) -> ::core::ffi::c_int;
    fn __gmpn_popcount(_: mp_srcptr, _: mp_size_t) -> mp_bitcnt_t;
    fn php_info_print_table_row(num_cols: ::core::ffi::c_int, ...);
    fn php_info_print_table_start();
    fn php_info_print_table_end();
    fn php_var_serialize(
        buf: *mut smart_str,
        struc: *mut zval,
        data: *mut php_serialize_data_t,
    );
    fn php_var_unserialize(
        rval: *mut zval,
        p: *mut *const ::core::ffi::c_uchar,
        max: *const ::core::ffi::c_uchar,
        var_hash: *mut php_unserialize_data_t,
    ) -> ::core::ffi::c_int;
    fn php_var_serialize_init() -> php_serialize_data_t;
    fn php_var_serialize_destroy(d: php_serialize_data_t);
    fn php_var_unserialize_init() -> php_unserialize_data_t;
    fn php_var_unserialize_destroy(d: php_unserialize_data_t);
    fn var_tmp_var(var_hashx: *mut php_unserialize_data_t) -> *mut zval;
    fn php_random_bytes(
        bytes: *mut ::core::ffi::c_void,
        size: size_t,
        should_throw: bool,
    ) -> zend_result;
    static mut zend_ce_value_error: *mut zend_class_entry;
    static mut zend_ce_division_by_zero_error: *mut zend_class_entry;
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
    fn php_random_generate_fallback_seed() -> uint64_t;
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
pub type copy_ctor_func_t = Option<unsafe extern "C" fn(*mut zval) -> ()>;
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
pub type zend_string_init_interned_func_t = Option<
    unsafe extern "C" fn(*const ::core::ffi::c_char, size_t, bool) -> *mut zend_string,
>;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_constant {
    pub value: zval,
    pub name: *mut zend_string,
    pub filename: *mut zend_string,
    pub attributes: *mut HashTable,
}
pub type zend_constant = _zend_constant;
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
pub type mp_limb_t = ::core::ffi::c_ulong;
pub type mp_bitcnt_t = ::core::ffi::c_ulong;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __mpz_struct {
    pub _mp_alloc: ::core::ffi::c_int,
    pub _mp_size: ::core::ffi::c_int,
    pub _mp_d: *mut mp_limb_t,
}
pub type mpz_t = [__mpz_struct; 1];
pub type mp_ptr = *mut mp_limb_t;
pub type mp_srcptr = *const mp_limb_t;
pub type mp_size_t = ::core::ffi::c_long;
pub type gmp_randalg_t = ::core::ffi::c_uint;
pub const GMP_RAND_ALG_LC: gmp_randalg_t = 0;
pub const GMP_RAND_ALG_DEFAULT: gmp_randalg_t = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __gmp_randstate_struct {
    pub _mp_seed: mpz_t,
    pub _mp_alg: gmp_randalg_t,
    pub _mp_algdata: C2RustUnnamed_16,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_16 {
    pub _mp_lc: *mut ::core::ffi::c_void,
}
pub type gmp_randstate_t = [__gmp_randstate_struct; 1];
pub type mpz_srcptr = *const __mpz_struct;
pub type mpz_ptr = *mut __mpz_struct;
pub type gmp_randstate_ptr = *mut __gmp_randstate_struct;
pub type zend_gmp_globals = _zend_gmp_globals;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_gmp_globals {
    pub rand_initialized: bool,
    pub rand_state: gmp_randstate_t,
    pub zpp_arg: [mpz_t; 3],
}
pub type gmp_object = _gmp_object;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _gmp_object {
    pub num: mpz_t,
    pub std: zend_object,
}
pub type gmp_binary_op_t = Option<
    unsafe extern "C" fn(mpz_ptr, mpz_srcptr, mpz_srcptr) -> (),
>;
pub type gmp_binary_ui_op_t = Option<
    unsafe extern "C" fn(mpz_ptr, mpz_srcptr, gmp_ulong) -> (),
>;
pub type gmp_ulong = ::core::ffi::c_ulong;
pub type php_unserialize_data_t = *mut php_unserialize_data;
pub type php_serialize_data_t = *mut php_serialize_data;
pub const INT64_MAX: i64 = i64::MAX;
pub const SIZE_MAX: size_t = size_t::MAX;
pub const ZEND_LONG_MAX: zend_long = zend_long::MAX;
pub const _ZEND_TYPE_NULLABLE_BIT: ::core::ffi::c_uint = 0x2 as ::core::ffi::c_uint;
pub const IS_UNDEF: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_FALSE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const IS_TRUE: ::core::ffi::c_int = 3;
pub const IS_LONG: ::core::ffi::c_int = 4;
pub const IS_DOUBLE: ::core::ffi::c_int = 5;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const IS_OBJECT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const _IS_BOOL: ::core::ffi::c_int = 18 as ::core::ffi::c_int;
pub const _IS_NUMBER: ::core::ffi::c_int = 19;
#[inline(always)]
unsafe extern "C" fn zval_get_type(mut pz: *const zval) -> uint8_t {
    return (*pz).u1.v.type_0;
}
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
pub const IS_INTERNED_STRING_EX: ::core::ffi::c_int = IS_STRING;
pub const IS_STRING_EX: ::core::ffi::c_int = IS_STRING
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT;
pub const IS_ARRAY_EX: ::core::ffi::c_int = IS_ARRAY
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT
    | IS_TYPE_COLLECTABLE << Z_TYPE_FLAGS_SHIFT;
pub const IS_OBJECT_EX: ::core::ffi::c_int = IS_OBJECT
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT
    | IS_TYPE_COLLECTABLE << Z_TYPE_FLAGS_SHIFT;
pub const IS_STR_INTERNED: ::core::ffi::c_int = GC_IMMUTABLE;
pub const IS_STR_PERSISTENT: ::core::ffi::c_int = GC_PERSISTENT;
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
unsafe extern "C" fn zend_gc_try_delref(mut p: *mut zend_refcounted_h) {
    if php_zend_type_core::flags_are_clear((*p).u.type_info, GC_IMMUTABLE as uint32_t) {
        (*p).refcount = (*p).refcount.wrapping_sub(1);
    }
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
pub const ZEND_ACC_FINAL: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 5 as ::core::ffi::c_int;
pub const ZEND_ACC_USE_GUARDS: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 30 as ::core::ffi::c_int;
pub const ZEND_ACC_STRICT_TYPES: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 31 as ::core::ffi::c_int;
pub const ZEND_CALL_FRAME_SLOT: ::core::ffi::c_int = (::core::mem::size_of::<
    zend_execute_data,
>() as ::core::ffi::c_ulong)
    .wrapping_add(::core::mem::size_of::<zval>() as ::core::ffi::c_ulong)
    .wrapping_sub(1 as ::core::ffi::c_ulong)
    .wrapping_div(::core::mem::size_of::<zval>() as ::core::ffi::c_ulong)
    as ::core::ffi::c_int;
pub const ZEND_ADD: ::core::ffi::c_int = 1;
pub const ZEND_SUB: ::core::ffi::c_int = 2;
pub const ZEND_MUL: ::core::ffi::c_int = 3;
pub const ZEND_DIV: ::core::ffi::c_int = 4;
pub const ZEND_MOD: ::core::ffi::c_int = 5;
pub const ZEND_SL: ::core::ffi::c_int = 6;
pub const ZEND_SR: ::core::ffi::c_int = 7;
pub const ZEND_BW_OR: ::core::ffi::c_int = 9;
pub const ZEND_BW_AND: ::core::ffi::c_int = 10;
pub const ZEND_BW_XOR: ::core::ffi::c_int = 11;
pub const ZEND_POW: ::core::ffi::c_int = 12;
pub const ZEND_BW_NOT: ::core::ffi::c_int = 13;
pub const ZEND_MODULE_API_NO: ::core::ffi::c_int = 20250925 as ::core::ffi::c_int;
pub const USING_ZTS: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZEND_PARSE_PARAMS_QUIET: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn add_assoc_zval(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut value: *mut zval,
) {
    add_assoc_zval_ex(arg, key, strlen(key), value);
}
pub const ZPP_ERROR_OK: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZPP_ERROR_FAILURE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZPP_ERROR_WRONG_ARG: ::core::ffi::c_int = 9 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_long_ex(
    mut arg: *mut zval,
    mut dest: *mut zend_long,
    mut is_null: *mut bool,
    mut check_null: bool,
    mut arg_num: uint32_t,
    mut frameless: bool,
) -> bool {
    if check_null {
        *is_null = 0 as ::core::ffi::c_int != 0;
    }
    if (zval_get_type(arg) as ::core::ffi::c_int == 4 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        *dest = (*arg).value.lval;
    } else if php_zend_type_core::value_is_nonzero(check_null as ::core::ffi::c_int)
        && zval_get_type(arg) as ::core::ffi::c_int == IS_NULL
    {
        *is_null = 1 as ::core::ffi::c_int != 0;
        *dest = 0 as zend_long;
    } else if frameless {
        return zend_flf_parse_arg_long_slow(arg, dest, arg_num)
    } else {
        return zend_parse_arg_long_slow(arg, dest, arg_num)
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_long(
    mut arg: *mut zval,
    mut dest: *mut zend_long,
    mut is_null: *mut bool,
    mut check_null: bool,
    mut arg_num: uint32_t,
) -> bool {
    return zend_parse_arg_long_ex(arg, dest, is_null, check_null, arg_num, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_array_ht(
    mut arg: *const zval,
    mut dest: *mut *mut HashTable,
    mut check_null: bool,
    mut or_object: bool,
    mut separate: bool,
) -> bool {
    if (zval_get_type(arg) as ::core::ffi::c_int == 7 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        *dest = (*arg).value.arr as *mut HashTable;
    } else if php_zend_type_core::value_is_nonzero(or_object as ::core::ffi::c_int)
        && (zval_get_type(arg) as ::core::ffi::c_int == 8 as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        let mut zobj: *mut zend_object = (*arg).value.obj as *mut zend_object;
        if php_zend_type_core::value_is_nonzero(separate as ::core::ffi::c_int) && php_zend_type_core::ptr_is_present((*zobj).properties.is_null())
            && (zend_gc_refcount(&raw mut (*(*zobj).properties).gc) > 1 as uint32_t)
                as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            if (zval_gc_flags((*(*zobj).properties).gc.u.type_info)
                & ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t
                == 0) as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                zend_gc_delref(&raw mut (*(*zobj).properties).gc);
            }
            (*zobj).properties = zend_array_dup((*zobj).properties);
        }
        *dest = (*(*zobj).handlers)
            .get_properties
            .expect("non-null function pointer")(zobj);
    } else if php_zend_type_core::value_is_nonzero(check_null as ::core::ffi::c_int)
        && (php_zend_type_core::value_is_one(zval_get_type(arg) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        *dest = ::core::ptr::null_mut::<HashTable>();
    } else {
        return 0 as ::core::ffi::c_int != 0
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_str_or_long(
    mut arg: *mut zval,
    mut dest_str: *mut *mut zend_string,
    mut dest_long: *mut zend_long,
    mut is_null: *mut bool,
    mut allow_null: bool,
    mut arg_num: uint32_t,
) -> bool {
    if allow_null {
        *is_null = 0 as ::core::ffi::c_int != 0;
    }
    if (zval_get_type(arg) as ::core::ffi::c_int == 6 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        *dest_str = (*arg).value.str_0 as *mut zend_string;
    } else if (zval_get_type(arg) as ::core::ffi::c_int == 4 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        *dest_str = ::core::ptr::null_mut::<zend_string>();
        *dest_long = (*arg).value.lval;
    } else if php_zend_type_core::value_is_nonzero(allow_null as ::core::ffi::c_int)
        && (php_zend_type_core::value_is_one(zval_get_type(arg) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        *dest_str = ::core::ptr::null_mut::<zend_string>();
        *is_null = 1 as ::core::ffi::c_int != 0;
    } else {
        return zend_parse_arg_str_or_long_slow(arg, dest_str, dest_long, arg_num)
    }
    return 1 as ::core::ffi::c_int != 0;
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
unsafe extern "C" fn zend_string_safe_falloc(
    mut n: size_t,
    mut m: size_t,
    mut l: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> *mut zend_string {
    let mut ret: *mut zend_string = (if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
        _safe_malloc(
            n,
            m,
            (24 as size_t)
                .wrapping_add(l)
                .wrapping_add(1 as size_t)
                .wrapping_add(8 as ::core::ffi::c_int as size_t)
                .wrapping_sub(1 as size_t)
                & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
        )
    } else if php_zend_type_core::value_is_nonzero(fallible as ::core::ffi::c_int) {
        _safe_femalloc(
            n,
            m,
            (24 as size_t)
                .wrapping_add(l)
                .wrapping_add(1 as size_t)
                .wrapping_add(8 as ::core::ffi::c_int as size_t)
                .wrapping_sub(1 as size_t)
                & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
        )
    } else {
        _safe_emalloc(
            n,
            m,
            (24 as size_t)
                .wrapping_add(l)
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
    (*ret).len = n.wrapping_mul(m).wrapping_add(l);
    return ret;
}
#[inline(always)]
unsafe extern "C" fn zend_string_safe_alloc(
    mut n: size_t,
    mut m: size_t,
    mut l: size_t,
    mut persistent: bool,
) -> *mut zend_string {
    return zend_string_safe_falloc(n, m, l, persistent, false_0 != 0);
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
#[inline(always)]
unsafe extern "C" fn zend_hash_num_elements(mut ht: *const HashTable) -> uint32_t {
    return (*ht).nNumOfElements;
}
#[inline(always)]
unsafe extern "C" fn zval_ptr_dtor_str(mut zval_ptr: *mut zval) {
    if php_zend_type_core::value_is_nonzero((*zval_ptr).u1.v.type_flags as ::core::ffi::c_int)
        && zval_delref_p(zval_ptr) == 0
    {
        _efree((*zval_ptr).value.str_0 as *mut ::core::ffi::c_void);
    }
}
#[inline(always)]
unsafe extern "C" fn zval_get_long(mut op: *const zval) -> zend_long {
    return if (zval_get_type(op) as ::core::ffi::c_int == 4 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        (*op).value.lval
    } else {
        zval_get_long_func(op, false_0 != 0)
    };
}
pub const ZEND_UNCOMPARABLE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_object_properties_size(
    mut ce: *mut zend_class_entry,
) -> size_t {
    return (::core::mem::size_of::<zval>() as size_t)
        .wrapping_mul(
            ((*ce).default_properties_count
                - (if php_zend_type_core::flags_any_set((*ce).ce_flags, ZEND_ACC_USE_GUARDS as uint32_t) {
                    0 as ::core::ffi::c_int
                } else {
                    1 as ::core::ffi::c_int
                })) as size_t,
        );
}
#[inline(always)]
unsafe extern "C" fn zend_object_alloc(
    mut obj_size: size_t,
    mut ce: *mut zend_class_entry,
) -> *mut ::core::ffi::c_void {
    let mut obj: *mut ::core::ffi::c_void = if 0 != 0 {
        if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 8 as size_t {
            _emalloc_8()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 16 as size_t
        {
            _emalloc_16()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 24 as size_t
        {
            _emalloc_24()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 32 as size_t
        {
            _emalloc_32()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 40 as size_t
        {
            _emalloc_40()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 48 as size_t
        {
            _emalloc_48()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 56 as size_t
        {
            _emalloc_56()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 64 as size_t
        {
            _emalloc_64()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 80 as size_t
        {
            _emalloc_80()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 96 as size_t
        {
            _emalloc_96()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 112 as size_t
        {
            _emalloc_112()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 128 as size_t
        {
            _emalloc_128()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 160 as size_t
        {
            _emalloc_160()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 192 as size_t
        {
            _emalloc_192()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 224 as size_t
        {
            _emalloc_224()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 256 as size_t
        {
            _emalloc_256()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 320 as size_t
        {
            _emalloc_320()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 384 as size_t
        {
            _emalloc_384()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 448 as size_t
        {
            _emalloc_448()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 512 as size_t
        {
            _emalloc_512()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 640 as size_t
        {
            _emalloc_640()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 768 as size_t
        {
            _emalloc_768()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce)) <= 896 as size_t
        {
            _emalloc_896()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce))
            <= 1024 as size_t
        {
            _emalloc_1024()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce))
            <= 1280 as size_t
        {
            _emalloc_1280()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce))
            <= 1536 as size_t
        {
            _emalloc_1536()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce))
            <= 1792 as size_t
        {
            _emalloc_1792()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce))
            <= 2048 as size_t
        {
            _emalloc_2048()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce))
            <= 2560 as size_t
        {
            _emalloc_2560()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce))
            <= 3072 as size_t
        {
            _emalloc_3072()
        } else if obj_size.wrapping_add(zend_object_properties_size(ce))
            <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(obj_size.wrapping_add(zend_object_properties_size(ce)))
        } else {
            _emalloc_huge(obj_size.wrapping_add(zend_object_properties_size(ce)))
        }
    } else {
        _emalloc(obj_size.wrapping_add(zend_object_properties_size(ce)))
    };
    memset(
        obj,
        0 as ::core::ffi::c_int,
        obj_size.wrapping_sub(::core::mem::size_of::<zend_object>() as size_t),
    );
    return obj;
}
pub const GMP_LIMB_BITS: ::core::ffi::c_int = 64 as ::core::ffi::c_int;
pub const GMP_NAIL_BITS: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const GMP_NUMB_BITS: ::core::ffi::c_int = GMP_LIMB_BITS - GMP_NAIL_BITS;
#[inline]
unsafe extern "C" fn __gmpz_abs(mut __gmp_w: mpz_ptr, mut __gmp_u: mpz_srcptr) {
    if __gmp_w != __gmp_u as mpz_ptr {
        __gmpz_set(__gmp_w, __gmp_u);
    }
    (*__gmp_w)._mp_size = if (*__gmp_w)._mp_size >= 0 as ::core::ffi::c_int {
        (*__gmp_w)._mp_size
    } else {
        -(*__gmp_w)._mp_size
    };
}
#[inline]
unsafe extern "C" fn __gmpz_get_ui(mut __gmp_z: mpz_srcptr) -> ::core::ffi::c_ulong {
    let mut __gmp_p: mp_ptr = (*__gmp_z)._mp_d as mp_ptr;
    let mut __gmp_n: mp_size_t = (*__gmp_z)._mp_size as mp_size_t;
    let mut __gmp_l: mp_limb_t = *__gmp_p.offset(0 as ::core::ffi::c_int as isize);
    return if php_zend_type_core::value_is_nonzero(__gmp_n) {
        __gmp_l as ::core::ffi::c_ulong
    } else {
        0 as ::core::ffi::c_ulong
    };
}
#[inline]
unsafe extern "C" fn __gmpz_neg(mut __gmp_w: mpz_ptr, mut __gmp_u: mpz_srcptr) {
    if __gmp_w != __gmp_u as mpz_ptr {
        __gmpz_set(__gmp_w, __gmp_u);
    }
    (*__gmp_w)._mp_size = -(*__gmp_w)._mp_size;
}
#[inline]
unsafe extern "C" fn __gmpz_perfect_square_p(
    mut __gmp_a: mpz_srcptr,
) -> ::core::ffi::c_int {
    let mut __gmp_asize: mp_size_t = 0;
    let mut __gmp_result: ::core::ffi::c_int = 0;
    __gmp_asize = (*__gmp_a)._mp_size as mp_size_t;
    __gmp_result = (php_zend_type_core::value_is_nonnegative(__gmp_asize)) as ::core::ffi::c_int;
    if ((php_zend_type_core::value_is_positive(__gmp_asize)) as ::core::ffi::c_int != 0 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        __gmp_result = __gmpn_perfect_square_p(
            (*__gmp_a)._mp_d as mp_srcptr,
            __gmp_asize,
        );
    }
    return __gmp_result;
}
#[inline]
unsafe extern "C" fn __gmpz_popcount(mut __gmp_u: mpz_srcptr) -> mp_bitcnt_t {
    let mut __gmp_usize: mp_size_t = 0;
    let mut __gmp_result: mp_bitcnt_t = 0;
    __gmp_usize = (*__gmp_u)._mp_size as mp_size_t;
    __gmp_result = if php_zend_type_core::value_is_negative(__gmp_usize) {
        !(0 as ::core::ffi::c_int as mp_bitcnt_t)
    } else {
        0 as ::core::ffi::c_int as mp_bitcnt_t
    };
    if ((php_zend_type_core::value_is_positive(__gmp_usize)) as ::core::ffi::c_int != 0 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        __gmp_result = __gmpn_popcount((*__gmp_u)._mp_d as mp_srcptr, __gmp_usize);
    }
    return __gmp_result;
}
pub const GMP_ROUND_ZERO: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const GMP_ROUND_PLUSINF: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const GMP_ROUND_MINUSINF: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const GMP_MSW_FIRST: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_int;
pub const GMP_LSW_FIRST: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_int;
pub const GMP_LITTLE_ENDIAN: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 2 as ::core::ffi::c_int;
pub const GMP_BIG_ENDIAN: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 3 as ::core::ffi::c_int;
pub const GMP_NATIVE_ENDIAN: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 4 as ::core::ffi::c_int;
#[no_mangle]
pub static mut gmp_globals: zend_gmp_globals = _zend_gmp_globals {
    rand_initialized: false,
    rand_state: [__gmp_randstate_struct {
        _mp_seed: [__mpz_struct {
            _mp_alloc: 0,
            _mp_size: 0,
            _mp_d: ::core::ptr::null::<mp_limb_t>() as *mut mp_limb_t,
        }; 1],
        _mp_alg: GMP_RAND_ALG_DEFAULT,
        _mp_algdata: C2RustUnnamed_16 {
            _mp_lc: ::core::ptr::null::<::core::ffi::c_void>()
                as *mut ::core::ffi::c_void,
        },
    }; 1],
    zpp_arg: [[__mpz_struct {
        _mp_alloc: 0,
        _mp_size: 0,
        _mp_d: ::core::ptr::null::<mp_limb_t>() as *mut mp_limb_t,
    }; 1]; 3],
};
#[no_mangle]
pub static mut gmp_module_entry: zend_module_entry = unsafe {
    _zend_module_entry {
        size: ::core::mem::size_of::<zend_module_entry>() as ::core::ffi::c_ushort,
        zend_api: ZEND_MODULE_API_NO as ::core::ffi::c_uint,
        zend_debug: ZEND_DEBUG as ::core::ffi::c_uchar,
        zts: USING_ZTS as ::core::ffi::c_uchar,
        ini_entry: ::core::ptr::null::<_zend_ini_entry>(),
        deps: ::core::ptr::null::<_zend_module_dep>(),
        name: b"gmp\0" as *const u8 as *const ::core::ffi::c_char,
        functions: &raw const ext_functions as *const _zend_function_entry,
        module_startup_func: Some(
            zm_startup_gmp
                as unsafe extern "C" fn(
                    ::core::ffi::c_int,
                    ::core::ffi::c_int,
                ) -> zend_result,
        ),
        module_shutdown_func: None,
        request_startup_func: None,
        request_shutdown_func: Some(
            zm_deactivate_gmp
                as unsafe extern "C" fn(
                    ::core::ffi::c_int,
                    ::core::ffi::c_int,
                ) -> zend_result,
        ),
        info_func: Some(
            zm_info_gmp as unsafe extern "C" fn(*mut zend_module_entry) -> (),
        ),
        version: PHP_GMP_VERSION.as_ptr(),
        globals_size: ::core::mem::size_of::<zend_gmp_globals>() as size_t,
        globals_ptr: &raw const gmp_globals as *mut zend_gmp_globals
            as *mut ::core::ffi::c_void,
        globals_ctor: ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut zend_gmp_globals) -> ()>,
            Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
        >(
            Some(
                zm_globals_ctor_gmp as unsafe extern "C" fn(*mut zend_gmp_globals) -> (),
            ),
        ),
        globals_dtor: ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut zend_gmp_globals) -> ()>,
            Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
        >(
            Some(
                zm_globals_dtor_gmp as unsafe extern "C" fn(*mut zend_gmp_globals) -> (),
            ),
        ),
        post_deactivate_func: None,
        module_started: 0 as ::core::ffi::c_int,
        type_0: 0 as ::core::ffi::c_uchar,
        handle: NULL_0,
        module_number: 0 as ::core::ffi::c_int,
        build_id: b"API20250925,NTS\0" as *const u8 as *const ::core::ffi::c_char,
    }
};
static mut gmp_ce: *mut zend_class_entry = ::core::ptr::null::<zend_class_entry>()
    as *mut zend_class_entry;
static mut gmp_object_handlers: zend_object_handlers = _zend_object_handlers {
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
pub unsafe extern "C" fn php_gmp_class_entry() -> *mut zend_class_entry {
    return gmp_ce;
}
pub const GMP_MAX_BASE: ::core::ffi::c_int = 62 as ::core::ffi::c_int;
unsafe extern "C" fn gmp_zend_parse_arg_into_mpz_ex(
    mut arg: *mut zval,
    mut destination_mpz_ptr: *mut mpz_ptr,
    mut arg_num: uint32_t,
    mut is_operator: bool,
) -> bool {
    if (zval_get_type(arg) as ::core::ffi::c_int == 8 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if ((*(*arg).value.obj).ce == gmp_ce) as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
        {
            *destination_mpz_ptr = &raw mut (*(php_gmp_object_from_zend_object
                as unsafe extern "C" fn(
                    *mut zend_object,
                ) -> *mut gmp_object)((*arg).value.obj as *mut zend_object))
                .num as *mut __mpz_struct as mpz_ptr;
            return true_0 != 0;
        }
        return false_0 != 0;
    }
    *destination_mpz_ptr = &raw mut *(&raw mut gmp_globals.zpp_arg as *mut mpz_t)
        .offset(arg_num.wrapping_sub(1 as uint32_t) as isize) as *mut __mpz_struct
        as mpz_ptr;
    if zval_get_type(arg) as ::core::ffi::c_int == IS_STRING {
        return convert_zstr_to_gmp(
            *destination_mpz_ptr,
            (*arg).value.str_0,
            0 as zend_long,
            (if php_zend_type_core::value_is_nonzero(is_operator as ::core::ffi::c_int) {
                0 as uint32_t
            } else {
                arg_num
            }),
        ) as ::core::ffi::c_int != FAILURE as ::core::ffi::c_int;
    }
    if zval_get_type(arg) as ::core::ffi::c_int == IS_LONG {
        __gmpz_set_si(*destination_mpz_ptr, (*arg).value.lval as ::core::ffi::c_long);
        return true_0 != 0;
    }
    if !(php_zend_type_core::ptr_is_present((*executor_globals.current_execute_data).prev_execute_data.is_null())
        && !(*(*executor_globals.current_execute_data).prev_execute_data).func.is_null()
        && (*(*(*executor_globals.current_execute_data).prev_execute_data).func).common.fn_flags & ZEND_ACC_STRICT_TYPES as uint32_t != 0 as uint32_t)
    {
        let mut lval: zend_long = 0 as zend_long;
        if php_zend_type_core::value_is_nonzero(is_operator as ::core::ffi::c_int)
            && zval_get_type(arg) as ::core::ffi::c_int == IS_NULL
        {
            return false_0 != 0;
        }
        if !zend_parse_arg_long_weak(arg, &raw mut lval, arg_num) {
            return false_0 != 0;
        }
        __gmpz_set_si(*destination_mpz_ptr, lval as ::core::ffi::c_long);
        return true_0 != 0;
    }
    return false_0 != 0;
}
unsafe extern "C" fn gmp_zend_parse_arg_into_mpz(
    mut arg: *mut zval,
    mut destination_mpz_ptr: *mut mpz_ptr,
    mut arg_num: uint32_t,
) -> bool {
    return gmp_zend_parse_arg_into_mpz_ex(
        arg,
        destination_mpz_ptr,
        arg_num,
        false_0 != 0,
    );
}
unsafe extern "C" fn gmp_free_object_storage(mut obj: *mut zend_object) {
    let mut intern: *mut gmp_object = php_gmp_object_from_zend_object(obj);
    __gmpz_clear(&raw mut (*intern).num as mpz_ptr);
    zend_object_std_dtor(&raw mut (*intern).std);
}
#[inline]
unsafe extern "C" fn gmp_create_object_ex(
    mut ce: *mut zend_class_entry,
    mut gmpnum_target: *mut mpz_ptr,
) -> *mut zend_object {
    let mut intern: *mut gmp_object = zend_object_alloc(
        ::core::mem::size_of::<gmp_object>() as size_t,
        ce,
    ) as *mut gmp_object;
    zend_object_std_init(&raw mut (*intern).std, ce);
    object_properties_init(&raw mut (*intern).std, ce);
    __gmpz_init(&raw mut (*intern).num as mpz_ptr);
    *gmpnum_target = &raw mut (*intern).num as *mut __mpz_struct as mpz_ptr;
    return &raw mut (*intern).std;
}
unsafe extern "C" fn gmp_create_object(
    mut ce: *mut zend_class_entry,
) -> *mut zend_object {
    let mut gmpnum_dummy: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    return gmp_create_object_ex(ce, &raw mut gmpnum_dummy);
}
#[inline]
unsafe extern "C" fn gmp_create(mut target: *mut zval, mut gmpnum_target: *mut mpz_ptr) {
    let mut __z: *mut zval = target;
    (*__z).value.obj = gmp_create_object_ex(gmp_ce, gmpnum_target) as *mut zend_object;
    (*__z).u1.type_info = IS_OBJECT_EX as uint32_t;
}
unsafe extern "C" fn gmp_cast_object(
    mut readobj: *mut zend_object,
    mut writeobj: *mut zval,
    mut type_0: ::core::ffi::c_int,
) -> zend_result {
    let mut gmpnum: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    match type_0 {
        IS_STRING => {
            gmpnum = &raw mut (*(php_gmp_object_from_zend_object
                as unsafe extern "C" fn(*mut zend_object) -> *mut gmp_object)(readobj))
                .num as *mut __mpz_struct as mpz_ptr;
            gmp_strval(writeobj, gmpnum as *mut __mpz_struct, 10 as ::core::ffi::c_int);
            return SUCCESS;
        }
        IS_LONG => {
            gmpnum = &raw mut (*(php_gmp_object_from_zend_object
                as unsafe extern "C" fn(*mut zend_object) -> *mut gmp_object)(readobj))
                .num as *mut __mpz_struct as mpz_ptr;
            let mut __z: *mut zval = writeobj;
            (*__z).value.lval = __gmpz_get_si(gmpnum as mpz_srcptr) as zend_long;
            (*__z).u1.type_info = IS_LONG as uint32_t;
            return SUCCESS;
        }
        IS_DOUBLE => {
            gmpnum = &raw mut (*(php_gmp_object_from_zend_object
                as unsafe extern "C" fn(*mut zend_object) -> *mut gmp_object)(readobj))
                .num as *mut __mpz_struct as mpz_ptr;
            let mut __z_0: *mut zval = writeobj;
            (*__z_0).value.dval = __gmpz_get_d(gmpnum as mpz_srcptr);
            (*__z_0).u1.type_info = IS_DOUBLE as uint32_t;
            return SUCCESS;
        }
        _IS_NUMBER => {
            gmpnum = &raw mut (*(php_gmp_object_from_zend_object
                as unsafe extern "C" fn(*mut zend_object) -> *mut gmp_object)(readobj))
                .num as *mut __mpz_struct as mpz_ptr;
            if __gmpz_fits_slong_p(gmpnum as mpz_srcptr) != 0 {
                let mut __z_1: *mut zval = writeobj;
                (*__z_1).value.lval = __gmpz_get_si(gmpnum as mpz_srcptr) as zend_long;
                (*__z_1).u1.type_info = IS_LONG as uint32_t;
            } else {
                let mut __z_2: *mut zval = writeobj;
                (*__z_2).value.dval = __gmpz_get_d(gmpnum as mpz_srcptr);
                (*__z_2).u1.type_info = IS_DOUBLE as uint32_t;
            }
            return SUCCESS;
        }
        _IS_BOOL => {
            gmpnum = &raw mut (*(php_gmp_object_from_zend_object
                as unsafe extern "C" fn(*mut zend_object) -> *mut gmp_object)(readobj))
                .num as *mut __mpz_struct as mpz_ptr;
            (*writeobj).u1.type_info = (if (if (*gmpnum)._mp_size
                < 0 as ::core::ffi::c_int
            {
                -(1 as ::core::ffi::c_int)
            } else {
                ((*gmpnum)._mp_size > 0 as ::core::ffi::c_int) as ::core::ffi::c_int
            }) != 0 as ::core::ffi::c_int
            {
                IS_TRUE
            } else {
                IS_FALSE
            }) as uint32_t;
            return SUCCESS;
        }
        _ => return FAILURE,
    };
}
unsafe extern "C" fn gmp_get_debug_info(
    mut obj: *mut zend_object,
    mut is_temp: *mut ::core::ffi::c_int,
) -> *mut HashTable {
    let mut ht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut props: *mut HashTable = zend_std_get_properties(obj);
    let mut gmpnum: mpz_ptr = &raw mut (*(php_gmp_object_from_zend_object
        as unsafe extern "C" fn(*mut zend_object) -> *mut gmp_object)(obj))
        .num as mpz_ptr;
    let mut zv: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    *is_temp = 1 as ::core::ffi::c_int;
    ht = zend_array_dup(props);
    gmp_strval(&raw mut zv, gmpnum as *mut __mpz_struct, 10 as ::core::ffi::c_int);
    zend_hash_str_update(
        ht,
        b"num\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
            .wrapping_sub(1 as size_t),
        &raw mut zv,
    );
    return ht;
}
unsafe extern "C" fn gmp_clone_obj(mut obj: *mut zend_object) -> *mut zend_object {
    let mut old_object: *mut gmp_object = php_gmp_object_from_zend_object(obj);
    let mut new_object: *mut gmp_object = php_gmp_object_from_zend_object(
        gmp_create_object((*obj).ce as *mut zend_class_entry),
    );
    zend_objects_clone_members(&raw mut (*new_object).std, &raw mut (*old_object).std);
    __gmpz_set(
        &raw mut (*new_object).num as mpz_ptr,
        &raw mut (*old_object).num as *mut __mpz_struct as mpz_srcptr,
    );
    return &raw mut (*new_object).std;
}
unsafe extern "C" fn binop_operator_helper(
    mut gmp_op: gmp_binary_op_t,
    mut return_value: *mut zval,
    mut op1: *mut zval,
    mut op2: *mut zval,
) -> zend_result {
    let mut gmp_op1: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    let mut gmp_op2: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    let mut gmp_result: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    if !gmp_zend_parse_arg_into_mpz_ex(
        op1,
        &raw mut gmp_op1,
        1 as uint32_t,
        true_0 != 0,
    ) {
        if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
            zend_type_error(
                b"Number must be of type GMP|string|int, %s given\0" as *const u8
                    as *const ::core::ffi::c_char,
                zend_zval_value_name(op1),
            );
        }
        return FAILURE;
    }
    if !gmp_zend_parse_arg_into_mpz_ex(
        op2,
        &raw mut gmp_op2,
        2 as uint32_t,
        true_0 != 0,
    ) {
        if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
            zend_type_error(
                b"Number must be of type GMP|string|int, %s given\0" as *const u8
                    as *const ::core::ffi::c_char,
                zend_zval_value_name(op2),
            );
        }
        return FAILURE;
    }
    if gmp_op
        == Some(
            __gmpz_tdiv_q as unsafe extern "C" fn(mpz_ptr, mpz_srcptr, mpz_srcptr) -> (),
        )
        && (if 0 != 0 && 0 as ::core::ffi::c_int == 0 as ::core::ffi::c_int {
            (if (*gmp_op2)._mp_size < 0 as ::core::ffi::c_int {
                -(1 as ::core::ffi::c_int)
            } else {
                ((*gmp_op2)._mp_size > 0 as ::core::ffi::c_int) as ::core::ffi::c_int
            })
        } else {
            __gmpz_cmp_ui(gmp_op2 as mpz_srcptr, 0 as ::core::ffi::c_ulong)
        }) == 0 as ::core::ffi::c_int
    {
        zend_throw_exception_ex(
            zend_ce_division_by_zero_error,
            0 as zend_long,
            b"Division by zero\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return FAILURE;
    }
    if gmp_op
        == Some(
            __gmpz_mod as unsafe extern "C" fn(mpz_ptr, mpz_srcptr, mpz_srcptr) -> (),
        )
        && (if 0 != 0 && 0 as ::core::ffi::c_int == 0 as ::core::ffi::c_int {
            (if (*gmp_op2)._mp_size < 0 as ::core::ffi::c_int {
                -(1 as ::core::ffi::c_int)
            } else {
                ((*gmp_op2)._mp_size > 0 as ::core::ffi::c_int) as ::core::ffi::c_int
            })
        } else {
            __gmpz_cmp_ui(gmp_op2 as mpz_srcptr, 0 as ::core::ffi::c_ulong)
        }) == 0 as ::core::ffi::c_int
    {
        zend_throw_exception_ex(
            zend_ce_division_by_zero_error,
            0 as zend_long,
            b"Modulo by zero\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return FAILURE;
    }
    gmp_create(return_value, &raw mut gmp_result);
    gmp_op
        .expect(
            "non-null function pointer",
        )(gmp_result, gmp_op1 as mpz_srcptr, gmp_op2 as mpz_srcptr);
    return SUCCESS;
}
unsafe extern "C" fn shift_operator_helper(
    mut op: gmp_binary_ui_op_t,
    mut return_value: *mut zval,
    mut op1: *mut zval,
    mut op2: *mut zval,
    mut opcode: uint8_t,
) -> zend_result {
    let mut op_sigil: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut current_block: u64;
    let mut shift: zend_long = 0 as zend_long;
    if (zval_get_type(op2) as ::core::ffi::c_int != 4 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if !(zval_get_type(op2) as ::core::ffi::c_int == 8 as ::core::ffi::c_int
            && (*(*op2).value.obj).ce == gmp_ce) as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
        {
            match zval_get_type(op2) as ::core::ffi::c_int {
                IS_DOUBLE => {
                    current_block = 5683539577707478019;
                    match current_block {
                        7795248288284448892 => {
                            if is_numeric_str_function(
                                (*op2).value.str_0,
                                &raw mut shift,
                                ::core::ptr::null_mut::<::core::ffi::c_double>(),
                            ) as ::core::ffi::c_int != IS_LONG
                            {
                                zend_value_error(
                                    b"Number is not an integer string\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                );
                                return FAILURE;
                            }
                        }
                        _ => {
                            shift = zval_get_long(op2);
                            if php_zend_type_core::ptr_is_present(executor_globals.exception.is_null())
                                as ::core::ffi::c_int as ::core::ffi::c_long != 0
                            {
                                return FAILURE;
                            }
                        }
                    }
                    current_block = 12800627514080957624;
                }
                IS_STRING => {
                    current_block = 7795248288284448892;
                    match current_block {
                        7795248288284448892 => {
                            if is_numeric_str_function(
                                (*op2).value.str_0,
                                &raw mut shift,
                                ::core::ptr::null_mut::<::core::ffi::c_double>(),
                            ) as ::core::ffi::c_int != IS_LONG
                            {
                                zend_value_error(
                                    b"Number is not an integer string\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                );
                                return FAILURE;
                            }
                        }
                        _ => {
                            shift = zval_get_long(op2);
                            if php_zend_type_core::ptr_is_present(executor_globals.exception.is_null())
                                as ::core::ffi::c_int as ::core::ffi::c_long != 0
                            {
                                return FAILURE;
                            }
                        }
                    }
                    current_block = 12800627514080957624;
                }
                _ => {
                    current_block = 11307063007268554308;
                }
            }
        } else {
            shift = zval_get_long(op2);
            current_block = 12800627514080957624;
        }
    } else {
        shift = (*op2).value.lval;
        current_block = 12800627514080957624;
    }
    match current_block {
        12800627514080957624 => {
            if php_zend_type_core::value_is_negative(shift) {
                zend_throw_error(
                    zend_ce_value_error as *mut zend_class_entry,
                    b"%s must be greater than or equal to 0\0" as *const u8
                        as *const ::core::ffi::c_char,
                    if opcode as ::core::ffi::c_int == ZEND_POW {
                        b"Exponent\0" as *const u8 as *const ::core::ffi::c_char
                    } else {
                        b"Shift\0" as *const u8 as *const ::core::ffi::c_char
                    },
                );
                (*return_value).u1.type_info = IS_UNDEF as uint32_t;
                return FAILURE;
            } else {
                let mut gmpnum_op: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
                let mut gmpnum_result: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
                if gmp_zend_parse_arg_into_mpz_ex(
                    op1,
                    &raw mut gmpnum_op,
                    1 as uint32_t,
                    true_0 != 0,
                ) {
                    gmp_create(return_value, &raw mut gmpnum_result);
                    op
                        .expect(
                            "non-null function pointer",
                        )(gmpnum_result, gmpnum_op as mpz_srcptr, shift as gmp_ulong);
                    return SUCCESS;
                }
            }
        }
        _ => {}
    }
    op_sigil = ::core::ptr::null::<::core::ffi::c_char>();
    match opcode as ::core::ffi::c_int {
        ZEND_POW => {
            op_sigil = b"**\0" as *const u8 as *const ::core::ffi::c_char;
        }
        ZEND_SL => {
            op_sigil = b"<<\0" as *const u8 as *const ::core::ffi::c_char;
        }
        ZEND_SR => {
            op_sigil = b">>\0" as *const u8 as *const ::core::ffi::c_char;
        }
        _ => {
            unreachable!();
        }
    }
    zend_type_error(
        b"Unsupported operand types: %s %s %s\0" as *const u8
            as *const ::core::ffi::c_char,
        zend_zval_type_name(op1),
        op_sigil,
        zend_zval_type_name(op2),
    );
    return FAILURE;
}
unsafe extern "C" fn gmp_do_operation_ex(
    mut opcode: uint8_t,
    mut result: *mut zval,
    mut op1: *mut zval,
    mut op2: *mut zval,
) -> zend_result {
    let mut gmp_result: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    match opcode as ::core::ffi::c_int {
        ZEND_ADD => {
            return binop_operator_helper(
                Some(
                    __gmpz_add
                        as unsafe extern "C" fn(mpz_ptr, mpz_srcptr, mpz_srcptr) -> (),
                ),
                result,
                op1,
                op2,
            );
        }
        ZEND_SUB => {
            return binop_operator_helper(
                Some(
                    __gmpz_sub
                        as unsafe extern "C" fn(mpz_ptr, mpz_srcptr, mpz_srcptr) -> (),
                ),
                result,
                op1,
                op2,
            );
        }
        ZEND_MUL => {
            return binop_operator_helper(
                Some(
                    __gmpz_mul
                        as unsafe extern "C" fn(mpz_ptr, mpz_srcptr, mpz_srcptr) -> (),
                ),
                result,
                op1,
                op2,
            );
        }
        ZEND_POW => {
            return shift_operator_helper(
                Some(
                    __gmpz_pow_ui
                        as unsafe extern "C" fn(
                            mpz_ptr,
                            mpz_srcptr,
                            ::core::ffi::c_ulong,
                        ) -> (),
                ),
                result,
                op1,
                op2,
                opcode,
            );
        }
        ZEND_DIV => {
            return binop_operator_helper(
                Some(
                    __gmpz_tdiv_q
                        as unsafe extern "C" fn(mpz_ptr, mpz_srcptr, mpz_srcptr) -> (),
                ),
                result,
                op1,
                op2,
            );
        }
        ZEND_MOD => {
            return binop_operator_helper(
                Some(
                    __gmpz_mod
                        as unsafe extern "C" fn(mpz_ptr, mpz_srcptr, mpz_srcptr) -> (),
                ),
                result,
                op1,
                op2,
            );
        }
        ZEND_SL => {
            return shift_operator_helper(
                Some(
                    __gmpz_mul_2exp
                        as unsafe extern "C" fn(mpz_ptr, mpz_srcptr, mp_bitcnt_t) -> (),
                ),
                result,
                op1,
                op2,
                opcode,
            );
        }
        ZEND_SR => {
            return shift_operator_helper(
                Some(
                    __gmpz_fdiv_q_2exp
                        as unsafe extern "C" fn(mpz_ptr, mpz_srcptr, mp_bitcnt_t) -> (),
                ),
                result,
                op1,
                op2,
                opcode,
            );
        }
        ZEND_BW_OR => {
            return binop_operator_helper(
                Some(
                    __gmpz_ior
                        as unsafe extern "C" fn(mpz_ptr, mpz_srcptr, mpz_srcptr) -> (),
                ),
                result,
                op1,
                op2,
            );
        }
        ZEND_BW_AND => {
            return binop_operator_helper(
                Some(
                    __gmpz_and
                        as unsafe extern "C" fn(mpz_ptr, mpz_srcptr, mpz_srcptr) -> (),
                ),
                result,
                op1,
                op2,
            );
        }
        ZEND_BW_XOR => {
            return binop_operator_helper(
                Some(
                    __gmpz_xor
                        as unsafe extern "C" fn(mpz_ptr, mpz_srcptr, mpz_srcptr) -> (),
                ),
                result,
                op1,
                op2,
            );
        }
        ZEND_BW_NOT => {
            gmp_create(result, &raw mut gmp_result);
            __gmpz_com(
                gmp_result,
                &raw mut (*(php_gmp_object_from_zend_object
                    as unsafe extern "C" fn(
                        *mut zend_object,
                    ) -> *mut gmp_object)((*op1).value.obj as *mut zend_object))
                    .num as *mut __mpz_struct as mpz_srcptr,
            );
            return SUCCESS;
        }
        _ => return FAILURE,
    };
}
unsafe extern "C" fn gmp_do_operation(
    mut opcode: uint8_t,
    mut result: *mut zval,
    mut op1: *mut zval,
    mut op2: *mut zval,
) -> zend_result {
    let mut op1_copy: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    if result == op1 {
        let mut _z1: *mut zval = &raw mut op1_copy;
        let mut _z2: *const zval = op1;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
        op1 = &raw mut op1_copy;
    }
    let mut retval: zend_result = gmp_do_operation_ex(opcode, result, op1, op2);
    if retval as ::core::ffi::c_int == SUCCESS as ::core::ffi::c_int
        && op1 == &raw mut op1_copy
    {
        zval_ptr_dtor(op1 as *mut zval);
    }
    return retval;
}
unsafe extern "C" fn gmp_compare(
    mut op1: *mut zval,
    mut op2: *mut zval,
) -> ::core::ffi::c_int {
    let mut gmp_op1: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    let mut gmp_op2: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    let mut status: bool = false_0 != 0;
    status = gmp_zend_parse_arg_into_mpz_ex(
        op1,
        &raw mut gmp_op1,
        1 as uint32_t,
        true_0 != 0,
    );
    if !status {
        if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
            zend_type_error(
                b"Number must be of type GMP|string|int, %s given\0" as *const u8
                    as *const ::core::ffi::c_char,
                zend_zval_value_name(op1),
            );
        }
        return ZEND_UNCOMPARABLE;
    }
    status = gmp_zend_parse_arg_into_mpz_ex(
        op2,
        &raw mut gmp_op2,
        2 as uint32_t,
        true_0 != 0,
    );
    if !status {
        if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
            zend_type_error(
                b"Number must be of type GMP|string|int, %s given\0" as *const u8
                    as *const ::core::ffi::c_char,
                zend_zval_value_name(op2),
            );
        }
        return ZEND_UNCOMPARABLE;
    }
    let mut ret: ::core::ffi::c_int = __gmpz_cmp(
        gmp_op1 as mpz_srcptr,
        gmp_op2 as mpz_srcptr,
    );
    return if ret == 0 as ::core::ffi::c_int {
        0 as ::core::ffi::c_int
    } else if ret < 0 as ::core::ffi::c_int {
        -(1 as ::core::ffi::c_int)
    } else {
        1 as ::core::ffi::c_int
    };
}
unsafe extern "C" fn gmp_serialize(
    mut object: *mut zval,
    mut buffer: *mut *mut ::core::ffi::c_uchar,
    mut buf_len: *mut size_t,
    mut data: *mut zend_serialize_data,
) -> ::core::ffi::c_int {
    let mut gmpnum: mpz_ptr = &raw mut (*(php_gmp_object_from_zend_object
        as unsafe extern "C" fn(
            *mut zend_object,
        ) -> *mut gmp_object)((*object).value.obj as *mut zend_object))
        .num as mpz_ptr;
    let mut buf: smart_str = smart_str {
        s: ::core::ptr::null_mut::<zend_string>(),
        a: 0,
    };
    let mut zv: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut serialize_data: php_serialize_data_t = ::core::ptr::null_mut::<
        php_serialize_data,
    >();
    serialize_data = php_var_serialize_init();
    gmp_strval(&raw mut zv, gmpnum as *mut __mpz_struct, 10 as ::core::ffi::c_int);
    php_var_serialize(&raw mut buf, &raw mut zv, &raw mut serialize_data);
    zval_ptr_dtor_str(&raw mut zv);
    let mut __arr: *mut zend_array = zend_std_get_properties(
        (*object).value.obj as *mut zend_object,
    ) as *mut zend_array;
    let mut __z: *mut zval = &raw mut zv;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    php_var_serialize(&raw mut buf, &raw mut zv, &raw mut serialize_data);
    php_var_serialize_destroy(serialize_data);
    *buffer = _estrndup(&raw mut (*buf.s).val as *mut ::core::ffi::c_char, (*buf.s).len)
        as *mut ::core::ffi::c_uchar;
    *buf_len = (*buf.s).len;
    zend_string_release_ex(buf.s as *mut zend_string, 0 as ::core::ffi::c_int != 0);
    return SUCCESS as ::core::ffi::c_int;
}
unsafe extern "C" fn gmp_unserialize(
    mut object: *mut zval,
    mut ce: *mut zend_class_entry,
    mut buf: *const ::core::ffi::c_uchar,
    mut buf_len: size_t,
    mut data: *mut zend_unserialize_data,
) -> ::core::ffi::c_int {
    let mut gmpnum: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    let mut p: *const ::core::ffi::c_uchar = ::core::ptr::null::<::core::ffi::c_uchar>();
    let mut max: *const ::core::ffi::c_uchar = ::core::ptr::null::<
        ::core::ffi::c_uchar,
    >();
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut retval: zend_result = FAILURE;
    let mut unserialize_data: php_unserialize_data_t = ::core::ptr::null_mut::<
        php_unserialize_data,
    >();
    let mut zobj: *mut zend_object = ::core::ptr::null_mut::<zend_object>();
    unserialize_data = php_var_unserialize_init();
    gmp_create(object, &raw mut gmpnum);
    zobj = (*object).value.obj as *mut zend_object;
    p = buf;
    max = buf.offset(buf_len as isize);
    zv = var_tmp_var(&raw mut unserialize_data);
    if php_var_unserialize(zv, &raw mut p, max, &raw mut unserialize_data) == 0
        || zval_get_type(zv) as ::core::ffi::c_int != IS_STRING
        || convert_zstr_to_gmp(
            gmpnum as *mut __mpz_struct,
            (*zv).value.str_0,
            10 as zend_long,
            0 as uint32_t,
        ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        zend_throw_exception(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Could not unserialize number\0" as *const u8 as *const ::core::ffi::c_char,
            0 as zend_long,
        );
    } else {
        zv = var_tmp_var(&raw mut unserialize_data);
        if php_var_unserialize(zv, &raw mut p, max, &raw mut unserialize_data) == 0
            || zval_get_type(zv) as ::core::ffi::c_int != IS_ARRAY
        {
            zend_throw_exception(
                ::core::ptr::null_mut::<zend_class_entry>(),
                b"Could not unserialize properties\0" as *const u8
                    as *const ::core::ffi::c_char,
                0 as zend_long,
            );
        } else {
            if zend_hash_num_elements((*zv).value.arr) != 0 as uint32_t {
                zend_hash_copy(
                    zend_std_get_properties(zobj),
                    (*zv).value.arr,
                    ::core::mem::transmute::<
                        Option<unsafe extern "C" fn(*mut zval) -> ()>,
                        copy_ctor_func_t,
                    >(Some(zval_add_ref as unsafe extern "C" fn(*mut zval) -> ())),
                );
            }
            retval = SUCCESS;
        }
    }
    php_var_unserialize_destroy(unserialize_data);
    return retval as ::core::ffi::c_int;
}
pub unsafe extern "C" fn zm_globals_ctor_gmp(mut gmp_globals_0: *mut zend_gmp_globals) {
    (*gmp_globals_0).rand_initialized = 0 as ::core::ffi::c_int != 0;
    __gmpz_init(
        &raw mut *(&raw mut (*gmp_globals_0).zpp_arg as *mut mpz_t)
            .offset(0 as ::core::ffi::c_int as isize) as mpz_ptr,
    );
    __gmpz_init(
        &raw mut *(&raw mut (*gmp_globals_0).zpp_arg as *mut mpz_t)
            .offset(1 as ::core::ffi::c_int as isize) as mpz_ptr,
    );
    __gmpz_init(
        &raw mut *(&raw mut (*gmp_globals_0).zpp_arg as *mut mpz_t)
            .offset(2 as ::core::ffi::c_int as isize) as mpz_ptr,
    );
}
unsafe extern "C" fn zm_globals_dtor_gmp(mut gmp_globals_0: *mut zend_gmp_globals) {
    __gmpz_clear(
        &raw mut *(&raw mut (*gmp_globals_0).zpp_arg as *mut mpz_t)
            .offset(0 as ::core::ffi::c_int as isize) as mpz_ptr,
    );
    __gmpz_clear(
        &raw mut *(&raw mut (*gmp_globals_0).zpp_arg as *mut mpz_t)
            .offset(1 as ::core::ffi::c_int as isize) as mpz_ptr,
    );
    __gmpz_clear(
        &raw mut *(&raw mut (*gmp_globals_0).zpp_arg as *mut mpz_t)
            .offset(2 as ::core::ffi::c_int as isize) as mpz_ptr,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zm_startup_gmp(
    mut type_0: ::core::ffi::c_int,
    mut module_number: ::core::ffi::c_int,
) -> zend_result {
    gmp_ce = register_class_GMP();
    (*gmp_ce).c2rust_unnamed_0.create_object = Some(
        gmp_create_object
            as unsafe extern "C" fn(*mut zend_class_entry) -> *mut zend_object,
    ) as Option<unsafe extern "C" fn(*mut zend_class_entry) -> *mut zend_object>;
    (*gmp_ce).default_object_handlers = &raw mut gmp_object_handlers;
    (*gmp_ce).serialize = Some(
        gmp_serialize
            as unsafe extern "C" fn(
                *mut zval,
                *mut *mut ::core::ffi::c_uchar,
                *mut size_t,
                *mut zend_serialize_data,
            ) -> ::core::ffi::c_int,
    )
        as Option<
            unsafe extern "C" fn(
                *mut zval,
                *mut *mut ::core::ffi::c_uchar,
                *mut size_t,
                *mut zend_serialize_data,
            ) -> ::core::ffi::c_int,
        >;
    (*gmp_ce).unserialize = Some(
        gmp_unserialize
            as unsafe extern "C" fn(
                *mut zval,
                *mut zend_class_entry,
                *const ::core::ffi::c_uchar,
                size_t,
                *mut zend_unserialize_data,
            ) -> ::core::ffi::c_int,
    )
        as Option<
            unsafe extern "C" fn(
                *mut zval,
                *mut zend_class_entry,
                *const ::core::ffi::c_uchar,
                size_t,
                *mut zend_unserialize_data,
            ) -> ::core::ffi::c_int,
        >;
    memcpy(
        &raw mut gmp_object_handlers as *mut ::core::ffi::c_void,
        &raw const std_object_handlers as *const ::core::ffi::c_void,
        ::core::mem::size_of::<zend_object_handlers>() as size_t,
    );
    gmp_object_handlers.offset = 16 as ::core::ffi::c_ulong as ::core::ffi::c_int;
    gmp_object_handlers.free_obj = Some(
        gmp_free_object_storage as unsafe extern "C" fn(*mut zend_object) -> (),
    ) as zend_object_free_obj_t;
    gmp_object_handlers.cast_object = Some(
        gmp_cast_object
            as unsafe extern "C" fn(
                *mut zend_object,
                *mut zval,
                ::core::ffi::c_int,
            ) -> zend_result,
    ) as zend_object_cast_t;
    gmp_object_handlers.get_debug_info = Some(
        gmp_get_debug_info
            as unsafe extern "C" fn(
                *mut zend_object,
                *mut ::core::ffi::c_int,
            ) -> *mut HashTable,
    ) as zend_object_get_debug_info_t;
    gmp_object_handlers.clone_obj = Some(
        gmp_clone_obj as unsafe extern "C" fn(*mut zend_object) -> *mut zend_object,
    ) as zend_object_clone_obj_t;
    gmp_object_handlers.do_operation = Some(
        gmp_do_operation
            as unsafe extern "C" fn(
                uint8_t,
                *mut zval,
                *mut zval,
                *mut zval,
            ) -> zend_result,
    ) as zend_object_do_operation_t;
    gmp_object_handlers.compare = Some(
        gmp_compare as unsafe extern "C" fn(*mut zval, *mut zval) -> ::core::ffi::c_int,
    ) as zend_object_compare_t;
    register_gmp_symbols(module_number);
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn zm_deactivate_gmp(
    mut type_0: ::core::ffi::c_int,
    mut module_number: ::core::ffi::c_int,
) -> zend_result {
    if gmp_globals.rand_initialized {
        __gmp_randclear(&raw mut gmp_globals.rand_state as gmp_randstate_ptr);
        gmp_globals.rand_initialized = 0 as ::core::ffi::c_int != 0;
    }
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn zm_info_gmp(mut zend_module: *mut zend_module_entry) {
    php_info_print_table_start();
    php_info_print_table_row(
        2 as ::core::ffi::c_int,
        b"gmp support\0" as *const u8 as *const ::core::ffi::c_char,
        b"enabled\0" as *const u8 as *const ::core::ffi::c_char,
    );
    php_info_print_table_row(
        2 as ::core::ffi::c_int,
        b"GMP version\0" as *const u8 as *const ::core::ffi::c_char,
        __gmp_version,
    );
    php_info_print_table_end();
}
unsafe extern "C" fn convert_zstr_to_gmp(
    mut gmp_number: *mut __mpz_struct,
    mut val: *const zend_string,
    mut base: zend_long,
    mut arg_pos: uint32_t,
) -> zend_result {
    let mut num_str: *const ::core::ffi::c_char = &raw const (*val).val
        as *const ::core::ffi::c_char;
    let mut skip_lead: bool = false_0 != 0;
    let mut num_len: size_t = (*val).len;
    while *(*__ctype_b_loc())
        .offset(*num_str as ::core::ffi::c_uchar as ::core::ffi::c_int as isize)
        as ::core::ffi::c_int
        & _ISspace as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
        != 0
    {
        num_str = num_str.offset(1);
        num_len = num_len.wrapping_sub(1);
    }
    if num_len >= 2 as size_t
        && *num_str.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == '0' as i32
    {
        if (php_zend_type_core::value_is_zero(base) || base == 16 as zend_long)
            && (*num_str.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                == 'x' as i32
                || *num_str.offset(1 as ::core::ffi::c_int as isize)
                    as ::core::ffi::c_int == 'X' as i32)
        {
            base = 16 as zend_long;
            skip_lead = true_0 != 0;
        } else if (php_zend_type_core::value_is_zero(base) || base == 8 as zend_long)
            && (*num_str.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                == 'o' as i32
                || *num_str.offset(1 as ::core::ffi::c_int as isize)
                    as ::core::ffi::c_int == 'O' as i32)
        {
            base = 8 as zend_long;
            skip_lead = true_0 != 0;
        } else if (php_zend_type_core::value_is_zero(base) || base == 2 as zend_long)
            && (*num_str.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                == 'b' as i32
                || *num_str.offset(1 as ::core::ffi::c_int as isize)
                    as ::core::ffi::c_int == 'B' as i32)
        {
            base = 2 as zend_long;
            skip_lead = true_0 != 0;
        }
    }
    let mut gmp_ret: ::core::ffi::c_int = __gmpz_set_str(
        gmp_number as mpz_ptr,
        if php_zend_type_core::value_is_nonzero(skip_lead as ::core::ffi::c_int) {
            num_str.offset(2 as ::core::ffi::c_int as isize)
                as *const ::core::ffi::c_char
        } else {
            num_str
        },
        base as ::core::ffi::c_int,
    );
    if -(1 as ::core::ffi::c_int) == gmp_ret {
        if php_zend_type_core::value_is_zero(arg_pos) {
            zend_value_error(
                b"Number is not an integer string\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        } else {
            zend_argument_value_error(
                arg_pos,
                b"is not an integer string\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
        return FAILURE;
    }
    return SUCCESS;
}
unsafe extern "C" fn gmp_strval(
    mut result: *mut zval,
    mut gmpnum: *mut __mpz_struct,
    mut base: ::core::ffi::c_int,
) {
    let mut num_len: size_t = 0;
    let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    num_len = __gmpz_sizeinbase(gmpnum as mpz_srcptr, abs(base));
    if (if (*gmpnum)._mp_size < 0 as ::core::ffi::c_int {
        -(1 as ::core::ffi::c_int)
    } else {
        ((*gmpnum)._mp_size > 0 as ::core::ffi::c_int) as ::core::ffi::c_int
    }) < 0 as ::core::ffi::c_int
    {
        num_len = num_len.wrapping_add(1);
    }
    str = zend_string_alloc(num_len, 0 as ::core::ffi::c_int != 0) as *mut zend_string;
    __gmpz_get_str(
        &raw mut (*str).val as *mut ::core::ffi::c_char,
        base,
        gmpnum as mpz_srcptr,
    );
    if *(&raw mut (*str).val as *mut ::core::ffi::c_char)
        .offset((*str).len.wrapping_sub(1 as size_t) as isize) as ::core::ffi::c_int
        == '\0' as i32
    {
        (*str).len = (*str).len.wrapping_sub(1);
    } else {
        *(&raw mut (*str).val as *mut ::core::ffi::c_char).offset((*str).len as isize) = '\0'
            as i32 as ::core::ffi::c_char;
    }
    let mut __z: *mut zval = result;
    let mut __s: *mut zend_string = str;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
}
unsafe extern "C" fn gmp_verify_base(
    mut base: zend_long,
    mut arg_num: uint32_t,
) -> bool {
    if php_zend_type_core::value_is_nonzero(base) && (base < 2 as zend_long || base > GMP_MAX_BASE as zend_long) {
        zend_argument_value_error(
            arg_num,
            b"must be 0 or between 2 and %d\0" as *const u8
                as *const ::core::ffi::c_char,
            GMP_MAX_BASE,
        );
        return false_0 != 0;
    }
    return true_0 != 0;
}
unsafe extern "C" fn gmp_initialize_number(
    mut gmp_number: mpz_ptr,
    mut arg_str: *const zend_string,
    mut arg_l: zend_long,
    mut base: zend_long,
) -> zend_result {
    if php_zend_type_core::ptr_is_present(arg_str.is_null()) {
        return convert_zstr_to_gmp(
            gmp_number as *mut __mpz_struct,
            arg_str,
            base,
            1 as uint32_t,
        );
    }
    __gmpz_set_si(gmp_number, arg_l as ::core::ffi::c_long);
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn zif_gmp_init(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut gmp_number: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    let mut arg_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut arg_l: zend_long = 0 as zend_long;
    let mut base: zend_long = 0 as zend_long;
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 2 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_72: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_72 = 11739054925370445424;
            } else {
                current_block_72 = 12147880666119273379;
            }
        } else {
            current_block_72 = 12147880666119273379;
        }
        match current_block_72 {
            11739054925370445424 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_str_or_long(
                    _arg,
                    &raw mut arg_str,
                    &raw mut arg_l,
                    &raw mut _dummy,
                    0 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_STRING_OR_LONG_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_STRING_OR_LONG as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    _optional = 1 as ::core::ffi::c_int != 0;
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                        {
                            current_block_72 = 11739054925370445424;
                        } else {
                            current_block_72 = 5891011138178424807;
                        }
                    } else {
                        current_block_72 = 5891011138178424807;
                    }
                    match current_block_72 {
                        11739054925370445424 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_long(
                                _arg,
                                &raw mut base,
                                &raw mut _dummy,
                                0 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                            {
                                _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_LONG as ::core::ffi::c_int
                                }) as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if !gmp_verify_base(base, 2 as uint32_t) {
        return;
    }
    gmp_create(return_value, &raw mut gmp_number);
    if gmp_initialize_number(gmp_number, arg_str, arg_l, base) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
}
unsafe extern "C" fn gmp_import_export_validate(
    mut size: zend_long,
    mut options: zend_long,
    mut order: *mut ::core::ffi::c_int,
    mut endian: *mut ::core::ffi::c_int,
) -> bool {
    if size < 1 as zend_long {
        zend_argument_value_error(
            2 as uint32_t,
            b"must be greater than or equal to 1\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return false_0 != 0;
    }
    match options & (GMP_LSW_FIRST | GMP_MSW_FIRST) as zend_long {
        2 => {
            *order = -(1 as ::core::ffi::c_int);
        }
        1 | 0 => {
            *order = 1 as ::core::ffi::c_int;
        }
        _ => {
            zend_argument_value_error(
                3 as uint32_t,
                b"cannot use multiple word order options\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return false_0 != 0;
        }
    }
    match options & (GMP_LITTLE_ENDIAN | GMP_BIG_ENDIAN | GMP_NATIVE_ENDIAN) as zend_long
    {
        4 => {
            *endian = -(1 as ::core::ffi::c_int);
        }
        8 => {
            *endian = 1 as ::core::ffi::c_int;
        }
        16 | 0 => {
            *endian = 0 as ::core::ffi::c_int;
        }
        _ => {
            zend_argument_value_error(
                3 as uint32_t,
                b"cannot use multiple endian options\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return false_0 != 0;
        }
    }
    return true_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn zif_gmp_import(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut data: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut data_len: size_t = 0;
    let mut size: zend_long = 1 as zend_long;
    let mut options: zend_long = (GMP_MSW_FIRST | GMP_NATIVE_ENDIAN) as zend_long;
    let mut order: ::core::ffi::c_int = 0;
    let mut endian: ::core::ffi::c_int = 0;
    let mut gmpnumber: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"s|ll\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut data,
        &raw mut data_len,
        &raw mut size,
        &raw mut options,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if !gmp_import_export_validate(size, options, &raw mut order, &raw mut endian) {
        return;
    }
    if data_len.wrapping_rem(size as size_t) != 0 as size_t {
        zend_argument_value_error(
            1 as uint32_t,
            b"must be a multiple of argument #2 ($word_size)\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    gmp_create(return_value, &raw mut gmpnumber);
    __gmpz_import(
        gmpnumber,
        data_len.wrapping_div(size as size_t),
        order,
        size as size_t,
        endian,
        0 as size_t,
        data as *const ::core::ffi::c_void,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zif_gmp_export(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut size: zend_long = 1 as zend_long;
    let mut options: zend_long = (GMP_MSW_FIRST | GMP_NATIVE_ENDIAN) as zend_long;
    let mut order: ::core::ffi::c_int = 0;
    let mut endian: ::core::ffi::c_int = 0;
    let mut gmpnumber: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 3 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_102: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_102 = 14851765859726653900;
            } else {
                current_block_102 = 12147880666119273379;
            }
        } else {
            current_block_102 = 12147880666119273379;
        }
        match current_block_102 {
            14851765859726653900 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !gmp_zend_parse_arg_into_mpz(_arg, &raw mut gmpnumber, _i)
                    as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    _error_code = ZPP_ERROR_FAILURE;
                    if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                        zend_argument_type_error(
                            _i,
                            b"must be of type GMP|string|int, %s given\0" as *const u8
                                as *const ::core::ffi::c_char,
                            zend_zval_value_name(_arg),
                        );
                    }
                } else {
                    _optional = 1 as ::core::ffi::c_int != 0;
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                        {
                            current_block_102 = 14851765859726653900;
                        } else {
                            current_block_102 = 11777552016271000781;
                        }
                    } else {
                        current_block_102 = 11777552016271000781;
                    }
                    match current_block_102 {
                        14851765859726653900 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_long(
                                _arg,
                                &raw mut size,
                                &raw mut _dummy,
                                0 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                            {
                                _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_LONG as ::core::ffi::c_int
                                }) as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            } else {
                                _i = _i.wrapping_add(1);
                                if _optional {
                                    if (_i > _num_args) as ::core::ffi::c_int
                                        as ::core::ffi::c_long != 0
                                    {
                                        current_block_102 = 14851765859726653900;
                                    } else {
                                        current_block_102 = 17787701279558130514;
                                    }
                                } else {
                                    current_block_102 = 17787701279558130514;
                                }
                                match current_block_102 {
                                    14851765859726653900 => {}
                                    _ => {
                                        _real_arg = _real_arg.offset(1);
                                        _arg = _real_arg;
                                        if !zend_parse_arg_long(
                                            _arg,
                                            &raw mut options,
                                            &raw mut _dummy,
                                            0 as ::core::ffi::c_int != 0,
                                            _i,
                                        ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                                        {
                                            _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                                Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                                            } else {
                                                Z_EXPECTED_LONG as ::core::ffi::c_int
                                            }) as zend_expected_type;
                                            _error_code = ZPP_ERROR_WRONG_ARG;
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if !gmp_import_export_validate(size, options, &raw mut order, &raw mut endian) {
        return;
    }
    if (if (*gmpnumber)._mp_size < 0 as ::core::ffi::c_int {
        -(1 as ::core::ffi::c_int)
    } else {
        ((*gmpnumber)._mp_size > 0 as ::core::ffi::c_int) as ::core::ffi::c_int
    }) == 0 as ::core::ffi::c_int
    {
        let mut __z_2: *mut zval = return_value;
        let mut __s: *mut zend_string = zend_empty_string as *mut zend_string;
        (*__z_2).value.str_0 = __s as *mut zend_string;
        (*__z_2).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
    } else {
        let mut size_in_base_2: size_t = __gmpz_sizeinbase(
            gmpnumber as mpz_srcptr,
            2 as ::core::ffi::c_int,
        );
        if size > ZEND_LONG_MAX as zend_long / 4 as zend_long
            || size_in_base_2
                > (SIZE_MAX as size_t)
                    .wrapping_sub((size as size_t).wrapping_mul(8 as size_t))
                    .wrapping_add(1 as size_t)
        {
            zend_argument_value_error(
                2 as uint32_t,
                b"is too large for argument #1 ($num)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return;
        }
        let mut bits_per_word: size_t = (size as size_t).wrapping_mul(8 as size_t);
        let mut count: size_t = size_in_base_2
            .wrapping_add(bits_per_word)
            .wrapping_sub(1 as size_t)
            .wrapping_div(bits_per_word);
        let mut out_string: *mut zend_string = zend_string_safe_alloc(
            count,
            size as size_t,
            0 as size_t,
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        __gmpz_export(
            &raw mut (*out_string).val as *mut ::core::ffi::c_char
                as *mut ::core::ffi::c_void,
            ::core::ptr::null_mut::<size_t>(),
            order,
            size as size_t,
            endian,
            0 as size_t,
            gmpnumber as mpz_srcptr,
        );
        *(&raw mut (*out_string).val as *mut ::core::ffi::c_char)
            .offset((*out_string).len as isize) = '\0' as i32 as ::core::ffi::c_char;
        let mut __z_3: *mut zval = return_value;
        let mut __s_0: *mut zend_string = out_string;
        (*__z_3).value.str_0 = __s_0 as *mut zend_string;
        (*__z_3).u1.type_info = IS_STRING_EX as uint32_t;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zif_gmp_intval(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut gmpnum: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_43: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_43 = 6174974146017752131;
            } else {
                current_block_43 = 12124785117276362961;
            }
        } else {
            current_block_43 = 12124785117276362961;
        }
        match current_block_43 {
            6174974146017752131 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !gmp_zend_parse_arg_into_mpz(_arg, &raw mut gmpnum, _i)
                    as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    _error_code = ZPP_ERROR_FAILURE;
                    if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                        zend_argument_type_error(
                            _i,
                            b"must be of type GMP|string|int, %s given\0" as *const u8
                                as *const ::core::ffi::c_char,
                            zend_zval_value_name(_arg),
                        );
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    let mut __z_0: *mut zval = return_value;
    (*__z_0).value.lval = __gmpz_get_si(gmpnum as mpz_srcptr) as zend_long;
    (*__z_0).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_gmp_strval(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut base: zend_long = 10 as zend_long;
    let mut gmpnum: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 2 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_73: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_73 = 10435735846551762309;
            } else {
                current_block_73 = 13797916685926291137;
            }
        } else {
            current_block_73 = 13797916685926291137;
        }
        match current_block_73 {
            10435735846551762309 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !gmp_zend_parse_arg_into_mpz(_arg, &raw mut gmpnum, _i)
                    as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    _error_code = ZPP_ERROR_FAILURE;
                    if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                        zend_argument_type_error(
                            _i,
                            b"must be of type GMP|string|int, %s given\0" as *const u8
                                as *const ::core::ffi::c_char,
                            zend_zval_value_name(_arg),
                        );
                    }
                } else {
                    _optional = 1 as ::core::ffi::c_int != 0;
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                        {
                            current_block_73 = 10435735846551762309;
                        } else {
                            current_block_73 = 5141539773904409130;
                        }
                    } else {
                        current_block_73 = 5141539773904409130;
                    }
                    match current_block_73 {
                        10435735846551762309 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_long(
                                _arg,
                                &raw mut base,
                                &raw mut _dummy,
                                0 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                            {
                                _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_LONG as ::core::ffi::c_int
                                }) as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if base < 2 as zend_long && base > -(2 as ::core::ffi::c_int) as zend_long
        || base > GMP_MAX_BASE as zend_long
        || base < -(36 as ::core::ffi::c_int) as zend_long
    {
        zend_argument_value_error(
            2 as uint32_t,
            b"must be between 2 and %d, or -2 and -36\0" as *const u8
                as *const ::core::ffi::c_char,
            GMP_MAX_BASE,
        );
        return;
    }
    gmp_strval(return_value, gmpnum as *mut __mpz_struct, base as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn zif_gmp_div_qr(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut gmpnum_a: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    let mut gmpnum_b: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    let mut round: zend_long = GMP_ROUND_ZERO as zend_long;
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 2 as uint32_t;
    let mut _max_num_args: uint32_t = 3 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_104: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_104 = 11865390570819897086;
            } else {
                current_block_104 = 13797916685926291137;
            }
        } else {
            current_block_104 = 13797916685926291137;
        }
        match current_block_104 {
            11865390570819897086 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !gmp_zend_parse_arg_into_mpz(_arg, &raw mut gmpnum_a, _i)
                    as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    _error_code = ZPP_ERROR_FAILURE;
                    if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                        zend_argument_type_error(
                            _i,
                            b"must be of type GMP|string|int, %s given\0" as *const u8
                                as *const ::core::ffi::c_char,
                            zend_zval_value_name(_arg),
                        );
                    }
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                        {
                            current_block_104 = 11865390570819897086;
                        } else {
                            current_block_104 = 14945149239039849694;
                        }
                    } else {
                        current_block_104 = 14945149239039849694;
                    }
                    match current_block_104 {
                        11865390570819897086 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !gmp_zend_parse_arg_into_mpz(_arg, &raw mut gmpnum_b, _i)
                                as ::core::ffi::c_int as ::core::ffi::c_long != 0
                            {
                                _error_code = ZPP_ERROR_FAILURE;
                                if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                                    zend_argument_type_error(
                                        _i,
                                        b"must be of type GMP|string|int, %s given\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        zend_zval_value_name(_arg),
                                    );
                                }
                            } else {
                                _optional = 1 as ::core::ffi::c_int != 0;
                                _i = _i.wrapping_add(1);
                                if _optional {
                                    if (_i > _num_args) as ::core::ffi::c_int
                                        as ::core::ffi::c_long != 0
                                    {
                                        current_block_104 = 11865390570819897086;
                                    } else {
                                        current_block_104 = 2472048668343472511;
                                    }
                                } else {
                                    current_block_104 = 2472048668343472511;
                                }
                                match current_block_104 {
                                    11865390570819897086 => {}
                                    _ => {
                                        _real_arg = _real_arg.offset(1);
                                        _arg = _real_arg;
                                        if !zend_parse_arg_long(
                                            _arg,
                                            &raw mut round,
                                            &raw mut _dummy,
                                            0 as ::core::ffi::c_int != 0,
                                            _i,
                                        ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                                        {
                                            _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                                Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                                            } else {
                                                Z_EXPECTED_LONG as ::core::ffi::c_int
                                            }) as zend_expected_type;
                                            _error_code = ZPP_ERROR_WRONG_ARG;
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if (if 0 != 0 && 0 as ::core::ffi::c_int == 0 as ::core::ffi::c_int {
        (if (*gmpnum_b)._mp_size < 0 as ::core::ffi::c_int {
            -(1 as ::core::ffi::c_int)
        } else {
            ((*gmpnum_b)._mp_size > 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        })
    } else {
        __gmpz_cmp_ui(gmpnum_b as mpz_srcptr, 0 as ::core::ffi::c_ulong)
    }) == 0 as ::core::ffi::c_int
    {
        zend_argument_error(
            zend_ce_division_by_zero_error,
            2 as uint32_t,
            b"Division by zero\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if round != GMP_ROUND_ZERO as zend_long && round != GMP_ROUND_PLUSINF as zend_long
        && round != GMP_ROUND_MINUSINF as zend_long
    {
        zend_argument_value_error(
            3 as uint32_t,
            b"must be one of GMP_ROUND_ZERO, GMP_ROUND_PLUSINF, or GMP_ROUND_MINUSINF\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    let mut result1: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut result2: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut gmpnum_result1: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    let mut gmpnum_result2: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    gmp_create(&raw mut result1, &raw mut gmpnum_result1);
    gmp_create(&raw mut result2, &raw mut gmpnum_result2);
    let mut __arr_2: *mut zend_array = zend_new_pair(&raw mut result1, &raw mut result2)
        as *mut zend_array;
    let mut __z_2: *mut zval = return_value;
    (*__z_2).value.arr = __arr_2 as *mut zend_array;
    (*__z_2).u1.type_info = IS_ARRAY_EX as uint32_t;
    match round {
        0 => {
            __gmpz_tdiv_qr(
                gmpnum_result1,
                gmpnum_result2,
                gmpnum_a as mpz_srcptr,
                gmpnum_b as mpz_srcptr,
            );
        }
        1 => {
            __gmpz_cdiv_qr(
                gmpnum_result1,
                gmpnum_result2,
                gmpnum_a as mpz_srcptr,
                gmpnum_b as mpz_srcptr,
            );
        }
        2 => {
            __gmpz_fdiv_qr(
                gmpnum_result1,
                gmpnum_result2,
                gmpnum_a as mpz_srcptr,
                gmpnum_b as mpz_srcptr,
            );
        }
        _ => {
            unreachable!();
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn zif_gmp_div_r(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut gmpnum_a: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    let mut gmpnum_b: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    let mut gmpnum_result: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    let mut round: zend_long = GMP_ROUND_ZERO as zend_long;
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 2 as uint32_t;
    let mut _max_num_args: uint32_t = 3 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_104: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_104 = 11865390570819897086;
            } else {
                current_block_104 = 13797916685926291137;
            }
        } else {
            current_block_104 = 13797916685926291137;
        }
        match current_block_104 {
            11865390570819897086 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !gmp_zend_parse_arg_into_mpz(_arg, &raw mut gmpnum_a, _i)
                    as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    _error_code = ZPP_ERROR_FAILURE;
                    if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                        zend_argument_type_error(
                            _i,
                            b"must be of type GMP|string|int, %s given\0" as *const u8
                                as *const ::core::ffi::c_char,
                            zend_zval_value_name(_arg),
                        );
                    }
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                        {
                            current_block_104 = 11865390570819897086;
                        } else {
                            current_block_104 = 14945149239039849694;
                        }
                    } else {
                        current_block_104 = 14945149239039849694;
                    }
                    match current_block_104 {
                        11865390570819897086 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !gmp_zend_parse_arg_into_mpz(_arg, &raw mut gmpnum_b, _i)
                                as ::core::ffi::c_int as ::core::ffi::c_long != 0
                            {
                                _error_code = ZPP_ERROR_FAILURE;
                                if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                                    zend_argument_type_error(
                                        _i,
                                        b"must be of type GMP|string|int, %s given\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        zend_zval_value_name(_arg),
                                    );
                                }
                            } else {
                                _optional = 1 as ::core::ffi::c_int != 0;
                                _i = _i.wrapping_add(1);
                                if _optional {
                                    if (_i > _num_args) as ::core::ffi::c_int
                                        as ::core::ffi::c_long != 0
                                    {
                                        current_block_104 = 11865390570819897086;
                                    } else {
                                        current_block_104 = 2472048668343472511;
                                    }
                                } else {
                                    current_block_104 = 2472048668343472511;
                                }
                                match current_block_104 {
                                    11865390570819897086 => {}
                                    _ => {
                                        _real_arg = _real_arg.offset(1);
                                        _arg = _real_arg;
                                        if !zend_parse_arg_long(
                                            _arg,
                                            &raw mut round,
                                            &raw mut _dummy,
                                            0 as ::core::ffi::c_int != 0,
                                            _i,
                                        ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                                        {
                                            _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                                Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                                            } else {
                                                Z_EXPECTED_LONG as ::core::ffi::c_int
                                            }) as zend_expected_type;
                                            _error_code = ZPP_ERROR_WRONG_ARG;
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if (if 0 != 0 && 0 as ::core::ffi::c_int == 0 as ::core::ffi::c_int {
        (if (*gmpnum_b)._mp_size < 0 as ::core::ffi::c_int {
            -(1 as ::core::ffi::c_int)
        } else {
            ((*gmpnum_b)._mp_size > 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        })
    } else {
        __gmpz_cmp_ui(gmpnum_b as mpz_srcptr, 0 as ::core::ffi::c_ulong)
    }) == 0 as ::core::ffi::c_int
    {
        zend_argument_error(
            zend_ce_division_by_zero_error,
            2 as uint32_t,
            b"Division by zero\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    match round {
        0 => {
            gmp_create(return_value, &raw mut gmpnum_result);
            __gmpz_tdiv_r(gmpnum_result, gmpnum_a as mpz_srcptr, gmpnum_b as mpz_srcptr);
            return;
        }
        1 => {
            gmp_create(return_value, &raw mut gmpnum_result);
            __gmpz_cdiv_r(gmpnum_result, gmpnum_a as mpz_srcptr, gmpnum_b as mpz_srcptr);
            return;
        }
        2 => {
            gmp_create(return_value, &raw mut gmpnum_result);
            __gmpz_fdiv_r(gmpnum_result, gmpnum_a as mpz_srcptr, gmpnum_b as mpz_srcptr);
            return;
        }
        _ => {
            zend_argument_value_error(
                3 as uint32_t,
                b"must be one of GMP_ROUND_ZERO, GMP_ROUND_PLUSINF, or GMP_ROUND_MINUSINF\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            return;
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn zif_gmp_div_q(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut gmpnum_a: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    let mut gmpnum_b: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    let mut gmpnum_result: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    let mut round: zend_long = GMP_ROUND_ZERO as zend_long;
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 2 as uint32_t;
    let mut _max_num_args: uint32_t = 3 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_104: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_104 = 11865390570819897086;
            } else {
                current_block_104 = 13797916685926291137;
            }
        } else {
            current_block_104 = 13797916685926291137;
        }
        match current_block_104 {
            11865390570819897086 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !gmp_zend_parse_arg_into_mpz(_arg, &raw mut gmpnum_a, _i)
                    as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    _error_code = ZPP_ERROR_FAILURE;
                    if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                        zend_argument_type_error(
                            _i,
                            b"must be of type GMP|string|int, %s given\0" as *const u8
                                as *const ::core::ffi::c_char,
                            zend_zval_value_name(_arg),
                        );
                    }
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                        {
                            current_block_104 = 11865390570819897086;
                        } else {
                            current_block_104 = 14945149239039849694;
                        }
                    } else {
                        current_block_104 = 14945149239039849694;
                    }
                    match current_block_104 {
                        11865390570819897086 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !gmp_zend_parse_arg_into_mpz(_arg, &raw mut gmpnum_b, _i)
                                as ::core::ffi::c_int as ::core::ffi::c_long != 0
                            {
                                _error_code = ZPP_ERROR_FAILURE;
                                if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                                    zend_argument_type_error(
                                        _i,
                                        b"must be of type GMP|string|int, %s given\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        zend_zval_value_name(_arg),
                                    );
                                }
                            } else {
                                _optional = 1 as ::core::ffi::c_int != 0;
                                _i = _i.wrapping_add(1);
                                if _optional {
                                    if (_i > _num_args) as ::core::ffi::c_int
                                        as ::core::ffi::c_long != 0
                                    {
                                        current_block_104 = 11865390570819897086;
                                    } else {
                                        current_block_104 = 2472048668343472511;
                                    }
                                } else {
                                    current_block_104 = 2472048668343472511;
                                }
                                match current_block_104 {
                                    11865390570819897086 => {}
                                    _ => {
                                        _real_arg = _real_arg.offset(1);
                                        _arg = _real_arg;
                                        if !zend_parse_arg_long(
                                            _arg,
                                            &raw mut round,
                                            &raw mut _dummy,
                                            0 as ::core::ffi::c_int != 0,
                                            _i,
                                        ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                                        {
                                            _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                                Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                                            } else {
                                                Z_EXPECTED_LONG as ::core::ffi::c_int
                                            }) as zend_expected_type;
                                            _error_code = ZPP_ERROR_WRONG_ARG;
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if (if 0 != 0 && 0 as ::core::ffi::c_int == 0 as ::core::ffi::c_int {
        (if (*gmpnum_b)._mp_size < 0 as ::core::ffi::c_int {
            -(1 as ::core::ffi::c_int)
        } else {
            ((*gmpnum_b)._mp_size > 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        })
    } else {
        __gmpz_cmp_ui(gmpnum_b as mpz_srcptr, 0 as ::core::ffi::c_ulong)
    }) == 0 as ::core::ffi::c_int
    {
        zend_argument_error(
            zend_ce_division_by_zero_error,
            2 as uint32_t,
            b"Division by zero\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    match round {
        0 => {
            gmp_create(return_value, &raw mut gmpnum_result);
            __gmpz_tdiv_q(gmpnum_result, gmpnum_a as mpz_srcptr, gmpnum_b as mpz_srcptr);
            return;
        }
        1 => {
            gmp_create(return_value, &raw mut gmpnum_result);
            __gmpz_cdiv_q(gmpnum_result, gmpnum_a as mpz_srcptr, gmpnum_b as mpz_srcptr);
            return;
        }
        2 => {
            gmp_create(return_value, &raw mut gmpnum_result);
            __gmpz_fdiv_q(gmpnum_result, gmpnum_a as mpz_srcptr, gmpnum_b as mpz_srcptr);
            return;
        }
        _ => {
            zend_argument_value_error(
                3 as uint32_t,
                b"must be one of GMP_ROUND_ZERO, GMP_ROUND_PLUSINF, or GMP_ROUND_MINUSINF\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            return;
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn zif_gmp_mod(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut gmpnum_a: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    let mut gmpnum_b: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    let mut gmpnum_result: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 2 as uint32_t;
    let mut _max_num_args: uint32_t = 2 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_74: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_74 = 5854763015135596753;
            } else {
                current_block_74 = 12124785117276362961;
            }
        } else {
            current_block_74 = 12124785117276362961;
        }
        match current_block_74 {
            5854763015135596753 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !gmp_zend_parse_arg_into_mpz(_arg, &raw mut gmpnum_a, _i)
                    as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    _error_code = ZPP_ERROR_FAILURE;
                    if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                        zend_argument_type_error(
                            _i,
                            b"must be of type GMP|string|int, %s given\0" as *const u8
                                as *const ::core::ffi::c_char,
                            zend_zval_value_name(_arg),
                        );
                    }
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                        {
                            current_block_74 = 5854763015135596753;
                        } else {
                            current_block_74 = 13678349939556791712;
                        }
                    } else {
                        current_block_74 = 13678349939556791712;
                    }
                    match current_block_74 {
                        5854763015135596753 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !gmp_zend_parse_arg_into_mpz(_arg, &raw mut gmpnum_b, _i)
                                as ::core::ffi::c_int as ::core::ffi::c_long != 0
                            {
                                _error_code = ZPP_ERROR_FAILURE;
                                if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                                    zend_argument_type_error(
                                        _i,
                                        b"must be of type GMP|string|int, %s given\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        zend_zval_value_name(_arg),
                                    );
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if (if 0 != 0 && 0 as ::core::ffi::c_int == 0 as ::core::ffi::c_int {
        (if (*gmpnum_b)._mp_size < 0 as ::core::ffi::c_int {
            -(1 as ::core::ffi::c_int)
        } else {
            ((*gmpnum_b)._mp_size > 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        })
    } else {
        __gmpz_cmp_ui(gmpnum_b as mpz_srcptr, 0 as ::core::ffi::c_ulong)
    }) == 0 as ::core::ffi::c_int
    {
        zend_argument_error(
            zend_ce_division_by_zero_error,
            2 as uint32_t,
            b"Modulo by zero\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    gmp_create(return_value, &raw mut gmpnum_result);
    __gmpz_mod(gmpnum_result, gmpnum_a as mpz_srcptr, gmpnum_b as mpz_srcptr);
}
#[no_mangle]
pub unsafe extern "C" fn zif_gmp_divexact(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut gmpnum_a: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    let mut gmpnum_b: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    let mut gmpnum_result: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 2 as uint32_t;
    let mut _max_num_args: uint32_t = 2 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_74: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_74 = 5854763015135596753;
            } else {
                current_block_74 = 12124785117276362961;
            }
        } else {
            current_block_74 = 12124785117276362961;
        }
        match current_block_74 {
            5854763015135596753 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !gmp_zend_parse_arg_into_mpz(_arg, &raw mut gmpnum_a, _i)
                    as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    _error_code = ZPP_ERROR_FAILURE;
                    if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                        zend_argument_type_error(
                            _i,
                            b"must be of type GMP|string|int, %s given\0" as *const u8
                                as *const ::core::ffi::c_char,
                            zend_zval_value_name(_arg),
                        );
                    }
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                        {
                            current_block_74 = 5854763015135596753;
                        } else {
                            current_block_74 = 13678349939556791712;
                        }
                    } else {
                        current_block_74 = 13678349939556791712;
                    }
                    match current_block_74 {
                        5854763015135596753 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !gmp_zend_parse_arg_into_mpz(_arg, &raw mut gmpnum_b, _i)
                                as ::core::ffi::c_int as ::core::ffi::c_long != 0
                            {
                                _error_code = ZPP_ERROR_FAILURE;
                                if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                                    zend_argument_type_error(
                                        _i,
                                        b"must be of type GMP|string|int, %s given\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        zend_zval_value_name(_arg),
                                    );
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if (if 0 != 0 && 0 as ::core::ffi::c_int == 0 as ::core::ffi::c_int {
        (if (*gmpnum_b)._mp_size < 0 as ::core::ffi::c_int {
            -(1 as ::core::ffi::c_int)
        } else {
            ((*gmpnum_b)._mp_size > 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        })
    } else {
        __gmpz_cmp_ui(gmpnum_b as mpz_srcptr, 0 as ::core::ffi::c_ulong)
    }) == 0 as ::core::ffi::c_int
    {
        zend_argument_error(
            zend_ce_division_by_zero_error,
            2 as uint32_t,
            b"Division by zero\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    gmp_create(return_value, &raw mut gmpnum_result);
    __gmpz_divexact(gmpnum_result, gmpnum_a as mpz_srcptr, gmpnum_b as mpz_srcptr);
}
#[no_mangle]
pub unsafe extern "C" fn zif_gmp_neg(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut gmpnum_a: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    let mut gmpnum_result: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_43: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_43 = 6174974146017752131;
            } else {
                current_block_43 = 12124785117276362961;
            }
        } else {
            current_block_43 = 12124785117276362961;
        }
        match current_block_43 {
            6174974146017752131 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !gmp_zend_parse_arg_into_mpz(_arg, &raw mut gmpnum_a, _i)
                    as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    _error_code = ZPP_ERROR_FAILURE;
                    if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                        zend_argument_type_error(
                            _i,
                            b"must be of type GMP|string|int, %s given\0" as *const u8
                                as *const ::core::ffi::c_char,
                            zend_zval_value_name(_arg),
                        );
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    gmp_create(return_value, &raw mut gmpnum_result);
    __gmpz_neg(gmpnum_result, gmpnum_a as mpz_srcptr);
}
#[no_mangle]
pub unsafe extern "C" fn zif_gmp_abs(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut gmpnum_a: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    let mut gmpnum_result: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_43: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_43 = 6174974146017752131;
            } else {
                current_block_43 = 12124785117276362961;
            }
        } else {
            current_block_43 = 12124785117276362961;
        }
        match current_block_43 {
            6174974146017752131 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !gmp_zend_parse_arg_into_mpz(_arg, &raw mut gmpnum_a, _i)
                    as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    _error_code = ZPP_ERROR_FAILURE;
                    if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                        zend_argument_type_error(
                            _i,
                            b"must be of type GMP|string|int, %s given\0" as *const u8
                                as *const ::core::ffi::c_char,
                            zend_zval_value_name(_arg),
                        );
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    gmp_create(return_value, &raw mut gmpnum_result);
    __gmpz_abs(gmpnum_result, gmpnum_a as mpz_srcptr);
}
#[no_mangle]
pub unsafe extern "C" fn zif_gmp_com(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut gmpnum_a: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    let mut gmpnum_result: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_43: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_43 = 6174974146017752131;
            } else {
                current_block_43 = 12124785117276362961;
            }
        } else {
            current_block_43 = 12124785117276362961;
        }
        match current_block_43 {
            6174974146017752131 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !gmp_zend_parse_arg_into_mpz(_arg, &raw mut gmpnum_a, _i)
                    as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    _error_code = ZPP_ERROR_FAILURE;
                    if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                        zend_argument_type_error(
                            _i,
                            b"must be of type GMP|string|int, %s given\0" as *const u8
                                as *const ::core::ffi::c_char,
                            zend_zval_value_name(_arg),
                        );
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    gmp_create(return_value, &raw mut gmpnum_result);
    __gmpz_com(gmpnum_result, gmpnum_a as mpz_srcptr);
}
#[no_mangle]
pub unsafe extern "C" fn zif_gmp_nextprime(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut gmpnum_a: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    let mut gmpnum_result: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_43: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_43 = 6174974146017752131;
            } else {
                current_block_43 = 12124785117276362961;
            }
        } else {
            current_block_43 = 12124785117276362961;
        }
        match current_block_43 {
            6174974146017752131 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !gmp_zend_parse_arg_into_mpz(_arg, &raw mut gmpnum_a, _i)
                    as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    _error_code = ZPP_ERROR_FAILURE;
                    if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                        zend_argument_type_error(
                            _i,
                            b"must be of type GMP|string|int, %s given\0" as *const u8
                                as *const ::core::ffi::c_char,
                            zend_zval_value_name(_arg),
                        );
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    gmp_create(return_value, &raw mut gmpnum_result);
    __gmpz_nextprime(gmpnum_result, gmpnum_a as mpz_srcptr);
}
#[no_mangle]
pub unsafe extern "C" fn zif_gmp_add(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut gmpnum_a: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    let mut gmpnum_b: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    let mut gmpnum_result: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 2 as uint32_t;
    let mut _max_num_args: uint32_t = 2 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_74: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_74 = 5854763015135596753;
            } else {
                current_block_74 = 12124785117276362961;
            }
        } else {
            current_block_74 = 12124785117276362961;
        }
        match current_block_74 {
            5854763015135596753 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !gmp_zend_parse_arg_into_mpz(_arg, &raw mut gmpnum_a, _i)
                    as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    _error_code = ZPP_ERROR_FAILURE;
                    if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                        zend_argument_type_error(
                            _i,
                            b"must be of type GMP|string|int, %s given\0" as *const u8
                                as *const ::core::ffi::c_char,
                            zend_zval_value_name(_arg),
                        );
                    }
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                        {
                            current_block_74 = 5854763015135596753;
                        } else {
                            current_block_74 = 13678349939556791712;
                        }
                    } else {
                        current_block_74 = 13678349939556791712;
                    }
                    match current_block_74 {
                        5854763015135596753 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !gmp_zend_parse_arg_into_mpz(_arg, &raw mut gmpnum_b, _i)
                                as ::core::ffi::c_int as ::core::ffi::c_long != 0
                            {
                                _error_code = ZPP_ERROR_FAILURE;
                                if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                                    zend_argument_type_error(
                                        _i,
                                        b"must be of type GMP|string|int, %s given\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        zend_zval_value_name(_arg),
                                    );
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    gmp_create(return_value, &raw mut gmpnum_result);
    __gmpz_add(gmpnum_result, gmpnum_a as mpz_srcptr, gmpnum_b as mpz_srcptr);
}
#[no_mangle]
pub unsafe extern "C" fn zif_gmp_sub(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut gmpnum_a: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    let mut gmpnum_b: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    let mut gmpnum_result: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 2 as uint32_t;
    let mut _max_num_args: uint32_t = 2 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_74: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_74 = 5854763015135596753;
            } else {
                current_block_74 = 12124785117276362961;
            }
        } else {
            current_block_74 = 12124785117276362961;
        }
        match current_block_74 {
            5854763015135596753 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !gmp_zend_parse_arg_into_mpz(_arg, &raw mut gmpnum_a, _i)
                    as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    _error_code = ZPP_ERROR_FAILURE;
                    if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                        zend_argument_type_error(
                            _i,
                            b"must be of type GMP|string|int, %s given\0" as *const u8
                                as *const ::core::ffi::c_char,
                            zend_zval_value_name(_arg),
                        );
                    }
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                        {
                            current_block_74 = 5854763015135596753;
                        } else {
                            current_block_74 = 13678349939556791712;
                        }
                    } else {
                        current_block_74 = 13678349939556791712;
                    }
                    match current_block_74 {
                        5854763015135596753 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !gmp_zend_parse_arg_into_mpz(_arg, &raw mut gmpnum_b, _i)
                                as ::core::ffi::c_int as ::core::ffi::c_long != 0
                            {
                                _error_code = ZPP_ERROR_FAILURE;
                                if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                                    zend_argument_type_error(
                                        _i,
                                        b"must be of type GMP|string|int, %s given\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        zend_zval_value_name(_arg),
                                    );
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    gmp_create(return_value, &raw mut gmpnum_result);
    __gmpz_sub(gmpnum_result, gmpnum_a as mpz_srcptr, gmpnum_b as mpz_srcptr);
}
#[no_mangle]
pub unsafe extern "C" fn zif_gmp_mul(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut gmpnum_a: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    let mut gmpnum_b: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    let mut gmpnum_result: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 2 as uint32_t;
    let mut _max_num_args: uint32_t = 2 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_74: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_74 = 5854763015135596753;
            } else {
                current_block_74 = 12124785117276362961;
            }
        } else {
            current_block_74 = 12124785117276362961;
        }
        match current_block_74 {
            5854763015135596753 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !gmp_zend_parse_arg_into_mpz(_arg, &raw mut gmpnum_a, _i)
                    as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    _error_code = ZPP_ERROR_FAILURE;
                    if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                        zend_argument_type_error(
                            _i,
                            b"must be of type GMP|string|int, %s given\0" as *const u8
                                as *const ::core::ffi::c_char,
                            zend_zval_value_name(_arg),
                        );
                    }
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                        {
                            current_block_74 = 5854763015135596753;
                        } else {
                            current_block_74 = 13678349939556791712;
                        }
                    } else {
                        current_block_74 = 13678349939556791712;
                    }
                    match current_block_74 {
                        5854763015135596753 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !gmp_zend_parse_arg_into_mpz(_arg, &raw mut gmpnum_b, _i)
                                as ::core::ffi::c_int as ::core::ffi::c_long != 0
                            {
                                _error_code = ZPP_ERROR_FAILURE;
                                if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                                    zend_argument_type_error(
                                        _i,
                                        b"must be of type GMP|string|int, %s given\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        zend_zval_value_name(_arg),
                                    );
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    gmp_create(return_value, &raw mut gmpnum_result);
    __gmpz_mul(gmpnum_result, gmpnum_a as mpz_srcptr, gmpnum_b as mpz_srcptr);
}
#[no_mangle]
pub unsafe extern "C" fn zif_gmp_gcd(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut gmpnum_a: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    let mut gmpnum_b: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    let mut gmpnum_result: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 2 as uint32_t;
    let mut _max_num_args: uint32_t = 2 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_74: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_74 = 5854763015135596753;
            } else {
                current_block_74 = 12124785117276362961;
            }
        } else {
            current_block_74 = 12124785117276362961;
        }
        match current_block_74 {
            5854763015135596753 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !gmp_zend_parse_arg_into_mpz(_arg, &raw mut gmpnum_a, _i)
                    as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    _error_code = ZPP_ERROR_FAILURE;
                    if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                        zend_argument_type_error(
                            _i,
                            b"must be of type GMP|string|int, %s given\0" as *const u8
                                as *const ::core::ffi::c_char,
                            zend_zval_value_name(_arg),
                        );
                    }
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                        {
                            current_block_74 = 5854763015135596753;
                        } else {
                            current_block_74 = 13678349939556791712;
                        }
                    } else {
                        current_block_74 = 13678349939556791712;
                    }
                    match current_block_74 {
                        5854763015135596753 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !gmp_zend_parse_arg_into_mpz(_arg, &raw mut gmpnum_b, _i)
                                as ::core::ffi::c_int as ::core::ffi::c_long != 0
                            {
                                _error_code = ZPP_ERROR_FAILURE;
                                if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                                    zend_argument_type_error(
                                        _i,
                                        b"must be of type GMP|string|int, %s given\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        zend_zval_value_name(_arg),
                                    );
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    gmp_create(return_value, &raw mut gmpnum_result);
    __gmpz_gcd(gmpnum_result, gmpnum_a as mpz_srcptr, gmpnum_b as mpz_srcptr);
}
#[no_mangle]
pub unsafe extern "C" fn zif_gmp_lcm(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut gmpnum_a: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    let mut gmpnum_b: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    let mut gmpnum_result: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 2 as uint32_t;
    let mut _max_num_args: uint32_t = 2 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_74: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_74 = 5854763015135596753;
            } else {
                current_block_74 = 12124785117276362961;
            }
        } else {
            current_block_74 = 12124785117276362961;
        }
        match current_block_74 {
            5854763015135596753 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !gmp_zend_parse_arg_into_mpz(_arg, &raw mut gmpnum_a, _i)
                    as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    _error_code = ZPP_ERROR_FAILURE;
                    if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                        zend_argument_type_error(
                            _i,
                            b"must be of type GMP|string|int, %s given\0" as *const u8
                                as *const ::core::ffi::c_char,
                            zend_zval_value_name(_arg),
                        );
                    }
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                        {
                            current_block_74 = 5854763015135596753;
                        } else {
                            current_block_74 = 13678349939556791712;
                        }
                    } else {
                        current_block_74 = 13678349939556791712;
                    }
                    match current_block_74 {
                        5854763015135596753 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !gmp_zend_parse_arg_into_mpz(_arg, &raw mut gmpnum_b, _i)
                                as ::core::ffi::c_int as ::core::ffi::c_long != 0
                            {
                                _error_code = ZPP_ERROR_FAILURE;
                                if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                                    zend_argument_type_error(
                                        _i,
                                        b"must be of type GMP|string|int, %s given\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        zend_zval_value_name(_arg),
                                    );
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    gmp_create(return_value, &raw mut gmpnum_result);
    __gmpz_lcm(gmpnum_result, gmpnum_a as mpz_srcptr, gmpnum_b as mpz_srcptr);
}
#[no_mangle]
pub unsafe extern "C" fn zif_gmp_and(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut gmpnum_a: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    let mut gmpnum_b: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    let mut gmpnum_result: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 2 as uint32_t;
    let mut _max_num_args: uint32_t = 2 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_74: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_74 = 5854763015135596753;
            } else {
                current_block_74 = 12124785117276362961;
            }
        } else {
            current_block_74 = 12124785117276362961;
        }
        match current_block_74 {
            5854763015135596753 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !gmp_zend_parse_arg_into_mpz(_arg, &raw mut gmpnum_a, _i)
                    as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    _error_code = ZPP_ERROR_FAILURE;
                    if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                        zend_argument_type_error(
                            _i,
                            b"must be of type GMP|string|int, %s given\0" as *const u8
                                as *const ::core::ffi::c_char,
                            zend_zval_value_name(_arg),
                        );
                    }
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                        {
                            current_block_74 = 5854763015135596753;
                        } else {
                            current_block_74 = 13678349939556791712;
                        }
                    } else {
                        current_block_74 = 13678349939556791712;
                    }
                    match current_block_74 {
                        5854763015135596753 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !gmp_zend_parse_arg_into_mpz(_arg, &raw mut gmpnum_b, _i)
                                as ::core::ffi::c_int as ::core::ffi::c_long != 0
                            {
                                _error_code = ZPP_ERROR_FAILURE;
                                if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                                    zend_argument_type_error(
                                        _i,
                                        b"must be of type GMP|string|int, %s given\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        zend_zval_value_name(_arg),
                                    );
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    gmp_create(return_value, &raw mut gmpnum_result);
    __gmpz_and(gmpnum_result, gmpnum_a as mpz_srcptr, gmpnum_b as mpz_srcptr);
}
#[no_mangle]
pub unsafe extern "C" fn zif_gmp_xor(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut gmpnum_a: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    let mut gmpnum_b: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    let mut gmpnum_result: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 2 as uint32_t;
    let mut _max_num_args: uint32_t = 2 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_74: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_74 = 5854763015135596753;
            } else {
                current_block_74 = 12124785117276362961;
            }
        } else {
            current_block_74 = 12124785117276362961;
        }
        match current_block_74 {
            5854763015135596753 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !gmp_zend_parse_arg_into_mpz(_arg, &raw mut gmpnum_a, _i)
                    as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    _error_code = ZPP_ERROR_FAILURE;
                    if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                        zend_argument_type_error(
                            _i,
                            b"must be of type GMP|string|int, %s given\0" as *const u8
                                as *const ::core::ffi::c_char,
                            zend_zval_value_name(_arg),
                        );
                    }
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                        {
                            current_block_74 = 5854763015135596753;
                        } else {
                            current_block_74 = 13678349939556791712;
                        }
                    } else {
                        current_block_74 = 13678349939556791712;
                    }
                    match current_block_74 {
                        5854763015135596753 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !gmp_zend_parse_arg_into_mpz(_arg, &raw mut gmpnum_b, _i)
                                as ::core::ffi::c_int as ::core::ffi::c_long != 0
                            {
                                _error_code = ZPP_ERROR_FAILURE;
                                if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                                    zend_argument_type_error(
                                        _i,
                                        b"must be of type GMP|string|int, %s given\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        zend_zval_value_name(_arg),
                                    );
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    gmp_create(return_value, &raw mut gmpnum_result);
    __gmpz_xor(gmpnum_result, gmpnum_a as mpz_srcptr, gmpnum_b as mpz_srcptr);
}
#[no_mangle]
pub unsafe extern "C" fn zif_gmp_or(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut gmpnum_a: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    let mut gmpnum_b: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    let mut gmpnum_result: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 2 as uint32_t;
    let mut _max_num_args: uint32_t = 2 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_74: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_74 = 5854763015135596753;
            } else {
                current_block_74 = 12124785117276362961;
            }
        } else {
            current_block_74 = 12124785117276362961;
        }
        match current_block_74 {
            5854763015135596753 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !gmp_zend_parse_arg_into_mpz(_arg, &raw mut gmpnum_a, _i)
                    as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    _error_code = ZPP_ERROR_FAILURE;
                    if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                        zend_argument_type_error(
                            _i,
                            b"must be of type GMP|string|int, %s given\0" as *const u8
                                as *const ::core::ffi::c_char,
                            zend_zval_value_name(_arg),
                        );
                    }
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                        {
                            current_block_74 = 5854763015135596753;
                        } else {
                            current_block_74 = 13678349939556791712;
                        }
                    } else {
                        current_block_74 = 13678349939556791712;
                    }
                    match current_block_74 {
                        5854763015135596753 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !gmp_zend_parse_arg_into_mpz(_arg, &raw mut gmpnum_b, _i)
                                as ::core::ffi::c_int as ::core::ffi::c_long != 0
                            {
                                _error_code = ZPP_ERROR_FAILURE;
                                if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                                    zend_argument_type_error(
                                        _i,
                                        b"must be of type GMP|string|int, %s given\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        zend_zval_value_name(_arg),
                                    );
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    gmp_create(return_value, &raw mut gmpnum_result);
    __gmpz_ior(gmpnum_result, gmpnum_a as mpz_srcptr, gmpnum_b as mpz_srcptr);
}
#[no_mangle]
pub unsafe extern "C" fn zif_gmp_fact(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut gmpnum: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    let mut gmpnum_result: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_43: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_43 = 14775119014532381840;
            } else {
                current_block_43 = 13797916685926291137;
            }
        } else {
            current_block_43 = 13797916685926291137;
        }
        match current_block_43 {
            14775119014532381840 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !gmp_zend_parse_arg_into_mpz(_arg, &raw mut gmpnum, _i)
                    as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    _error_code = ZPP_ERROR_FAILURE;
                    if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                        zend_argument_type_error(
                            _i,
                            b"must be of type GMP|string|int, %s given\0" as *const u8
                                as *const ::core::ffi::c_char,
                            zend_zval_value_name(_arg),
                        );
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if (if (*gmpnum)._mp_size < 0 as ::core::ffi::c_int {
        -(1 as ::core::ffi::c_int)
    } else {
        ((*gmpnum)._mp_size > 0 as ::core::ffi::c_int) as ::core::ffi::c_int
    }) < 0 as ::core::ffi::c_int
    {
        zend_argument_value_error(
            1 as uint32_t,
            b"must be greater than or equal to 0\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    gmp_create(return_value, &raw mut gmpnum_result);
    __gmpz_fac_ui(gmpnum_result, __gmpz_get_ui(gmpnum as mpz_srcptr));
}
#[no_mangle]
pub unsafe extern "C" fn zif_gmp_binomial(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut gmpnum_n: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    let mut k: zend_long = 0;
    let mut gmpnum_result: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 2 as uint32_t;
    let mut _max_num_args: uint32_t = 2 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_72: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_72 = 17441561948628420366;
            } else {
                current_block_72 = 26972500619410423;
            }
        } else {
            current_block_72 = 26972500619410423;
        }
        match current_block_72 {
            17441561948628420366 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !gmp_zend_parse_arg_into_mpz(_arg, &raw mut gmpnum_n, _i)
                    as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    _error_code = ZPP_ERROR_FAILURE;
                    if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                        zend_argument_type_error(
                            _i,
                            b"must be of type GMP|string|int, %s given\0" as *const u8
                                as *const ::core::ffi::c_char,
                            zend_zval_value_name(_arg),
                        );
                    }
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                        {
                            current_block_72 = 17441561948628420366;
                        } else {
                            current_block_72 = 11793792312832361944;
                        }
                    } else {
                        current_block_72 = 11793792312832361944;
                    }
                    match current_block_72 {
                        17441561948628420366 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_long(
                                _arg,
                                &raw mut k,
                                &raw mut _dummy,
                                0 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                            {
                                _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_LONG as ::core::ffi::c_int
                                }) as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if php_zend_type_core::value_is_negative(k) {
        zend_argument_value_error(
            2 as uint32_t,
            b"must be greater than or equal to 0\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    gmp_create(return_value, &raw mut gmpnum_result);
    __gmpz_bin_ui(gmpnum_result, gmpnum_n as mpz_srcptr, k as ::core::ffi::c_ulong);
}
#[no_mangle]
pub unsafe extern "C" fn zif_gmp_pow(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut gmpnum_result: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    let mut gmpnum_base: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    let mut exp: zend_long = 0;
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 2 as uint32_t;
    let mut _max_num_args: uint32_t = 2 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_72: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_72 = 17441561948628420366;
            } else {
                current_block_72 = 26972500619410423;
            }
        } else {
            current_block_72 = 26972500619410423;
        }
        match current_block_72 {
            17441561948628420366 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !gmp_zend_parse_arg_into_mpz(_arg, &raw mut gmpnum_base, _i)
                    as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    _error_code = ZPP_ERROR_FAILURE;
                    if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                        zend_argument_type_error(
                            _i,
                            b"must be of type GMP|string|int, %s given\0" as *const u8
                                as *const ::core::ffi::c_char,
                            zend_zval_value_name(_arg),
                        );
                    }
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                        {
                            current_block_72 = 17441561948628420366;
                        } else {
                            current_block_72 = 11793792312832361944;
                        }
                    } else {
                        current_block_72 = 11793792312832361944;
                    }
                    match current_block_72 {
                        17441561948628420366 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_long(
                                _arg,
                                &raw mut exp,
                                &raw mut _dummy,
                                0 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                            {
                                _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_LONG as ::core::ffi::c_int
                                }) as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if php_zend_type_core::value_is_negative(exp) {
        zend_argument_value_error(
            2 as uint32_t,
            b"must be greater than or equal to 0\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    gmp_create(return_value, &raw mut gmpnum_result);
    __gmpz_pow_ui(gmpnum_result, gmpnum_base as mpz_srcptr, exp as ::core::ffi::c_ulong);
}
#[no_mangle]
pub unsafe extern "C" fn zif_gmp_powm(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut gmpnum_base: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    let mut gmpnum_exp: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    let mut gmpnum_mod: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    let mut gmpnum_result: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 3 as uint32_t;
    let mut _max_num_args: uint32_t = 3 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_105: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_105 = 14483658890531361756;
            } else {
                current_block_105 = 12124785117276362961;
            }
        } else {
            current_block_105 = 12124785117276362961;
        }
        match current_block_105 {
            14483658890531361756 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !gmp_zend_parse_arg_into_mpz(_arg, &raw mut gmpnum_base, _i)
                    as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    _error_code = ZPP_ERROR_FAILURE;
                    if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                        zend_argument_type_error(
                            _i,
                            b"must be of type GMP|string|int, %s given\0" as *const u8
                                as *const ::core::ffi::c_char,
                            zend_zval_value_name(_arg),
                        );
                    }
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                        {
                            current_block_105 = 14483658890531361756;
                        } else {
                            current_block_105 = 13678349939556791712;
                        }
                    } else {
                        current_block_105 = 13678349939556791712;
                    }
                    match current_block_105 {
                        14483658890531361756 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !gmp_zend_parse_arg_into_mpz(
                                _arg,
                                &raw mut gmpnum_exp,
                                _i,
                            ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                            {
                                _error_code = ZPP_ERROR_FAILURE;
                                if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                                    zend_argument_type_error(
                                        _i,
                                        b"must be of type GMP|string|int, %s given\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        zend_zval_value_name(_arg),
                                    );
                                }
                            } else {
                                _i = _i.wrapping_add(1);
                                if _optional {
                                    if (_i > _num_args) as ::core::ffi::c_int
                                        as ::core::ffi::c_long != 0
                                    {
                                        current_block_105 = 14483658890531361756;
                                    } else {
                                        current_block_105 = 17787701279558130514;
                                    }
                                } else {
                                    current_block_105 = 17787701279558130514;
                                }
                                match current_block_105 {
                                    14483658890531361756 => {}
                                    _ => {
                                        _real_arg = _real_arg.offset(1);
                                        _arg = _real_arg;
                                        if !gmp_zend_parse_arg_into_mpz(
                                            _arg,
                                            &raw mut gmpnum_mod,
                                            _i,
                                        ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                                        {
                                            _error_code = ZPP_ERROR_FAILURE;
                                            if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                                                zend_argument_type_error(
                                                    _i,
                                                    b"must be of type GMP|string|int, %s given\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    zend_zval_value_name(_arg),
                                                );
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if (if (*gmpnum_exp)._mp_size < 0 as ::core::ffi::c_int {
        -(1 as ::core::ffi::c_int)
    } else {
        ((*gmpnum_exp)._mp_size > 0 as ::core::ffi::c_int) as ::core::ffi::c_int
    }) < 0 as ::core::ffi::c_int
    {
        zend_argument_value_error(
            2 as uint32_t,
            b"must be greater than or equal to 0\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if if 0 != 0 && 0 as ::core::ffi::c_int == 0 as ::core::ffi::c_int {
        if (*gmpnum_mod)._mp_size < 0 as ::core::ffi::c_int {
            -(1 as ::core::ffi::c_int)
        } else {
            ((*gmpnum_mod)._mp_size > 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        }
    } else {
        __gmpz_cmp_ui(gmpnum_mod as mpz_srcptr, 0 as ::core::ffi::c_ulong)
    } == 0
    {
        zend_throw_exception_ex(
            zend_ce_division_by_zero_error,
            0 as zend_long,
            b"Modulo by zero\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    gmp_create(return_value, &raw mut gmpnum_result);
    __gmpz_powm(
        gmpnum_result,
        gmpnum_base as mpz_srcptr,
        gmpnum_exp as mpz_srcptr,
        gmpnum_mod as mpz_srcptr,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zif_gmp_sqrt(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut gmpnum_a: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    let mut gmpnum_result: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_43: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_43 = 6174974146017752131;
            } else {
                current_block_43 = 12124785117276362961;
            }
        } else {
            current_block_43 = 12124785117276362961;
        }
        match current_block_43 {
            6174974146017752131 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !gmp_zend_parse_arg_into_mpz(_arg, &raw mut gmpnum_a, _i)
                    as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    _error_code = ZPP_ERROR_FAILURE;
                    if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                        zend_argument_type_error(
                            _i,
                            b"must be of type GMP|string|int, %s given\0" as *const u8
                                as *const ::core::ffi::c_char,
                            zend_zval_value_name(_arg),
                        );
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if (if (*gmpnum_a)._mp_size < 0 as ::core::ffi::c_int {
        -(1 as ::core::ffi::c_int)
    } else {
        ((*gmpnum_a)._mp_size > 0 as ::core::ffi::c_int) as ::core::ffi::c_int
    }) < 0 as ::core::ffi::c_int
    {
        zend_argument_value_error(
            1 as uint32_t,
            b"must be greater than or equal to 0\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    gmp_create(return_value, &raw mut gmpnum_result);
    __gmpz_sqrt(gmpnum_result, gmpnum_a as mpz_srcptr);
}
#[no_mangle]
pub unsafe extern "C" fn zif_gmp_sqrtrem(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut gmpnum_a: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    let mut gmpnum_result1: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    let mut gmpnum_result2: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    let mut result1: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut result2: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_43: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_43 = 14775119014532381840;
            } else {
                current_block_43 = 13797916685926291137;
            }
        } else {
            current_block_43 = 13797916685926291137;
        }
        match current_block_43 {
            14775119014532381840 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !gmp_zend_parse_arg_into_mpz(_arg, &raw mut gmpnum_a, _i)
                    as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    _error_code = ZPP_ERROR_FAILURE;
                    if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                        zend_argument_type_error(
                            _i,
                            b"must be of type GMP|string|int, %s given\0" as *const u8
                                as *const ::core::ffi::c_char,
                            zend_zval_value_name(_arg),
                        );
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if (if (*gmpnum_a)._mp_size < 0 as ::core::ffi::c_int {
        -(1 as ::core::ffi::c_int)
    } else {
        ((*gmpnum_a)._mp_size > 0 as ::core::ffi::c_int) as ::core::ffi::c_int
    }) < 0 as ::core::ffi::c_int
    {
        zend_argument_value_error(
            1 as uint32_t,
            b"must be greater than or equal to 0\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    gmp_create(&raw mut result1, &raw mut gmpnum_result1);
    gmp_create(&raw mut result2, &raw mut gmpnum_result2);
    let mut __arr_0: *mut zend_array = zend_new_pair(&raw mut result1, &raw mut result2)
        as *mut zend_array;
    let mut __z_0: *mut zval = return_value;
    (*__z_0).value.arr = __arr_0 as *mut zend_array;
    (*__z_0).u1.type_info = IS_ARRAY_EX as uint32_t;
    __gmpz_sqrtrem(gmpnum_result1, gmpnum_result2, gmpnum_a as mpz_srcptr);
}
#[no_mangle]
pub unsafe extern "C" fn zif_gmp_root(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut nth: zend_long = 0;
    let mut gmpnum_a: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    let mut gmpnum_result: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 2 as uint32_t;
    let mut _max_num_args: uint32_t = 2 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_72: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_72 = 11796148217846552555;
            } else {
                current_block_72 = 13797916685926291137;
            }
        } else {
            current_block_72 = 13797916685926291137;
        }
        match current_block_72 {
            11796148217846552555 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !gmp_zend_parse_arg_into_mpz(_arg, &raw mut gmpnum_a, _i)
                    as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    _error_code = ZPP_ERROR_FAILURE;
                    if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                        zend_argument_type_error(
                            _i,
                            b"must be of type GMP|string|int, %s given\0" as *const u8
                                as *const ::core::ffi::c_char,
                            zend_zval_value_name(_arg),
                        );
                    }
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                        {
                            current_block_72 = 11796148217846552555;
                        } else {
                            current_block_72 = 14945149239039849694;
                        }
                    } else {
                        current_block_72 = 14945149239039849694;
                    }
                    match current_block_72 {
                        11796148217846552555 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_long(
                                _arg,
                                &raw mut nth,
                                &raw mut _dummy,
                                0 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                            {
                                _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_LONG as ::core::ffi::c_int
                                }) as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if php_zend_type_core::value_is_nonpositive(nth) {
        zend_argument_value_error(
            2 as uint32_t,
            b"must be greater than 0\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if nth % 2 as zend_long == 0 as zend_long
        && (if (*gmpnum_a)._mp_size < 0 as ::core::ffi::c_int {
            -(1 as ::core::ffi::c_int)
        } else {
            ((*gmpnum_a)._mp_size > 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        }) < 0 as ::core::ffi::c_int
    {
        zend_argument_value_error(
            2 as uint32_t,
            b"must be odd if argument #1 ($a) is negative\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    gmp_create(return_value, &raw mut gmpnum_result);
    __gmpz_root(gmpnum_result, gmpnum_a as mpz_srcptr, nth as ::core::ffi::c_ulong);
}
#[no_mangle]
pub unsafe extern "C" fn zif_gmp_rootrem(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut nth: zend_long = 0;
    let mut gmpnum_a: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    let mut gmpnum_result1: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    let mut gmpnum_result2: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    let mut result1: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut result2: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 2 as uint32_t;
    let mut _max_num_args: uint32_t = 2 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_72: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_72 = 17441561948628420366;
            } else {
                current_block_72 = 26972500619410423;
            }
        } else {
            current_block_72 = 26972500619410423;
        }
        match current_block_72 {
            17441561948628420366 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !gmp_zend_parse_arg_into_mpz(_arg, &raw mut gmpnum_a, _i)
                    as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    _error_code = ZPP_ERROR_FAILURE;
                    if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                        zend_argument_type_error(
                            _i,
                            b"must be of type GMP|string|int, %s given\0" as *const u8
                                as *const ::core::ffi::c_char,
                            zend_zval_value_name(_arg),
                        );
                    }
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                        {
                            current_block_72 = 17441561948628420366;
                        } else {
                            current_block_72 = 11793792312832361944;
                        }
                    } else {
                        current_block_72 = 11793792312832361944;
                    }
                    match current_block_72 {
                        17441561948628420366 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_long(
                                _arg,
                                &raw mut nth,
                                &raw mut _dummy,
                                0 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                            {
                                _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_LONG as ::core::ffi::c_int
                                }) as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if php_zend_type_core::value_is_nonpositive(nth) {
        zend_argument_value_error(
            2 as uint32_t,
            b"must be greater than or equal to 1\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if nth % 2 as zend_long == 0 as zend_long
        && (if (*gmpnum_a)._mp_size < 0 as ::core::ffi::c_int {
            -(1 as ::core::ffi::c_int)
        } else {
            ((*gmpnum_a)._mp_size > 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        }) < 0 as ::core::ffi::c_int
    {
        zend_argument_value_error(
            2 as uint32_t,
            b"must be odd if argument #1 ($a) is negative\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    gmp_create(&raw mut result1, &raw mut gmpnum_result1);
    gmp_create(&raw mut result2, &raw mut gmpnum_result2);
    let mut __arr_1: *mut zend_array = zend_new_pair(&raw mut result1, &raw mut result2)
        as *mut zend_array;
    let mut __z_1: *mut zval = return_value;
    (*__z_1).value.arr = __arr_1 as *mut zend_array;
    (*__z_1).u1.type_info = IS_ARRAY_EX as uint32_t;
    __gmpz_rootrem(
        gmpnum_result1,
        gmpnum_result2,
        gmpnum_a as mpz_srcptr,
        nth as ::core::ffi::c_ulong,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zif_gmp_perfect_square(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut gmpnum_a: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_43: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_43 = 6174974146017752131;
            } else {
                current_block_43 = 12124785117276362961;
            }
        } else {
            current_block_43 = 12124785117276362961;
        }
        match current_block_43 {
            6174974146017752131 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !gmp_zend_parse_arg_into_mpz(_arg, &raw mut gmpnum_a, _i)
                    as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    _error_code = ZPP_ERROR_FAILURE;
                    if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                        zend_argument_type_error(
                            _i,
                            b"must be of type GMP|string|int, %s given\0" as *const u8
                                as *const ::core::ffi::c_char,
                            zend_zval_value_name(_arg),
                        );
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    (*return_value).u1.type_info = (if __gmpz_perfect_square_p(gmpnum_a as mpz_srcptr)
        != 0 as ::core::ffi::c_int
    {
        IS_TRUE
    } else {
        IS_FALSE
    }) as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_gmp_perfect_power(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut gmpnum_a: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_43: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_43 = 6174974146017752131;
            } else {
                current_block_43 = 12124785117276362961;
            }
        } else {
            current_block_43 = 12124785117276362961;
        }
        match current_block_43 {
            6174974146017752131 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !gmp_zend_parse_arg_into_mpz(_arg, &raw mut gmpnum_a, _i)
                    as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    _error_code = ZPP_ERROR_FAILURE;
                    if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                        zend_argument_type_error(
                            _i,
                            b"must be of type GMP|string|int, %s given\0" as *const u8
                                as *const ::core::ffi::c_char,
                            zend_zval_value_name(_arg),
                        );
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    (*return_value).u1.type_info = (if __gmpz_perfect_power_p(gmpnum_a as mpz_srcptr)
        != 0 as ::core::ffi::c_int
    {
        IS_TRUE
    } else {
        IS_FALSE
    }) as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_gmp_prob_prime(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut gmpnum_a: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    let mut reps: zend_long = 10 as zend_long;
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 2 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_73: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_73 = 10435735846551762309;
            } else {
                current_block_73 = 13797916685926291137;
            }
        } else {
            current_block_73 = 13797916685926291137;
        }
        match current_block_73 {
            10435735846551762309 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !gmp_zend_parse_arg_into_mpz(_arg, &raw mut gmpnum_a, _i)
                    as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    _error_code = ZPP_ERROR_FAILURE;
                    if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                        zend_argument_type_error(
                            _i,
                            b"must be of type GMP|string|int, %s given\0" as *const u8
                                as *const ::core::ffi::c_char,
                            zend_zval_value_name(_arg),
                        );
                    }
                } else {
                    _optional = 1 as ::core::ffi::c_int != 0;
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                        {
                            current_block_73 = 10435735846551762309;
                        } else {
                            current_block_73 = 5141539773904409130;
                        }
                    } else {
                        current_block_73 = 5141539773904409130;
                    }
                    match current_block_73 {
                        10435735846551762309 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_long(
                                _arg,
                                &raw mut reps,
                                &raw mut _dummy,
                                0 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                            {
                                _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_LONG as ::core::ffi::c_int
                                }) as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    let mut __z_1: *mut zval = return_value;
    (*__z_1).value.lval = __gmpz_probab_prime_p(
        gmpnum_a as mpz_srcptr,
        reps as ::core::ffi::c_int,
    ) as zend_long;
    (*__z_1).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_gmp_gcdext(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut gmpnum_a: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    let mut gmpnum_b: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    let mut gmpnum_t: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    let mut gmpnum_s: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    let mut gmpnum_g: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    let mut result_g: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut result_s: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut result_t: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 2 as uint32_t;
    let mut _max_num_args: uint32_t = 2 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_74: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_74 = 13723035087248630346;
            } else {
                current_block_74 = 13797916685926291137;
            }
        } else {
            current_block_74 = 13797916685926291137;
        }
        match current_block_74 {
            13723035087248630346 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !gmp_zend_parse_arg_into_mpz(_arg, &raw mut gmpnum_a, _i)
                    as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    _error_code = ZPP_ERROR_FAILURE;
                    if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                        zend_argument_type_error(
                            _i,
                            b"must be of type GMP|string|int, %s given\0" as *const u8
                                as *const ::core::ffi::c_char,
                            zend_zval_value_name(_arg),
                        );
                    }
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                        {
                            current_block_74 = 13723035087248630346;
                        } else {
                            current_block_74 = 14945149239039849694;
                        }
                    } else {
                        current_block_74 = 14945149239039849694;
                    }
                    match current_block_74 {
                        13723035087248630346 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !gmp_zend_parse_arg_into_mpz(_arg, &raw mut gmpnum_b, _i)
                                as ::core::ffi::c_int as ::core::ffi::c_long != 0
                            {
                                _error_code = ZPP_ERROR_FAILURE;
                                if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                                    zend_argument_type_error(
                                        _i,
                                        b"must be of type GMP|string|int, %s given\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        zend_zval_value_name(_arg),
                                    );
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    gmp_create(&raw mut result_g, &raw mut gmpnum_g);
    gmp_create(&raw mut result_s, &raw mut gmpnum_s);
    gmp_create(&raw mut result_t, &raw mut gmpnum_t);
    let mut __arr_1: *mut zend_array = if 0 != 0 {
        if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array(0 as uint32_t) as *mut zend_array
    };
    let mut __z_1: *mut zval = return_value;
    (*__z_1).value.arr = __arr_1 as *mut zend_array;
    (*__z_1).u1.type_info = IS_ARRAY_EX as uint32_t;
    add_assoc_zval(
        return_value,
        b"g\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut result_g,
    );
    add_assoc_zval(
        return_value,
        b"s\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut result_s,
    );
    add_assoc_zval(
        return_value,
        b"t\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut result_t,
    );
    __gmpz_gcdext(
        gmpnum_g,
        gmpnum_s,
        gmpnum_t,
        gmpnum_a as mpz_srcptr,
        gmpnum_b as mpz_srcptr,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zif_gmp_invert(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut gmpnum_a: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    let mut gmpnum_b: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    let mut gmpnum_result: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    let mut res: ::core::ffi::c_int = 0;
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 2 as uint32_t;
    let mut _max_num_args: uint32_t = 2 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_74: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_74 = 13723035087248630346;
            } else {
                current_block_74 = 13797916685926291137;
            }
        } else {
            current_block_74 = 13797916685926291137;
        }
        match current_block_74 {
            13723035087248630346 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !gmp_zend_parse_arg_into_mpz(_arg, &raw mut gmpnum_a, _i)
                    as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    _error_code = ZPP_ERROR_FAILURE;
                    if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                        zend_argument_type_error(
                            _i,
                            b"must be of type GMP|string|int, %s given\0" as *const u8
                                as *const ::core::ffi::c_char,
                            zend_zval_value_name(_arg),
                        );
                    }
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                        {
                            current_block_74 = 13723035087248630346;
                        } else {
                            current_block_74 = 14945149239039849694;
                        }
                    } else {
                        current_block_74 = 14945149239039849694;
                    }
                    match current_block_74 {
                        13723035087248630346 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !gmp_zend_parse_arg_into_mpz(_arg, &raw mut gmpnum_b, _i)
                                as ::core::ffi::c_int as ::core::ffi::c_long != 0
                            {
                                _error_code = ZPP_ERROR_FAILURE;
                                if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                                    zend_argument_type_error(
                                        _i,
                                        b"must be of type GMP|string|int, %s given\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        zend_zval_value_name(_arg),
                                    );
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if if 0 != 0 && 0 as ::core::ffi::c_int == 0 as ::core::ffi::c_int {
        if (*gmpnum_b)._mp_size < 0 as ::core::ffi::c_int {
            -(1 as ::core::ffi::c_int)
        } else {
            ((*gmpnum_b)._mp_size > 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        }
    } else {
        __gmpz_cmp_ui(gmpnum_b as mpz_srcptr, 0 as ::core::ffi::c_ulong)
    } == 0
    {
        zend_throw_exception_ex(
            zend_ce_division_by_zero_error,
            0 as zend_long,
            b"Division by zero\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    gmp_create(return_value, &raw mut gmpnum_result);
    res = __gmpz_invert(gmpnum_result, gmpnum_a as mpz_srcptr, gmpnum_b as mpz_srcptr);
    if php_zend_type_core::value_is_zero(res) {
        zval_ptr_dtor(return_value as *mut zval);
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
}
#[no_mangle]
pub unsafe extern "C" fn zif_gmp_jacobi(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut gmpnum_a: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    let mut gmpnum_b: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 2 as uint32_t;
    let mut _max_num_args: uint32_t = 2 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_74: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_74 = 5854763015135596753;
            } else {
                current_block_74 = 12124785117276362961;
            }
        } else {
            current_block_74 = 12124785117276362961;
        }
        match current_block_74 {
            5854763015135596753 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !gmp_zend_parse_arg_into_mpz(_arg, &raw mut gmpnum_a, _i)
                    as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    _error_code = ZPP_ERROR_FAILURE;
                    if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                        zend_argument_type_error(
                            _i,
                            b"must be of type GMP|string|int, %s given\0" as *const u8
                                as *const ::core::ffi::c_char,
                            zend_zval_value_name(_arg),
                        );
                    }
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                        {
                            current_block_74 = 5854763015135596753;
                        } else {
                            current_block_74 = 13678349939556791712;
                        }
                    } else {
                        current_block_74 = 13678349939556791712;
                    }
                    match current_block_74 {
                        5854763015135596753 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !gmp_zend_parse_arg_into_mpz(_arg, &raw mut gmpnum_b, _i)
                                as ::core::ffi::c_int as ::core::ffi::c_long != 0
                            {
                                _error_code = ZPP_ERROR_FAILURE;
                                if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                                    zend_argument_type_error(
                                        _i,
                                        b"must be of type GMP|string|int, %s given\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        zend_zval_value_name(_arg),
                                    );
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    let mut __z_1: *mut zval = return_value;
    (*__z_1).value.lval = __gmpz_jacobi(gmpnum_a as mpz_srcptr, gmpnum_b as mpz_srcptr)
        as zend_long;
    (*__z_1).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_gmp_legendre(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut gmpnum_a: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    let mut gmpnum_b: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 2 as uint32_t;
    let mut _max_num_args: uint32_t = 2 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_74: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_74 = 5854763015135596753;
            } else {
                current_block_74 = 12124785117276362961;
            }
        } else {
            current_block_74 = 12124785117276362961;
        }
        match current_block_74 {
            5854763015135596753 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !gmp_zend_parse_arg_into_mpz(_arg, &raw mut gmpnum_a, _i)
                    as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    _error_code = ZPP_ERROR_FAILURE;
                    if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                        zend_argument_type_error(
                            _i,
                            b"must be of type GMP|string|int, %s given\0" as *const u8
                                as *const ::core::ffi::c_char,
                            zend_zval_value_name(_arg),
                        );
                    }
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                        {
                            current_block_74 = 5854763015135596753;
                        } else {
                            current_block_74 = 13678349939556791712;
                        }
                    } else {
                        current_block_74 = 13678349939556791712;
                    }
                    match current_block_74 {
                        5854763015135596753 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !gmp_zend_parse_arg_into_mpz(_arg, &raw mut gmpnum_b, _i)
                                as ::core::ffi::c_int as ::core::ffi::c_long != 0
                            {
                                _error_code = ZPP_ERROR_FAILURE;
                                if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                                    zend_argument_type_error(
                                        _i,
                                        b"must be of type GMP|string|int, %s given\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        zend_zval_value_name(_arg),
                                    );
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    let mut __z_1: *mut zval = return_value;
    (*__z_1).value.lval = __gmpz_jacobi(gmpnum_a as mpz_srcptr, gmpnum_b as mpz_srcptr)
        as zend_long;
    (*__z_1).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_gmp_kronecker(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut gmpnum_a: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    let mut gmpnum_b: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 2 as uint32_t;
    let mut _max_num_args: uint32_t = 2 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_74: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_74 = 5854763015135596753;
            } else {
                current_block_74 = 12124785117276362961;
            }
        } else {
            current_block_74 = 12124785117276362961;
        }
        match current_block_74 {
            5854763015135596753 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !gmp_zend_parse_arg_into_mpz(_arg, &raw mut gmpnum_a, _i)
                    as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    _error_code = ZPP_ERROR_FAILURE;
                    if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                        zend_argument_type_error(
                            _i,
                            b"must be of type GMP|string|int, %s given\0" as *const u8
                                as *const ::core::ffi::c_char,
                            zend_zval_value_name(_arg),
                        );
                    }
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                        {
                            current_block_74 = 5854763015135596753;
                        } else {
                            current_block_74 = 13678349939556791712;
                        }
                    } else {
                        current_block_74 = 13678349939556791712;
                    }
                    match current_block_74 {
                        5854763015135596753 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !gmp_zend_parse_arg_into_mpz(_arg, &raw mut gmpnum_b, _i)
                                as ::core::ffi::c_int as ::core::ffi::c_long != 0
                            {
                                _error_code = ZPP_ERROR_FAILURE;
                                if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                                    zend_argument_type_error(
                                        _i,
                                        b"must be of type GMP|string|int, %s given\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        zend_zval_value_name(_arg),
                                    );
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    let mut __z_1: *mut zval = return_value;
    (*__z_1).value.lval = __gmpz_jacobi(gmpnum_a as mpz_srcptr, gmpnum_b as mpz_srcptr)
        as zend_long;
    (*__z_1).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_gmp_cmp(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut gmpnum_a: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    let mut gmpnum_b: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 2 as uint32_t;
    let mut _max_num_args: uint32_t = 2 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_74: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_74 = 5854763015135596753;
            } else {
                current_block_74 = 12124785117276362961;
            }
        } else {
            current_block_74 = 12124785117276362961;
        }
        match current_block_74 {
            5854763015135596753 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !gmp_zend_parse_arg_into_mpz(_arg, &raw mut gmpnum_a, _i)
                    as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    _error_code = ZPP_ERROR_FAILURE;
                    if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                        zend_argument_type_error(
                            _i,
                            b"must be of type GMP|string|int, %s given\0" as *const u8
                                as *const ::core::ffi::c_char,
                            zend_zval_value_name(_arg),
                        );
                    }
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                        {
                            current_block_74 = 5854763015135596753;
                        } else {
                            current_block_74 = 13678349939556791712;
                        }
                    } else {
                        current_block_74 = 13678349939556791712;
                    }
                    match current_block_74 {
                        5854763015135596753 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !gmp_zend_parse_arg_into_mpz(_arg, &raw mut gmpnum_b, _i)
                                as ::core::ffi::c_int as ::core::ffi::c_long != 0
                            {
                                _error_code = ZPP_ERROR_FAILURE;
                                if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                                    zend_argument_type_error(
                                        _i,
                                        b"must be of type GMP|string|int, %s given\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        zend_zval_value_name(_arg),
                                    );
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    let mut ret: ::core::ffi::c_int = __gmpz_cmp(
        gmpnum_a as mpz_srcptr,
        gmpnum_b as mpz_srcptr,
    );
    let mut __z_1: *mut zval = return_value;
    (*__z_1).value.lval = (if ret == 0 as ::core::ffi::c_int {
        0 as ::core::ffi::c_int
    } else if ret < 0 as ::core::ffi::c_int {
        -(1 as ::core::ffi::c_int)
    } else {
        1 as ::core::ffi::c_int
    }) as zend_long;
    (*__z_1).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_gmp_sign(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut gmpnum_a: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_43: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_43 = 6174974146017752131;
            } else {
                current_block_43 = 12124785117276362961;
            }
        } else {
            current_block_43 = 12124785117276362961;
        }
        match current_block_43 {
            6174974146017752131 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !gmp_zend_parse_arg_into_mpz(_arg, &raw mut gmpnum_a, _i)
                    as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    _error_code = ZPP_ERROR_FAILURE;
                    if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                        zend_argument_type_error(
                            _i,
                            b"must be of type GMP|string|int, %s given\0" as *const u8
                                as *const ::core::ffi::c_char,
                            zend_zval_value_name(_arg),
                        );
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    let mut __z_0: *mut zval = return_value;
    (*__z_0).value.lval = (if (*gmpnum_a)._mp_size < 0 as ::core::ffi::c_int {
        -(1 as ::core::ffi::c_int)
    } else {
        ((*gmpnum_a)._mp_size > 0 as ::core::ffi::c_int) as ::core::ffi::c_int
    }) as zend_long;
    (*__z_0).u1.type_info = IS_LONG as uint32_t;
}
unsafe extern "C" fn gmp_init_random() {
    if !gmp_globals.rand_initialized {
        __gmp_randinit_mt(&raw mut gmp_globals.rand_state as gmp_randstate_ptr);
        let mut seed: ::core::ffi::c_ulong = 0 as ::core::ffi::c_ulong;
        if php_random_bytes_silent(
            &raw mut seed as *mut ::core::ffi::c_void,
            ::core::mem::size_of::<::core::ffi::c_ulong>() as size_t,
        ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
        {
            seed = php_random_generate_fallback_seed() as ::core::ffi::c_ulong;
        }
        __gmp_randseed_ui(&raw mut gmp_globals.rand_state as gmp_randstate_ptr, seed);
        gmp_globals.rand_initialized = 1 as ::core::ffi::c_int != 0;
    }
}
#[no_mangle]
pub unsafe extern "C" fn zif_gmp_random_seed(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut gmpnum_seed: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_43: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_43 = 6174974146017752131;
            } else {
                current_block_43 = 12124785117276362961;
            }
        } else {
            current_block_43 = 12124785117276362961;
        }
        match current_block_43 {
            6174974146017752131 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !gmp_zend_parse_arg_into_mpz(_arg, &raw mut gmpnum_seed, _i)
                    as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    _error_code = ZPP_ERROR_FAILURE;
                    if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                        zend_argument_type_error(
                            _i,
                            b"must be of type GMP|string|int, %s given\0" as *const u8
                                as *const ::core::ffi::c_char,
                            zend_zval_value_name(_arg),
                        );
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    gmp_init_random();
    __gmp_randseed(
        &raw mut gmp_globals.rand_state as gmp_randstate_ptr,
        gmpnum_seed as mpz_srcptr,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zif_gmp_random_bits(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut bits: zend_long = 0;
    let mut gmpnum_result: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut bits,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let maxbits: zend_long = INT_MAX as zend_long;
    if php_zend_type_core::value_is_nonpositive(bits) || bits > maxbits {
        zend_argument_value_error(
            1 as uint32_t,
            b"must be between 1 and %ld\0" as *const u8 as *const ::core::ffi::c_char,
            maxbits,
        );
        return;
    }
    gmp_create(return_value, &raw mut gmpnum_result);
    gmp_init_random();
    __gmpz_urandomb(
        gmpnum_result,
        &raw mut gmp_globals.rand_state as gmp_randstate_ptr,
        bits as mp_bitcnt_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zif_gmp_random_range(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut gmpnum_min: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    let mut gmpnum_max: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    let mut gmpnum_result: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 2 as uint32_t;
    let mut _max_num_args: uint32_t = 2 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_74: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_74 = 5854763015135596753;
            } else {
                current_block_74 = 12124785117276362961;
            }
        } else {
            current_block_74 = 12124785117276362961;
        }
        match current_block_74 {
            5854763015135596753 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !gmp_zend_parse_arg_into_mpz(_arg, &raw mut gmpnum_min, _i)
                    as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    _error_code = ZPP_ERROR_FAILURE;
                    if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                        zend_argument_type_error(
                            _i,
                            b"must be of type GMP|string|int, %s given\0" as *const u8
                                as *const ::core::ffi::c_char,
                            zend_zval_value_name(_arg),
                        );
                    }
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                        {
                            current_block_74 = 5854763015135596753;
                        } else {
                            current_block_74 = 13678349939556791712;
                        }
                    } else {
                        current_block_74 = 13678349939556791712;
                    }
                    match current_block_74 {
                        5854763015135596753 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !gmp_zend_parse_arg_into_mpz(
                                _arg,
                                &raw mut gmpnum_max,
                                _i,
                            ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                            {
                                _error_code = ZPP_ERROR_FAILURE;
                                if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                                    zend_argument_type_error(
                                        _i,
                                        b"must be of type GMP|string|int, %s given\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        zend_zval_value_name(_arg),
                                    );
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    gmp_init_random();
    if __gmpz_cmp(gmpnum_max as mpz_srcptr, gmpnum_min as mpz_srcptr)
        <= 0 as ::core::ffi::c_int
    {
        zend_argument_value_error(
            1 as uint32_t,
            b"must be less than argument #2 ($maximum)\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    gmp_create(return_value, &raw mut gmpnum_result);
    let mut gmpnum_range: mpz_ptr = &raw mut *(&raw mut gmp_globals.zpp_arg
        as *mut mpz_t)
        .offset(2 as ::core::ffi::c_int as isize) as mpz_ptr;
    __gmpz_sub(gmpnum_range, gmpnum_max as mpz_srcptr, gmpnum_min as mpz_srcptr);
    __gmpz_add_ui(gmpnum_range, gmpnum_range as mpz_srcptr, 1 as ::core::ffi::c_ulong);
    __gmpz_urandomm(
        gmpnum_result,
        &raw mut gmp_globals.rand_state as gmp_randstate_ptr,
        gmpnum_range as mpz_srcptr,
    );
    __gmpz_add(gmpnum_result, gmpnum_result as mpz_srcptr, gmpnum_min as mpz_srcptr);
}
unsafe extern "C" fn gmp_is_bit_index_valid(mut index: zend_long) -> bool {
    return php_zend_type_core::value_is_nonnegative(index)
        && (index / GMP_NUMB_BITS as zend_long) < INT_MAX as zend_long;
}
#[no_mangle]
pub unsafe extern "C" fn zif_gmp_setbit(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut a_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut index: zend_long = 0;
    let mut set: bool = 1 as ::core::ffi::c_int != 0;
    let mut gmpnum_a: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"Ol|b\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut a_arg,
        gmp_ce,
        &raw mut index,
        &raw mut set,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if !gmp_is_bit_index_valid(index) {
        zend_argument_value_error(
            2 as uint32_t,
            b"must be between 0 and %d * %d\0" as *const u8
                as *const ::core::ffi::c_char,
            INT_MAX,
            GMP_NUMB_BITS,
        );
        return;
    }
    gmpnum_a = &raw mut (*(php_gmp_object_from_zend_object
        as unsafe extern "C" fn(
            *mut zend_object,
        ) -> *mut gmp_object)((*a_arg).value.obj as *mut zend_object))
        .num as *mut __mpz_struct as mpz_ptr;
    if set {
        __gmpz_setbit(gmpnum_a, index as mp_bitcnt_t);
    } else {
        __gmpz_clrbit(gmpnum_a, index as mp_bitcnt_t);
    };
}
#[no_mangle]
pub unsafe extern "C" fn zif_gmp_clrbit(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut a_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut index: zend_long = 0;
    let mut gmpnum_a: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"Ol\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut a_arg,
        gmp_ce,
        &raw mut index,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if !gmp_is_bit_index_valid(index) {
        zend_argument_value_error(
            2 as uint32_t,
            b"must be between 0 and %d * %d\0" as *const u8
                as *const ::core::ffi::c_char,
            INT_MAX,
            GMP_NUMB_BITS,
        );
        return;
    }
    gmpnum_a = &raw mut (*(php_gmp_object_from_zend_object
        as unsafe extern "C" fn(
            *mut zend_object,
        ) -> *mut gmp_object)((*a_arg).value.obj as *mut zend_object))
        .num as *mut __mpz_struct as mpz_ptr;
    __gmpz_clrbit(gmpnum_a, index as mp_bitcnt_t);
}
#[no_mangle]
pub unsafe extern "C" fn zif_gmp_testbit(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut index: zend_long = 0;
    let mut gmpnum_a: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 2 as uint32_t;
    let mut _max_num_args: uint32_t = 2 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_72: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_72 = 11796148217846552555;
            } else {
                current_block_72 = 13797916685926291137;
            }
        } else {
            current_block_72 = 13797916685926291137;
        }
        match current_block_72 {
            11796148217846552555 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !gmp_zend_parse_arg_into_mpz(_arg, &raw mut gmpnum_a, _i)
                    as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    _error_code = ZPP_ERROR_FAILURE;
                    if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                        zend_argument_type_error(
                            _i,
                            b"must be of type GMP|string|int, %s given\0" as *const u8
                                as *const ::core::ffi::c_char,
                            zend_zval_value_name(_arg),
                        );
                    }
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                        {
                            current_block_72 = 11796148217846552555;
                        } else {
                            current_block_72 = 14945149239039849694;
                        }
                    } else {
                        current_block_72 = 14945149239039849694;
                    }
                    match current_block_72 {
                        11796148217846552555 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_long(
                                _arg,
                                &raw mut index,
                                &raw mut _dummy,
                                0 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                            {
                                _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_LONG as ::core::ffi::c_int
                                }) as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if !gmp_is_bit_index_valid(index) {
        zend_argument_value_error(
            2 as uint32_t,
            b"must be between 0 and %d * %d\0" as *const u8
                as *const ::core::ffi::c_char,
            INT_MAX,
            GMP_NUMB_BITS,
        );
        return;
    }
    (*return_value).u1.type_info = (if __gmpz_tstbit(
        gmpnum_a as mpz_srcptr,
        index as mp_bitcnt_t,
    ) != 0
    {
        IS_TRUE
    } else {
        IS_FALSE
    }) as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_gmp_popcount(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut gmpnum_a: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_43: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_43 = 6174974146017752131;
            } else {
                current_block_43 = 12124785117276362961;
            }
        } else {
            current_block_43 = 12124785117276362961;
        }
        match current_block_43 {
            6174974146017752131 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !gmp_zend_parse_arg_into_mpz(_arg, &raw mut gmpnum_a, _i)
                    as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    _error_code = ZPP_ERROR_FAILURE;
                    if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                        zend_argument_type_error(
                            _i,
                            b"must be of type GMP|string|int, %s given\0" as *const u8
                                as *const ::core::ffi::c_char,
                            zend_zval_value_name(_arg),
                        );
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    let mut __z_0: *mut zval = return_value;
    (*__z_0).value.lval = __gmpz_popcount(gmpnum_a as mpz_srcptr) as zend_long;
    (*__z_0).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_gmp_hamdist(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut gmpnum_a: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    let mut gmpnum_b: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 2 as uint32_t;
    let mut _max_num_args: uint32_t = 2 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_74: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_74 = 5854763015135596753;
            } else {
                current_block_74 = 12124785117276362961;
            }
        } else {
            current_block_74 = 12124785117276362961;
        }
        match current_block_74 {
            5854763015135596753 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !gmp_zend_parse_arg_into_mpz(_arg, &raw mut gmpnum_a, _i)
                    as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    _error_code = ZPP_ERROR_FAILURE;
                    if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                        zend_argument_type_error(
                            _i,
                            b"must be of type GMP|string|int, %s given\0" as *const u8
                                as *const ::core::ffi::c_char,
                            zend_zval_value_name(_arg),
                        );
                    }
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                        {
                            current_block_74 = 5854763015135596753;
                        } else {
                            current_block_74 = 13678349939556791712;
                        }
                    } else {
                        current_block_74 = 13678349939556791712;
                    }
                    match current_block_74 {
                        5854763015135596753 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !gmp_zend_parse_arg_into_mpz(_arg, &raw mut gmpnum_b, _i)
                                as ::core::ffi::c_int as ::core::ffi::c_long != 0
                            {
                                _error_code = ZPP_ERROR_FAILURE;
                                if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                                    zend_argument_type_error(
                                        _i,
                                        b"must be of type GMP|string|int, %s given\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        zend_zval_value_name(_arg),
                                    );
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    let mut __z_1: *mut zval = return_value;
    (*__z_1).value.lval = __gmpz_hamdist(gmpnum_a as mpz_srcptr, gmpnum_b as mpz_srcptr)
        as zend_long;
    (*__z_1).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_gmp_scan0(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut gmpnum_a: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    let mut start: zend_long = 0;
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 2 as uint32_t;
    let mut _max_num_args: uint32_t = 2 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_72: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_72 = 11796148217846552555;
            } else {
                current_block_72 = 13797916685926291137;
            }
        } else {
            current_block_72 = 13797916685926291137;
        }
        match current_block_72 {
            11796148217846552555 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !gmp_zend_parse_arg_into_mpz(_arg, &raw mut gmpnum_a, _i)
                    as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    _error_code = ZPP_ERROR_FAILURE;
                    if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                        zend_argument_type_error(
                            _i,
                            b"must be of type GMP|string|int, %s given\0" as *const u8
                                as *const ::core::ffi::c_char,
                            zend_zval_value_name(_arg),
                        );
                    }
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                        {
                            current_block_72 = 11796148217846552555;
                        } else {
                            current_block_72 = 14945149239039849694;
                        }
                    } else {
                        current_block_72 = 14945149239039849694;
                    }
                    match current_block_72 {
                        11796148217846552555 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_long(
                                _arg,
                                &raw mut start,
                                &raw mut _dummy,
                                0 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                            {
                                _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_LONG as ::core::ffi::c_int
                                }) as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if !gmp_is_bit_index_valid(start) {
        zend_argument_value_error(
            2 as uint32_t,
            b"must be between 0 and %d * %d\0" as *const u8
                as *const ::core::ffi::c_char,
            INT_MAX,
            GMP_NUMB_BITS,
        );
        return;
    }
    let mut __z_1: *mut zval = return_value;
    (*__z_1).value.lval = __gmpz_scan0(gmpnum_a as mpz_srcptr, start as mp_bitcnt_t)
        as zend_long;
    (*__z_1).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_gmp_scan1(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut gmpnum_a: mpz_ptr = ::core::ptr::null_mut::<__mpz_struct>();
    let mut start: zend_long = 0;
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 2 as uint32_t;
    let mut _max_num_args: uint32_t = 2 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_72: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_72 = 11796148217846552555;
            } else {
                current_block_72 = 13797916685926291137;
            }
        } else {
            current_block_72 = 13797916685926291137;
        }
        match current_block_72 {
            11796148217846552555 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !gmp_zend_parse_arg_into_mpz(_arg, &raw mut gmpnum_a, _i)
                    as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    _error_code = ZPP_ERROR_FAILURE;
                    if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                        zend_argument_type_error(
                            _i,
                            b"must be of type GMP|string|int, %s given\0" as *const u8
                                as *const ::core::ffi::c_char,
                            zend_zval_value_name(_arg),
                        );
                    }
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                        {
                            current_block_72 = 11796148217846552555;
                        } else {
                            current_block_72 = 14945149239039849694;
                        }
                    } else {
                        current_block_72 = 14945149239039849694;
                    }
                    match current_block_72 {
                        11796148217846552555 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_long(
                                _arg,
                                &raw mut start,
                                &raw mut _dummy,
                                0 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                            {
                                _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_LONG as ::core::ffi::c_int
                                }) as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if !gmp_is_bit_index_valid(start) {
        zend_argument_value_error(
            2 as uint32_t,
            b"must be between 0 and %d * %d\0" as *const u8
                as *const ::core::ffi::c_char,
            INT_MAX,
            GMP_NUMB_BITS,
        );
        return;
    }
    let mut __z_1: *mut zval = return_value;
    (*__z_1).value.lval = __gmpz_scan1(gmpnum_a as mpz_srcptr, start as mp_bitcnt_t)
        as zend_long;
    (*__z_1).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_GMP___construct(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut arg_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut arg_l: zend_long = 0 as zend_long;
    let mut base: zend_long = 0 as zend_long;
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 0 as uint32_t;
    let mut _max_num_args: uint32_t = 2 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_72: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _optional = 1 as ::core::ffi::c_int != 0;
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_72 = 919954187481050311;
            } else {
                current_block_72 = 224731115979188411;
            }
        } else {
            current_block_72 = 224731115979188411;
        }
        match current_block_72 {
            919954187481050311 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_str_or_long(
                    _arg,
                    &raw mut arg_str,
                    &raw mut arg_l,
                    &raw mut _dummy,
                    0 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_STRING_OR_LONG_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_STRING_OR_LONG as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                        {
                            current_block_72 = 919954187481050311;
                        } else {
                            current_block_72 = 1423531122933789233;
                        }
                    } else {
                        current_block_72 = 1423531122933789233;
                    }
                    match current_block_72 {
                        919954187481050311 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_long(
                                _arg,
                                &raw mut base,
                                &raw mut _dummy,
                                0 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                            {
                                _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_LONG as ::core::ffi::c_int
                                }) as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if !gmp_verify_base(base, 2 as uint32_t) {
        return;
    }
    return_value = &raw mut (*execute_data).This;
    let mut gmp_number: mpz_ptr = &raw mut (*(php_gmp_object_from_zend_object
        as unsafe extern "C" fn(
            *mut zend_object,
        ) -> *mut gmp_object)((*execute_data).This.value.obj as *mut zend_object))
        .num as mpz_ptr;
    if gmp_initialize_number(gmp_number, arg_str, arg_l, base) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
}
#[no_mangle]
pub unsafe extern "C" fn zim_GMP___serialize(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    if (php_zend_type_core::value_is_nonzero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        zend_wrong_parameters_none_error();
        return;
    }
    let mut zv: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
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
    let mut gmpnum: mpz_ptr = &raw mut (*(php_gmp_object_from_zend_object
        as unsafe extern "C" fn(
            *mut zend_object,
        ) -> *mut gmp_object)((*execute_data).This.value.obj as *mut zend_object))
        .num as mpz_ptr;
    gmp_strval(&raw mut zv, gmpnum as *mut __mpz_struct, 16 as ::core::ffi::c_int);
    zend_hash_next_index_insert(
        (*return_value).value.arr as *mut HashTable,
        &raw mut zv,
    );
    let mut props: *mut HashTable = (*(*execute_data).This.value.obj).properties;
    if php_zend_type_core::ptr_is_present(props.is_null()) && zend_hash_num_elements(props) != 0 as uint32_t {
        let mut __arr_0: *mut zend_array = zend_proptable_to_symtable(
            zend_std_get_properties((*execute_data).This.value.obj as *mut zend_object),
            1 as ::core::ffi::c_int != 0,
        ) as *mut zend_array;
        let mut __z_0: *mut zval = &raw mut zv;
        (*__z_0).value.arr = __arr_0 as *mut zend_array;
        (*__z_0).u1.type_info = IS_ARRAY_EX as uint32_t;
        zend_hash_next_index_insert(
            (*return_value).value.arr as *mut HashTable,
            &raw mut zv,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn zim_GMP___unserialize(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut data: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_41: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval)
            .offset(
                (ZEND_CALL_FRAME_SLOT
                    + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
            );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_41 = 14447253356787937536;
            } else {
                current_block_41 = 12124785117276362961;
            }
        } else {
            current_block_41 = 12124785117276362961;
        }
        match current_block_41 {
            14447253356787937536 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_array_ht(
                    _arg,
                    &raw mut data,
                    0 as ::core::ffi::c_int != 0,
                    0 as ::core::ffi::c_int != 0,
                    0 as ::core::ffi::c_int != 0,
                ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_ARRAY_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_ARRAY as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    let mut num: *mut zval = zend_hash_index_find(data, 0 as zend_ulong) as *mut zval;
    if php_zend_type_core::ptr_is_absent(num.is_null()) || zval_get_type(num) as ::core::ffi::c_int != IS_STRING
        || convert_zstr_to_gmp(
            &raw mut (*(php_gmp_object_from_zend_object
                as unsafe extern "C" fn(
                    *mut zend_object,
                ) -> *mut gmp_object)(
                (*execute_data).This.value.obj as *mut zend_object,
            ))
                .num as *mut __mpz_struct,
            (*num).value.str_0,
            16 as zend_long,
            0 as uint32_t,
        ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        zend_throw_exception(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Could not unserialize number\0" as *const u8 as *const ::core::ffi::c_char,
            0 as zend_long,
        );
        return;
    }
    let mut props: *mut zval = zend_hash_index_find(data, 1 as zend_ulong) as *mut zval;
    if php_zend_type_core::ptr_is_present(props.is_null()) {
        if zval_get_type(props) as ::core::ffi::c_int != IS_ARRAY {
            zend_throw_exception(
                ::core::ptr::null_mut::<zend_class_entry>(),
                b"Could not unserialize properties\0" as *const u8
                    as *const ::core::ffi::c_char,
                0 as zend_long,
            );
            return;
        }
        object_properties_load(
            (*execute_data).This.value.obj as *mut zend_object,
            (*props).value.arr as *mut HashTable,
        );
    }
}
pub const PHP_GMP_VERSION: [::core::ffi::c_char; 11] = PHP_VERSION;
#[inline]
unsafe extern "C" fn php_gmp_object_from_zend_object(
    mut zobj: *mut zend_object,
) -> *mut gmp_object {
    return (zobj as *mut ::core::ffi::c_char)
        .offset(-(16 as ::core::ffi::c_ulong as isize)) as *mut gmp_object;
}
#[inline]
unsafe extern "C" fn php_random_bytes_silent(
    mut bytes: *mut ::core::ffi::c_void,
    mut size: size_t,
) -> zend_result {
    return php_random_bytes(bytes, size, false_0 != 0);
}
pub const ZEND_DEBUG: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const INT_MAX: ::core::ffi::c_int = __INT_MAX__;
pub const ZEND_MM_CHUNK_SIZE: size_t = (2 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int = 4 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t = ZEND_MM_CHUNK_SIZE
    .wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
pub const PHP_VERSION: [::core::ffi::c_char; 11] = unsafe {
    ::core::mem::transmute::<[u8; 11], [::core::ffi::c_char; 11]>(*b"8.5.15-dev\0")
};
static mut arginfo_gmp_init: [zend_internal_arg_info; 3] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
static mut arginfo_gmp_import: [zend_internal_arg_info; 4] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 4];
static mut arginfo_gmp_export: [zend_internal_arg_info; 4] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 4];
static mut arginfo_gmp_intval: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_gmp_strval: [zend_internal_arg_info; 3] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
static mut arginfo_gmp_add: [zend_internal_arg_info; 3] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
static mut arginfo_gmp_div_qr: [zend_internal_arg_info; 4] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 4];
static mut arginfo_gmp_div_q: [zend_internal_arg_info; 4] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 4];
static mut arginfo_gmp_neg: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_gmp_sqrtrem: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_gmp_root: [zend_internal_arg_info; 3] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
static mut arginfo_gmp_rootrem: [zend_internal_arg_info; 3] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
static mut arginfo_gmp_pow: [zend_internal_arg_info; 3] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
static mut arginfo_gmp_powm: [zend_internal_arg_info; 4] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 4];
static mut arginfo_gmp_perfect_square: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_gmp_prob_prime: [zend_internal_arg_info; 3] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
static mut arginfo_gmp_gcdext: [zend_internal_arg_info; 3] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
static mut arginfo_gmp_invert: [zend_internal_arg_info; 3] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
static mut arginfo_gmp_jacobi: [zend_internal_arg_info; 3] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
static mut arginfo_gmp_random_seed: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_gmp_random_bits: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_gmp_random_range: [zend_internal_arg_info; 3] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
static mut arginfo_gmp_setbit: [zend_internal_arg_info; 4] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 4];
static mut arginfo_gmp_clrbit: [zend_internal_arg_info; 3] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
static mut arginfo_gmp_testbit: [zend_internal_arg_info; 3] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
static mut arginfo_gmp_scan0: [zend_internal_arg_info; 3] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
static mut arginfo_gmp_binomial: [zend_internal_arg_info; 3] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
static mut arginfo_class_GMP___construct: [zend_internal_arg_info; 3] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
static mut arginfo_class_GMP___serialize: [zend_internal_arg_info; 1] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 1];
static mut arginfo_class_GMP___unserialize: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
pub static mut ext_functions: [zend_function_entry; 52] = [_zend_function_entry {
    fname: ::core::ptr::null::<::core::ffi::c_char>(),
    handler: None,
    arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
    num_args: 0,
    flags: 0,
    frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
    doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
}; 52];
static mut class_GMP_methods: [zend_function_entry; 4] = [_zend_function_entry {
    fname: ::core::ptr::null::<::core::ffi::c_char>(),
    handler: None,
    arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
    num_args: 0,
    flags: 0,
    frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
    doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
}; 4];
unsafe extern "C" fn register_gmp_symbols(mut module_number: ::core::ffi::c_int) {
    zend_register_long_constant(
        b"GMP_ROUND_ZERO\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        0 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"GMP_ROUND_PLUSINF\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
            .wrapping_sub(1 as size_t),
        1 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"GMP_ROUND_MINUSINF\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
            .wrapping_sub(1 as size_t),
        2 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_string_constant(
        b"GMP_VERSION\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
            .wrapping_sub(1 as size_t),
        __gmp_version as *mut ::core::ffi::c_char,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"GMP_MSW_FIRST\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"GMP_LSW_FIRST\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        ((1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int) as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"GMP_LITTLE_ENDIAN\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
            .wrapping_sub(1 as size_t),
        ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"GMP_BIG_ENDIAN\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        ((1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int) as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"GMP_NATIVE_ENDIAN\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
            .wrapping_sub(1 as size_t),
        ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
}
unsafe extern "C" fn register_class_GMP() -> *mut zend_class_entry {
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
    let mut class_entry: *mut zend_class_entry = ::core::ptr::null_mut::<
        zend_class_entry,
    >();
    memset(
        &raw mut ce as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<zend_class_entry>() as size_t,
    );
    ce.name = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"GMP\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"GMP\0" as *const u8 as *const ::core::ffi::c_char),
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    ce.default_object_handlers = &raw const std_object_handlers;
    ce.info.internal.builtin_functions = &raw const class_GMP_methods
        as *const zend_function_entry as *const _zend_function_entry;
    class_entry = zend_register_internal_class_with_flags(
        &raw mut ce,
        ::core::ptr::null_mut::<zend_class_entry>(),
        ZEND_ACC_FINAL as uint32_t,
    );
    return class_entry;
}
pub const __INT_MAX__: ::core::ffi::c_int = 2147483647 as ::core::ffi::c_int;
unsafe extern "C" fn run_static_initializers() {
    class_GMP_methods = [
        _zend_function_entry {
            fname: b"__construct\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_GMP___construct
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_GMP___construct
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 3]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"__serialize\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_GMP___serialize
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_GMP___serialize
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"__unserialize\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_GMP___unserialize
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_GMP___unserialize
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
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
    arginfo_class_GMP___unserialize = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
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
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"data\0" as *const u8 as *const ::core::ffi::c_char,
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
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_class_GMP___serialize = [
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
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
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_class_GMP___construct = [
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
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
            name: b"num\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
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
                        }))) as uint32_t,
            },
            default_value: b"0\0" as *const u8 as *const ::core::ffi::c_char,
        },
        _zend_internal_arg_info {
            name: b"base\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 4 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 4 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 4 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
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
                            (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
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
            default_value: b"0\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    ext_functions = [
        _zend_function_entry {
            fname: b"gmp_init\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_gmp_init
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_gmp_init as *const _zend_internal_arg_info,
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
            fname: b"gmp_import\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_gmp_import
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_gmp_import as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 4]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"gmp_export\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_gmp_export
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_gmp_export as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 4]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"gmp_intval\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_gmp_intval
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_gmp_intval as *const _zend_internal_arg_info,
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
            fname: b"gmp_strval\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_gmp_strval
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_gmp_strval as *const _zend_internal_arg_info,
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
            fname: b"gmp_add\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_gmp_add
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_gmp_add as *const _zend_internal_arg_info,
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
            fname: b"gmp_sub\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_gmp_sub
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_gmp_add as *const _zend_internal_arg_info,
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
            fname: b"gmp_mul\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_gmp_mul
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_gmp_add as *const _zend_internal_arg_info,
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
            fname: b"gmp_div_qr\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_gmp_div_qr
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_gmp_div_qr as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 4]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"gmp_div_q\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_gmp_div_q
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_gmp_div_q as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 4]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"gmp_div_r\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_gmp_div_r
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_gmp_div_q as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 4]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"gmp_div\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_gmp_div_q
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_gmp_div_q as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 4]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"gmp_mod\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_gmp_mod
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_gmp_add as *const _zend_internal_arg_info,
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
            fname: b"gmp_divexact\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_gmp_divexact
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_gmp_add as *const _zend_internal_arg_info,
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
            fname: b"gmp_neg\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_gmp_neg
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_gmp_neg as *const _zend_internal_arg_info,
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
            fname: b"gmp_abs\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_gmp_abs
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_gmp_neg as *const _zend_internal_arg_info,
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
            fname: b"gmp_fact\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_gmp_fact
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_gmp_neg as *const _zend_internal_arg_info,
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
            fname: b"gmp_sqrt\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_gmp_sqrt
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_gmp_neg as *const _zend_internal_arg_info,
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
            fname: b"gmp_sqrtrem\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_gmp_sqrtrem
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_gmp_sqrtrem as *const _zend_internal_arg_info,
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
            fname: b"gmp_root\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_gmp_root
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_gmp_root as *const _zend_internal_arg_info,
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
            fname: b"gmp_rootrem\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_gmp_rootrem
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_gmp_rootrem as *const _zend_internal_arg_info,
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
            fname: b"gmp_pow\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_gmp_pow
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_gmp_pow as *const _zend_internal_arg_info,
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
            fname: b"gmp_powm\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_gmp_powm
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_gmp_powm as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 4]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"gmp_perfect_square\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_gmp_perfect_square
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_gmp_perfect_square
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
            fname: b"gmp_perfect_power\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_gmp_perfect_power
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_gmp_perfect_square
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
            fname: b"gmp_prob_prime\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_gmp_prob_prime
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_gmp_prob_prime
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
            fname: b"gmp_gcd\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_gmp_gcd
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_gmp_add as *const _zend_internal_arg_info,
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
            fname: b"gmp_gcdext\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_gmp_gcdext
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_gmp_gcdext as *const _zend_internal_arg_info,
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
            fname: b"gmp_lcm\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_gmp_lcm
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_gmp_add as *const _zend_internal_arg_info,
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
            fname: b"gmp_invert\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_gmp_invert
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_gmp_invert as *const _zend_internal_arg_info,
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
            fname: b"gmp_jacobi\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_gmp_jacobi
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_gmp_jacobi as *const _zend_internal_arg_info,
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
            fname: b"gmp_legendre\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_gmp_legendre
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_gmp_jacobi as *const _zend_internal_arg_info,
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
            fname: b"gmp_kronecker\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_gmp_kronecker
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_gmp_jacobi as *const _zend_internal_arg_info,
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
            fname: b"gmp_cmp\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_gmp_cmp
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_gmp_jacobi as *const _zend_internal_arg_info,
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
            fname: b"gmp_sign\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_gmp_sign
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_gmp_intval as *const _zend_internal_arg_info,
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
            fname: b"gmp_random_seed\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_gmp_random_seed
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_gmp_random_seed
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
            fname: b"gmp_random_bits\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_gmp_random_bits
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_gmp_random_bits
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
            fname: b"gmp_random_range\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_gmp_random_range
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_gmp_random_range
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
            fname: b"gmp_and\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_gmp_and
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_gmp_add as *const _zend_internal_arg_info,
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
            fname: b"gmp_or\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_gmp_or
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_gmp_add as *const _zend_internal_arg_info,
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
            fname: b"gmp_com\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_gmp_com
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_gmp_neg as *const _zend_internal_arg_info,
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
            fname: b"gmp_xor\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_gmp_xor
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_gmp_add as *const _zend_internal_arg_info,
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
            fname: b"gmp_setbit\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_gmp_setbit
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_gmp_setbit as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 4]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"gmp_clrbit\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_gmp_clrbit
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_gmp_clrbit as *const _zend_internal_arg_info,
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
            fname: b"gmp_testbit\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_gmp_testbit
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_gmp_testbit as *const _zend_internal_arg_info,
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
            fname: b"gmp_scan0\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_gmp_scan0
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_gmp_scan0 as *const _zend_internal_arg_info,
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
            fname: b"gmp_scan1\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_gmp_scan1
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_gmp_scan0 as *const _zend_internal_arg_info,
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
            fname: b"gmp_popcount\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_gmp_popcount
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_gmp_intval as *const _zend_internal_arg_info,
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
            fname: b"gmp_hamdist\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_gmp_hamdist
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_gmp_jacobi as *const _zend_internal_arg_info,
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
            fname: b"gmp_nextprime\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_gmp_nextprime
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_gmp_neg as *const _zend_internal_arg_info,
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
            fname: b"gmp_binomial\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_gmp_binomial
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_gmp_binomial as *const _zend_internal_arg_info,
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
    arginfo_gmp_binomial = [
        _zend_internal_arg_info {
            name: 2 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"GMP\0" as *const u8 as *const ::core::ffi::c_char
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
        _zend_internal_arg_info {
            name: b"n\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"GMP\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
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
                            }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"k\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 4 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 4 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 4 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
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
                            (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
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
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_gmp_neg = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"GMP\0" as *const u8 as *const ::core::ffi::c_char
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
        _zend_internal_arg_info {
            name: b"num\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"GMP\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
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
                            }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_gmp_jacobi = [
        _zend_internal_arg_info {
            name: 2 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 4 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 4 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 4 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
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
                            (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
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
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"num1\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"GMP\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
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
                            }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"num2\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"GMP\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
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
                            }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_gmp_intval = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 4 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 4 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 4 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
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
                            (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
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
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"num\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"GMP\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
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
                            }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_gmp_scan0 = [
        _zend_internal_arg_info {
            name: 2 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 4 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 4 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 4 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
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
                            (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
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
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"num1\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"GMP\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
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
                            }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"start\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 4 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 4 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 4 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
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
                            (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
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
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_gmp_testbit = [
        _zend_internal_arg_info {
            name: 2 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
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
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"num\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"GMP\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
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
                            }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"index\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 4 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 4 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 4 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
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
                            (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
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
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_gmp_clrbit = [
        _zend_internal_arg_info {
            name: 2 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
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
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"num\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"GMP\0" as *const u8 as *const ::core::ffi::c_char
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
        _zend_internal_arg_info {
            name: b"index\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 4 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 4 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 4 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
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
                            (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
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
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_gmp_setbit = [
        _zend_internal_arg_info {
            name: 2 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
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
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"num\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"GMP\0" as *const u8 as *const ::core::ffi::c_char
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
        _zend_internal_arg_info {
            name: b"index\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 4 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 4 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 4 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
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
                            (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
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
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"value\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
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
            default_value: b"true\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_gmp_add = [
        _zend_internal_arg_info {
            name: 2 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"GMP\0" as *const u8 as *const ::core::ffi::c_char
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
        _zend_internal_arg_info {
            name: b"num1\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"GMP\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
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
                            }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"num2\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"GMP\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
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
                            }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_gmp_random_range = [
        _zend_internal_arg_info {
            name: 2 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"GMP\0" as *const u8 as *const ::core::ffi::c_char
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
        _zend_internal_arg_info {
            name: b"min\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"GMP\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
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
                            }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"max\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"GMP\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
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
                            }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_gmp_random_bits = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"GMP\0" as *const u8 as *const ::core::ffi::c_char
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
        _zend_internal_arg_info {
            name: b"bits\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 4 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 4 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 4 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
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
                            (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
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
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_gmp_random_seed = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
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
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"seed\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"GMP\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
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
                            }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_gmp_invert = [
        _zend_internal_arg_info {
            name: 2 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"GMP\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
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
                            }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"num1\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"GMP\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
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
                            }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"num2\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"GMP\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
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
                            }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_gmp_gcdext = [
        _zend_internal_arg_info {
            name: 2 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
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
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"num1\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"GMP\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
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
                            }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"num2\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"GMP\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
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
                            }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_gmp_prob_prime = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 4 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 4 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 4 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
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
                            (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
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
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"num\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"GMP\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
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
                            }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"repetitions\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 4 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 4 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 4 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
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
                            (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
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
            default_value: b"10\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_gmp_perfect_square = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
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
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"num\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"GMP\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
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
                            }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_gmp_powm = [
        _zend_internal_arg_info {
            name: 3 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"GMP\0" as *const u8 as *const ::core::ffi::c_char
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
        _zend_internal_arg_info {
            name: b"num\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"GMP\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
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
                            }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"exponent\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"GMP\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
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
                            }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"modulus\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"GMP\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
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
                            }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_gmp_pow = [
        _zend_internal_arg_info {
            name: 2 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"GMP\0" as *const u8 as *const ::core::ffi::c_char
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
        _zend_internal_arg_info {
            name: b"num\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"GMP\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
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
                            }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"exponent\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 4 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 4 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 4 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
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
                            (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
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
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_gmp_rootrem = [
        _zend_internal_arg_info {
            name: 2 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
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
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"num\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"GMP\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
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
                            }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"nth\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 4 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 4 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 4 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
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
                            (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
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
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_gmp_root = [
        _zend_internal_arg_info {
            name: 2 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"GMP\0" as *const u8 as *const ::core::ffi::c_char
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
        _zend_internal_arg_info {
            name: b"num\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"GMP\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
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
                            }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"nth\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 4 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 4 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 4 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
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
                            (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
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
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_gmp_sqrtrem = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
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
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"num\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"GMP\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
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
                            }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_gmp_div_q = [
        _zend_internal_arg_info {
            name: 2 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"GMP\0" as *const u8 as *const ::core::ffi::c_char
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
        _zend_internal_arg_info {
            name: b"num1\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"GMP\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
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
                            }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"num2\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"GMP\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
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
                            }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"rounding_mode\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 4 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 4 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 4 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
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
                            (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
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
            default_value: b"GMP_ROUND_ZERO\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_gmp_div_qr = [
        _zend_internal_arg_info {
            name: 2 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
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
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"num1\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"GMP\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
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
                            }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"num2\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"GMP\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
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
                            }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"rounding_mode\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 4 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 4 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 4 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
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
                            (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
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
            default_value: b"GMP_ROUND_ZERO\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_gmp_strval = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 6 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 6 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 6 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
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
                            (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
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
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"num\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"GMP\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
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
                            }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"base\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 4 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 4 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 4 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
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
                            (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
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
            default_value: b"10\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_gmp_export = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 6 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 6 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 6 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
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
                            (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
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
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"num\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"GMP\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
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
                            }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"word_size\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 4 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 4 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 4 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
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
                            (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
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
            default_value: b"1\0" as *const u8 as *const ::core::ffi::c_char,
        },
        _zend_internal_arg_info {
            name: b"flags\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 4 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 4 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 4 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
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
                            (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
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
            default_value: b"GMP_MSW_FIRST | GMP_NATIVE_ENDIAN\0" as *const u8
                as *const ::core::ffi::c_char,
        },
    ];
    arginfo_gmp_import = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"GMP\0" as *const u8 as *const ::core::ffi::c_char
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
        _zend_internal_arg_info {
            name: b"data\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 6 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 6 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 6 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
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
                            (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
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
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"word_size\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 4 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 4 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 4 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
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
                            (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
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
            default_value: b"1\0" as *const u8 as *const ::core::ffi::c_char,
        },
        _zend_internal_arg_info {
            name: b"flags\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 4 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 4 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 4 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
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
                            (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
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
            default_value: b"GMP_MSW_FIRST | GMP_NATIVE_ENDIAN\0" as *const u8
                as *const ::core::ffi::c_char,
        },
    ];
    arginfo_gmp_init = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"GMP\0" as *const u8 as *const ::core::ffi::c_char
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
        _zend_internal_arg_info {
            name: b"num\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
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
                        }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"base\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 4 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 4 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 4 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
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
                            (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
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
            default_value: b"0\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
}
#[used]
#[cfg_attr(target_os = "linux", link_section = ".init_array")]
#[cfg_attr(target_os = "windows", link_section = ".CRT$XIB")]
#[cfg_attr(target_os = "macos", link_section = "__DATA,__mod_init_func")]
static INIT_ARRAY: [unsafe extern "C" fn(); 1] = [run_static_initializers];
