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
pub struct _zend_fiber_stack {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct _zend_encoding {
    _private: [u8; 0],
}

extern "C" {
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn realloc(__ptr: *mut ::core::ffi::c_void, __size: size_t) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn exit(__status: ::core::ffi::c_int) -> !;
    fn getenv(__name: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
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
    fn memcmp(
        __s1: *const ::core::ffi::c_void,
        __s2: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn memrchr(
        __s: *const ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn strchr(__s: *const ::core::ffi::c_char, __c: ::core::ffi::c_int)
        -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn strcasecmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn dlclose(__handle: *mut ::core::ffi::c_void) -> ::core::ffi::c_int;
    fn zend_class_init_statics(ce: *mut zend_class_entry);
    fn zend_std_get_static_method(
        ce: *mut zend_class_entry,
        function_name_strval: *mut zend_string,
        key: *const zval,
    ) -> *mut zend_function;
    fn zend_std_get_static_property_with_info(
        ce: *mut zend_class_entry,
        property_name: *mut zend_string,
        type_0: ::core::ffi::c_int,
        prop_info: *mut *mut _zend_property_info,
    ) -> *mut zval;
    fn zend_std_get_static_property(
        ce: *mut zend_class_entry,
        property_name: *mut zend_string,
        type_0: ::core::ffi::c_int,
    ) -> *mut zval;
    fn zend_get_property_info(
        ce: *const zend_class_entry,
        member: *mut zend_string,
        silent: ::core::ffi::c_int,
    ) -> *mut _zend_property_info;
    fn rebuild_object_properties_internal(zobj: *mut zend_object) -> *mut HashTable;
    fn zend_check_protected(ce: *const zend_class_entry, scope: *const zend_class_entry) -> bool;
    fn zend_get_call_trampoline_func(
        ce: *const zend_class_entry,
        method_name: *mut zend_string,
        is_static: bool,
    ) -> *mut zend_function;
    fn zend_vspprintf(
        pbuf: *mut *mut ::core::ffi::c_char,
        max_len: size_t,
        format: *const ::core::ffi::c_char,
        ap: ::core::ffi::VaList,
    ) -> size_t;
    fn zend_spprintf(
        message: *mut *mut ::core::ffi::c_char,
        max_len: size_t,
        format: *const ::core::ffi::c_char,
        ...
    ) -> size_t;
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
    fn zend_argument_count_error(format: *const ::core::ffi::c_char, ...);
    fn zend_illegal_container_offset(
        container: *const zend_string,
        offset: *const zval,
        type_0: ::core::ffi::c_int,
    );
    static mut zend_standard_class_def: *mut zend_class_entry;
    fn zend_const_expr_to_zval(result: *mut zval, ast_ptr: *mut *mut zend_ast, allow_dynamic: bool);
    fn zend_visibility_string(fn_flags: uint32_t) -> *mut ::core::ffi::c_char;
    fn zend_file_context_begin(prev_context: *mut zend_file_context);
    fn zend_file_context_end(prev_context: *mut zend_file_context);
    fn zval_make_interned_string(zv: *mut zval) -> *mut zend_string;
    fn zend_compile_string_to_ast(
        code: *mut zend_string,
        ast_arena: *mut *mut _zend_arena,
        filename: *mut zend_string,
    ) -> *mut zend_ast;
    fn zend_create_member_string(
        class_name: *mut zend_string,
        member_name: *mut zend_string,
    ) -> *mut zend_string;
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
    fn zend_initialize_class_data(ce: *mut zend_class_entry, nullify_handlers: bool);
    fn zend_set_function_arg_flags(func: *mut zend_function);
    fn zend_assert_valid_class_name(
        const_name: *const zend_string,
        type_0: *const ::core::ffi::c_char,
    );
    fn zend_type_to_string(type_0: zend_type) -> *mut zend_string;
    fn zend_lazy_object_get_properties(object: *mut zend_object) -> *mut HashTable;
    fn zend_ast_destroy(ast: *mut zend_ast);
    static mut zend_flf_count: size_t;
    static mut zend_flf_capacity: size_t;
    static mut zend_flf_handlers: *mut *mut ::core::ffi::c_void;
    static mut zend_flf_functions: *mut *mut zend_function;
    fn zend_unregister_ini_entries_ex(
        module_number: ::core::ffi::c_int,
        module_type: ::core::ffi::c_int,
    );
    fn zend_call_function(
        fci: *mut zend_fcall_info,
        fci_cache: *mut zend_fcall_info_cache,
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
    fn _erealloc(ptr: *mut ::core::ffi::c_void, size: size_t) -> *mut ::core::ffi::c_void;
    fn _estrdup(s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree_256(_: *mut ::core::ffi::c_void);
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
    fn _efree_160(_: *mut ::core::ffi::c_void);
    fn _efree_192(_: *mut ::core::ffi::c_void);
    fn _efree_224(_: *mut ::core::ffi::c_void);
    fn _efree_320(_: *mut ::core::ffi::c_void);
    fn _efree_384(_: *mut ::core::ffi::c_void);
    fn _efree_448(_: *mut ::core::ffi::c_void);
    fn _efree_512(_: *mut ::core::ffi::c_void);
    fn _efree_640(_: *mut ::core::ffi::c_void);
    fn _efree_768(_: *mut ::core::ffi::c_void);
    fn _efree_896(_: *mut ::core::ffi::c_void);
    fn _efree_1024(_: *mut ::core::ffi::c_void);
    fn _efree_1280(_: *mut ::core::ffi::c_void);
    fn _efree_1536(_: *mut ::core::ffi::c_void);
    fn _efree_1792(_: *mut ::core::ffi::c_void);
    fn _efree_2048(_: *mut ::core::ffi::c_void);
    fn _efree_2560(_: *mut ::core::ffi::c_void);
    fn _efree_128(_: *mut ::core::ffi::c_void);
    fn _efree_large(_: *mut ::core::ffi::c_void, size: size_t);
    fn _efree_huge(_: *mut ::core::ffi::c_void, size: size_t);
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_realloc(p: *mut ::core::ffi::c_void, len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn zend_map_ptr_new() -> *mut ::core::ffi::c_void;
    fn zend_alloc_ce_cache(type_name: *mut zend_string);
    fn _exit(__status: ::core::ffi::c_int) -> !;
    static mut zend_new_interned_string: zend_new_interned_string_func_t;
    static mut zend_string_init_interned: zend_string_init_interned_func_t;
    fn zend_string_hash_func(str: *mut zend_string) -> zend_ulong;
    fn zend_string_concat2(
        str1: *const ::core::ffi::c_char,
        str1_len: size_t,
        str2: *const ::core::ffi::c_char,
        str2_len: size_t,
    ) -> *mut zend_string;
    fn zend_string_concat3(
        str1: *const ::core::ffi::c_char,
        str1_len: size_t,
        str2: *const ::core::ffi::c_char,
        str2_len: size_t,
        str3: *const ::core::ffi::c_char,
        str3_len: size_t,
    ) -> *mut zend_string;
    static mut zend_empty_string: *mut zend_string;
    static mut zend_known_strings: *mut *mut zend_string;
    fn zend_string_equal_val(s1: *const zend_string, s2: *const zend_string) -> bool;
    static zend_empty_array: HashTable;
    fn _zend_hash_init(
        ht: *mut HashTable,
        nSize: uint32_t,
        pDestructor: dtor_func_t,
        persistent: bool,
    );
    fn zend_hash_extend(ht: *mut HashTable, nSize: uint32_t, packed: bool);
    fn zend_hash_update(ht: *mut HashTable, key: *mut zend_string, pData: *mut zval) -> *mut zval;
    fn zend_hash_add(ht: *mut HashTable, key: *mut zend_string, pData: *mut zval) -> *mut zval;
    fn zend_hash_str_update(
        ht: *mut HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_index_update(ht: *mut HashTable, h: zend_ulong, pData: *mut zval) -> *mut zval;
    fn zend_hash_next_index_insert(ht: *mut HashTable, pData: *mut zval) -> *mut zval;
    fn zend_hash_next_index_insert_new(ht: *mut HashTable, pData: *mut zval) -> *mut zval;
    fn zend_hash_graceful_reverse_destroy(ht: *mut HashTable);
    fn zend_hash_apply(ht: *mut HashTable, apply_func: apply_func_t);
    fn zend_hash_apply_with_argument(
        ht: *mut HashTable,
        apply_func: apply_func_arg_t,
        _: *mut ::core::ffi::c_void,
    );
    fn zend_hash_del(ht: *mut HashTable, key: *mut zend_string) -> zend_result;
    fn zend_hash_str_del(
        ht: *mut HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
    ) -> zend_result;
    fn zend_hash_del_bucket(ht: *mut HashTable, p: *mut Bucket);
    fn zend_hash_find(ht: *const HashTable, key: *mut zend_string) -> *mut zval;
    fn zend_hash_str_find(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
    ) -> *mut zval;
    fn zend_hash_index_find(ht: *const HashTable, h: zend_ulong) -> *mut zval;
    fn zend_hash_sort_ex(
        ht: *mut HashTable,
        sort_func: sort_func_t,
        compare_func: bucket_compare_func_t,
        renumber: bool,
    );
    fn zend_hash_rehash(ht: *mut HashTable);
    fn _zend_new_array_0() -> *mut HashTable;
    fn _zend_new_array(size: uint32_t) -> *mut HashTable;
    fn zend_array_dup(source: *const HashTable) -> *mut HashTable;
    fn _zend_handle_numeric_str_ex(
        key: *const ::core::ffi::c_char,
        length: size_t,
        idx: *mut zend_ulong,
    ) -> bool;
    fn rc_dtor_func(p: *mut zend_refcounted);
    fn zval_ptr_dtor(zval_ptr: *mut zval);
    fn zval_add_ref(p: *mut zval);
    fn gc_possible_root(ref_0: *mut zend_refcounted);
    fn __sigsetjmp(__env: *mut __jmp_buf_tag, __savemask: ::core::ffi::c_int)
        -> ::core::ffi::c_int;
    static mut compiler_globals: _zend_compiler_globals;
    static mut executor_globals: zend_executor_globals;
    fn zend_lookup_class(name: *mut zend_string) -> *mut zend_class_entry;
    fn zend_get_called_scope(ex: *mut zend_execute_data) -> *mut zend_class_entry;
    fn zend_get_this_object(ex: *mut zend_execute_data) -> *mut zend_object;
    fn zend_use_resource_as_offset(dim: *const zval);
    fn zend_verify_ref_assignable_zval(
        ref_0: *mut zend_reference,
        zv: *mut zval,
        strict: bool,
    ) -> bool;
    fn zend_readonly_property_modification_error(info: *const zend_property_info);
    fn zend_assign_to_typed_ref(
        variable_ptr: *mut zval,
        value: *mut zval,
        value_type: uint8_t,
        strict: bool,
    ) -> *mut zval;
    fn zval_update_constant_ex(pp: *mut zval, scope: *mut zend_class_entry) -> zend_result;
    fn get_active_class_name(space: *mut *const ::core::ffi::c_char) -> *const ::core::ffi::c_char;
    fn get_active_function_name() -> *const ::core::ffi::c_char;
    fn get_active_function_arg_name(arg_num: uint32_t) -> *const ::core::ffi::c_char;
    fn zend_active_function_ex(execute_data: *mut zend_execute_data) -> *mut zend_function;
    fn get_active_function_or_method_name() -> *mut zend_string;
    fn zend_fetch_function(name: *mut zend_string) -> *mut zend_function;
    fn zend_verify_class_constant_type(
        c: *const zend_class_constant,
        name: *const zend_string,
        constant: *mut zval,
    ) -> bool;
    fn zend_verify_property_type(
        info: *const zend_property_info,
        property: *mut zval,
        strict: bool,
    ) -> bool;
    fn zend_class_implements_interface(
        class_ce: *const zend_class_entry,
        interface_ce: *const zend_class_entry,
    ) -> bool;
    fn instanceof_function_slow(
        instance_ce: *const zend_class_entry,
        ce: *const zend_class_entry,
    ) -> bool;
    fn zend_incompatible_double_to_long_error(d: ::core::ffi::c_double);
    fn zend_incompatible_string_to_long_error(s: *const zend_string);
    fn zend_oob_double_to_long_error(d: ::core::ffi::c_double);
    fn zend_dval_to_lval_slow(d: ::core::ffi::c_double) -> zend_long;
    fn is_numeric_str_function(
        str: *const zend_string,
        lval: *mut zend_long,
        dval: *mut ::core::ffi::c_double,
    ) -> uint8_t;
    fn _convert_to_string(op: *mut zval);
    fn zval_get_string_func(op: *mut zval) -> *mut zend_string;
    fn _try_convert_to_string(op: *mut zval) -> bool;
    fn zend_is_true(op: *const zval) -> bool;
    fn zend_str_tolower_copy(
        dest: *mut ::core::ffi::c_char,
        source: *const ::core::ffi::c_char,
        length: size_t,
    ) -> *mut ::core::ffi::c_char;
    fn zend_string_tolower_ex(str: *mut zend_string, persistent: bool) -> *mut zend_string;
    fn zend_binary_strcasecmp(
        s1: *const ::core::ffi::c_char,
        len1: size_t,
        s2: *const ::core::ffi::c_char,
        len2: size_t,
    ) -> ::core::ffi::c_int;
    fn zend_long_to_str(num: zend_long) -> *mut zend_string;
    fn zend_objects_store_del(object: *mut zend_object);
    fn zend_objects_new(ce: *mut zend_class_entry) -> *mut zend_object;
    fn zend_objects_fnew(ce: *mut zend_class_entry) -> *mut zend_object;
    fn clean_module_constants(module_number: ::core::ffi::c_int);
    fn zend_clean_module_rsrc_dtors(module_number: ::core::ffi::c_int);
    fn zend_rsrc_list_get_rsrc_type(res: *mut zend_resource) -> *const ::core::ffi::c_char;
    fn zend_internal_run_time_cache_reserved_size() -> size_t;
    fn zend_get_extension(extension_name: *const ::core::ffi::c_char) -> *mut zend_extension;
    static mut zend_ce_traversable: *mut zend_class_entry;
    static mut zend_ce_countable: *mut zend_class_entry;
    static mut zend_ce_stringable: *mut zend_class_entry;
    static mut zend_ce_type_error: *mut zend_class_entry;
    static mut zend_ce_value_error: *mut zend_class_entry;
    fn zend_get_closure_method_def(obj: *mut zend_object) -> *const zend_function;
    fn zend_do_implement_interface(ce: *mut zend_class_entry, iface: *mut zend_class_entry);
    fn zend_do_inheritance_ex(
        ce: *mut zend_class_entry,
        parent_ce: *mut zend_class_entry,
        checked: bool,
    );
    fn zend_build_properties_info_table(ce: *mut zend_class_entry);
    static mut zend_observer_fcall_op_array_extension: ::core::ffi::c_int;
    static mut zend_observer_class_linked_observed: bool;
    fn _zend_observer_class_linked_notify(ce: *mut zend_class_entry, name: *mut zend_string);
    fn zend_enum_build_backed_enum_table(ce: *mut zend_class_entry) -> zend_result;
}
pub type __builtin_va_list = [__va_list_tag; 1];
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __va_list_tag {
    pub gp_offset: ::core::ffi::c_uint,
    pub fp_offset: ::core::ffi::c_uint,
    pub overflow_arg_area: *mut ::core::ffi::c_void,
    pub reg_save_area: *mut ::core::ffi::c_void,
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
pub type __gnuc_va_list = __builtin_va_list;
pub type va_list = __gnuc_va_list;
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
    pub displayer: Option<unsafe extern "C" fn(*mut zend_ini_entry, ::core::ffi::c_int) -> ()>,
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
    pub displayer: Option<unsafe extern "C" fn(*mut zend_ini_entry, ::core::ffi::c_int) -> ()>,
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
pub type compare_func_t = Option<
    unsafe extern "C" fn(
        *const ::core::ffi::c_void,
        *const ::core::ffi::c_void,
    ) -> ::core::ffi::c_int,
>;
pub type swap_func_t =
    Option<unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> ()>;
pub type sort_func_t = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        size_t,
        size_t,
        compare_func_t,
        swap_func_t,
    ) -> (),
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct zend_type_list {
    pub num_types: uint32_t,
    pub types: [zend_type; 1],
}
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
pub type zend_new_interned_string_func_t =
    Option<unsafe extern "C" fn(*mut zend_string) -> *mut zend_string>;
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
pub type apply_func_t = Option<unsafe extern "C" fn(*mut zval) -> ::core::ffi::c_int>;
pub type apply_func_arg_t =
    Option<unsafe extern "C" fn(*mut zval, *mut ::core::ffi::c_void) -> ::core::ffi::c_int>;
pub type bucket_compare_func_t =
    Option<unsafe extern "C" fn(*mut Bucket, *mut Bucket) -> ::core::ffi::c_int>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_ast_list {
    pub kind: zend_ast_kind,
    pub attr: zend_ast_attr,
    pub lineno: uint32_t,
    pub children: uint32_t,
    pub child: [*mut zend_ast; 1],
}
pub type zend_ast_list = _zend_ast_list;
pub type sigjmp_buf = [__jmp_buf_tag; 1];
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __jmp_buf_tag {
    pub __jmpbuf: __jmp_buf,
    pub __mask_was_saved: ::core::ffi::c_int,
    pub __saved_mask: __sigset_t,
}
pub type __jmp_buf = [::core::ffi::c_long; 8];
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
pub type zend_fcall_info_cache = _zend_fcall_info_cache;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_fcall_info_cache {
    pub function_handler: *mut zend_function,
    pub calling_scope: *mut zend_class_entry,
    pub called_scope: *mut zend_class_entry,
    pub object: *mut zend_object,
    pub closure: *mut zend_object,
}
pub type zend_fcall_info = _zend_fcall_info;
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
pub type zend_lazy_objects_store = _zend_lazy_objects_store;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_lazy_objects_store {
    pub infos: HashTable,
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
pub type zend_error_handling_t = ::core::ffi::c_uint;
pub const EH_THROW: zend_error_handling_t = 1;
pub const EH_NORMAL: zend_error_handling_t = 0;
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
pub type zend_property_hook_kind = ::core::ffi::c_uint;
pub const ZEND_PROPERTY_HOOK_SET: zend_property_hook_kind = 1;
pub const ZEND_PROPERTY_HOOK_GET: zend_property_hook_kind = 0;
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
pub type zend_function_entry = _zend_function_entry;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct zend_error_handling {
    pub handling: zend_error_handling_t,
    pub exception: *mut zend_class_entry,
}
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_internal_function_info {
    pub required_num_args: uintptr_t,
    pub type_0: zend_type,
    pub default_value: *const ::core::ffi::c_char,
}
pub type zend_internal_function_info = _zend_internal_function_info;
pub type zend_module_dep = _zend_module_dep;
pub type zend_extension = _zend_extension;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_extension {
    pub name: *const ::core::ffi::c_char,
    pub version: *const ::core::ffi::c_char,
    pub author: *const ::core::ffi::c_char,
    pub URL: *const ::core::ffi::c_char,
    pub copyright: *const ::core::ffi::c_char,
    pub startup: startup_func_t,
    pub shutdown: shutdown_func_t,
    pub activate: activate_func_t,
    pub deactivate: deactivate_func_t,
    pub message_handler: message_handler_func_t,
    pub op_array_handler: op_array_handler_func_t,
    pub statement_handler: statement_handler_func_t,
    pub fcall_begin_handler: fcall_begin_handler_func_t,
    pub fcall_end_handler: fcall_end_handler_func_t,
    pub op_array_ctor: op_array_ctor_func_t,
    pub op_array_dtor: op_array_dtor_func_t,
    pub api_no_check: Option<unsafe extern "C" fn(::core::ffi::c_int) -> ::core::ffi::c_int>,
    pub build_id_check:
        Option<unsafe extern "C" fn(*const ::core::ffi::c_char) -> ::core::ffi::c_int>,
    pub op_array_persist_calc: op_array_persist_calc_func_t,
    pub op_array_persist: op_array_persist_func_t,
    pub reserved5: *mut ::core::ffi::c_void,
    pub reserved6: *mut ::core::ffi::c_void,
    pub reserved7: *mut ::core::ffi::c_void,
    pub reserved8: *mut ::core::ffi::c_void,
    pub handle: *mut ::core::ffi::c_void,
    pub resource_number: ::core::ffi::c_int,
}
pub type op_array_persist_func_t =
    Option<unsafe extern "C" fn(*mut zend_op_array, *mut ::core::ffi::c_void) -> size_t>;
pub type op_array_persist_calc_func_t = Option<unsafe extern "C" fn(*mut zend_op_array) -> size_t>;
pub type op_array_dtor_func_t = Option<unsafe extern "C" fn(*mut zend_op_array) -> ()>;
pub type op_array_ctor_func_t = Option<unsafe extern "C" fn(*mut zend_op_array) -> ()>;
pub type fcall_end_handler_func_t = Option<unsafe extern "C" fn(*mut zend_execute_data) -> ()>;
pub type fcall_begin_handler_func_t = Option<unsafe extern "C" fn(*mut zend_execute_data) -> ()>;
pub type statement_handler_func_t = Option<unsafe extern "C" fn(*mut zend_execute_data) -> ()>;
pub type op_array_handler_func_t = Option<unsafe extern "C" fn(*mut zend_op_array) -> ()>;
pub type message_handler_func_t =
    Option<unsafe extern "C" fn(::core::ffi::c_int, *mut ::core::ffi::c_void) -> ()>;
pub type deactivate_func_t = Option<unsafe extern "C" fn() -> ()>;
pub type activate_func_t = Option<unsafe extern "C" fn() -> ()>;
pub type shutdown_func_t = Option<unsafe extern "C" fn(*mut zend_extension) -> ()>;
pub type startup_func_t = Option<unsafe extern "C" fn(*mut zend_extension) -> ::core::ffi::c_int>;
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
pub const INT64_MIN: ::core::ffi::c_long =
    -(9223372036854775807 as ::core::ffi::c_long) - 1 as ::core::ffi::c_long;
pub const INT64_MAX: ::core::ffi::c_long = 9223372036854775807 as ::core::ffi::c_long;
pub const UINT32_MAX: ::core::ffi::c_uint = 4294967295 as ::core::ffi::c_uint;
pub const ZEND_LONG_MAX: ::core::ffi::c_long = INT64_MAX;
pub const ZEND_LONG_MIN: ::core::ffi::c_long = INT64_MIN;
pub const ZEND_MAX_RESERVED_RESOURCES: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_atomic_load_acquire_32(mut ptr: *const uint32_t) -> uint32_t {
    // Stable equivalent of the atomic_load_acquire intrinsic
    // (nightly-only); AtomicU32::from_ptr is stable since 1.83.
    return ::core::sync::atomic::AtomicU32::from_ptr(ptr as *mut u32)
        .load(::core::sync::atomic::Ordering::Acquire);
}
pub const _ZEND_TYPE_EXTRA_FLAGS_SHIFT: ::core::ffi::c_int = 25 as ::core::ffi::c_int;
pub const _ZEND_TYPE_MASK: ::core::ffi::c_uint =
    ((1 as ::core::ffi::c_uint) << 25 as ::core::ffi::c_int).wrapping_sub(1 as ::core::ffi::c_uint);
pub const _ZEND_TYPE_NAME_BIT: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 24 as ::core::ffi::c_int;
pub const _ZEND_TYPE_LITERAL_NAME_BIT: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 23 as ::core::ffi::c_int;
pub const _ZEND_TYPE_LIST_BIT: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 22 as ::core::ffi::c_int;
pub const _ZEND_TYPE_KIND_MASK: ::core::ffi::c_uint =
    _ZEND_TYPE_LIST_BIT | _ZEND_TYPE_NAME_BIT | _ZEND_TYPE_LITERAL_NAME_BIT;
pub const _ZEND_TYPE_ITERABLE_BIT: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 21 as ::core::ffi::c_int;
pub const _ZEND_TYPE_UNION_BIT: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 18 as ::core::ffi::c_int;
pub const _ZEND_TYPE_MAY_BE_MASK: ::core::ffi::c_uint =
    ((1 as ::core::ffi::c_uint) << 18 as ::core::ffi::c_int).wrapping_sub(1 as ::core::ffi::c_uint);
pub const _ZEND_TYPE_NULLABLE_BIT: ::core::ffi::c_uint = 0x2 as ::core::ffi::c_uint;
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
pub const IS_CONSTANT_AST: ::core::ffi::c_int = 11 as ::core::ffi::c_int;
pub const IS_CALLABLE: ::core::ffi::c_int = 12;
pub const IS_ITERABLE: ::core::ffi::c_int = 13;
pub const IS_VOID: ::core::ffi::c_int = 14;
pub const IS_STATIC: ::core::ffi::c_int = 15 as ::core::ffi::c_int;
pub const IS_MIXED: ::core::ffi::c_int = 16;
pub const IS_NEVER: ::core::ffi::c_int = 17 as ::core::ffi::c_int;
pub const IS_INDIRECT: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
pub const IS_PTR: ::core::ffi::c_int = 13 as ::core::ffi::c_int;
pub const IS_ALIAS_PTR: ::core::ffi::c_int = 14 as ::core::ffi::c_int;
pub const _IS_BOOL: ::core::ffi::c_int = 18 as ::core::ffi::c_int;
pub const _IS_NUMBER: ::core::ffi::c_int = 19;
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
pub const GC_NOT_COLLECTABLE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int;
pub const GC_PROTECTED: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int;
pub const GC_IMMUTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
pub const GC_PERSISTENT: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int;
pub const GC_STRING: ::core::ffi::c_int = IS_STRING | GC_NOT_COLLECTABLE << GC_FLAGS_SHIFT;
pub const GC_REFERENCE: ::core::ffi::c_int = IS_REFERENCE | GC_NOT_COLLECTABLE << GC_FLAGS_SHIFT;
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
pub const IS_RESOURCE_EX: ::core::ffi::c_int =
    IS_RESOURCE | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT;
pub const IS_REFERENCE_EX: ::core::ffi::c_int = IS_REFERENCE
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT
    | IS_TYPE_COLLECTABLE << Z_TYPE_FLAGS_SHIFT;
pub const IS_STR_CLASS_NAME_MAP_PTR: ::core::ffi::c_int = GC_PROTECTED;
pub const IS_STR_INTERNED: ::core::ffi::c_int = GC_IMMUTABLE;
pub const IS_STR_PERSISTENT: ::core::ffi::c_int = GC_PERSISTENT;
pub const IS_OBJ_LAZY_UNINITIALIZED: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 31 as ::core::ffi::c_int;
pub const IS_OBJ_LAZY_PROXY: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 30 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zstr_has_ce_cache(mut s: *const zend_string) -> bool {
    let mut type_info: uint32_t = zend_atomic_load_acquire_32(&raw const (*s).gc.u.type_info);
    return type_info & (IS_STR_CLASS_NAME_MAP_PTR << GC_FLAGS_SHIFT) as uint32_t != 0 as uint32_t;
}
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
unsafe extern "C" fn zval_set_refcount_p(mut pz: *mut zval, mut rc: uint32_t) -> uint32_t {
    return zend_gc_set_refcount(&raw mut (*(*pz).value.counted).gc, rc);
}
#[inline(always)]
unsafe extern "C" fn zval_addref_p(mut pz: *mut zval) -> uint32_t {
    return zend_gc_addref(&raw mut (*(*pz).value.counted).gc);
}
#[inline(always)]
unsafe extern "C" fn zval_delref_p(mut pz: *mut zval) -> uint32_t {
    return zend_gc_delref(&raw mut (*(*pz).value.counted).gc);
}
pub const IS_PROP_UNINIT: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const IS_PROP_REINITABLE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const ZEND_WRONG_PROPERTY_INFO: *mut _zend_property_info =
    -(1 as ::core::ffi::c_int) as intptr_t as *mut _zend_property_info;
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
pub const ZEND_ACC_PUBLIC: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const ZEND_ACC_PROTECTED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const ZEND_ACC_PRIVATE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
pub const ZEND_ACC_CHANGED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int;
pub const ZEND_ACC_STATIC: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int;
pub const ZEND_ACC_FINAL: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int;
pub const ZEND_ACC_ABSTRACT: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
pub const ZEND_ACC_EXPLICIT_ABSTRACT_CLASS: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
pub const ZEND_ACC_READONLY: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int;
pub const ZEND_ACC_HAS_TYPE_HINTS: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int;
pub const ZEND_ACC_DEPRECATED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 11 as ::core::ffi::c_int;
pub const ZEND_ACC_VIRTUAL: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int;
pub const ZEND_ACC_PUBLIC_SET: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 10 as ::core::ffi::c_int;
pub const ZEND_ACC_PROTECTED_SET: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 11 as ::core::ffi::c_int;
pub const ZEND_ACC_PRIVATE_SET: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 12 as ::core::ffi::c_int;
pub const ZEND_ACC_INTERFACE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const ZEND_ACC_TRAIT: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const ZEND_ACC_ENUM: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 28 as ::core::ffi::c_int;
pub const ZEND_ACC_LINKED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int;
pub const ZEND_ACC_IMPLICIT_ABSTRACT_CLASS: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int;
pub const ZEND_ACC_USE_GUARDS: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 30 as ::core::ffi::c_int;
pub const ZEND_ACC_CONSTANTS_UPDATED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 12 as ::core::ffi::c_int;
pub const ZEND_ACC_ALLOW_DYNAMIC_PROPERTIES: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 15 as ::core::ffi::c_int;
pub const ZEND_ACC_RESOLVED_PARENT: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 17 as ::core::ffi::c_int;
pub const ZEND_ACC_RESOLVED_INTERFACES: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 18 as ::core::ffi::c_int;
pub const ZEND_ACC_HAS_READONLY_PROPS: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int;
pub const ZEND_ACC_HAS_AST_CONSTANTS: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 24 as ::core::ffi::c_int;
pub const ZEND_ACC_HAS_AST_PROPERTIES: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int;
pub const ZEND_ACC_HAS_AST_STATICS: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 26 as ::core::ffi::c_int;
pub const ZEND_ACC_RETURN_REFERENCE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 12 as ::core::ffi::c_int;
pub const ZEND_ACC_HAS_RETURN_TYPE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 13 as ::core::ffi::c_int;
pub const ZEND_ACC_VARIADIC: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 14 as ::core::ffi::c_int;
pub const ZEND_ACC_CALL_VIA_TRAMPOLINE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 18 as ::core::ffi::c_int;
pub const ZEND_ACC_CTOR: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int;
pub const ZEND_ACC_FAKE_CLOSURE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int;
pub const ZEND_ACC_NODISCARD: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 29 as ::core::ffi::c_int;
pub const ZEND_ACC_STRICT_TYPES: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 31 as ::core::ffi::c_int;
pub const ZEND_ACC_PPP_MASK: ::core::ffi::c_int =
    ZEND_ACC_PUBLIC | ZEND_ACC_PROTECTED | ZEND_ACC_PRIVATE;
pub const ZEND_ACC_PPP_SET_MASK: ::core::ffi::c_int =
    ZEND_ACC_PUBLIC_SET | ZEND_ACC_PROTECTED_SET | ZEND_ACC_PRIVATE_SET;
#[inline(always)]
unsafe extern "C" fn zend_visibility_to_set_visibility(mut visibility: uint32_t) -> uint32_t {
    match visibility {
        1 => return ZEND_ACC_PUBLIC_SET as uint32_t,
        2 => return ZEND_ACC_PROTECTED_SET as uint32_t,
        4 => return ZEND_ACC_PRIVATE_SET as uint32_t,
        _ => {
            unreachable!();
        }
    };
}
pub const ZEND_CALL_HAS_EXTRA_NAMED_PARAMS: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 27 as ::core::ffi::c_int;
pub const ZEND_CALL_FRAME_SLOT: ::core::ffi::c_int = (::core::mem::size_of::<zend_execute_data>()
    as ::core::ffi::c_ulong)
    .wrapping_add(::core::mem::size_of::<zval>() as ::core::ffi::c_ulong)
    .wrapping_sub(1 as ::core::ffi::c_ulong)
    .wrapping_div(::core::mem::size_of::<zval>() as ::core::ffi::c_ulong)
    as ::core::ffi::c_int;
pub const IS_CONST: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const IS_TMP_VAR: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const IS_CV: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_get_unmangled_property_name(
    mut mangled_prop: *const zend_string,
) -> *const ::core::ffi::c_char {
    let mut class_name: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut prop_name: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    zend_unmangle_property_name_ex(
        mangled_prop,
        &raw mut class_name,
        &raw mut prop_name,
        ::core::ptr::null_mut::<size_t>(),
    );
    return prop_name;
}
pub const BP_VAR_R: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const BP_VAR_W: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const BP_VAR_IS: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const ZEND_INTERNAL_FUNCTION: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_INTERNAL_CLASS: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_USER_CLASS: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const ZEND_SEND_BY_REF: ::core::ffi::c_uint = 1 as ::core::ffi::c_uint;
pub const ZEND_SEND_PREFER_REF: ::core::ffi::c_uint = 2 as ::core::ffi::c_uint;
pub const _ZEND_SEND_MODE_SHIFT: ::core::ffi::c_int = _ZEND_TYPE_EXTRA_FLAGS_SHIFT;
pub const _ZEND_IS_VARIADIC_BIT: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << _ZEND_TYPE_EXTRA_FLAGS_SHIFT + 2 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_check_arg_send_type(
    mut zf: *const zend_function,
    mut arg_num: uint32_t,
    mut mask: uint32_t,
) -> bool {
    arg_num = arg_num.wrapping_sub(1);
    if (arg_num >= (*zf).common.num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if ((*zf).common.fn_flags
            & ((1 as ::core::ffi::c_int) << 14 as ::core::ffi::c_int) as uint32_t
            == 0 as uint32_t) as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            return 0 as ::core::ffi::c_int != 0;
        }
        arg_num = (*zf).common.num_args;
    }
    return ((*(*zf).common.arg_info.offset(arg_num as isize))
        .type_0
        .type_mask
        >> 25 as ::core::ffi::c_int
        & 3 as uint32_t
        & mask
        != 0 as uint32_t) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0;
}
pub const ZEND_COMPILE_NO_CONSTANT_SUBSTITUTION: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
pub const ZEND_COMPILE_NO_PERSISTENT_CONSTANT_SUBSTITUTION: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_object_is_lazy(mut obj: *const zend_object) -> bool {
    return (*obj).extra_flags
        & (IS_OBJ_LAZY_UNINITIALIZED as uint32_t | IS_OBJ_LAZY_PROXY as uint32_t)
        != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_lazy_object_must_init(mut obj: *const zend_object) -> bool {
    return zend_object_is_lazy(obj);
}
#[inline(always)]
unsafe extern "C" fn zend_ast_get_list(mut ast: *mut zend_ast) -> *mut zend_ast_list {
    return ast as *mut zend_ast_list;
}
pub const MODULE_PERSISTENT: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const MODULE_TEMPORARY: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const MODULE_DEP_REQUIRED: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const MODULE_DEP_CONFLICTS: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const MODULE_DEP_OPTIONAL: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const ZEND_PARSE_PARAMS_QUIET: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const IS_CALLABLE_CHECK_SYNTAX_ONLY: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const IS_CALLABLE_SUPPRESS_DEPRECATIONS: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_class_constants_table(mut ce: *mut zend_class_entry) -> *mut HashTable {
    if crate::zend_type_core::flags_any_set((*ce).ce_flags, ZEND_ACC_HAS_AST_CONSTANTS as uint32_t)
        && crate::zend_type_core::ptr_is_present((*ce).mutable_data__ptr.is_null())
    {
        let mut mutable_data: *mut zend_class_mutable_data =
            *((compiler_globals.map_ptr_base as *mut ::core::ffi::c_char)
                .offset((*ce).mutable_data__ptr as intptr_t as isize)
                as *mut *mut ::core::ffi::c_void) as *mut zend_class_mutable_data;
        if crate::zend_type_core::ptr_is_present(mutable_data.is_null()) && crate::zend_type_core::ptr_is_present((*mutable_data).constants_table.is_null()) {
            return (*mutable_data).constants_table;
        } else {
            return zend_separate_class_constants_table(ce);
        }
    } else {
        return &raw mut (*ce).constants_table;
    };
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
#[inline(always)]
unsafe extern "C" fn zend_get_object_type(
    mut ce: *const zend_class_entry,
) -> *const ::core::ffi::c_char {
    return zend_get_object_type_case(ce, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn zend_str_has_nul_byte(mut str: *const zend_string) -> bool {
    return (*str).len != strlen(&raw const (*str).val as *const ::core::ffi::c_char);
}
pub const ZPP_ERROR_FAILURE: ::core::ffi::c_int = 1;
pub const ZPP_ERROR_WRONG_CALLBACK: ::core::ffi::c_int = 2;
pub const ZPP_ERROR_WRONG_CLASS: ::core::ffi::c_int = 3;
pub const ZPP_ERROR_WRONG_CLASS_OR_NULL: ::core::ffi::c_int = 4;
pub const ZPP_ERROR_WRONG_CLASS_OR_STRING: ::core::ffi::c_int = 5;
pub const ZPP_ERROR_WRONG_CLASS_OR_STRING_OR_NULL: ::core::ffi::c_int = 6;
pub const ZPP_ERROR_WRONG_CLASS_OR_LONG: ::core::ffi::c_int = 7;
pub const ZPP_ERROR_WRONG_CLASS_OR_LONG_OR_NULL: ::core::ffi::c_int = 8;
pub const ZPP_ERROR_WRONG_ARG: ::core::ffi::c_int = 9;
pub const ZPP_ERROR_UNEXPECTED_EXTRA_NAMED: ::core::ffi::c_int = 11;
pub const ZPP_ERROR_WRONG_CALLBACK_OR_NULL: ::core::ffi::c_int = 12;
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_bool_ex(
    mut arg: *const zval,
    mut dest: *mut bool,
    mut is_null: *mut bool,
    mut check_null: bool,
    mut arg_num: uint32_t,
    mut frameless: bool,
) -> bool {
    if check_null {
        *is_null = 0 as ::core::ffi::c_int != 0;
    }
    // pure-Rust line: fast dispatch in forbid zend_type_core.
    match crate::zend_type_core::parse_arg_bool_decision(
        zval_get_type(arg) as ::core::ffi::c_int,
        check_null,
        frameless,
    ) {
        crate::zend_type_core::ParseBoolDecision::True => {
            *dest = 1 as ::core::ffi::c_int != 0;
        }
        crate::zend_type_core::ParseBoolDecision::False => {
            *dest = 0 as ::core::ffi::c_int != 0;
        }
        crate::zend_type_core::ParseBoolDecision::Null => {
            *is_null = 1 as ::core::ffi::c_int != 0;
            *dest = 0 as ::core::ffi::c_int != 0;
        }
        crate::zend_type_core::ParseBoolDecision::FramelessSlow => {
            return zend_flf_parse_arg_bool_slow(arg, dest, arg_num);
        }
        crate::zend_type_core::ParseBoolDecision::Slow => {
            return zend_parse_arg_bool_slow(arg, dest, arg_num);
        }
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_bool(
    mut arg: *const zval,
    mut dest: *mut bool,
    mut is_null: *mut bool,
    mut check_null: bool,
    mut arg_num: uint32_t,
) -> bool {
    return zend_parse_arg_bool_ex(arg, dest, is_null, check_null, arg_num, false_0 != 0);
}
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
    // pure-Rust line: fast dispatch in forbid zend_type_core.
    match crate::zend_type_core::parse_arg_long_decision(
        zval_get_type(arg) as ::core::ffi::c_int,
        check_null,
        frameless,
    ) {
        crate::zend_type_core::ParseScalarDecision::Direct => {
            *dest = (*arg).value.lval;
        }
        crate::zend_type_core::ParseScalarDecision::Null => {
            *is_null = 1 as ::core::ffi::c_int != 0;
            *dest = 0 as zend_long;
        }
        crate::zend_type_core::ParseScalarDecision::FramelessSlow => {
            return zend_flf_parse_arg_long_slow(arg, dest, arg_num);
        }
        crate::zend_type_core::ParseScalarDecision::Slow => {
            return zend_parse_arg_long_slow(arg, dest, arg_num);
        }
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
unsafe extern "C" fn zend_parse_arg_double(
    mut arg: *const zval,
    mut dest: *mut ::core::ffi::c_double,
    mut is_null: *mut bool,
    mut check_null: bool,
    mut arg_num: uint32_t,
) -> bool {
    if check_null {
        *is_null = 0 as ::core::ffi::c_int != 0;
    }
    // pure-Rust line: fast dispatch in forbid zend_type_core.
    match crate::zend_type_core::parse_arg_double_decision(
        zval_get_type(arg) as ::core::ffi::c_int,
        check_null,
    ) {
        crate::zend_type_core::ParseScalarDecision::Direct => {
            *dest = (*arg).value.dval;
        }
        crate::zend_type_core::ParseScalarDecision::Null => {
            *is_null = 1 as ::core::ffi::c_int != 0;
            *dest = 0.0f64;
        }
        _ => {
            return zend_parse_arg_double_slow(arg, dest, arg_num);
        }
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_number(
    mut arg: *mut zval,
    mut dest: *mut *mut zval,
    mut check_null: bool,
    mut arg_num: uint32_t,
) -> bool {
    // pure-Rust line: fast dispatch in forbid zend_type_core.
    match crate::zend_type_core::parse_arg_number_decision(
        zval_get_type(arg) as ::core::ffi::c_int,
        check_null,
    ) {
        crate::zend_type_core::ParseScalarDecision::Direct => {
            *dest = arg;
        }
        crate::zend_type_core::ParseScalarDecision::Null => {
            *dest = ::core::ptr::null_mut::<zval>();
        }
        _ => {
            return zend_parse_arg_number_slow(arg, dest, arg_num);
        }
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_str_ex(
    mut arg: *mut zval,
    mut dest: *mut *mut zend_string,
    mut check_null: bool,
    mut arg_num: uint32_t,
    mut frameless: bool,
) -> bool {
    // pure-Rust line: fast dispatch in forbid zend_type_core.
    match crate::zend_type_core::parse_arg_str_decision(
        zval_get_type(arg) as ::core::ffi::c_int,
        check_null,
        frameless,
    ) {
        crate::zend_type_core::ParseScalarDecision::Direct => {
            *dest = (*arg).value.str_0 as *mut zend_string;
        }
        crate::zend_type_core::ParseScalarDecision::Null => {
            *dest = ::core::ptr::null_mut::<zend_string>();
        }
        crate::zend_type_core::ParseScalarDecision::FramelessSlow => {
            return zend_flf_parse_arg_str_slow(arg, dest, arg_num);
        }
        crate::zend_type_core::ParseScalarDecision::Slow => {
            return zend_parse_arg_str_slow(arg, dest, arg_num);
        }
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_str(
    mut arg: *mut zval,
    mut dest: *mut *mut zend_string,
    mut check_null: bool,
    mut arg_num: uint32_t,
) -> bool {
    return zend_parse_arg_str_ex(arg, dest, check_null, arg_num, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_string(
    mut arg: *mut zval,
    mut dest: *mut *mut ::core::ffi::c_char,
    mut dest_len: *mut size_t,
    mut check_null: bool,
    mut arg_num: uint32_t,
) -> bool {
    let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if !zend_parse_arg_str(arg, &raw mut str, check_null, arg_num) {
        return 0 as ::core::ffi::c_int != 0;
    }
    if crate::zend_type_core::parse_arg_string_is_null(check_null, crate::zend_type_core::ptr_is_absent(str.is_null())) {
        *dest = ::core::ptr::null_mut::<::core::ffi::c_char>();
        *dest_len = 0 as size_t;
    } else {
        *dest = &raw mut (*str).val as *mut ::core::ffi::c_char;
        *dest_len = (*str).len;
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_path_str(
    mut arg: *mut zval,
    mut dest: *mut *mut zend_string,
    mut check_null: bool,
    mut arg_num: uint32_t,
) -> bool {
    let parse_ok = zend_parse_arg_str(arg, dest, check_null, arg_num);
    // pure-Rust line: rejection decision in forbid zend_type_core.
    // has_nul is only consulted for a non-null dest, as upstream.
    let has_nul = parse_ok && crate::zend_type_core::ptr_is_present((*dest).is_null()) && zend_str_has_nul_byte(*dest);
    if crate::zend_type_core::parse_arg_path_rejected(parse_ok, crate::zend_type_core::ptr_is_absent((*dest).is_null()), has_nul) {
        return 0 as ::core::ffi::c_int != 0;
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_path(
    mut arg: *mut zval,
    mut dest: *mut *mut ::core::ffi::c_char,
    mut dest_len: *mut size_t,
    mut check_null: bool,
    mut arg_num: uint32_t,
) -> bool {
    let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if !zend_parse_arg_path_str(arg, &raw mut str, check_null, arg_num) {
        return 0 as ::core::ffi::c_int != 0;
    }
    if crate::zend_type_core::parse_arg_string_is_null(check_null, crate::zend_type_core::ptr_is_absent(str.is_null())) {
        *dest = ::core::ptr::null_mut::<::core::ffi::c_char>();
        *dest_len = 0 as size_t;
    } else {
        *dest = &raw mut (*str).val as *mut ::core::ffi::c_char;
        *dest_len = (*str).len;
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_array(
    mut arg: *mut zval,
    mut dest: *mut *mut zval,
    mut check_null: bool,
    mut or_object: bool,
) -> bool {
    // pure-Rust line: fast dispatch in forbid zend_type_core.
    match crate::zend_type_core::parse_arg_array_decision(
        zval_get_type(arg) as ::core::ffi::c_int,
        check_null,
        or_object,
    ) {
        crate::zend_type_core::ParseContainerDecision::Direct => {
            *dest = arg;
        }
        crate::zend_type_core::ParseContainerDecision::Null => {
            *dest = ::core::ptr::null_mut::<zval>();
        }
        _ => {
            return 0 as ::core::ffi::c_int != 0;
        }
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_array_ht(
    mut arg: *const zval,
    mut dest: *mut *mut HashTable,
    mut check_null: bool,
    mut or_object: bool,
    mut separate: bool,
) -> bool {
    // pure-Rust line: fast dispatch in forbid zend_type_core.
    match crate::zend_type_core::parse_arg_array_ht_decision(
        zval_get_type(arg) as ::core::ffi::c_int,
        check_null,
        or_object,
    ) {
        crate::zend_type_core::ParseContainerDecision::Direct => {
            *dest = (*arg).value.arr as *mut HashTable;
        }
        crate::zend_type_core::ParseContainerDecision::ObjectProperties => {
            let mut zobj: *mut zend_object = (*arg).value.obj as *mut zend_object;
            if crate::zend_type_core::parse_arg_ht_separate(
                separate,
                crate::zend_type_core::ptr_is_present((*zobj).properties.is_null()),
                if crate::zend_type_core::ptr_is_absent((*zobj).properties.is_null()) {
                    0
                } else {
                    zend_gc_refcount(&raw mut (*(*zobj).properties).gc)
                },
            ) {
                if crate::zend_type_core::parse_arg_ht_delref(zval_gc_flags(
                    (*(*zobj).properties).gc.u.type_info,
                )) {
                    zend_gc_delref(&raw mut (*(*zobj).properties).gc);
                }
                (*zobj).properties = zend_array_dup((*zobj).properties);
            }
            *dest = (*(*zobj).handlers)
                .get_properties
                .expect("non-null function pointer")(zobj);
        }
        crate::zend_type_core::ParseContainerDecision::Null => {
            *dest = ::core::ptr::null_mut::<HashTable>();
        }
        _ => {
            return 0 as ::core::ffi::c_int != 0;
        }
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_object(
    mut arg: *mut zval,
    mut dest: *mut *mut zval,
    mut ce: *mut zend_class_entry,
    mut check_null: bool,
) -> bool {
    // pure-Rust line: fast dispatch in forbid zend_type_core;
    // instanceof evaluated only for objects with a class.
    let instanceof_ok = zval_get_type(arg) as ::core::ffi::c_int == 8 as ::core::ffi::c_int
        && crate::zend_type_core::ptr_is_present(ce.is_null())
        && instanceof_function((*(*arg).value.obj).ce, ce) as ::core::ffi::c_int
            != 0 as ::core::ffi::c_int;
    match crate::zend_type_core::parse_arg_object_decision(
        zval_get_type(arg) as ::core::ffi::c_int,
        check_null,
        crate::zend_type_core::ptr_is_absent(ce.is_null()),
        instanceof_ok,
    ) {
        crate::zend_type_core::ParseContainerDecision::Direct => {
            *dest = arg;
        }
        crate::zend_type_core::ParseContainerDecision::Null => {
            *dest = ::core::ptr::null_mut::<zval>();
        }
        _ => {
            return 0 as ::core::ffi::c_int != 0;
        }
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_resource(
    mut arg: *mut zval,
    mut dest: *mut *mut zval,
    mut check_null: bool,
) -> bool {
    // pure-Rust line: fast dispatch in forbid zend_type_core.
    match crate::zend_type_core::parse_arg_resource_decision(
        zval_get_type(arg) as ::core::ffi::c_int,
        check_null,
    ) {
        crate::zend_type_core::ParseContainerDecision::Direct => {
            *dest = arg;
        }
        crate::zend_type_core::ParseContainerDecision::Null => {
            *dest = ::core::ptr::null_mut::<zval>();
        }
        _ => {
            return 0 as ::core::ffi::c_int != 0;
        }
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_zval_deref(
    mut arg: *mut zval,
    mut dest: *mut *mut zval,
    mut check_null: bool,
) {
    *dest = if crate::zend_type_core::parse_arg_deref_is_null(
        zval_get_type(arg) as ::core::ffi::c_int,
        check_null,
    ) {
        ::core::ptr::null_mut::<zval>()
    } else {
        arg
    };
}
pub const ZEND_MM_ALIGNMENT_MASK: size_t = !ZEND_MM_ALIGNMENT.wrapping_sub(1 as size_t);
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
unsafe extern "C" fn zend_string_falloc(
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> *mut zend_string {
    let mut ret: *mut zend_string = (if crate::zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
        __zend_malloc(
            (24 as size_t)
                .wrapping_add(len)
                .wrapping_add(1 as size_t)
                .wrapping_add(8 as ::core::ffi::c_int as size_t)
                .wrapping_sub(1 as size_t)
                & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
        )
    } else if crate::zend_type_core::value_is_nonzero(fallible as ::core::ffi::c_int) {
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
    if (if 0 != 0 {
        fallible as ::core::ffi::c_int
    } else {
        1 as ::core::ffi::c_int
    }) != 0
        && crate::zend_type_core::ptr_is_absent(ret.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return ret;
    }
    zend_gc_set_refcount(&raw mut (*ret).gc, 1 as uint32_t);
    (*ret).gc.u.type_info = (GC_STRING
        | (if crate::zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
            IS_STR_PERSISTENT
        } else {
            0 as ::core::ffi::c_int
        }) << GC_FLAGS_SHIFT) as uint32_t;
    (*ret).h = 0 as zend_ulong;
    (*ret).len = len;
    return ret;
}
#[inline(always)]
unsafe extern "C" fn zend_string_alloc(mut len: size_t, mut persistent: bool) -> *mut zend_string {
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
    *(&raw mut (*ret).val as *mut ::core::ffi::c_char).offset(len as isize) =
        '\0' as i32 as ::core::ffi::c_char;
    return ret;
}
#[inline(always)]
unsafe extern "C" fn zend_string_copy(mut s: *mut zend_string) -> *mut zend_string {
    if crate::zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        zend_gc_addref(&raw mut (*s).gc);
    }
    return s;
}
#[inline(always)]
unsafe extern "C" fn zend_string_efree(mut s: *mut zend_string) {
    _efree(s as *mut ::core::ffi::c_void);
}
#[inline(always)]
unsafe extern "C" fn zend_string_release(mut s: *mut zend_string) {
    if crate::zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        if zend_gc_delref(&raw mut (*s).gc) == 0 as uint32_t {
            if zval_gc_flags((*s).gc.u.type_info)
                & ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int) as uint32_t
                != 0
            {
                free(s as *mut ::core::ffi::c_void);
            } else {
                _efree(s as *mut ::core::ffi::c_void);
            };
        }
    }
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
#[inline(always)]
unsafe extern "C" fn zend_string_equals_cstr(
    mut s1: *const zend_string,
    mut s2: *const ::core::ffi::c_char,
    mut s2_length: size_t,
) -> bool {
    return (*s1).len == s2_length
        && memcmp(
            &raw const (*s1).val as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
            s2 as *const ::core::ffi::c_void,
            s2_length,
        ) == 0;
}
#[inline(always)]
unsafe extern "C" fn zend_string_equal_content(
    mut s1: *const zend_string,
    mut s2: *const zend_string,
) -> bool {
    return (*s1).len == (*s2).len && crate::zend_type_core::value_is_nonzero(zend_string_equal_val(s1, s2) as ::core::ffi::c_int);
}
#[inline(always)]
unsafe extern "C" fn zend_string_equals(
    mut s1: *const zend_string,
    mut s2: *const zend_string,
) -> bool {
    return s1 == s2 || crate::zend_type_core::value_is_nonzero(zend_string_equal_content(s1, s2) as ::core::ffi::c_int);
}
pub const HASH_FLAG_PACKED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
pub const HASH_FLAG_STATIC_KEYS: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int;
pub const ZEND_HASH_APPLY_KEEP: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZEND_HASH_APPLY_REMOVE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_hash_exists(mut ht: *const HashTable, mut key: *mut zend_string) -> bool {
    return !zend_hash_find(ht, key).is_null();
}
#[inline(always)]
unsafe extern "C" fn zend_hash_num_elements(mut ht: *const HashTable) -> uint32_t {
    return (*ht).nNumOfElements;
}
#[inline(always)]
unsafe extern "C" fn _zend_handle_numeric_str(
    mut key: *const ::core::ffi::c_char,
    mut length: size_t,
    mut idx: *mut zend_ulong,
) -> bool {
    let mut tmp: *const ::core::ffi::c_char = key;
    if (*tmp as ::core::ffi::c_int > '9' as i32) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return 0 as ::core::ffi::c_int != 0;
    } else if (*tmp as ::core::ffi::c_int) < '0' as i32 {
        if *tmp as ::core::ffi::c_int != '-' as i32 {
            return 0 as ::core::ffi::c_int != 0;
        }
        tmp = tmp.offset(1);
        if *tmp as ::core::ffi::c_int > '9' as i32 || (*tmp as ::core::ffi::c_int) < '0' as i32 {
            return 0 as ::core::ffi::c_int != 0;
        }
    }
    return _zend_handle_numeric_str_ex(key, length, idx);
}
#[inline(always)]
unsafe extern "C" fn zend_symtable_update(
    mut ht: *mut HashTable,
    mut key: *mut zend_string,
    mut pData: *mut zval,
) -> *mut zval {
    let mut idx: zend_ulong = 0;
    if _zend_handle_numeric_str(
        &raw mut (*key).val as *mut ::core::ffi::c_char,
        (*key).len,
        &raw mut idx,
    ) {
        return zend_hash_index_update(ht, idx, pData);
    } else {
        return zend_hash_update(ht, key, pData);
    };
}
#[inline(always)]
unsafe extern "C" fn zend_symtable_str_update(
    mut ht: *mut HashTable,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut pData: *mut zval,
) -> *mut zval {
    let mut idx: zend_ulong = 0;
    if _zend_handle_numeric_str(str, len, &raw mut idx) {
        return zend_hash_index_update(ht, idx, pData);
    } else {
        return zend_hash_str_update(ht, str, len, pData);
    };
}
#[inline(always)]
unsafe extern "C" fn zend_hash_add_ptr(
    mut ht: *mut HashTable,
    mut key: *mut zend_string,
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
    zv = zend_hash_add(ht, key, &raw mut tmp);
    if crate::zend_type_core::ptr_is_present(zv.is_null()) {
        return (*zv).value.ptr;
    } else {
        return NULL;
    };
}
#[inline(always)]
unsafe extern "C" fn zend_hash_update_ptr(
    mut ht: *mut HashTable,
    mut key: *mut zend_string,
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
    zv = zend_hash_update(ht, key, &raw mut tmp);
    return (*zv).value.ptr;
}
#[inline(always)]
unsafe extern "C" fn zend_hash_find_ptr(
    mut ht: *const HashTable,
    mut key: *mut zend_string,
) -> *mut ::core::ffi::c_void {
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    zv = zend_hash_find(ht, key);
    if crate::zend_type_core::ptr_is_present(zv.is_null()) {
        return (*zv).value.ptr;
    } else {
        return NULL;
    };
}
#[inline(always)]
unsafe extern "C" fn zend_hash_str_find_ptr(
    mut ht: *const HashTable,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
) -> *mut ::core::ffi::c_void {
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    zv = zend_hash_str_find(ht, str, len);
    if crate::zend_type_core::ptr_is_present(zv.is_null()) {
        return (*zv).value.ptr;
    } else {
        return NULL;
    };
}
#[inline(always)]
unsafe extern "C" fn zend_hash_index_find_deref(
    mut ht: *const HashTable,
    mut h: zend_ulong,
) -> *mut zval {
    let mut zv: *mut zval = zend_hash_index_find(ht, h);
    if crate::zend_type_core::ptr_is_present(zv.is_null()) {
        if (zval_get_type(zv) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            zv = &raw mut (*(*zv).value.ref_0).val;
        }
    }
    return zv;
}
#[inline(always)]
unsafe extern "C" fn _zend_hash_append_ptr_ex(
    mut ht: *mut HashTable,
    mut key: *mut zend_string,
    mut ptr: *mut ::core::ffi::c_void,
    mut key_guaranteed_interned: bool,
) -> *mut zval {
    let fresh0 = (*ht).nNumUsed;
    (*ht).nNumUsed = (*ht).nNumUsed.wrapping_add(1);
    let mut idx: uint32_t = fresh0;
    let mut nIndex: uint32_t = 0;
    let mut p: *mut Bucket = (*ht).c2rust_unnamed.arData.offset(idx as isize);
    (*p).val.value.ptr = ptr;
    (*p).val.u1.type_info = IS_PTR as uint32_t;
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
unsafe extern "C" fn _zend_hash_append_ptr(
    mut ht: *mut HashTable,
    mut key: *mut zend_string,
    mut ptr: *mut ::core::ffi::c_void,
) -> *mut zval {
    return _zend_hash_append_ptr_ex(ht, key, ptr, 0 as ::core::ffi::c_int != 0);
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
unsafe extern "C" fn gc_check_possible_root_no_ref(mut ref_0: *mut zend_refcounted) {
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
#[no_mangle]
pub static mut module_registry: HashTable = _zend_array {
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
};
#[no_mangle]
pub static mut zend_dl_use_deepbind: bool = false_0 != 0;
static mut module_request_startup_handlers: *mut *mut zend_module_entry =
    ::core::ptr::null::<*mut zend_module_entry>() as *mut *mut zend_module_entry;
static mut module_request_shutdown_handlers: *mut *mut zend_module_entry =
    ::core::ptr::null::<*mut zend_module_entry>() as *mut *mut zend_module_entry;
static mut module_post_deactivate_handlers: *mut *mut zend_module_entry =
    ::core::ptr::null::<*mut zend_module_entry>() as *mut *mut zend_module_entry;
static mut modules_dl_loaded: *mut *mut zend_module_entry =
    ::core::ptr::null::<*mut zend_module_entry>() as *mut *mut zend_module_entry;
static mut class_cleanup_handlers: *mut *mut zend_class_entry =
    ::core::ptr::null::<*mut zend_class_entry>() as *mut *mut zend_class_entry;
#[no_mangle]
pub unsafe extern "C" fn zend_set_dl_use_deepbind(mut use_deepbind: bool) {
    zend_dl_use_deepbind = use_deepbind;
}
#[no_mangle]
pub unsafe extern "C" fn zend_get_parameters_array_ex(
    mut param_count: uint32_t,
    mut argument_array: *mut zval,
) -> zend_result {
    let mut param_ptr: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut arg_count: uint32_t = 0;
    param_ptr = (executor_globals.current_execute_data as *mut zval).offset(
        (ZEND_CALL_FRAME_SLOT + (1 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
    );
    arg_count = (*executor_globals.current_execute_data).This.u2.num_args;
    if param_count > arg_count {
        return FAILURE;
    }
    loop {
        let fresh7 = param_count;
        param_count = param_count.wrapping_sub(1);
        if !(crate::zend_type_core::value_is_positive(fresh7)) {
            break;
        }
        let mut _z1: *mut zval = argument_array;
        let mut _z2: *const zval = param_ptr;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
        argument_array = argument_array.offset(1);
        param_ptr = param_ptr.offset(1);
    }
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn zend_copy_parameters_array(
    mut param_count: uint32_t,
    mut argument_array: *mut zval,
) -> zend_result {
    let mut param_ptr: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut arg_count: uint32_t = 0;
    param_ptr = (executor_globals.current_execute_data as *mut zval).offset(
        (ZEND_CALL_FRAME_SLOT + (1 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
    );
    arg_count = (*executor_globals.current_execute_data).This.u2.num_args;
    if param_count > arg_count {
        return FAILURE;
    }
    loop {
        let fresh8 = param_count;
        param_count = param_count.wrapping_sub(1);
        if !(crate::zend_type_core::value_is_positive(fresh8)) {
            break;
        }
        let mut _pz: *mut zval = param_ptr;
        if crate::zend_type_core::value_is_nonzero((*_pz).u1.v.type_flags as ::core::ffi::c_int) {
            zval_addref_p(_pz as *mut zval);
        }
        zend_hash_next_index_insert_new(
            (*argument_array).value.arr as *mut HashTable,
            param_ptr as *mut zval,
        );
        param_ptr = param_ptr.offset(1);
    }
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn zend_wrong_param_count() {
    let mut space: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut class_name: *const ::core::ffi::c_char = get_active_class_name(&raw mut space);
    zend_argument_count_error(
        crate::zend_type_core::wrong_param_count_format().as_ptr() as *const ::core::ffi::c_char,
        class_name,
        space,
        get_active_function_name(),
    );
}
#[no_mangle]
pub unsafe extern "C" fn zend_wrong_property_read(mut object: *mut zval, mut property: *mut zval) {
    let mut tmp_property_name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut property_name: *mut zend_string =
        zval_get_tmp_string(property as *mut zval, &raw mut tmp_property_name);
    zend_error(
        E_WARNING,
        crate::zend_type_core::wrong_property_read_format().as_ptr() as *const ::core::ffi::c_char,
        &raw mut (*property_name).val as *mut ::core::ffi::c_char,
        zend_zval_value_name(object),
    );
    zend_tmp_string_release(tmp_property_name);
}
#[no_mangle]
pub unsafe extern "C" fn zend_get_type_by_const(
    mut type_0: ::core::ffi::c_int,
) -> *const ::core::ffi::c_char {
    // pure-Rust line: dispatch in forbid zend_type_core.
    match crate::zend_type_core::type_name_by_const(type_0) {
        Some(name) => name.as_ptr() as *const ::core::ffi::c_char,
        None => unreachable!(),
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_zval_value_name(mut arg: *const zval) -> *const ::core::ffi::c_char {
    // pure-Rust line: dispatch in forbid zend_type_core.
    if crate::zend_type_core::value_name_unwrap_reference(zval_get_type(arg) as i32) {
        arg = &raw mut (*(*arg).value.ref_0).val;
    }
    match crate::zend_type_core::value_name_decision(zval_get_type(arg) as i32, true) {
        crate::zend_type_core::ValueNameDecision::Null => {
            crate::zend_type_core::value_name_null_literal().as_ptr() as *const ::core::ffi::c_char
        }
        crate::zend_type_core::ValueNameDecision::ClassName => {
            &raw mut (*(*(*(*arg).value.obj).ce).name).val as *mut ::core::ffi::c_char
        }
        crate::zend_type_core::ValueNameDecision::FalseLiteral => {
            crate::zend_type_core::value_name_false_literal().as_ptr() as *const ::core::ffi::c_char
        }
        crate::zend_type_core::ValueNameDecision::TrueLiteral => {
            crate::zend_type_core::value_name_true_literal().as_ptr() as *const ::core::ffi::c_char
        }
        crate::zend_type_core::ValueNameDecision::ByConst => {
            zend_get_type_by_const(zval_get_type(arg) as ::core::ffi::c_int)
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_zval_type_name(mut arg: *const zval) -> *const ::core::ffi::c_char {
    // pure-Rust line: dispatch in forbid zend_type_core.
    if crate::zend_type_core::value_name_unwrap_reference(zval_get_type(arg) as i32) {
        arg = &raw mut (*(*arg).value.ref_0).val;
    }
    match crate::zend_type_core::value_name_decision(zval_get_type(arg) as i32, false) {
        crate::zend_type_core::ValueNameDecision::Null => {
            crate::zend_type_core::value_name_null_literal().as_ptr() as *const ::core::ffi::c_char
        }
        crate::zend_type_core::ValueNameDecision::ClassName => {
            &raw mut (*(*(*(*arg).value.obj).ce).name).val as *mut ::core::ffi::c_char
        }
        _ => zend_get_type_by_const(zval_get_type(arg) as ::core::ffi::c_int),
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_zval_get_legacy_type(mut arg: *const zval) -> *mut zend_string {
    // pure-Rust line: known-string selection in forbid zend_type_core.
    let resource_open = zval_get_type(arg) as ::core::ffi::c_int == IS_RESOURCE
        && !zend_rsrc_list_get_rsrc_type((*arg).value.res).is_null();
    match crate::zend_type_core::legacy_type_known_id(
        zval_get_type(arg) as ::core::ffi::c_int,
        resource_open,
    ) {
        Some(id) => *zend_known_strings.offset(id as isize) as *mut zend_string,
        None => ::core::ptr::null_mut::<zend_string>(),
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_wrong_parameters_none_error() {
    let mut num_args: ::core::ffi::c_int =
        (*executor_globals.current_execute_data).This.u2.num_args as ::core::ffi::c_int;
    let mut func_name: *mut zend_string = get_active_function_or_method_name();
    zend_argument_count_error(
        crate::zend_type_core::wrong_none_format().as_ptr() as *const ::core::ffi::c_char,
        &raw mut (*func_name).val as *mut ::core::ffi::c_char,
        num_args,
    );
    zend_string_release(func_name as *mut zend_string);
}
#[no_mangle]
pub unsafe extern "C" fn zend_wrong_parameters_count_error(
    mut min_num_args: uint32_t,
    mut max_num_args: uint32_t,
) {
    let mut num_args: uint32_t = (*executor_globals.current_execute_data).This.u2.num_args;
    let mut func_name: *mut zend_string = get_active_function_or_method_name();
    // pure-Rust line: wording decision in forbid zend_type_core.
    let bound: uint32_t =
        crate::zend_type_core::wrong_count_bound(min_num_args, num_args, max_num_args);
    zend_argument_count_error(
        crate::zend_type_core::wrong_count_format().as_ptr() as *const ::core::ffi::c_char,
        &raw mut (*func_name).val as *mut ::core::ffi::c_char,
        crate::zend_type_core::wrong_count_qualifier(min_num_args, max_num_args, num_args).as_ptr()
            as *const ::core::ffi::c_char,
        bound,
        crate::zend_type_core::wrong_count_plural(bound).as_ptr() as *const ::core::ffi::c_char,
        num_args,
    );
    zend_string_release(func_name as *mut zend_string);
}
#[no_mangle]
pub unsafe extern "C" fn zend_wrong_parameter_error(
    mut error_code: ::core::ffi::c_int,
    mut num: uint32_t,
    mut name: *mut ::core::ffi::c_char,
    mut expected_type: zend_expected_type,
    mut arg: *mut zval,
) {
    // pure-Rust line: dispatch decision in forbid zend_type_core.
    use crate::zend_type_core::WrongParameterDispatch as D;
    match crate::zend_type_core::wrong_parameter_dispatch(error_code) {
        Some(D::Callback) => {
            zend_wrong_callback_error(num, name);
        }
        Some(D::CallbackOrNull) => {
            zend_wrong_callback_or_null_error(num, name);
        }
        Some(D::Class) => {
            zend_wrong_parameter_class_error(num, name, arg);
        }
        Some(D::ClassOrNull) => {
            zend_wrong_parameter_class_or_null_error(num, name, arg);
        }
        Some(D::ClassOrString) => {
            zend_wrong_parameter_class_or_string_error(num, name, arg);
        }
        Some(D::ClassOrStringOrNull) => {
            zend_wrong_parameter_class_or_string_or_null_error(num, name, arg);
        }
        Some(D::ClassOrLong) => {
            zend_wrong_parameter_class_or_long_error(num, name, arg);
        }
        Some(D::ClassOrLongOrNull) => {
            zend_wrong_parameter_class_or_long_or_null_error(num, name, arg);
        }
        Some(D::WrongArg) => {
            zend_wrong_parameter_type_error(num, expected_type, arg);
        }
        Some(D::UnexpectedExtraNamed) => {
            zend_unexpected_extra_named_error();
        }
        Some(D::Failure) => {}
        None => {
            unreachable!();
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn zend_wrong_parameter_type_error(
    mut num: uint32_t,
    mut expected_type: zend_expected_type,
    mut arg: *mut zval,
) {
    // pure-Rust line: expected-type table + path decision in
    // forbid zend_type_core.
    if crate::zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
        return;
    }
    if crate::zend_type_core::wrong_type_is_path_null_bytes(
        expected_type as ::core::ffi::c_uint,
        zval_get_type(arg) as ::core::ffi::c_int,
    ) {
        zend_argument_value_error(
            num,
            crate::zend_type_core::wrong_type_null_bytes_format().as_ptr()
                as *const ::core::ffi::c_char,
        );
        return;
    }
    zend_argument_type_error(
        num,
        crate::zend_type_core::wrong_type_must_be_format().as_ptr()
            as *const ::core::ffi::c_char,
        match crate::zend_type_core::expected_type_error_str(
            expected_type as ::core::ffi::c_uint,
        ) {
            Some(s) => s.as_ptr() as *const ::core::ffi::c_char,
            None => ::core::ptr::null::<::core::ffi::c_char>(),
        },
        zend_zval_value_name(arg),
    );
}
#[no_mangle]
pub unsafe extern "C" fn zend_wrong_parameter_class_error(
    mut num: uint32_t,
    mut name: *const ::core::ffi::c_char,
    mut arg: *mut zval,
) {
    if crate::zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
        return;
    }
    zend_argument_type_error(
        num,
        crate::zend_type_core::wrong_class_format().as_ptr() as *const ::core::ffi::c_char,
        name,
        zend_zval_value_name(arg),
    );
}
#[no_mangle]
pub unsafe extern "C" fn zend_wrong_parameter_class_or_null_error(
    mut num: uint32_t,
    mut name: *const ::core::ffi::c_char,
    mut arg: *mut zval,
) {
    if crate::zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
        return;
    }
    zend_argument_type_error(
        num,
        crate::zend_type_core::wrong_class_or_null_format().as_ptr() as *const ::core::ffi::c_char,
        name,
        zend_zval_value_name(arg),
    );
}
#[no_mangle]
pub unsafe extern "C" fn zend_wrong_parameter_class_or_long_error(
    mut num: uint32_t,
    mut name: *const ::core::ffi::c_char,
    mut arg: *mut zval,
) {
    if crate::zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
        return;
    }
    zend_argument_type_error(
        num,
        crate::zend_type_core::wrong_class_or_long_format().as_ptr() as *const ::core::ffi::c_char,
        name,
        zend_zval_value_name(arg),
    );
}
#[no_mangle]
pub unsafe extern "C" fn zend_wrong_parameter_class_or_long_or_null_error(
    mut num: uint32_t,
    mut name: *const ::core::ffi::c_char,
    mut arg: *mut zval,
) {
    if crate::zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
        return;
    }
    zend_argument_type_error(
        num,
        crate::zend_type_core::wrong_class_or_long_or_null_format().as_ptr() as *const ::core::ffi::c_char,
        name,
        zend_zval_value_name(arg),
    );
}
#[no_mangle]
pub unsafe extern "C" fn zend_wrong_parameter_class_or_string_error(
    mut num: uint32_t,
    mut name: *const ::core::ffi::c_char,
    mut arg: *mut zval,
) {
    if crate::zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
        return;
    }
    zend_argument_type_error(
        num,
        crate::zend_type_core::wrong_class_or_string_format().as_ptr() as *const ::core::ffi::c_char,
        name,
        zend_zval_value_name(arg),
    );
}
#[no_mangle]
pub unsafe extern "C" fn zend_wrong_parameter_class_or_string_or_null_error(
    mut num: uint32_t,
    mut name: *const ::core::ffi::c_char,
    mut arg: *mut zval,
) {
    if crate::zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
        return;
    }
    zend_argument_type_error(
        num,
        crate::zend_type_core::wrong_class_or_string_or_null_format().as_ptr() as *const ::core::ffi::c_char,
        name,
        zend_zval_value_name(arg),
    );
}
#[no_mangle]
pub unsafe extern "C" fn zend_wrong_callback_error(
    mut num: uint32_t,
    mut error: *mut ::core::ffi::c_char,
) {
    if crate::zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
        zend_argument_type_error(
            num,
            crate::zend_type_core::wrong_callback_format().as_ptr() as *const ::core::ffi::c_char,
            error,
        );
    }
    _efree(error as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn zend_wrong_callback_or_null_error(
    mut num: uint32_t,
    mut error: *mut ::core::ffi::c_char,
) {
    if crate::zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
        zend_argument_type_error(
            num,
            crate::zend_type_core::wrong_callback_or_null_format().as_ptr() as *const ::core::ffi::c_char,
            error,
        );
    }
    _efree(error as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn zend_unexpected_extra_named_error() {
    let mut space: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut class_name: *const ::core::ffi::c_char = get_active_class_name(&raw mut space);
    zend_argument_count_error(
        crate::zend_type_core::unexpected_extra_named_format().as_ptr() as *const ::core::ffi::c_char,
        class_name,
        space,
        get_active_function_name(),
    );
}
#[no_mangle]
pub unsafe extern "C" fn zend_argument_error_variadic(
    mut error_ce: *mut zend_class_entry,
    mut arg_num: uint32_t,
    mut format: *const ::core::ffi::c_char,
    mut va: ::core::ffi::VaList,
) {
    let mut func_name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut arg_name: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut message: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    if crate::zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
        return;
    }
    func_name = get_active_function_or_method_name();
    arg_name = get_active_function_arg_name(arg_num);
    // NOTE (round 4): a received VaList is passed straight through;
    // VaList::as_va_list() does not exist on stable Rust (E0599).
    zend_vspprintf(&raw mut message, 0 as size_t, format, va);
    zend_throw_error(
        error_ce as *mut zend_class_entry,
        crate::zend_type_core::argument_error_format().as_ptr() as *const ::core::ffi::c_char,
        &raw mut (*func_name).val as *mut ::core::ffi::c_char,
        arg_num,
        crate::zend_type_core::argument_name_open(crate::zend_type_core::ptr_is_present(arg_name.is_null())).as_ptr()
            as *const ::core::ffi::c_char,
        if crate::zend_type_core::ptr_is_present(arg_name.is_null()) {
            arg_name
        } else {
            crate::zend_type_core::argument_name_empty().as_ptr()
                as *const ::core::ffi::c_char
        },
        crate::zend_type_core::argument_name_close(crate::zend_type_core::ptr_is_present(arg_name.is_null())).as_ptr()
            as *const ::core::ffi::c_char,
        message,
    );
    _efree(message as *mut ::core::ffi::c_void);
    zend_string_release(func_name as *mut zend_string);
}
#[no_mangle]
pub unsafe extern "C" fn zend_argument_error(
    mut error_ce: *mut zend_class_entry,
    mut arg_num: uint32_t,
    mut format: *const ::core::ffi::c_char,
    mut args: ...
) {
    let mut va: VaListImpl;
    va = VaListImpl::from_va_list(args.clone());
    zend_argument_error_variadic(error_ce, arg_num, format, va.as_va_list());
}
#[no_mangle]
pub unsafe extern "C" fn zend_argument_type_error(
    mut arg_num: uint32_t,
    mut format: *const ::core::ffi::c_char,
    mut args: ...
) {
    let mut va: VaListImpl;
    va = VaListImpl::from_va_list(args.clone());
    zend_argument_error_variadic(zend_ce_type_error, arg_num, format, va.as_va_list());
}
#[no_mangle]
pub unsafe extern "C" fn zend_argument_value_error(
    mut arg_num: uint32_t,
    mut format: *const ::core::ffi::c_char,
    mut args: ...
) {
    let mut va: VaListImpl;
    va = VaListImpl::from_va_list(args.clone());
    zend_argument_error_variadic(zend_ce_value_error, arg_num, format, va.as_va_list());
}
#[no_mangle]
pub unsafe extern "C" fn zend_argument_must_not_be_empty_error(mut arg_num: uint32_t) {
    zend_argument_value_error(
        arg_num,
        crate::zend_type_core::must_not_be_empty_format().as_ptr() as *const ::core::ffi::c_char,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zend_class_redeclaration_error_ex(
    mut type_0: ::core::ffi::c_int,
    mut new_name: *mut zend_string,
    mut old_ce: *mut zend_class_entry,
) {
    if (*old_ce).type_0 as ::core::ffi::c_int == ZEND_INTERNAL_CLASS {
        zend_error(
            type_0,
            b"Cannot redeclare %s %s\0" as *const u8 as *const ::core::ffi::c_char,
            zend_get_object_type(old_ce),
            &raw mut (*new_name).val as *mut ::core::ffi::c_char,
        );
    } else {
        zend_error(
            type_0,
            b"Cannot redeclare %s %s (previously declared in %s:%d)\0" as *const u8
                as *const ::core::ffi::c_char,
            zend_get_object_type(old_ce),
            &raw mut (*new_name).val as *mut ::core::ffi::c_char,
            &raw mut (*(*old_ce).info.user.filename).val as *mut ::core::ffi::c_char,
            (*old_ce).info.user.line_start,
        );
    };
}
#[no_mangle]
pub unsafe extern "C" fn zend_class_redeclaration_error(
    mut type_0: ::core::ffi::c_int,
    mut old_ce: *mut zend_class_entry,
) {
    zend_class_redeclaration_error_ex(type_0, (*old_ce).name, old_ce);
}
#[no_mangle]
pub unsafe extern "C" fn zend_parse_arg_class(
    mut arg: *mut zval,
    mut pce: *mut *mut zend_class_entry,
    mut num: uint32_t,
    mut check_null: bool,
) -> bool {
    let mut ce_base: *mut zend_class_entry = *pce;
    if crate::zend_type_core::parse_arg_class_null_ok(
        check_null,
        zval_get_type(arg) as ::core::ffi::c_int,
    ) {
        *pce = ::core::ptr::null_mut::<zend_class_entry>();
        return 1 as ::core::ffi::c_int != 0;
    }
    if !try_convert_to_string(arg as *mut zval) {
        *pce = ::core::ptr::null_mut::<zend_class_entry>();
        return 0 as ::core::ffi::c_int != 0;
    }
    *pce = zend_lookup_class((*arg).value.str_0 as *mut zend_string);
    if crate::zend_type_core::parse_arg_class_base_error(
        crate::zend_type_core::ptr_is_absent(ce_base.is_null()),
        crate::zend_type_core::ptr_is_absent((*pce).is_null()),
        crate::zend_type_core::ptr_is_absent(ce_base.is_null()) || crate::zend_type_core::ptr_is_absent((*pce).is_null()) || instanceof_function(*pce, ce_base),
    ) {
            zend_argument_type_error(
                num,
                crate::zend_type_core::parse_arg_class_derived_format().as_ptr()
                    as *const ::core::ffi::c_char,
                &raw mut (*(*ce_base).name).val as *mut ::core::ffi::c_char,
                &raw mut (*(*arg).value.str_0).val as *mut ::core::ffi::c_char,
            );
            *pce = ::core::ptr::null_mut::<zend_class_entry>();
        return 0 as ::core::ffi::c_int != 0;
    }
    if crate::zend_type_core::parse_arg_class_valid_error(crate::zend_type_core::ptr_is_absent((*pce).is_null())) {
        zend_argument_type_error(
            num,
            crate::zend_type_core::parse_arg_class_valid_format().as_ptr() as *const ::core::ffi::c_char,
            &raw mut (*(*arg).value.str_0).val as *mut ::core::ffi::c_char,
        );
        return 0 as ::core::ffi::c_int != 0;
    }
    return 1 as ::core::ffi::c_int != 0;
}
unsafe extern "C" fn zend_null_arg_deprecated(
    mut fallback_type: *const ::core::ffi::c_char,
    mut arg_num: uint32_t,
) -> bool {
    let mut func: *mut zend_function = zend_active_function();
    let mut arg_offset: uint32_t =
        crate::zend_type_core::null_arg_offset(arg_num, (*func).common.num_args);
    let mut arg_info: *mut zend_arg_info =
        (*func).common.arg_info.offset(arg_offset as isize) as *mut zend_arg_info;
    let mut func_name: *mut zend_string = get_active_function_or_method_name();
    let mut arg_name: *const ::core::ffi::c_char = get_active_function_arg_name(arg_num);
    let mut type_str: *mut zend_string = zend_type_to_string((*arg_info).type_0);
    let mut type_0: *const ::core::ffi::c_char = if !crate::zend_type_core::null_arg_use_fallback_type(crate::zend_type_core::ptr_is_absent(type_str.is_null())) {
        &raw mut (*type_str).val as *mut ::core::ffi::c_char as *const ::core::ffi::c_char
    } else {
        fallback_type
    };
    zend_error(
        E_DEPRECATED,
        crate::zend_type_core::null_arg_deprecated_format().as_ptr()
            as *const ::core::ffi::c_char,
        &raw mut (*func_name).val as *mut ::core::ffi::c_char,
        arg_num,
        crate::zend_type_core::null_arg_name_open(crate::zend_type_core::ptr_is_present(arg_name.is_null())).as_ptr()
            as *const ::core::ffi::c_char,
        if crate::zend_type_core::ptr_is_present(arg_name.is_null()) {
            arg_name
        } else {
            b"\0" as *const u8 as *const ::core::ffi::c_char
        },
        crate::zend_type_core::null_arg_name_close(crate::zend_type_core::ptr_is_present(arg_name.is_null())).as_ptr()
            as *const ::core::ffi::c_char,
        type_0,
    );
    zend_string_release(func_name as *mut zend_string);
    if crate::zend_type_core::ptr_is_present(type_str.is_null()) {
        zend_string_release(type_str as *mut zend_string);
    }
    return crate::zend_type_core::null_arg_deprecated_result(crate::zend_type_core::ptr_is_absent(executor_globals.exception.is_null()));
}
#[no_mangle]
pub unsafe extern "C" fn zend_parse_arg_bool_weak(
    mut arg: *const zval,
    mut dest: *mut bool,
    mut arg_num: uint32_t,
) -> bool {
    if crate::zend_type_core::parse_arg_bool_weak_convertible(zval_get_type(arg) as ::core::ffi::c_int)
    {
        if crate::zend_type_core::parse_null_deprecated_needed(zval_get_type(arg) as ::core::ffi::c_int)
            && !zend_null_arg_deprecated(
                crate::zend_type_core::parse_fallback_bool().as_ptr() as *const ::core::ffi::c_char,
                arg_num,
            )
        {
            return 0 as ::core::ffi::c_int != 0;
        }
        *dest = zend_is_true(arg as *const zval);
        if crate::zend_type_core::parse_exception_pending(crate::zend_type_core::ptr_is_absent(executor_globals.exception.is_null())) {
            return 0 as ::core::ffi::c_int != 0;
        }
    } else {
        return 0 as ::core::ffi::c_int != 0;
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[no_mangle]
pub unsafe extern "C" fn zend_parse_arg_bool_slow(
    mut arg: *const zval,
    mut dest: *mut bool,
    mut arg_num: uint32_t,
) -> bool {
    if crate::zend_type_core::parse_strict_slow_reject(
        crate::zend_type_core::ptr_is_present((*executor_globals.current_execute_data).prev_execute_data.is_null()),
        crate::zend_type_core::ptr_is_present((*executor_globals.current_execute_data).prev_execute_data.is_null())
            && !(*(*executor_globals.current_execute_data).prev_execute_data).func.is_null(),
        crate::zend_type_core::ptr_is_present((*executor_globals.current_execute_data).prev_execute_data.is_null())
            && !(*(*executor_globals.current_execute_data).prev_execute_data).func.is_null()
            && crate::zend_type_core::parse_strict_types(
                (*(*(*executor_globals.current_execute_data).prev_execute_data).func)
                    .common
                    .fn_flags,
            ),
    )
    {
        return 0 as ::core::ffi::c_int != 0;
    }
    return zend_parse_arg_bool_weak(arg, dest, arg_num);
}
#[no_mangle]
pub unsafe extern "C" fn zend_flf_parse_arg_bool_slow(
    mut arg: *const zval,
    mut dest: *mut bool,
    mut arg_num: uint32_t,
) -> bool {
    if crate::zend_type_core::parse_strict_slow_reject(
        crate::zend_type_core::ptr_is_present(executor_globals.current_execute_data.is_null()),
        crate::zend_type_core::ptr_is_present(executor_globals.current_execute_data.is_null())
            && crate::zend_type_core::ptr_is_present((*executor_globals.current_execute_data).func.is_null()),
        crate::zend_type_core::ptr_is_present(executor_globals.current_execute_data.is_null())
            && crate::zend_type_core::ptr_is_present((*executor_globals.current_execute_data).func.is_null())
            && crate::zend_type_core::parse_strict_types(
                (*(*executor_globals.current_execute_data).func).common.fn_flags,
            ),
    )
    {
        return 0 as ::core::ffi::c_int != 0;
    }
    return zend_parse_arg_bool_weak(arg, dest, arg_num);
}
#[no_mangle]
pub unsafe extern "C" fn zend_parse_arg_long_weak(
    mut arg: *const zval,
    mut dest: *mut zend_long,
    mut arg_num: uint32_t,
) -> bool {
    if crate::zend_type_core::parse_arg_long_weak_decision(zval_get_type(arg) as ::core::ffi::c_int) == crate::zend_type_core::ParseWeakDecision::Double
    {
        if crate::zend_type_core::parse_arg_long_double_rejected((*arg).value.dval) {
            return 0 as ::core::ffi::c_int != 0;
        } else {
            let mut lval: zend_long = zend_dval_to_lval((*arg).value.dval);
            if !zend_is_long_compatible((*arg).value.dval, lval) as ::core::ffi::c_int
                as ::core::ffi::c_long
                != 0
            {
                if arg_num != -(1 as ::core::ffi::c_int) as uint32_t {
                    zend_incompatible_double_to_long_error((*arg).value.dval);
                }
                if crate::zend_type_core::ptr_is_present(executor_globals.exception.is_null()) as ::core::ffi::c_int
                    as ::core::ffi::c_long
                    != 0
                {
                    return 0 as ::core::ffi::c_int != 0;
                }
            }
            *dest = lval;
        }
    } else if crate::zend_type_core::parse_arg_long_weak_decision(zval_get_type(arg) as ::core::ffi::c_int) == crate::zend_type_core::ParseWeakDecision::String
    {
        let mut d: ::core::ffi::c_double = 0.;
        let mut type_0: uint8_t = 0;
        type_0 = is_numeric_str_function((*arg).value.str_0, dest, &raw mut d);
        if crate::zend_type_core::numeric_str_long_decision(type_0 as ::core::ffi::c_int) != crate::zend_type_core::NumericStrDecision::Already
        {
            if crate::zend_type_core::numeric_str_long_decision(type_0 as ::core::ffi::c_int) == crate::zend_type_core::NumericStrDecision::Convert
            {
                let mut lval_0: zend_long = 0;
                if crate::zend_type_core::parse_arg_long_double_rejected(d) {
                    return 0 as ::core::ffi::c_int != 0;
                }
                lval_0 = zend_dval_to_lval(d);
                if !zend_is_long_compatible(d, lval_0) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    if arg_num != -(1 as ::core::ffi::c_int) as uint32_t {
                        zend_incompatible_string_to_long_error((*arg).value.str_0);
                    }
                    if crate::zend_type_core::ptr_is_present(executor_globals.exception.is_null()) as ::core::ffi::c_int
                        as ::core::ffi::c_long
                        != 0
                    {
                        return 0 as ::core::ffi::c_int != 0;
                    }
                }
                *dest = lval_0;
            } else {
                return 0 as ::core::ffi::c_int != 0;
            }
        }
        if crate::zend_type_core::parse_exception_pending(crate::zend_type_core::ptr_is_absent(executor_globals.exception.is_null())) {
            return 0 as ::core::ffi::c_int != 0;
        }
    } else if crate::zend_type_core::parse_arg_long_weak_decision(zval_get_type(arg) as ::core::ffi::c_int) == crate::zend_type_core::ParseWeakDecision::Zero
    {
        if crate::zend_type_core::parse_null_deprecated_needed(zval_get_type(arg) as ::core::ffi::c_int)
            && !zend_null_arg_deprecated(
                crate::zend_type_core::parse_fallback_int().as_ptr() as *const ::core::ffi::c_char,
                arg_num,
            )
        {
            return 0 as ::core::ffi::c_int != 0;
        }
        *dest = 0 as zend_long;
    } else if crate::zend_type_core::parse_arg_long_weak_decision(zval_get_type(arg) as ::core::ffi::c_int) == crate::zend_type_core::ParseWeakDecision::One
    {
        *dest = 1 as zend_long;
    } else {
        return 0 as ::core::ffi::c_int != 0;
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[no_mangle]
pub unsafe extern "C" fn zend_parse_arg_long_slow(
    mut arg: *const zval,
    mut dest: *mut zend_long,
    mut arg_num: uint32_t,
) -> bool {
    if crate::zend_type_core::parse_strict_slow_reject(
        crate::zend_type_core::ptr_is_present((*executor_globals.current_execute_data).prev_execute_data.is_null()),
        crate::zend_type_core::ptr_is_present((*executor_globals.current_execute_data).prev_execute_data.is_null())
            && !(*(*executor_globals.current_execute_data).prev_execute_data).func.is_null(),
        crate::zend_type_core::ptr_is_present((*executor_globals.current_execute_data).prev_execute_data.is_null())
            && !(*(*executor_globals.current_execute_data).prev_execute_data).func.is_null()
            && crate::zend_type_core::parse_strict_types(
                (*(*(*executor_globals.current_execute_data).prev_execute_data).func)
                    .common
                    .fn_flags,
            ),
    )
    {
        return 0 as ::core::ffi::c_int != 0;
    }
    return zend_parse_arg_long_weak(arg, dest, arg_num);
}
#[no_mangle]
pub unsafe extern "C" fn zend_flf_parse_arg_long_slow(
    mut arg: *const zval,
    mut dest: *mut zend_long,
    mut arg_num: uint32_t,
) -> bool {
    if crate::zend_type_core::parse_strict_slow_reject(
        crate::zend_type_core::ptr_is_present(executor_globals.current_execute_data.is_null()),
        crate::zend_type_core::ptr_is_present(executor_globals.current_execute_data.is_null())
            && crate::zend_type_core::ptr_is_present((*executor_globals.current_execute_data).func.is_null()),
        crate::zend_type_core::ptr_is_present(executor_globals.current_execute_data.is_null())
            && crate::zend_type_core::ptr_is_present((*executor_globals.current_execute_data).func.is_null())
            && crate::zend_type_core::parse_strict_types(
                (*(*executor_globals.current_execute_data).func).common.fn_flags,
            ),
    )
    {
        return 0 as ::core::ffi::c_int != 0;
    }
    return zend_parse_arg_long_weak(arg, dest, arg_num);
}
#[no_mangle]
pub unsafe extern "C" fn zend_parse_arg_double_weak(
    mut arg: *const zval,
    mut dest: *mut ::core::ffi::c_double,
    mut arg_num: uint32_t,
) -> bool {
    if crate::zend_type_core::parse_arg_double_weak_decision(zval_get_type(arg) as ::core::ffi::c_int) == crate::zend_type_core::ParseWeakDecision::Long
    {
        *dest = (*arg).value.lval as ::core::ffi::c_double;
    } else if crate::zend_type_core::parse_arg_double_weak_decision(zval_get_type(arg) as ::core::ffi::c_int) == crate::zend_type_core::ParseWeakDecision::String
    {
        let mut l: zend_long = 0;
        let mut type_0: uint8_t = 0;
        type_0 = is_numeric_str_function((*arg).value.str_0, &raw mut l, dest);
        if crate::zend_type_core::numeric_str_double_decision(type_0 as ::core::ffi::c_int) != crate::zend_type_core::NumericStrDecision::Already
        {
            if crate::zend_type_core::numeric_str_double_decision(type_0 as ::core::ffi::c_int) == crate::zend_type_core::NumericStrDecision::Convert
            {
                *dest = l as ::core::ffi::c_double;
            } else {
                return 0 as ::core::ffi::c_int != 0;
            }
        }
        if crate::zend_type_core::parse_exception_pending(crate::zend_type_core::ptr_is_absent(executor_globals.exception.is_null())) {
            return 0 as ::core::ffi::c_int != 0;
        }
    } else if crate::zend_type_core::parse_arg_double_weak_decision(zval_get_type(arg) as ::core::ffi::c_int) == crate::zend_type_core::ParseWeakDecision::Zero
    {
        if crate::zend_type_core::parse_null_deprecated_needed(zval_get_type(arg) as ::core::ffi::c_int)
            && !zend_null_arg_deprecated(
                crate::zend_type_core::parse_fallback_float().as_ptr() as *const ::core::ffi::c_char,
                arg_num,
            )
        {
            return 0 as ::core::ffi::c_int != 0;
        }
        *dest = 0.0f64;
    } else if crate::zend_type_core::parse_arg_double_weak_decision(zval_get_type(arg) as ::core::ffi::c_int) == crate::zend_type_core::ParseWeakDecision::One
    {
        *dest = 1.0f64;
    } else {
        return 0 as ::core::ffi::c_int != 0;
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[no_mangle]
pub unsafe extern "C" fn zend_parse_arg_double_slow(
    mut arg: *const zval,
    mut dest: *mut ::core::ffi::c_double,
    mut arg_num: uint32_t,
) -> bool {
    if (zval_get_type(arg) as ::core::ffi::c_int == 4 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        *dest = (*arg).value.lval as ::core::ffi::c_double;
    } else if crate::zend_type_core::parse_strict_slow_reject(
        crate::zend_type_core::ptr_is_present((*executor_globals.current_execute_data).prev_execute_data.is_null()),
        crate::zend_type_core::ptr_is_present((*executor_globals.current_execute_data).prev_execute_data.is_null())
            && !(*(*executor_globals.current_execute_data).prev_execute_data).func.is_null(),
        crate::zend_type_core::ptr_is_present((*executor_globals.current_execute_data).prev_execute_data.is_null())
            && !(*(*executor_globals.current_execute_data).prev_execute_data).func.is_null()
            && crate::zend_type_core::parse_strict_types(
                (*(*(*executor_globals.current_execute_data).prev_execute_data).func)
                    .common
                    .fn_flags,
            ),
    )
    {
        return 0 as ::core::ffi::c_int != 0;
    }
    return zend_parse_arg_double_weak(arg, dest, arg_num);
}
#[no_mangle]
pub unsafe extern "C" fn zend_parse_arg_number_slow(
    mut arg: *mut zval,
    mut dest: *mut *mut zval,
    mut arg_num: uint32_t,
) -> bool {
    if crate::zend_type_core::parse_strict_slow_reject(
        crate::zend_type_core::ptr_is_present((*executor_globals.current_execute_data).prev_execute_data.is_null()),
        crate::zend_type_core::ptr_is_present((*executor_globals.current_execute_data).prev_execute_data.is_null())
            && !(*(*executor_globals.current_execute_data).prev_execute_data).func.is_null(),
        crate::zend_type_core::ptr_is_present((*executor_globals.current_execute_data).prev_execute_data.is_null())
            && !(*(*executor_globals.current_execute_data).prev_execute_data).func.is_null()
            && crate::zend_type_core::parse_strict_types(
                (*(*(*executor_globals.current_execute_data).prev_execute_data).func)
                    .common
                    .fn_flags,
            ),
    )
    {
        return 0 as ::core::ffi::c_int != 0;
    }
    if crate::zend_type_core::parse_arg_number_slow_decision(zval_get_type(arg) as ::core::ffi::c_int) == crate::zend_type_core::ParseNumberSlowDecision::String {
        let mut str: *mut zend_string = (*arg).value.str_0 as *mut zend_string;
        let mut lval: zend_long = 0;
        let mut dval: ::core::ffi::c_double = 0.;
        let mut type_0: uint8_t = is_numeric_str_function(str, &raw mut lval, &raw mut dval);
        if type_0 as ::core::ffi::c_int == IS_LONG {
            let mut __z: *mut zval = arg;
            (*__z).value.lval = lval;
            (*__z).u1.type_info = IS_LONG as uint32_t;
        } else if type_0 as ::core::ffi::c_int == IS_DOUBLE {
            let mut __z_0: *mut zval = arg;
            (*__z_0).value.dval = dval;
            (*__z_0).u1.type_info = IS_DOUBLE as uint32_t;
        } else {
            return 0 as ::core::ffi::c_int != 0;
        }
        zend_string_release(str as *mut zend_string);
    } else if crate::zend_type_core::parse_arg_number_slow_decision(zval_get_type(arg) as ::core::ffi::c_int) == crate::zend_type_core::ParseNumberSlowDecision::Zero {
        if crate::zend_type_core::parse_null_deprecated_needed(zval_get_type(arg) as ::core::ffi::c_int)
            && !zend_null_arg_deprecated(
                crate::zend_type_core::parse_fallback_number().as_ptr() as *const ::core::ffi::c_char,
                arg_num,
            )
        {
            return 0 as ::core::ffi::c_int != 0;
        }
        let mut __z_1: *mut zval = arg;
        (*__z_1).value.lval = 0 as zend_long;
        (*__z_1).u1.type_info = IS_LONG as uint32_t;
    } else if crate::zend_type_core::parse_arg_number_slow_decision(zval_get_type(arg) as ::core::ffi::c_int) == crate::zend_type_core::ParseNumberSlowDecision::One {
        let mut __z_2: *mut zval = arg;
        (*__z_2).value.lval = 1 as zend_long;
        (*__z_2).u1.type_info = IS_LONG as uint32_t;
    } else {
        return 0 as ::core::ffi::c_int != 0;
    }
    *dest = arg;
    return 1 as ::core::ffi::c_int != 0;
}
#[no_mangle]
pub unsafe extern "C" fn zend_parse_arg_number_or_str_slow(
    mut arg: *mut zval,
    mut dest: *mut *mut zval,
    mut arg_num: uint32_t,
) -> bool {
    if crate::zend_type_core::parse_strict_slow_reject(
        crate::zend_type_core::ptr_is_present((*executor_globals.current_execute_data).prev_execute_data.is_null()),
        crate::zend_type_core::ptr_is_present((*executor_globals.current_execute_data).prev_execute_data.is_null())
            && !(*(*executor_globals.current_execute_data).prev_execute_data).func.is_null(),
        crate::zend_type_core::ptr_is_present((*executor_globals.current_execute_data).prev_execute_data.is_null())
            && !(*(*executor_globals.current_execute_data).prev_execute_data).func.is_null()
            && crate::zend_type_core::parse_strict_types(
                (*(*(*executor_globals.current_execute_data).prev_execute_data).func)
                    .common
                    .fn_flags,
            ),
    )
    {
        return false_0 != 0;
    }
    if crate::zend_type_core::parse_arg_number_or_str_decision(zval_get_type(arg) as ::core::ffi::c_int) == crate::zend_type_core::ParseNumberSlowDecision::Zero {
        if crate::zend_type_core::parse_null_deprecated_needed(zval_get_type(arg) as ::core::ffi::c_int)
            && !zend_null_arg_deprecated(
                crate::zend_type_core::parse_fallback_string_number().as_ptr() as *const ::core::ffi::c_char,
                arg_num,
            )
        {
            return false_0 != 0;
        }
        let mut __z: *mut zval = arg;
        (*__z).value.lval = 0 as zend_long;
        (*__z).u1.type_info = IS_LONG as uint32_t;
    } else if crate::zend_type_core::parse_arg_number_or_str_decision(zval_get_type(arg) as ::core::ffi::c_int) == crate::zend_type_core::ParseNumberSlowDecision::One {
        let mut __z_0: *mut zval = arg;
        (*__z_0).value.lval = 1 as zend_long;
        (*__z_0).u1.type_info = IS_LONG as uint32_t;
    } else if crate::zend_type_core::parse_arg_number_or_str_decision(zval_get_type(arg) as ::core::ffi::c_int) == crate::zend_type_core::ParseNumberSlowDecision::ObjectCast {
        let mut zobj: *mut zend_object = (*arg).value.obj as *mut zend_object;
        let mut obj: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        if crate::zend_type_core::parse_cast_object_ok(
            (*(*zobj).handlers)
            .cast_object
            .expect("non-null function pointer")(zobj, &raw mut obj, IS_STRING) as ::core::ffi::c_int,
            SUCCESS as ::core::ffi::c_int,
        ) {
            zend_object_release(zobj);
            let mut _z1: *mut zval = arg;
            let mut _z2: *const zval = &raw mut obj;
            let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
            let mut _t: uint32_t = (*_z2).u1.type_info;
            (*_z1).value.counted = _gc;
            (*_z1).u1.type_info = _t;
            *dest = arg;
            return true_0 != 0;
        }
        return false_0 != 0;
    } else {
        return false_0 != 0;
    }
    *dest = arg;
    return true_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn zend_parse_arg_str_weak(
    mut arg: *mut zval,
    mut dest: *mut *mut zend_string,
    mut arg_num: uint32_t,
) -> bool {
    if crate::zend_type_core::parse_arg_str_weak_decision(zval_get_type(arg) as ::core::ffi::c_int) == crate::zend_type_core::ParseStrWeakDecision::Convert {
        if crate::zend_type_core::parse_null_deprecated_needed(zval_get_type(arg) as ::core::ffi::c_int)
            && !zend_null_arg_deprecated(
                crate::zend_type_core::parse_fallback_string().as_ptr() as *const ::core::ffi::c_char,
                arg_num,
            )
        {
            return 0 as ::core::ffi::c_int != 0;
        }
        if zval_get_type(arg) as ::core::ffi::c_int != IS_STRING {
            _convert_to_string(arg as *mut zval);
        }
        if crate::zend_type_core::parse_exception_pending(crate::zend_type_core::ptr_is_absent(executor_globals.exception.is_null())) {
            return 0 as ::core::ffi::c_int != 0;
        }
        *dest = (*arg).value.str_0 as *mut zend_string;
    } else if crate::zend_type_core::parse_arg_str_weak_decision(zval_get_type(arg) as ::core::ffi::c_int) == crate::zend_type_core::ParseStrWeakDecision::ObjectCast {
        let mut zobj: *mut zend_object = (*arg).value.obj as *mut zend_object;
        let mut obj: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        if crate::zend_type_core::parse_cast_object_ok(
            (*(*zobj).handlers)
            .cast_object
            .expect("non-null function pointer")(zobj, &raw mut obj, IS_STRING) as ::core::ffi::c_int,
            SUCCESS as ::core::ffi::c_int,
        ) {
            zend_object_release(zobj);
            let mut _z1: *mut zval = arg;
            let mut _z2: *const zval = &raw mut obj;
            let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
            let mut _t: uint32_t = (*_z2).u1.type_info;
            (*_z1).value.counted = _gc;
            (*_z1).u1.type_info = _t;
            *dest = (*arg).value.str_0 as *mut zend_string;
            return 1 as ::core::ffi::c_int != 0;
        }
        return 0 as ::core::ffi::c_int != 0;
    } else {
        return 0 as ::core::ffi::c_int != 0;
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[no_mangle]
pub unsafe extern "C" fn zend_parse_arg_str_slow(
    mut arg: *mut zval,
    mut dest: *mut *mut zend_string,
    mut arg_num: uint32_t,
) -> bool {
    if crate::zend_type_core::parse_strict_slow_reject(
        crate::zend_type_core::ptr_is_present((*executor_globals.current_execute_data).prev_execute_data.is_null()),
        crate::zend_type_core::ptr_is_present((*executor_globals.current_execute_data).prev_execute_data.is_null())
            && !(*(*executor_globals.current_execute_data).prev_execute_data).func.is_null(),
        crate::zend_type_core::ptr_is_present((*executor_globals.current_execute_data).prev_execute_data.is_null())
            && !(*(*executor_globals.current_execute_data).prev_execute_data).func.is_null()
            && crate::zend_type_core::parse_strict_types(
                (*(*(*executor_globals.current_execute_data).prev_execute_data).func)
                    .common
                    .fn_flags,
            ),
    )
    {
        return 0 as ::core::ffi::c_int != 0;
    }
    return zend_parse_arg_str_weak(arg, dest, arg_num);
}
#[no_mangle]
pub unsafe extern "C" fn zend_flf_parse_arg_str_slow(
    mut arg: *mut zval,
    mut dest: *mut *mut zend_string,
    mut arg_num: uint32_t,
) -> bool {
    if crate::zend_type_core::parse_strict_slow_reject(
        crate::zend_type_core::ptr_is_present(executor_globals.current_execute_data.is_null()),
        crate::zend_type_core::ptr_is_present(executor_globals.current_execute_data.is_null())
            && crate::zend_type_core::ptr_is_present((*executor_globals.current_execute_data).func.is_null()),
        crate::zend_type_core::ptr_is_present(executor_globals.current_execute_data.is_null())
            && crate::zend_type_core::ptr_is_present((*executor_globals.current_execute_data).func.is_null())
            && crate::zend_type_core::parse_strict_types(
                (*(*executor_globals.current_execute_data).func).common.fn_flags,
            ),
    )
    {
        return 0 as ::core::ffi::c_int != 0;
    }
    return zend_parse_arg_str_weak(arg, dest, arg_num);
}
#[no_mangle]
pub unsafe extern "C" fn zend_parse_arg_str_or_long_slow(
    mut arg: *mut zval,
    mut dest_str: *mut *mut zend_string,
    mut dest_long: *mut zend_long,
    mut arg_num: uint32_t,
) -> bool {
    if crate::zend_type_core::parse_strict_slow_reject(
        crate::zend_type_core::ptr_is_present((*executor_globals.current_execute_data).prev_execute_data.is_null()),
        crate::zend_type_core::ptr_is_present((*executor_globals.current_execute_data).prev_execute_data.is_null())
            && !(*(*executor_globals.current_execute_data).prev_execute_data).func.is_null(),
        crate::zend_type_core::ptr_is_present((*executor_globals.current_execute_data).prev_execute_data.is_null())
            && !(*(*executor_globals.current_execute_data).prev_execute_data).func.is_null()
            && crate::zend_type_core::parse_strict_types(
                (*(*(*executor_globals.current_execute_data).prev_execute_data).func)
                    .common
                    .fn_flags,
            ),
    )
    {
        return 0 as ::core::ffi::c_int != 0;
    }
    let long_ok = zend_parse_arg_long_weak(arg, dest_long, arg_num);
    let str_ok = !long_ok && zend_parse_arg_str_weak(arg, dest_str, arg_num);
    match crate::zend_type_core::parse_str_or_long_decision(long_ok, str_ok) {
        crate::zend_type_core::StrOrLongDecision::Long => {
            *dest_str = ::core::ptr::null_mut::<zend_string>();
            return 1 as ::core::ffi::c_int != 0;
        }
        crate::zend_type_core::StrOrLongDecision::Str => {
            *dest_long = 0 as zend_long;
            return 1 as ::core::ffi::c_int != 0;
        }
        crate::zend_type_core::StrOrLongDecision::Fail => {
            return 0 as ::core::ffi::c_int != 0;
        }
    }
}
unsafe extern "C" fn zend_parse_arg_impl(
    mut arg: *mut zval,
    mut va: *mut VaListImpl,
    mut spec: *mut *const ::core::ffi::c_char,
    mut error: *mut *mut ::core::ffi::c_char,
    mut arg_num: uint32_t,
) -> *const ::core::ffi::c_char {
    let mut spec_walk: *const ::core::ffi::c_char = *spec;
    let fresh10 = spec_walk;
    spec_walk = spec_walk.offset(1);
    let mut c: ::core::ffi::c_char = *fresh10;
    let mut check_null: bool = 0 as ::core::ffi::c_int != 0;
    let mut separate: bool = 0 as ::core::ffi::c_int != 0;
    let mut real_arg: *mut zval = arg;
    if crate::zend_type_core::is_reference_type(zval_get_type(arg) as ::core::ffi::c_int) {
        arg = &raw mut (*(*arg).value.ref_0).val as *mut zval;
    }
    loop {
        if crate::zend_type_core::parse_spec_modifier_decision(*spec_walk as ::core::ffi::c_int)
            == crate::zend_type_core::SpecModifierDecision::Separate
        {
            let mut _zv: *mut zval = arg;
            if zval_get_type(_zv) as ::core::ffi::c_int == IS_ARRAY {
                let mut __zv: *mut zval = _zv;
                let mut _arr: *mut zend_array = (*__zv).value.arr as *mut zend_array;
                if crate::zend_type_core::parse_arg_separate_dup(
                    zval_get_type(_zv) as ::core::ffi::c_int,
                    zend_gc_refcount(&raw mut (*_arr).gc),
                ) {
                    let mut __arr: *mut zend_array = zend_array_dup(_arr) as *mut zend_array;
                    let mut __z: *mut zval = __zv;
                    (*__z).value.arr = __arr as *mut zend_array;
                    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
                    zend_gc_try_delref(&raw mut (*_arr).gc);
                }
            }
            real_arg = arg;
            separate = 1 as ::core::ffi::c_int != 0;
        } else {
            if crate::zend_type_core::parse_spec_modifier_decision(
                *spec_walk as ::core::ffi::c_int,
            ) != crate::zend_type_core::SpecModifierDecision::CheckNull
            {
                break;
            }
            check_null = 1 as ::core::ffi::c_int != 0;
        }
        spec_walk = spec_walk.offset(1);
    }
    match c as ::core::ffi::c_int {
        108 => {
            let mut p: *mut zend_long = (*va).arg::<*mut zend_long>();
            let mut is_null: *mut bool = ::core::ptr::null_mut::<bool>();
            if check_null {
                is_null = (*va).arg::<*mut bool>();
            }
            if !zend_parse_arg_long(arg, p, is_null, check_null, arg_num) {
                return crate::zend_type_core::parse_arg_expected(108, check_null).as_ptr() as *const ::core::ffi::c_char;
            }
        }
        100 => {
            let mut p_0: *mut ::core::ffi::c_double = (*va).arg::<*mut ::core::ffi::c_double>();
            let mut is_null_0: *mut bool = ::core::ptr::null_mut::<bool>();
            if check_null {
                is_null_0 = (*va).arg::<*mut bool>();
            }
            if !zend_parse_arg_double(arg, p_0, is_null_0, check_null, arg_num) {
                return crate::zend_type_core::parse_arg_expected(100, check_null).as_ptr() as *const ::core::ffi::c_char;
            }
        }
        110 => {
            let mut p_1: *mut *mut zval = (*va).arg::<*mut *mut zval>();
            if !zend_parse_arg_number(arg, p_1, check_null, arg_num) {
                return crate::zend_type_core::parse_arg_expected(110, check_null).as_ptr() as *const ::core::ffi::c_char;
            }
        }
        115 => {
            let mut p_2: *mut *mut ::core::ffi::c_char =
                (*va).arg::<*mut *mut ::core::ffi::c_char>();
            let mut pl: *mut size_t = (*va).arg::<*mut size_t>();
            if !zend_parse_arg_string(arg, p_2, pl, check_null, arg_num) {
                return crate::zend_type_core::parse_arg_expected(115, check_null).as_ptr() as *const ::core::ffi::c_char;
            }
        }
        112 => {
            let mut p_3: *mut *mut ::core::ffi::c_char =
                (*va).arg::<*mut *mut ::core::ffi::c_char>();
            let mut pl_0: *mut size_t = (*va).arg::<*mut size_t>();
            if !zend_parse_arg_path(arg, p_3, pl_0, check_null, arg_num) {
                if crate::zend_type_core::parse_arg_path_null_bytes(zval_get_type(arg) as ::core::ffi::c_int) {
                    zend_spprintf(
                        error,
                        0 as size_t,
                        b"must not contain any null bytes\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    return b"\0" as *const u8 as *const ::core::ffi::c_char;
                } else {
                    return crate::zend_type_core::parse_arg_expected(115, check_null).as_ptr() as *const ::core::ffi::c_char;
                }
            }
        }
        80 => {
            let mut str: *mut *mut zend_string = (*va).arg::<*mut *mut zend_string>();
            if !zend_parse_arg_path_str(arg, str, check_null, arg_num) {
                if crate::zend_type_core::parse_arg_path_null_bytes(zval_get_type(arg) as ::core::ffi::c_int) {
                    zend_spprintf(
                        error,
                        0 as size_t,
                        b"must not contain any null bytes\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    return b"\0" as *const u8 as *const ::core::ffi::c_char;
                } else {
                    return crate::zend_type_core::parse_arg_expected(115, check_null).as_ptr() as *const ::core::ffi::c_char;
                }
            }
        }
        83 => {
            let mut str_0: *mut *mut zend_string = (*va).arg::<*mut *mut zend_string>();
            if !zend_parse_arg_str(arg, str_0, check_null, arg_num) {
                return crate::zend_type_core::parse_arg_expected(115, check_null).as_ptr() as *const ::core::ffi::c_char;
            }
        }
        98 => {
            let mut p_4: *mut bool = (*va).arg::<*mut bool>();
            let mut is_null_1: *mut bool = ::core::ptr::null_mut::<bool>();
            if check_null {
                is_null_1 = (*va).arg::<*mut bool>();
            }
            if !zend_parse_arg_bool(arg, p_4, is_null_1, check_null, arg_num) {
                return crate::zend_type_core::parse_arg_expected(98, check_null).as_ptr() as *const ::core::ffi::c_char;
            }
        }
        114 => {
            let mut p_5: *mut *mut zval = (*va).arg::<*mut *mut zval>();
            if !zend_parse_arg_resource(arg, p_5, check_null) {
                return crate::zend_type_core::parse_arg_expected(114, check_null).as_ptr() as *const ::core::ffi::c_char;
            }
        }
        65 | 97 => {
            let mut p_6: *mut *mut zval = (*va).arg::<*mut *mut zval>();
            if !zend_parse_arg_array(arg, p_6, check_null, c as ::core::ffi::c_int == 'A' as i32) {
                return crate::zend_type_core::parse_arg_expected(97, check_null).as_ptr() as *const ::core::ffi::c_char;
            }
        }
        72 | 104 => {
            let mut p_7: *mut *mut HashTable = (*va).arg::<*mut *mut HashTable>();
            if !zend_parse_arg_array_ht(
                arg,
                p_7,
                check_null,
                c as ::core::ffi::c_int == 'H' as i32,
                separate,
            ) {
                return crate::zend_type_core::parse_arg_expected(97, check_null).as_ptr() as *const ::core::ffi::c_char;
            }
        }
        111 => {
            let mut p_8: *mut *mut zval = (*va).arg::<*mut *mut zval>();
            if !zend_parse_arg_object(
                arg,
                p_8,
                ::core::ptr::null_mut::<zend_class_entry>(),
                check_null,
            ) {
                return crate::zend_type_core::parse_arg_expected(111, check_null).as_ptr() as *const ::core::ffi::c_char;
            }
        }
        79 => {
            let mut p_9: *mut *mut zval = (*va).arg::<*mut *mut zval>();
            let mut ce: *mut zend_class_entry = (*va).arg::<*mut zend_class_entry>();
            if !zend_parse_arg_object(arg, p_9, ce, check_null) {
                if crate::zend_type_core::ptr_is_present(ce.is_null()) {
                    if check_null {
                        zend_spprintf(
                            error,
                            0 as size_t,
                            b"must be of type ?%s, %s given\0" as *const u8
                                as *const ::core::ffi::c_char,
                            &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
                            zend_zval_value_name(arg),
                        );
                        return b"\0" as *const u8 as *const ::core::ffi::c_char;
                    } else {
                        return &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char;
                    }
                } else {
                    return crate::zend_type_core::parse_arg_expected(111, check_null).as_ptr() as *const ::core::ffi::c_char;
                }
            }
        }
        67 => {
            let mut lookup: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
            let mut pce: *mut *mut zend_class_entry = (*va).arg::<*mut *mut zend_class_entry>();
            let mut ce_base: *mut zend_class_entry = *pce;
            if crate::zend_type_core::value_is_nonzero(check_null as ::core::ffi::c_int)
                && zval_get_type(arg) as ::core::ffi::c_int == IS_NULL
            {
                *pce = ::core::ptr::null_mut::<zend_class_entry>();
            } else {
                if !try_convert_to_string(arg as *mut zval) {
                    *pce = ::core::ptr::null_mut::<zend_class_entry>();
                    return b"\0" as *const u8 as *const ::core::ffi::c_char;
                }
                lookup = zend_lookup_class((*arg).value.str_0 as *mut zend_string);
                if crate::zend_type_core::ptr_is_absent(lookup.is_null()) {
                    *pce = ::core::ptr::null_mut::<zend_class_entry>();
                } else {
                    *pce = lookup;
                }
                if crate::zend_type_core::ptr_is_present(ce_base.is_null()) {
                    if crate::zend_type_core::ptr_is_absent((*pce).is_null()) || !instanceof_function(*pce, ce_base) {
                        zend_spprintf(
                            error,
                            0 as size_t,
                            b"must be a class name derived from %s%s, %s given\0" as *const u8
                                as *const ::core::ffi::c_char,
                            &raw mut (*(*ce_base).name).val as *mut ::core::ffi::c_char,
                            crate::zend_type_core::parse_arg_or_null_suffix(check_null).as_ptr() as *const ::core::ffi::c_char,
                            &raw mut (*(*arg).value.str_0).val as *mut ::core::ffi::c_char,
                        );
                        *pce = ::core::ptr::null_mut::<zend_class_entry>();
                        return b"\0" as *const u8 as *const ::core::ffi::c_char;
                    }
                }
                if crate::zend_type_core::ptr_is_absent((*pce).is_null()) {
                    zend_spprintf(
                        error,
                        0 as size_t,
                        b"must be a valid class name%s, %s given\0" as *const u8
                            as *const ::core::ffi::c_char,
                        crate::zend_type_core::parse_arg_or_null_suffix(check_null).as_ptr() as *const ::core::ffi::c_char,
                        &raw mut (*(*arg).value.str_0).val as *mut ::core::ffi::c_char,
                    );
                    return b"\0" as *const u8 as *const ::core::ffi::c_char;
                }
            }
        }
        70 | 102 => {
            let mut fci: *mut zend_fcall_info = (*va).arg::<*mut zend_fcall_info>();
            let mut fcc: *mut zend_fcall_info_cache = (*va).arg::<*mut zend_fcall_info_cache>();
            let mut is_callable_error: *mut ::core::ffi::c_char =
                ::core::ptr::null_mut::<::core::ffi::c_char>();
            if crate::zend_type_core::value_is_nonzero(check_null as ::core::ffi::c_int)
                && zval_get_type(arg) as ::core::ffi::c_int == IS_NULL
            {
                (*fci).size = 0 as size_t;
                (*fcc).function_handler = ::core::ptr::null_mut::<zend_function>();
            } else if zend_fcall_info_init(
                arg,
                0 as uint32_t,
                fci,
                fcc,
                ::core::ptr::null_mut::<*mut zend_string>(),
                &raw mut is_callable_error,
            ) as ::core::ffi::c_int
                == SUCCESS as ::core::ffi::c_int
            {
                if c as ::core::ffi::c_int == 'f' as i32 {
                    zend_release_fcall_info_cache(fcc);
                }
            } else if crate::zend_type_core::ptr_is_present(is_callable_error.is_null()) {
                zend_spprintf(
                    error,
                    0 as size_t,
                    b"must be a valid callback%s, %s\0" as *const u8 as *const ::core::ffi::c_char,
                    crate::zend_type_core::parse_arg_or_null_suffix(check_null).as_ptr() as *const ::core::ffi::c_char,
                    is_callable_error,
                );
                _efree(is_callable_error as *mut ::core::ffi::c_void);
                return b"\0" as *const u8 as *const ::core::ffi::c_char;
            } else {
                return crate::zend_type_core::parse_arg_expected(102, check_null).as_ptr() as *const ::core::ffi::c_char;
            }
        }
        122 => {
            let mut p_10: *mut *mut zval = (*va).arg::<*mut *mut zval>();
            zend_parse_arg_zval_deref(real_arg, p_10, check_null);
        }
        90 | 76 | _ => {
            return crate::zend_type_core::parse_arg_expected(c as ::core::ffi::c_int, check_null)
                .as_ptr() as *const ::core::ffi::c_char
        }
    }
    *spec = spec_walk;
    return ::core::ptr::null::<::core::ffi::c_char>();
}
unsafe extern "C" fn zend_parse_arg(
    mut arg_num: uint32_t,
    mut arg: *mut zval,
    mut va: *mut VaListImpl,
    mut spec: *mut *const ::core::ffi::c_char,
    mut flags: ::core::ffi::c_int,
) -> zend_result {
    let mut expected_type: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    expected_type = zend_parse_arg_impl(arg, va, spec, &raw mut error, arg_num);
    match crate::zend_type_core::parse_arg_wrapper_decision(
        crate::zend_type_core::ptr_is_present(expected_type.is_null()),
        crate::zend_type_core::ptr_is_present(executor_globals.exception.is_null()),
        crate::zend_type_core::flags_any_set(flags, ZEND_PARSE_PARAMS_QUIET),
        crate::zend_type_core::ptr_is_present(expected_type.is_null())
            && crate::zend_type_core::value_is_zero(*expected_type as ::core::ffi::c_int),
        crate::zend_type_core::ptr_is_present(error.is_null()),
    ) {
        crate::zend_type_core::ParseArgWrapperDecision::Success => SUCCESS,
        crate::zend_type_core::ParseArgWrapperDecision::FailureException
        | crate::zend_type_core::ParseArgWrapperDecision::FailureSilent => FAILURE,
        crate::zend_type_core::ParseArgWrapperDecision::ReportError => {
            match crate::zend_type_core::parse_arg_error_kind(
                strcmp(
                    error,
                    crate::zend_type_core::parse_arg_null_bytes_message().as_ptr()
                        as *const ::core::ffi::c_char,
                ) == 0 as ::core::ffi::c_int,
            ) {
                crate::zend_type_core::ParseArgErrorKind::Value => {
                    zend_argument_value_error(
                        arg_num,
                        b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                        error,
                    );
                }
                crate::zend_type_core::ParseArgErrorKind::Type => {
                    zend_argument_type_error(
                        arg_num,
                        b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                        error,
                    );
                }
            }
            _efree(error as *mut ::core::ffi::c_void);
            FAILURE
        }
        crate::zend_type_core::ParseArgWrapperDecision::ReportExpected => {
            zend_argument_type_error(
                arg_num,
                crate::zend_type_core::parse_arg_must_be_format().as_ptr()
                    as *const ::core::ffi::c_char,
                expected_type,
                zend_zval_value_name(arg),
            );
            FAILURE
        }
        crate::zend_type_core::ParseArgWrapperDecision::FailureFreeError => {
            _efree(error as *mut ::core::ffi::c_void);
            FAILURE
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_parse_parameter(
    mut flags: ::core::ffi::c_int,
    mut arg_num: uint32_t,
    mut arg: *mut zval,
    mut spec: *const ::core::ffi::c_char,
    mut args: ...
) -> zend_result {
    let mut va: VaListImpl;
    let mut ret: zend_result = SUCCESS;
    va = VaListImpl::from_va_list(args.clone());
    ret = zend_parse_arg(arg_num, arg, &raw mut va, &raw mut spec, flags);
    return ret;
}
unsafe extern "C" fn zend_parse_parameters_debug_error(mut msg: *const ::core::ffi::c_char) {
    let mut active_function: *mut zend_function = (*executor_globals.current_execute_data).func;
    let mut class_name: *const ::core::ffi::c_char = if crate::zend_type_core::ptr_is_present((*active_function).common.scope.is_null()) {
        &raw mut (*(*(*active_function).common.scope).name).val as *mut ::core::ffi::c_char
            as *const ::core::ffi::c_char
    } else {
        b"\0" as *const u8 as *const ::core::ffi::c_char
    };
    zend_error_noreturn(
        E_CORE_ERROR,
        crate::zend_type_core::parse_debug_error_format().as_ptr() as *const ::core::ffi::c_char,
        class_name,
        crate::zend_type_core::parse_debug_separator(
            crate::zend_type_core::value_is_nonzero(*class_name.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int),
        )
        .as_ptr() as *const ::core::ffi::c_char,
        &raw mut (*(*active_function).common.function_name).val as *mut ::core::ffi::c_char,
        msg,
    );
}
unsafe extern "C" fn zend_parse_va_args(
    mut num_args: uint32_t,
    mut type_spec: *const ::core::ffi::c_char,
    mut va: *mut VaListImpl,
    mut flags: ::core::ffi::c_int,
) -> zend_result {
    let mut spec_walk: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut c: ::core::ffi::c_char = 0;
    let mut i: uint32_t = 0;
    let mut min_num_args: uint32_t = 0 as uint32_t;
    let mut max_num_args: uint32_t = 0 as uint32_t;
    let mut post_varargs: uint32_t = 0 as uint32_t;
    let mut arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut have_varargs: bool = 0 as ::core::ffi::c_int != 0;
    let mut have_optional_args: bool = 0 as ::core::ffi::c_int != 0;
    let mut varargs: *mut *mut zval = ::core::ptr::null_mut::<*mut zval>();
    let mut n_varargs: *mut uint32_t = ::core::ptr::null_mut::<uint32_t>();
    spec_walk = type_spec;
    while *spec_walk != 0 {
        c = *spec_walk;
        match crate::zend_type_core::parse_spec_scan_decision(c as ::core::ffi::c_int) {
            crate::zend_type_core::SpecScanDecision::Arg => {
                max_num_args = max_num_args.wrapping_add(1);
            }
            crate::zend_type_core::SpecScanDecision::Optional => {
                min_num_args = max_num_args;
                have_optional_args = 1 as ::core::ffi::c_int != 0;
            }
            crate::zend_type_core::SpecScanDecision::Modifier => {}
            crate::zend_type_core::SpecScanDecision::Varargs
            | crate::zend_type_core::SpecScanDecision::VarargsPlus => {
                if crate::zend_type_core::parse_varargs_duplicate(have_varargs) {
                    zend_parse_parameters_debug_error(
                        crate::zend_type_core::parse_debug_only_one_varargs().as_ptr()
                            as *const ::core::ffi::c_char,
                    );
                    return FAILURE;
                }
                have_varargs = 1 as ::core::ffi::c_int != 0;
                if crate::zend_type_core::parse_varargs_plus_counts(c as ::core::ffi::c_int) {
                    max_num_args = max_num_args.wrapping_add(1);
                }
                post_varargs = max_num_args;
                if crate::zend_type_core::flags_any_set((*executor_globals.current_execute_data).This.u1.type_info, ZEND_CALL_HAS_EXTRA_NAMED_PARAMS as uint32_t)
                {
                    zend_unexpected_extra_named_error();
                    return FAILURE;
                }
            }
            crate::zend_type_core::SpecScanDecision::Bad => {
                zend_parse_parameters_debug_error(
                    crate::zend_type_core::parse_debug_bad_specifier().as_ptr()
                        as *const ::core::ffi::c_char,
                );
                return FAILURE;
            }
        }
        spec_walk = spec_walk.offset(1);
    }
    (min_num_args, max_num_args, post_varargs) =
        crate::zend_type_core::parse_spec_counts_finalize(
            have_optional_args,
            have_varargs,
            min_num_args,
            max_num_args,
            post_varargs,
        );
    if crate::zend_type_core::parse_arg_count_decision(num_args, min_num_args, max_num_args)
        != crate::zend_type_core::ArgCountDecision::Ok
    {
        if crate::zend_type_core::parse_count_error_report(crate::zend_type_core::flags_any_set(flags, ZEND_PARSE_PARAMS_QUIET)) {
            let mut func_name: *mut zend_string = get_active_function_or_method_name();
            zend_argument_count_error(
                b"%s() expects %s %d argument%s, %d given\0" as *const u8
                    as *const ::core::ffi::c_char,
                &raw mut (*func_name).val as *mut ::core::ffi::c_char,
                crate::zend_type_core::parse_arg_count_error_parts(
                    num_args,
                    min_num_args,
                    max_num_args,
                )
                .0
                .as_ptr() as *const ::core::ffi::c_char,
                crate::zend_type_core::parse_arg_count_error_parts(
                    num_args,
                    min_num_args,
                    max_num_args,
                )
                .1,
                crate::zend_type_core::parse_arg_count_error_parts(
                    num_args,
                    min_num_args,
                    max_num_args,
                )
                .2
                .as_ptr() as *const ::core::ffi::c_char,
                num_args,
            );
            zend_string_release(func_name as *mut zend_string);
        }
        return FAILURE;
    }
    if crate::zend_type_core::parse_frame_args_exceeded(
        num_args,
        (*executor_globals.current_execute_data).This.u2.num_args,
    ) {
        zend_parse_parameters_debug_error(
            crate::zend_type_core::parse_debug_could_not_obtain().as_ptr() as *const ::core::ffi::c_char,
        );
        return FAILURE;
    }
    i = 0 as uint32_t;
    loop {
        let fresh9 = num_args;
        num_args = num_args.wrapping_sub(1);
        if !(crate::zend_type_core::value_is_positive(fresh9)) {
            break;
        }
        if crate::zend_type_core::parse_loop_is_optional(*type_spec as ::core::ffi::c_int) {
            type_spec = type_spec.offset(1);
        }
        if crate::zend_type_core::parse_loop_is_varargs(*type_spec as ::core::ffi::c_int) {
            let mut num_varargs: uint32_t =
                crate::zend_type_core::parse_varargs_count(num_args, post_varargs);
            varargs = (*va).arg::<*mut *mut zval>();
            n_varargs = (*va).arg::<*mut uint32_t>();
            type_spec = type_spec.offset(1);
            if crate::zend_type_core::parse_varargs_fill(num_varargs) {
                *n_varargs = num_varargs;
                *varargs = (executor_globals.current_execute_data as *mut zval).offset(
                    (ZEND_CALL_FRAME_SLOT
                        + (i.wrapping_add(1 as uint32_t) as ::core::ffi::c_int
                            - 1 as ::core::ffi::c_int)) as isize,
                );
                num_args = crate::zend_type_core::parse_varargs_num_args(num_args, num_varargs);
                i = i.wrapping_add(num_varargs);
                continue;
            } else {
                *varargs = ::core::ptr::null_mut::<zval>();
                *n_varargs = 0 as uint32_t;
            }
        }
        arg = (executor_globals.current_execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT
                + (i.wrapping_add(1 as uint32_t) as ::core::ffi::c_int - 1 as ::core::ffi::c_int))
                as isize,
        );
        if zend_parse_arg(
            i.wrapping_add(1 as uint32_t),
            arg,
            va,
            &raw mut type_spec,
            flags,
        ) as ::core::ffi::c_int
            == FAILURE as ::core::ffi::c_int
        {
            if crate::zend_type_core::parse_failure_clears_varargs(crate::zend_type_core::ptr_is_present(varargs.is_null()), crate::zend_type_core::ptr_is_present(varargs.is_null()) && crate::zend_type_core::ptr_is_present((*varargs).is_null())) {
                *varargs = ::core::ptr::null_mut::<zval>();
            }
            return FAILURE;
        }
        i = i.wrapping_add(1);
    }
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn zend_parse_parameters_ex(
    mut flags: ::core::ffi::c_int,
    mut num_args: uint32_t,
    mut type_spec: *const ::core::ffi::c_char,
    mut args: ...
) -> zend_result {
    let mut va: VaListImpl;
    let mut retval: zend_result = SUCCESS;
    va = VaListImpl::from_va_list(args.clone());
    retval = zend_parse_va_args(num_args, type_spec, &raw mut va, flags);
    return retval;
}
#[no_mangle]
pub unsafe extern "C" fn zend_parse_parameters(
    mut num_args: uint32_t,
    mut type_spec: *const ::core::ffi::c_char,
    mut args: ...
) -> zend_result {
    let mut va: VaListImpl;
    let mut retval: zend_result = SUCCESS;
    let mut flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    va = VaListImpl::from_va_list(args.clone());
    retval = zend_parse_va_args(num_args, type_spec, &raw mut va, flags);
    return retval;
}
#[no_mangle]
pub unsafe extern "C" fn zend_parse_method_parameters(
    mut num_args: uint32_t,
    mut this_ptr: *mut zval,
    mut type_spec: *const ::core::ffi::c_char,
    mut args: ...
) -> zend_result {
    let mut va: VaListImpl;
    let mut retval: zend_result = SUCCESS;
    let mut flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut p: *const ::core::ffi::c_char = type_spec;
    let mut object: *mut *mut zval = ::core::ptr::null_mut::<*mut zval>();
    let mut ce: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
    let mut is_method: bool = !(*(*executor_globals.current_execute_data).func)
        .common
        .scope
        .is_null();
    if crate::zend_type_core::parse_method_params_decision(
        is_method,
        crate::zend_type_core::ptr_is_absent(this_ptr.is_null()),
        if crate::zend_type_core::ptr_is_absent(this_ptr.is_null()) { 0 } else { zval_get_type(this_ptr) as ::core::ffi::c_int },
    ) == crate::zend_type_core::MethodParamsDecision::Plain
    {
        va = VaListImpl::from_va_list(args.clone());
        retval = zend_parse_va_args(num_args, type_spec, &raw mut va, flags);
    } else {
        p = p.offset(1);
        va = VaListImpl::from_va_list(args.clone());
        object = va.arg::<*mut *mut zval>();
        ce = va.arg::<*mut zend_class_entry>();
        *object = this_ptr;
        if crate::zend_type_core::parse_method_ce_error(
            crate::zend_type_core::ptr_is_absent(ce.is_null()),
            crate::zend_type_core::ptr_is_absent(ce.is_null()) || instanceof_function((*(*this_ptr).value.obj).ce, ce),
        ) {
            zend_error_noreturn(
                E_CORE_ERROR,
                crate::zend_type_core::parse_method_derived_format().as_ptr()
                    as *const ::core::ffi::c_char,
                &raw mut (*(*(*(*this_ptr).value.obj).ce).name).val as *mut ::core::ffi::c_char,
                get_active_function_name(),
                &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
                get_active_function_name(),
            );
        }
        retval = zend_parse_va_args(num_args, p, &raw mut va, flags);
    }
    return retval;
}
#[no_mangle]
pub unsafe extern "C" fn zend_parse_method_parameters_ex(
    mut flags: ::core::ffi::c_int,
    mut num_args: uint32_t,
    mut this_ptr: *mut zval,
    mut type_spec: *const ::core::ffi::c_char,
    mut args: ...
) -> zend_result {
    let mut va: VaListImpl;
    let mut retval: zend_result = SUCCESS;
    let mut p: *const ::core::ffi::c_char = type_spec;
    let mut object: *mut *mut zval = ::core::ptr::null_mut::<*mut zval>();
    let mut ce: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
    if crate::zend_type_core::parse_method_params_ex_decision(crate::zend_type_core::ptr_is_absent(this_ptr.is_null()))
        == crate::zend_type_core::MethodParamsDecision::Plain
    {
        va = VaListImpl::from_va_list(args.clone());
        retval = zend_parse_va_args(num_args, type_spec, &raw mut va, flags);
    } else {
        p = p.offset(1);
        va = VaListImpl::from_va_list(args.clone());
        object = va.arg::<*mut *mut zval>();
        ce = va.arg::<*mut zend_class_entry>();
        *object = this_ptr;
        if crate::zend_type_core::parse_method_ce_error(
            crate::zend_type_core::ptr_is_absent(ce.is_null()),
            crate::zend_type_core::ptr_is_absent(ce.is_null()) || instanceof_function((*(*this_ptr).value.obj).ce, ce),
        ) {
            if crate::zend_type_core::parse_method_ex_error_report(crate::zend_type_core::flags_any_set(flags, ZEND_PARSE_PARAMS_QUIET)) {
                zend_error_noreturn(
                    E_CORE_ERROR,
                    crate::zend_type_core::parse_method_derived_format().as_ptr()
                        as *const ::core::ffi::c_char,
                    &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
                    get_active_function_name(),
                    &raw mut (*(*(*(*this_ptr).value.obj).ce).name).val as *mut ::core::ffi::c_char,
                    get_active_function_name(),
                );
            }
            return FAILURE;
        }
        retval = zend_parse_va_args(num_args, p, &raw mut va, flags);
    }
    return retval;
}
#[no_mangle]
pub unsafe extern "C" fn zend_merge_properties(mut obj: *mut zval, mut properties: *mut HashTable) {
    let mut zobj: *mut zend_object = (*obj).value.obj as *mut zend_object;
    let mut write_property: zend_object_write_property_t = (*(*zobj).handlers).write_property;
    let mut key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut value: *mut zval = ::core::ptr::null_mut::<zval>();
    if crate::zend_type_core::flags_any_set((*properties).u.flags, HASH_FLAG_PACKED as uint32_t) {
        return;
    }
    let mut old_scope: *const zend_class_entry = executor_globals.fake_scope;
    executor_globals.fake_scope = (*(*obj).value.obj).ce;
    let mut __ht: *const HashTable = properties;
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
        if 0 as ::core::ffi::c_int != 0 && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT {
            _z = (*_z).value.zv as *mut zval;
        }
        if !((crate::zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0)
        {
            key = (*_p).key as *mut zend_string;
            value = _z;
            if crate::zend_type_core::ptr_is_present(key.is_null()) {
                write_property.expect("non-null function pointer")(
                    zobj,
                    key,
                    value as *mut zval,
                    ::core::ptr::null_mut::<*mut ::core::ffi::c_void>(),
                );
            }
        }
        _p = _p.offset(1);
    }
    executor_globals.fake_scope = old_scope;
}
unsafe extern "C" fn zend_allocate_mutable_data(
    mut class_type: *mut zend_class_entry,
) -> *mut zend_class_mutable_data {
    let mut mutable_data: *mut zend_class_mutable_data =
        ::core::ptr::null_mut::<zend_class_mutable_data>();
    mutable_data = zend_arena_alloc(
        &raw mut compiler_globals.arena,
        ::core::mem::size_of::<zend_class_mutable_data>() as size_t,
    ) as *mut zend_class_mutable_data;
    memset(
        mutable_data as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<zend_class_mutable_data>() as size_t,
    );
    (*mutable_data).ce_flags = (*class_type).ce_flags;
    let mut __p: *mut *mut ::core::ffi::c_void = (compiler_globals.map_ptr_base
        as *mut ::core::ffi::c_char)
        .offset((*class_type).mutable_data__ptr as intptr_t as isize)
        as *mut *mut ::core::ffi::c_void;
    *__p = mutable_data as *mut ::core::ffi::c_void;
    return mutable_data;
}
#[no_mangle]
pub unsafe extern "C" fn zend_separate_class_constants_table(
    mut class_type: *mut zend_class_entry,
) -> *mut HashTable {
    let mut mutable_data: *mut zend_class_mutable_data =
        ::core::ptr::null_mut::<zend_class_mutable_data>();
    let mut constants_table: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut new_c: *mut zend_class_constant = ::core::ptr::null_mut::<zend_class_constant>();
    let mut c: *mut zend_class_constant = ::core::ptr::null_mut::<zend_class_constant>();
    constants_table = zend_arena_alloc(
        &raw mut compiler_globals.arena,
        ::core::mem::size_of::<HashTable>() as size_t,
    ) as *mut HashTable;
    _zend_hash_init(
        constants_table,
        zend_hash_num_elements(&raw mut (*class_type).constants_table),
        None,
        0 as ::core::ffi::c_int != 0,
    );
    zend_hash_extend(
        constants_table,
        zend_hash_num_elements(&raw mut (*class_type).constants_table),
        0 as ::core::ffi::c_int != 0,
    );
    let mut __ht: *const HashTable = &raw mut (*class_type).constants_table;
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
        if 0 as ::core::ffi::c_int != 0 && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT {
            _z = (*_z).value.zv as *mut zval;
        }
        if !((crate::zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0)
        {
            key = (*_p).key as *mut zend_string;
            c = (*_z).value.ptr as *mut zend_class_constant;
            if (*c).ce == class_type {
                if zval_get_type(&raw mut (*c).value) as ::core::ffi::c_int == IS_CONSTANT_AST
                    || crate::zend_type_core::flags_any_set((*c).value.u2.constant_flags, ZEND_ACC_DEPRECATED as uint32_t)
                {
                    new_c = zend_arena_alloc(
                        &raw mut compiler_globals.arena,
                        ::core::mem::size_of::<zend_class_constant>() as size_t,
                    ) as *mut zend_class_constant;
                    memcpy(
                        new_c as *mut ::core::ffi::c_void,
                        c as *const ::core::ffi::c_void,
                        ::core::mem::size_of::<zend_class_constant>() as size_t,
                    );
                    c = new_c;
                }
                let mut _pz: *mut zval = &raw mut (*c).value;
                if crate::zend_type_core::value_is_nonzero((*_pz).u1.v.type_flags as ::core::ffi::c_int) {
                    zval_addref_p(_pz as *mut zval);
                }
            } else if zval_get_type(&raw mut (*c).value) as ::core::ffi::c_int == IS_CONSTANT_AST {
                c = zend_hash_find_ptr(zend_class_constants_table((*c).ce), key as *mut zend_string)
                    as *mut zend_class_constant;
            }
            _zend_hash_append_ptr(
                constants_table,
                key as *mut zend_string,
                c as *mut ::core::ffi::c_void,
            );
        }
        _p = _p.offset(1);
    }
    mutable_data = *((compiler_globals.map_ptr_base as *mut ::core::ffi::c_char)
        .offset((*class_type).mutable_data__ptr as intptr_t as isize)
        as *mut *mut ::core::ffi::c_void) as *mut zend_class_mutable_data;
    if crate::zend_type_core::ptr_is_absent(mutable_data.is_null()) {
        mutable_data = zend_allocate_mutable_data(class_type);
    }
    (*mutable_data).constants_table = constants_table;
    return constants_table;
}
unsafe extern "C" fn update_property(
    mut val: *mut zval,
    mut prop_info: *mut zend_property_info,
) -> zend_result {
    if (*prop_info).type_0.type_mask & _ZEND_TYPE_MASK as uint32_t != 0 as uint32_t {
        let mut tmp: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        let mut _z1: *mut zval = &raw mut tmp;
        let mut _z2: *const zval = val;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
        if crate::zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
            zend_gc_addref(&raw mut (*_gc).gc);
        }
        if (zval_update_constant_ex(&raw mut tmp, (*prop_info).ce) as ::core::ffi::c_int
            != SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
            as ::core::ffi::c_long
            != 0
        {
            zval_ptr_dtor(&raw mut tmp);
            return FAILURE;
        }
        if !zend_verify_property_type(prop_info, &raw mut tmp, 1 as ::core::ffi::c_int != 0)
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            zval_ptr_dtor(&raw mut tmp);
            return FAILURE;
        }
        zval_ptr_dtor(val as *mut zval);
        let mut _z1_0: *mut zval = val;
        let mut _z2_0: *const zval = &raw mut tmp;
        let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
        let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
        (*_z1_0).value.counted = _gc_0;
        (*_z1_0).u1.type_info = _t_0;
        return SUCCESS;
    }
    return zval_update_constant_ex(val, (*prop_info).ce);
}
#[no_mangle]
pub unsafe extern "C" fn zend_update_class_constant(
    mut c: *mut zend_class_constant,
    mut name: *const zend_string,
    mut scope: *mut zend_class_entry,
) -> zend_result {
    if (!((*c).type_0.type_mask
        & ((1 as uint32_t) << 25 as ::core::ffi::c_int).wrapping_sub(1 as uint32_t)
        != 0 as uint32_t)
        || (*c).type_0.type_mask
            & ((1 as uint32_t) << 18 as ::core::ffi::c_int).wrapping_sub(1 as uint32_t)
            == ((1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int) as uint32_t)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        return zval_update_constant_ex(&raw mut (*c).value, scope);
    }
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut _z1: *mut zval = &raw mut tmp;
    let mut _z2: *const zval = &raw mut (*c).value;
    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
    let mut _t: uint32_t = (*_z2).u1.type_info;
    (*_z1).value.counted = _gc;
    (*_z1).u1.type_info = _t;
    if crate::zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
        zend_gc_addref(&raw mut (*_gc).gc);
    }
    let mut result: zend_result = zval_update_constant_ex(&raw mut tmp, scope);
    if result as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int {
        zval_ptr_dtor(&raw mut tmp);
        return FAILURE;
    }
    if !zend_verify_class_constant_type(c, name, &raw mut tmp) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        zval_ptr_dtor(&raw mut tmp);
        return FAILURE;
    }
    zval_ptr_dtor(&raw mut (*c).value);
    let mut _z1_0: *mut zval = &raw mut (*c).value;
    let mut _z2_0: *const zval = &raw mut tmp;
    let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
    let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
    (*_z1_0).value.counted = _gc_0;
    (*_z1_0).u1.type_info = _t_0;
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn zend_update_class_constants(
    mut class_type: *mut zend_class_entry,
) -> zend_result {
    let mut mutable_data: *mut zend_class_mutable_data =
        ::core::ptr::null_mut::<zend_class_mutable_data>();
    let mut default_properties_table: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut static_members_table: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut c: *mut zend_class_constant = ::core::ptr::null_mut::<zend_class_constant>();
    let mut val: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut ce_flags: uint32_t = 0;
    ce_flags = (*class_type).ce_flags;
    if crate::zend_type_core::flags_any_set(ce_flags, ZEND_ACC_CONSTANTS_UPDATED as uint32_t) {
        return SUCCESS;
    }
    let mut uses_mutable_data: bool = crate::zend_type_core::ptr_is_present((*class_type).mutable_data__ptr.is_null());
    if uses_mutable_data {
        mutable_data = *((compiler_globals.map_ptr_base as *mut ::core::ffi::c_char)
            .offset((*class_type).mutable_data__ptr as intptr_t as isize)
            as *mut *mut ::core::ffi::c_void)
            as *mut zend_class_mutable_data;
        if crate::zend_type_core::ptr_is_present(mutable_data.is_null()) {
            ce_flags = (*mutable_data).ce_flags;
            if crate::zend_type_core::flags_any_set(ce_flags, ZEND_ACC_CONSTANTS_UPDATED as uint32_t) {
                return SUCCESS;
            }
        } else {
            mutable_data = zend_allocate_mutable_data(class_type);
        }
    }
    if crate::zend_type_core::ptr_is_present((*class_type).c2rust_unnamed.parent.is_null()) {
        if (zend_update_class_constants(
            (*class_type).c2rust_unnamed.parent as *mut zend_class_entry,
        ) as ::core::ffi::c_int
            != SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
            as ::core::ffi::c_long
            != 0
        {
            return FAILURE;
        }
    }
    if crate::zend_type_core::flags_any_set(ce_flags, ZEND_ACC_HAS_AST_CONSTANTS as uint32_t) {
        let mut constants_table: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
        if uses_mutable_data {
            constants_table = (*mutable_data).constants_table;
            if crate::zend_type_core::ptr_is_absent(constants_table.is_null()) {
                constants_table = zend_separate_class_constants_table(class_type);
            }
        } else {
            constants_table = &raw mut (*class_type).constants_table;
        }
        let mut name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        let mut __ht: *const HashTable = constants_table;
        let mut _p: *mut Bucket = (*__ht)
            .c2rust_unnamed
            .arData
            .offset(0 as ::core::ffi::c_int as isize);
        let mut _end: *const Bucket = (*__ht)
            .c2rust_unnamed
            .arData
            .offset((*__ht).nNumUsed as isize);
        let mut current_block_40: u64;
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
                name = (*_p).key as *mut zend_string;
                val = _z;
                c = (*val).value.ptr as *mut zend_class_constant;
                if zval_get_type(&raw mut (*c).value) as ::core::ffi::c_int == IS_CONSTANT_AST {
                    if (*c).ce != class_type {
                        c = zend_hash_find_ptr(
                            zend_class_constants_table((*c).ce),
                            name as *mut zend_string,
                        ) as *mut zend_class_constant;
                        (*val).value.ptr = c as *mut ::core::ffi::c_void;
                        if zval_get_type(&raw mut (*c).value) as ::core::ffi::c_int
                            != IS_CONSTANT_AST
                        {
                            current_block_40 = 1608152415753874203;
                        } else {
                            current_block_40 = 980989089337379490;
                        }
                    } else {
                        current_block_40 = 980989089337379490;
                    }
                    match current_block_40 {
                        1608152415753874203 => {}
                        _ => {
                            val = &raw mut (*c).value;
                            if (zend_update_class_constant(c, name, (*c).ce) as ::core::ffi::c_int
                                != SUCCESS as ::core::ffi::c_int)
                                as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                return FAILURE;
                            }
                        }
                    }
                }
            }
            _p = _p.offset(1);
        }
    }
    if crate::zend_type_core::value_is_nonzero((*class_type).default_static_members_count) {
        static_members_table = (if (*class_type).static_members_table__ptr as uintptr_t
            & 1 as ::core::ffi::c_long as uintptr_t
            != 0
        {
            *((compiler_globals.map_ptr_base as *mut ::core::ffi::c_char)
                .offset((*class_type).static_members_table__ptr as intptr_t as isize)
                as *mut *mut ::core::ffi::c_void)
        } else {
            (*class_type).static_members_table__ptr as *mut ::core::ffi::c_void
        }) as *mut zval;
        if crate::zend_type_core::ptr_is_absent(static_members_table.is_null()) {
            zend_class_init_statics(class_type);
            static_members_table = (if (*class_type).static_members_table__ptr as uintptr_t
                & 1 as ::core::ffi::c_long as uintptr_t
                != 0
            {
                *((compiler_globals.map_ptr_base as *mut ::core::ffi::c_char)
                    .offset((*class_type).static_members_table__ptr as intptr_t as isize)
                    as *mut *mut ::core::ffi::c_void)
            } else {
                (*class_type).static_members_table__ptr as *mut ::core::ffi::c_void
            }) as *mut zval;
        }
    }
    default_properties_table = (*class_type).default_properties_table as *mut zval;
    if crate::zend_type_core::value_is_nonzero(uses_mutable_data as ::core::ffi::c_int)
        && crate::zend_type_core::flags_any_set(ce_flags, ZEND_ACC_HAS_AST_PROPERTIES as uint32_t)
    {
        let mut src: *mut zval = ::core::ptr::null_mut::<zval>();
        let mut dst: *mut zval = ::core::ptr::null_mut::<zval>();
        let mut end: *mut zval = ::core::ptr::null_mut::<zval>();
        default_properties_table = (*mutable_data).default_properties_table as *mut zval;
        if crate::zend_type_core::ptr_is_absent(default_properties_table.is_null()) {
            default_properties_table = zend_arena_alloc(
                &raw mut compiler_globals.arena,
                (::core::mem::size_of::<zval>() as size_t)
                    .wrapping_mul((*class_type).default_properties_count as size_t),
            ) as *mut zval;
            src = (*class_type).default_properties_table as *mut zval;
            dst = default_properties_table;
            end = dst.offset((*class_type).default_properties_count as isize);
            loop {
                let mut _z1: *mut zval = dst;
                let mut _z2: *const zval = src;
                let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
                let mut _t: uint32_t = (*_z2).u1.type_info;
                (*_z1).value.counted = _gc;
                (*_z1).u1.type_info = _t;
                if crate::zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
                    zend_gc_addref(&raw mut (*_gc).gc);
                }
                (*dst).u2.extra = (*src).u2.extra;
                src = src.offset(1);
                dst = dst.offset(1);
                if !(dst != end) {
                    break;
                }
            }
            (*mutable_data).default_properties_table = default_properties_table as *mut zval;
        }
    }
    if ce_flags & (ZEND_ACC_HAS_AST_PROPERTIES | ZEND_ACC_HAS_AST_STATICS) as uint32_t != 0 {
        let mut prop_info: *mut zend_property_info = ::core::ptr::null_mut::<zend_property_info>();
        let mut i: uint32_t = 0 as uint32_t;
        while i < (*class_type).default_properties_count as uint32_t {
            prop_info =
                *(*class_type).properties_info_table.offset(i as isize) as *mut zend_property_info;
            if crate::zend_type_core::ptr_is_present(prop_info.is_null()) {
                val = default_properties_table.offset(
                    ((*prop_info).offset.wrapping_sub((40 as usize).wrapping_add(
                        (::core::mem::size_of::<zval>() as usize).wrapping_mul(0 as usize),
                    ) as uint32_t) as usize)
                        .wrapping_div(::core::mem::size_of::<zval>() as usize)
                        as isize,
                ) as *mut zval;
                if zval_get_type(val) as ::core::ffi::c_int == IS_CONSTANT_AST
                    && (update_property(val, prop_info) as ::core::ffi::c_int
                        != SUCCESS as ::core::ffi::c_int)
                        as ::core::ffi::c_int as ::core::ffi::c_long
                        != 0
                {
                    return FAILURE;
                }
            }
            i = i.wrapping_add(1);
        }
        if crate::zend_type_core::value_is_nonzero((*class_type).default_static_members_count) {
            let mut __ht_0: *const HashTable = &raw mut (*class_type).properties_info;
            let mut _p_0: *mut Bucket = (*__ht_0)
                .c2rust_unnamed
                .arData
                .offset(0 as ::core::ffi::c_int as isize);
            let mut _end_0: *const Bucket = (*__ht_0)
                .c2rust_unnamed
                .arData
                .offset((*__ht_0).nNumUsed as isize);
            while _p_0 != _end_0 as *mut Bucket {
                let mut _z_0: *mut zval = &raw mut (*_p_0).val;
                if 0 as ::core::ffi::c_int != 0
                    && zval_get_type(_z_0) as ::core::ffi::c_int == IS_INDIRECT
                {
                    _z_0 = (*_z_0).value.zv as *mut zval;
                }
                if !((crate::zend_type_core::value_is_zero(zval_get_type(_z_0) as ::core::ffi::c_int))
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0)
                {
                    prop_info = (*_z_0).value.ptr as *mut zend_property_info;
                    if crate::zend_type_core::flags_any_set((*prop_info).flags, ZEND_ACC_STATIC as uint32_t) {
                        val = static_members_table.offset((*prop_info).offset as isize);
                        if zval_get_type(val) as ::core::ffi::c_int == IS_CONSTANT_AST
                            && (update_property(val, prop_info) as ::core::ffi::c_int
                                != SUCCESS as ::core::ffi::c_int)
                                as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                        {
                            return FAILURE;
                        }
                    }
                }
                _p_0 = _p_0.offset(1);
            }
        }
    }
    if (*class_type).type_0 as ::core::ffi::c_int == ZEND_USER_CLASS
        && crate::zend_type_core::flags_any_set((*class_type).ce_flags, ZEND_ACC_ENUM as uint32_t)
        && (*class_type).enum_backing_type != IS_UNDEF as uint32_t
    {
        if zend_enum_build_backed_enum_table(class_type) as ::core::ffi::c_int
            == FAILURE as ::core::ffi::c_int
        {
            return FAILURE;
        }
    }
    ce_flags |= ZEND_ACC_CONSTANTS_UPDATED as uint32_t;
    ce_flags &= !ZEND_ACC_HAS_AST_CONSTANTS as uint32_t;
    ce_flags &= !ZEND_ACC_HAS_AST_PROPERTIES as uint32_t;
    ce_flags &= !ZEND_ACC_HAS_AST_STATICS as uint32_t;
    if uses_mutable_data {
        (*mutable_data).ce_flags = ce_flags;
    } else {
        (*class_type).ce_flags = ce_flags;
    }
    return SUCCESS;
}
#[inline(always)]
unsafe extern "C" fn _object_properties_init(
    mut object: *mut zend_object,
    mut class_type: *mut zend_class_entry,
) {
    if crate::zend_type_core::value_is_nonzero((*class_type).default_properties_count) {
        let mut src: *mut zval = zend_class_default_properties_table(class_type);
        let mut dst: *mut zval = &raw mut (*object).properties_table as *mut zval;
        let mut end: *mut zval = src.offset((*class_type).default_properties_count as isize);
        if (crate::zend_type_core::value_is_one((*class_type).type_0 as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            loop {
                *dst = *src;
                src = src.offset(1);
                dst = dst.offset(1);
                if !(src != end) {
                    break;
                }
            }
        } else {
            loop {
                let mut _z1: *mut zval = dst;
                let mut _z2: *const zval = src;
                let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
                let mut _t: uint32_t = (*_z2).u1.type_info;
                (*_z1).value.counted = _gc;
                (*_z1).u1.type_info = _t;
                if crate::zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
                    zend_gc_addref(&raw mut (*_gc).gc);
                }
                (*dst).u2.extra = (*src).u2.extra;
                src = src.offset(1);
                dst = dst.offset(1);
                if !(src != end) {
                    break;
                }
            }
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn object_properties_init(
    mut object: *mut zend_object,
    mut class_type: *mut zend_class_entry,
) {
    (*object).properties = ::core::ptr::null_mut::<HashTable>();
    _object_properties_init(object, class_type);
}
#[no_mangle]
pub unsafe extern "C" fn object_properties_init_ex(
    mut object: *mut zend_object,
    mut properties: *mut HashTable,
) {
    (*object).properties = properties;
    if (*(*object).ce).default_properties_count != 0 {
        let mut prop: *mut zval = ::core::ptr::null_mut::<zval>();
        let mut key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        let mut property_info: *mut zend_property_info =
            ::core::ptr::null_mut::<zend_property_info>();
        let mut __ht: *const HashTable = properties;
        let mut _p: *mut Bucket = (*__ht)
            .c2rust_unnamed
            .arData
            .offset(0 as ::core::ffi::c_int as isize);
        let mut _end: *const Bucket = (*__ht)
            .c2rust_unnamed
            .arData
            .offset((*__ht).nNumUsed as isize);
        let mut current_block_31: u64;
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
                key = (*_p).key as *mut zend_string;
                prop = _z;
                property_info = zend_get_property_info((*object).ce, key, 1 as ::core::ffi::c_int)
                    as *mut zend_property_info;
                if property_info != ZEND_WRONG_PROPERTY_INFO
                    && crate::zend_type_core::ptr_is_present(property_info.is_null())
                    && crate::zend_type_core::flags_are_clear((*property_info).flags, ZEND_ACC_STATIC as uint32_t)
                {
                    let mut slot: *mut zval = (object as *mut ::core::ffi::c_char)
                        .offset((*property_info).offset as isize)
                        as *mut zval;
                    if (*property_info).type_0.type_mask & _ZEND_TYPE_MASK as uint32_t
                        != 0 as uint32_t
                    {
                        let mut tmp: zval = _zval_struct {
                            value: _zend_value { lval: 0 },
                            u1: C2RustUnnamed_0 { type_info: 0 },
                            u2: C2RustUnnamed { next: 0 },
                        };
                        let mut _z1: *mut zval = &raw mut tmp;
                        let mut _z2: *const zval = prop;
                        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
                        let mut _t: uint32_t = (*_z2).u1.type_info;
                        (*_z1).value.counted = _gc;
                        (*_z1).u1.type_info = _t;
                        if !zend_verify_property_type(
                            property_info,
                            &raw mut tmp,
                            0 as ::core::ffi::c_int != 0,
                        ) as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                        {
                            current_block_31 = 15427931788582360902;
                        } else {
                            let mut _z1_0: *mut zval = slot;
                            let mut _z2_0: *const zval = &raw mut tmp;
                            let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
                            let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
                            (*_z1_0).value.counted = _gc_0;
                            (*_z1_0).u1.type_info = _t_0;
                            current_block_31 = 4090602189656566074;
                        }
                    } else {
                        let mut _z1_1: *mut zval = slot;
                        let mut _z2_1: *const zval = prop;
                        let mut _gc_1: *mut zend_refcounted = (*_z2_1).value.counted;
                        let mut _t_1: uint32_t = (*_z2_1).u1.type_info;
                        (*_z1_1).value.counted = _gc_1;
                        (*_z1_1).u1.type_info = _t_1;
                        current_block_31 = 4090602189656566074;
                    }
                    match current_block_31 {
                        15427931788582360902 => {}
                        _ => {
                            (*prop).value.zv = slot as *mut zval;
                            (*prop).u1.type_info = IS_INDIRECT as uint32_t;
                        }
                    }
                }
            }
            _p = _p.offset(1);
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn object_properties_load(
    mut object: *mut zend_object,
    mut properties: *mut HashTable,
) {
    let mut prop: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut h: zend_long = 0;
    let mut property_info: *mut zend_property_info = ::core::ptr::null_mut::<zend_property_info>();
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
            h = __h as zend_long;
            key = __key;
            prop = _z;
            if crate::zend_type_core::ptr_is_present(key.is_null()) {
                if *(&raw mut (*key).val as *mut ::core::ffi::c_char)
                    .offset(0 as ::core::ffi::c_int as isize)
                    as ::core::ffi::c_int
                    == '\0' as i32
                {
                    let mut class_name: *const ::core::ffi::c_char =
                        ::core::ptr::null::<::core::ffi::c_char>();
                    let mut prop_name: *const ::core::ffi::c_char =
                        ::core::ptr::null::<::core::ffi::c_char>();
                    let mut prop_name_len: size_t = 0;
                    if zend_unmangle_property_name_ex(
                        key,
                        &raw mut class_name,
                        &raw mut prop_name,
                        &raw mut prop_name_len,
                    ) as ::core::ffi::c_int
                        == SUCCESS as ::core::ffi::c_int
                    {
                        let mut pname: *mut zend_string = zend_string_init(
                            prop_name,
                            prop_name_len,
                            0 as ::core::ffi::c_int != 0,
                        )
                            as *mut zend_string;
                        let mut prev_scope: *const zend_class_entry = executor_globals.fake_scope;
                        if crate::zend_type_core::ptr_is_present(class_name.is_null())
                            && *class_name.offset(0 as ::core::ffi::c_int as isize)
                                as ::core::ffi::c_int
                                != '*' as i32
                        {
                            let mut cname: *mut zend_string = zend_string_init(
                                class_name,
                                strlen(class_name),
                                0 as ::core::ffi::c_int != 0,
                            )
                                as *mut zend_string;
                            executor_globals.fake_scope = zend_lookup_class(cname);
                            zend_string_release_ex(
                                cname as *mut zend_string,
                                0 as ::core::ffi::c_int != 0,
                            );
                        }
                        property_info =
                            zend_get_property_info((*object).ce, pname, 1 as ::core::ffi::c_int)
                                as *mut zend_property_info;
                        zend_string_release_ex(
                            pname as *mut zend_string,
                            0 as ::core::ffi::c_int != 0,
                        );
                        executor_globals.fake_scope = prev_scope;
                    } else {
                        property_info = ZEND_WRONG_PROPERTY_INFO as *mut zend_property_info;
                    }
                } else {
                    property_info =
                        zend_get_property_info((*object).ce, key, 1 as ::core::ffi::c_int)
                            as *mut zend_property_info;
                }
                if property_info != ZEND_WRONG_PROPERTY_INFO
                    && crate::zend_type_core::ptr_is_present(property_info.is_null())
                    && crate::zend_type_core::flags_are_clear((*property_info).flags, ZEND_ACC_STATIC as uint32_t)
                {
                    let mut slot: *mut zval = (object as *mut ::core::ffi::c_char)
                        .offset((*property_info).offset as isize)
                        as *mut zval;
                    if ((*property_info).flags
                        & ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int) as uint32_t
                        != 0
                        && !(crate::zend_type_core::value_is_zero(zval_get_type(slot) as ::core::ffi::c_int)))
                        as ::core::ffi::c_int as ::core::ffi::c_long
                        != 0
                    {
                        if crate::zend_type_core::flags_any_set((*slot).u2.extra, IS_PROP_REINITABLE as uint32_t) {
                            (*slot).u2.extra &= !IS_PROP_REINITABLE as uint32_t;
                        } else {
                            zend_readonly_property_modification_error(property_info);
                            return;
                        }
                    }
                    zval_ptr_dtor(slot as *mut zval);
                    let mut _z1: *mut zval = slot;
                    let mut _z2: *const zval = prop;
                    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
                    let mut _t: uint32_t = (*_z2).u1.type_info;
                    (*_z1).value.counted = _gc;
                    (*_z1).u1.type_info = _t;
                    zval_add_ref(slot as *mut zval);
                    if crate::zend_type_core::ptr_is_present((*object).properties.is_null()) {
                        tmp.value.zv = slot as *mut zval;
                        tmp.u1.type_info = IS_INDIRECT as uint32_t;
                        zend_hash_update(
                            (*object).properties,
                            key as *mut zend_string,
                            &raw mut tmp,
                        );
                    }
                } else {
                    if ((*(*object).ce).ce_flags
                        & ((1 as ::core::ffi::c_int) << 13 as ::core::ffi::c_int) as uint32_t
                        != 0) as ::core::ffi::c_int as ::core::ffi::c_long
                        != 0
                    {
                        zend_throw_error(
                            ::core::ptr::null_mut::<zend_class_entry>(),
                            b"Cannot create dynamic property %s::$%s\0" as *const u8
                                as *const ::core::ffi::c_char,
                            &raw mut (*(*(*object).ce).name).val as *mut ::core::ffi::c_char,
                            if property_info != ZEND_WRONG_PROPERTY_INFO {
                                zend_get_unmangled_property_name(key)
                            } else {
                                b"\0" as *const u8 as *const ::core::ffi::c_char
                            },
                        );
                        return;
                    } else if crate::zend_type_core::flags_are_clear((*(*object).ce).ce_flags, ZEND_ACC_ALLOW_DYNAMIC_PROPERTIES as uint32_t)
                    {
                        zend_error(
                            E_DEPRECATED,
                            b"Creation of dynamic property %s::$%s is deprecated\0" as *const u8
                                as *const ::core::ffi::c_char,
                            &raw mut (*(*(*object).ce).name).val as *mut ::core::ffi::c_char,
                            if property_info != ZEND_WRONG_PROPERTY_INFO {
                                zend_get_unmangled_property_name(key)
                            } else {
                                b"\0" as *const u8 as *const ::core::ffi::c_char
                            },
                        );
                    }
                    prop = zend_hash_update(
                        zend_std_get_properties_ex(object),
                        key as *mut zend_string,
                        prop as *mut zval,
                    ) as *mut zval;
                    zval_add_ref(prop as *mut zval);
                }
            } else {
                if ((*(*object).ce).ce_flags
                    & ((1 as ::core::ffi::c_int) << 13 as ::core::ffi::c_int) as uint32_t
                    != 0) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    zend_throw_error(
                        ::core::ptr::null_mut::<zend_class_entry>(),
                        b"Cannot create dynamic property %s::$%ld\0" as *const u8
                            as *const ::core::ffi::c_char,
                        &raw mut (*(*(*object).ce).name).val as *mut ::core::ffi::c_char,
                        h,
                    );
                    return;
                } else if crate::zend_type_core::flags_are_clear((*(*object).ce).ce_flags, ZEND_ACC_ALLOW_DYNAMIC_PROPERTIES as uint32_t)
                {
                    zend_error(
                        E_DEPRECATED,
                        b"Creation of dynamic property %s::$%ld is deprecated\0" as *const u8
                            as *const ::core::ffi::c_char,
                        &raw mut (*(*(*object).ce).name).val as *mut ::core::ffi::c_char,
                        h,
                    );
                }
                let mut name: *mut zend_string = zend_long_to_str(h);
                prop = zend_hash_update(
                    zend_std_get_properties_ex(object),
                    name as *mut zend_string,
                    prop as *mut zval,
                ) as *mut zval;
                zend_string_release_ex(name as *mut zend_string, false_0 != 0);
                zval_add_ref(prop as *mut zval);
            }
        }
        _count = _count.wrapping_sub(1);
    }
}
#[inline(always)]
unsafe extern "C" fn _object_and_properties_init(
    mut arg: *mut zval,
    mut class_type: *mut zend_class_entry,
    mut properties: *mut HashTable,
) -> zend_result {
    if ((*class_type).ce_flags
        & ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
            | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
            | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
            | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
            | (1 as ::core::ffi::c_int) << 28 as ::core::ffi::c_int) as uint32_t
        != 0) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        if crate::zend_type_core::flags_any_set((*class_type).ce_flags, ZEND_ACC_INTERFACE as uint32_t) {
            zend_throw_error(
                ::core::ptr::null_mut::<zend_class_entry>(),
                b"Cannot instantiate interface %s\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut (*(*class_type).name).val as *mut ::core::ffi::c_char,
            );
        } else if crate::zend_type_core::flags_any_set((*class_type).ce_flags, ZEND_ACC_TRAIT as uint32_t) {
            zend_throw_error(
                ::core::ptr::null_mut::<zend_class_entry>(),
                b"Cannot instantiate trait %s\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut (*(*class_type).name).val as *mut ::core::ffi::c_char,
            );
        } else if crate::zend_type_core::flags_any_set((*class_type).ce_flags, ZEND_ACC_ENUM as uint32_t) {
            zend_throw_error(
                ::core::ptr::null_mut::<zend_class_entry>(),
                b"Cannot instantiate enum %s\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut (*(*class_type).name).val as *mut ::core::ffi::c_char,
            );
        } else {
            zend_throw_error(
                ::core::ptr::null_mut::<zend_class_entry>(),
                b"Cannot instantiate abstract class %s\0" as *const u8
                    as *const ::core::ffi::c_char,
                &raw mut (*(*class_type).name).val as *mut ::core::ffi::c_char,
            );
        }
        (*arg).u1.type_info = IS_NULL as uint32_t;
        (*arg).value.obj = ::core::ptr::null_mut::<zend_object>();
        return FAILURE;
    }
    if ((*class_type).ce_flags
        & ((1 as ::core::ffi::c_int) << 12 as ::core::ffi::c_int) as uint32_t
        == 0) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        if (zend_update_class_constants(class_type) as ::core::ffi::c_int
            != SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
            as ::core::ffi::c_long
            != 0
        {
            (*arg).u1.type_info = IS_NULL as uint32_t;
            (*arg).value.obj = ::core::ptr::null_mut::<zend_object>();
            return FAILURE;
        }
    }
    if (*class_type).c2rust_unnamed_0.create_object.is_none() {
        let mut obj: *mut zend_object = zend_objects_new(class_type);
        let mut __z: *mut zval = arg;
        (*__z).value.obj = obj as *mut zend_object;
        (*__z).u1.type_info = IS_OBJECT_EX as uint32_t;
        if crate::zend_type_core::ptr_is_present(properties.is_null()) {
            object_properties_init_ex(obj, properties);
        } else {
            _object_properties_init(obj, class_type);
        }
    } else {
        let mut __z_0: *mut zval = arg;
        (*__z_0).value.obj = (*class_type)
            .c2rust_unnamed_0
            .create_object
            .expect("non-null function pointer")(
            class_type as *mut zend_class_entry
        );
        (*__z_0).u1.type_info = IS_OBJECT_EX as uint32_t;
    }
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn object_and_properties_init(
    mut arg: *mut zval,
    mut class_type: *mut zend_class_entry,
    mut properties: *mut HashTable,
) -> zend_result {
    return _object_and_properties_init(arg, class_type, properties);
}
#[no_mangle]
pub unsafe extern "C" fn object_init_ex(
    mut arg: *mut zval,
    mut class_type: *mut zend_class_entry,
) -> zend_result {
    return _object_and_properties_init(arg, class_type, ::core::ptr::null_mut::<HashTable>());
}
#[no_mangle]
pub unsafe extern "C" fn object_init_with_constructor(
    mut arg: *mut zval,
    mut class_type: *mut zend_class_entry,
    mut param_count: uint32_t,
    mut params: *mut zval,
    mut named_params: *mut HashTable,
) -> zend_result {
    let mut status: zend_result =
        _object_and_properties_init(arg, class_type, ::core::ptr::null_mut::<HashTable>());
    if (status as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        (*arg).u1.type_info = IS_UNDEF as uint32_t;
        return FAILURE;
    }
    let mut obj: *mut zend_object = (*arg).value.obj as *mut zend_object;
    let mut constructor: *mut zend_function = (*(*obj).handlers)
        .get_constructor
        .expect("non-null function pointer")(obj)
        as *mut zend_function;
    if crate::zend_type_core::ptr_is_absent(constructor.is_null()) {
        if crate::zend_type_core::ptr_is_present(executor_globals.exception.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            zval_ptr_dtor(arg as *mut zval);
            (*arg).u1.type_info = IS_UNDEF as uint32_t;
            return FAILURE;
        }
        if (crate::zend_type_core::ptr_is_present(named_params.is_null()) && zend_hash_num_elements(named_params) != 0 as uint32_t)
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            let mut __ht: *const HashTable = named_params;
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
                    let mut arg_name: *mut zend_string = __key;
                    if crate::zend_type_core::ptr_is_present(arg_name.is_null()) {
                        zend_throw_error(
                            ::core::ptr::null_mut::<zend_class_entry>(),
                            b"Unknown named parameter $%s\0" as *const u8
                                as *const ::core::ffi::c_char,
                            &raw mut (*arg_name).val as *mut ::core::ffi::c_char,
                        );
                        zend_object_store_ctor_failed(obj);
                        zval_ptr_dtor(arg as *mut zval);
                        (*arg).u1.type_info = IS_UNDEF as uint32_t;
                        return FAILURE;
                    }
                }
                _count = _count.wrapping_sub(1);
            }
        }
        return SUCCESS;
    }
    let mut retval: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    zend_call_known_function(
        constructor,
        obj,
        class_type,
        &raw mut retval,
        param_count,
        params,
        named_params,
    );
    if zval_get_type(&raw mut retval) as ::core::ffi::c_int == IS_UNDEF {
        zend_object_store_ctor_failed(obj);
        zval_ptr_dtor(arg as *mut zval);
        (*arg).u1.type_info = IS_UNDEF as uint32_t;
        return FAILURE;
    } else {
        zval_ptr_dtor(&raw mut retval);
        return SUCCESS;
    };
}
#[no_mangle]
pub unsafe extern "C" fn object_init(mut arg: *mut zval) {
    let mut __z: *mut zval = arg;
    (*__z).value.obj =
        zend_objects_new(zend_standard_class_def as *mut zend_class_entry) as *mut zend_object;
    (*__z).u1.type_info = IS_OBJECT_EX as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn object_finit(mut arg: *mut zval) -> bool {
    let mut obj: *mut zend_object =
        zend_objects_fnew(zend_standard_class_def as *mut zend_class_entry);
    if crate::zend_type_core::ptr_is_absent(obj.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        (*arg).u1.type_info = IS_NULL as uint32_t;
        return false_0 != 0;
    }
    let mut __z: *mut zval = arg;
    (*__z).value.obj = obj as *mut zend_object;
    (*__z).u1.type_info = IS_OBJECT_EX as uint32_t;
    return true_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn add_assoc_long_ex(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut key_len: size_t,
    mut n: zend_long,
) {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z: *mut zval = &raw mut tmp;
    (*__z).value.lval = n;
    (*__z).u1.type_info = IS_LONG as uint32_t;
    zend_symtable_str_update(
        (*arg).value.arr as *mut HashTable,
        key,
        key_len,
        &raw mut tmp,
    );
}
#[no_mangle]
pub unsafe extern "C" fn add_assoc_null_ex(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut key_len: size_t,
) {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    tmp.u1.type_info = IS_NULL as uint32_t;
    zend_symtable_str_update(
        (*arg).value.arr as *mut HashTable,
        key,
        key_len,
        &raw mut tmp,
    );
}
#[no_mangle]
pub unsafe extern "C" fn add_assoc_bool_ex(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut key_len: size_t,
    mut b: bool,
) {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    tmp.u1.type_info = (if crate::zend_type_core::value_is_nonzero(b as ::core::ffi::c_int) {
        IS_TRUE
    } else {
        IS_FALSE
    }) as uint32_t;
    zend_symtable_str_update(
        (*arg).value.arr as *mut HashTable,
        key,
        key_len,
        &raw mut tmp,
    );
}
#[no_mangle]
pub unsafe extern "C" fn add_assoc_resource_ex(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut key_len: size_t,
    mut r: *mut zend_resource,
) {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z: *mut zval = &raw mut tmp;
    (*__z).value.res = r;
    (*__z).u1.type_info = IS_RESOURCE_EX as uint32_t;
    zend_symtable_str_update(
        (*arg).value.arr as *mut HashTable,
        key,
        key_len,
        &raw mut tmp,
    );
}
#[no_mangle]
pub unsafe extern "C" fn add_assoc_double_ex(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut key_len: size_t,
    mut d: ::core::ffi::c_double,
) {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z: *mut zval = &raw mut tmp;
    (*__z).value.dval = d;
    (*__z).u1.type_info = IS_DOUBLE as uint32_t;
    zend_symtable_str_update(
        (*arg).value.arr as *mut HashTable,
        key,
        key_len,
        &raw mut tmp,
    );
}
#[no_mangle]
pub unsafe extern "C" fn add_assoc_str_ex(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut key_len: size_t,
    mut str: *mut zend_string,
) {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z: *mut zval = &raw mut tmp;
    let mut __s: *mut zend_string = str;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info =
        (if crate::zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
            IS_INTERNED_STRING_EX
        } else {
            IS_STRING_EX
        }) as uint32_t;
    zend_symtable_str_update(
        (*arg).value.arr as *mut HashTable,
        key,
        key_len,
        &raw mut tmp,
    );
}
#[no_mangle]
pub unsafe extern "C" fn add_assoc_string_ex(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut key_len: size_t,
    mut str: *const ::core::ffi::c_char,
) {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut _s: *const ::core::ffi::c_char = str;
    let mut __z: *mut zval = &raw mut tmp;
    let mut __s: *mut zend_string =
        zend_string_init(_s, strlen(_s), 0 as ::core::ffi::c_int != 0) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    zend_symtable_str_update(
        (*arg).value.arr as *mut HashTable,
        key,
        key_len,
        &raw mut tmp,
    );
}
#[no_mangle]
pub unsafe extern "C" fn add_assoc_stringl_ex(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut key_len: size_t,
    mut str: *const ::core::ffi::c_char,
    mut length: size_t,
) {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z: *mut zval = &raw mut tmp;
    let mut __s: *mut zend_string =
        zend_string_init(str, length, 0 as ::core::ffi::c_int != 0) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    zend_symtable_str_update(
        (*arg).value.arr as *mut HashTable,
        key,
        key_len,
        &raw mut tmp,
    );
}
#[no_mangle]
pub unsafe extern "C" fn add_assoc_array_ex(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut key_len: size_t,
    mut arr: *mut zend_array,
) {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __arr: *mut zend_array = arr;
    let mut __z: *mut zval = &raw mut tmp;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    zend_symtable_str_update(
        (*arg).value.arr as *mut HashTable,
        key,
        key_len,
        &raw mut tmp,
    );
}
#[no_mangle]
pub unsafe extern "C" fn add_assoc_object_ex(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut key_len: size_t,
    mut obj: *mut zend_object,
) {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z: *mut zval = &raw mut tmp;
    (*__z).value.obj = obj as *mut zend_object;
    (*__z).u1.type_info = IS_OBJECT_EX as uint32_t;
    zend_symtable_str_update(
        (*arg).value.arr as *mut HashTable,
        key,
        key_len,
        &raw mut tmp,
    );
}
#[no_mangle]
pub unsafe extern "C" fn add_assoc_reference_ex(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut key_len: size_t,
    mut ref_0: *mut zend_reference,
) {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z: *mut zval = &raw mut tmp;
    (*__z).value.ref_0 = ref_0;
    (*__z).u1.type_info = IS_REFERENCE_EX as uint32_t;
    zend_symtable_str_update(
        (*arg).value.arr as *mut HashTable,
        key,
        key_len,
        &raw mut tmp,
    );
}
#[no_mangle]
pub unsafe extern "C" fn add_assoc_zval_ex(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut key_len: size_t,
    mut value: *mut zval,
) {
    zend_symtable_str_update(
        (*arg).value.arr as *mut HashTable,
        key,
        key_len,
        value as *mut zval,
    );
}
#[no_mangle]
pub unsafe extern "C" fn add_index_long(
    mut arg: *mut zval,
    mut index: zend_ulong,
    mut n: zend_long,
) {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z: *mut zval = &raw mut tmp;
    (*__z).value.lval = n;
    (*__z).u1.type_info = IS_LONG as uint32_t;
    zend_hash_index_update((*arg).value.arr as *mut HashTable, index, &raw mut tmp);
}
#[no_mangle]
pub unsafe extern "C" fn add_index_null(mut arg: *mut zval, mut index: zend_ulong) {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    tmp.u1.type_info = IS_NULL as uint32_t;
    zend_hash_index_update((*arg).value.arr as *mut HashTable, index, &raw mut tmp);
}
#[no_mangle]
pub unsafe extern "C" fn add_index_bool(mut arg: *mut zval, mut index: zend_ulong, mut b: bool) {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    tmp.u1.type_info = (if crate::zend_type_core::value_is_nonzero(b as ::core::ffi::c_int) {
        IS_TRUE
    } else {
        IS_FALSE
    }) as uint32_t;
    zend_hash_index_update((*arg).value.arr as *mut HashTable, index, &raw mut tmp);
}
#[no_mangle]
pub unsafe extern "C" fn add_index_resource(
    mut arg: *mut zval,
    mut index: zend_ulong,
    mut r: *mut zend_resource,
) {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z: *mut zval = &raw mut tmp;
    (*__z).value.res = r;
    (*__z).u1.type_info = IS_RESOURCE_EX as uint32_t;
    zend_hash_index_update((*arg).value.arr as *mut HashTable, index, &raw mut tmp);
}
#[no_mangle]
pub unsafe extern "C" fn add_index_double(
    mut arg: *mut zval,
    mut index: zend_ulong,
    mut d: ::core::ffi::c_double,
) {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z: *mut zval = &raw mut tmp;
    (*__z).value.dval = d;
    (*__z).u1.type_info = IS_DOUBLE as uint32_t;
    zend_hash_index_update((*arg).value.arr as *mut HashTable, index, &raw mut tmp);
}
#[no_mangle]
pub unsafe extern "C" fn add_index_str(
    mut arg: *mut zval,
    mut index: zend_ulong,
    mut str: *mut zend_string,
) {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z: *mut zval = &raw mut tmp;
    let mut __s: *mut zend_string = str;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info =
        (if crate::zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
            IS_INTERNED_STRING_EX
        } else {
            IS_STRING_EX
        }) as uint32_t;
    zend_hash_index_update((*arg).value.arr as *mut HashTable, index, &raw mut tmp);
}
#[no_mangle]
pub unsafe extern "C" fn add_index_string(
    mut arg: *mut zval,
    mut index: zend_ulong,
    mut str: *const ::core::ffi::c_char,
) {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut _s: *const ::core::ffi::c_char = str;
    let mut __z: *mut zval = &raw mut tmp;
    let mut __s: *mut zend_string =
        zend_string_init(_s, strlen(_s), 0 as ::core::ffi::c_int != 0) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    zend_hash_index_update((*arg).value.arr as *mut HashTable, index, &raw mut tmp);
}
#[no_mangle]
pub unsafe extern "C" fn add_index_stringl(
    mut arg: *mut zval,
    mut index: zend_ulong,
    mut str: *const ::core::ffi::c_char,
    mut length: size_t,
) {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z: *mut zval = &raw mut tmp;
    let mut __s: *mut zend_string =
        zend_string_init(str, length, 0 as ::core::ffi::c_int != 0) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    zend_hash_index_update((*arg).value.arr as *mut HashTable, index, &raw mut tmp);
}
#[no_mangle]
pub unsafe extern "C" fn add_index_array(
    mut arg: *mut zval,
    mut index: zend_ulong,
    mut arr: *mut zend_array,
) {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __arr: *mut zend_array = arr;
    let mut __z: *mut zval = &raw mut tmp;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    zend_hash_index_update((*arg).value.arr as *mut HashTable, index, &raw mut tmp);
}
#[no_mangle]
pub unsafe extern "C" fn add_index_object(
    mut arg: *mut zval,
    mut index: zend_ulong,
    mut obj: *mut zend_object,
) {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z: *mut zval = &raw mut tmp;
    (*__z).value.obj = obj as *mut zend_object;
    (*__z).u1.type_info = IS_OBJECT_EX as uint32_t;
    zend_hash_index_update((*arg).value.arr as *mut HashTable, index, &raw mut tmp);
}
#[no_mangle]
pub unsafe extern "C" fn add_index_reference(
    mut arg: *mut zval,
    mut index: zend_ulong,
    mut ref_0: *mut zend_reference,
) {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z: *mut zval = &raw mut tmp;
    (*__z).value.ref_0 = ref_0;
    (*__z).u1.type_info = IS_REFERENCE_EX as uint32_t;
    zend_hash_index_update((*arg).value.arr as *mut HashTable, index, &raw mut tmp);
}
#[no_mangle]
pub unsafe extern "C" fn add_next_index_long(mut arg: *mut zval, mut n: zend_long) -> zend_result {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z: *mut zval = &raw mut tmp;
    (*__z).value.lval = n;
    (*__z).u1.type_info = IS_LONG as uint32_t;
    return (if !zend_hash_next_index_insert((*arg).value.arr as *mut HashTable, &raw mut tmp)
        .is_null()
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        FAILURE as ::core::ffi::c_int
    }) as zend_result;
}
#[no_mangle]
pub unsafe extern "C" fn add_next_index_null(mut arg: *mut zval) -> zend_result {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    tmp.u1.type_info = IS_NULL as uint32_t;
    return (if !zend_hash_next_index_insert((*arg).value.arr as *mut HashTable, &raw mut tmp)
        .is_null()
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        FAILURE as ::core::ffi::c_int
    }) as zend_result;
}
#[no_mangle]
pub unsafe extern "C" fn add_next_index_bool(mut arg: *mut zval, mut b: bool) -> zend_result {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    tmp.u1.type_info = (if crate::zend_type_core::value_is_nonzero(b as ::core::ffi::c_int) {
        IS_TRUE
    } else {
        IS_FALSE
    }) as uint32_t;
    return (if !zend_hash_next_index_insert((*arg).value.arr as *mut HashTable, &raw mut tmp)
        .is_null()
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        FAILURE as ::core::ffi::c_int
    }) as zend_result;
}
#[no_mangle]
pub unsafe extern "C" fn add_next_index_resource(
    mut arg: *mut zval,
    mut r: *mut zend_resource,
) -> zend_result {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z: *mut zval = &raw mut tmp;
    (*__z).value.res = r;
    (*__z).u1.type_info = IS_RESOURCE_EX as uint32_t;
    return (if !zend_hash_next_index_insert((*arg).value.arr as *mut HashTable, &raw mut tmp)
        .is_null()
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        FAILURE as ::core::ffi::c_int
    }) as zend_result;
}
#[no_mangle]
pub unsafe extern "C" fn add_next_index_double(
    mut arg: *mut zval,
    mut d: ::core::ffi::c_double,
) -> zend_result {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z: *mut zval = &raw mut tmp;
    (*__z).value.dval = d;
    (*__z).u1.type_info = IS_DOUBLE as uint32_t;
    return (if !zend_hash_next_index_insert((*arg).value.arr as *mut HashTable, &raw mut tmp)
        .is_null()
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        FAILURE as ::core::ffi::c_int
    }) as zend_result;
}
#[no_mangle]
pub unsafe extern "C" fn add_next_index_str(
    mut arg: *mut zval,
    mut str: *mut zend_string,
) -> zend_result {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z: *mut zval = &raw mut tmp;
    let mut __s: *mut zend_string = str;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info =
        (if crate::zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
            IS_INTERNED_STRING_EX
        } else {
            IS_STRING_EX
        }) as uint32_t;
    return (if !zend_hash_next_index_insert((*arg).value.arr as *mut HashTable, &raw mut tmp)
        .is_null()
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        FAILURE as ::core::ffi::c_int
    }) as zend_result;
}
#[no_mangle]
pub unsafe extern "C" fn add_next_index_string(
    mut arg: *mut zval,
    mut str: *const ::core::ffi::c_char,
) -> zend_result {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut _s: *const ::core::ffi::c_char = str;
    let mut __z: *mut zval = &raw mut tmp;
    let mut __s: *mut zend_string =
        zend_string_init(_s, strlen(_s), 0 as ::core::ffi::c_int != 0) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    return (if !zend_hash_next_index_insert((*arg).value.arr as *mut HashTable, &raw mut tmp)
        .is_null()
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        FAILURE as ::core::ffi::c_int
    }) as zend_result;
}
#[no_mangle]
pub unsafe extern "C" fn add_next_index_stringl(
    mut arg: *mut zval,
    mut str: *const ::core::ffi::c_char,
    mut length: size_t,
) -> zend_result {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z: *mut zval = &raw mut tmp;
    let mut __s: *mut zend_string =
        zend_string_init(str, length, 0 as ::core::ffi::c_int != 0) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    return (if !zend_hash_next_index_insert((*arg).value.arr as *mut HashTable, &raw mut tmp)
        .is_null()
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        FAILURE as ::core::ffi::c_int
    }) as zend_result;
}
#[no_mangle]
pub unsafe extern "C" fn add_next_index_array(
    mut arg: *mut zval,
    mut arr: *mut zend_array,
) -> zend_result {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __arr: *mut zend_array = arr;
    let mut __z: *mut zval = &raw mut tmp;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    return (if !zend_hash_next_index_insert((*arg).value.arr as *mut HashTable, &raw mut tmp)
        .is_null()
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        FAILURE as ::core::ffi::c_int
    }) as zend_result;
}
#[no_mangle]
pub unsafe extern "C" fn add_next_index_object(
    mut arg: *mut zval,
    mut obj: *mut zend_object,
) -> zend_result {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z: *mut zval = &raw mut tmp;
    (*__z).value.obj = obj as *mut zend_object;
    (*__z).u1.type_info = IS_OBJECT_EX as uint32_t;
    return (if !zend_hash_next_index_insert((*arg).value.arr as *mut HashTable, &raw mut tmp)
        .is_null()
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        FAILURE as ::core::ffi::c_int
    }) as zend_result;
}
#[no_mangle]
pub unsafe extern "C" fn add_next_index_reference(
    mut arg: *mut zval,
    mut ref_0: *mut zend_reference,
) -> zend_result {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z: *mut zval = &raw mut tmp;
    (*__z).value.ref_0 = ref_0;
    (*__z).u1.type_info = IS_REFERENCE_EX as uint32_t;
    return (if !zend_hash_next_index_insert((*arg).value.arr as *mut HashTable, &raw mut tmp)
        .is_null()
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        FAILURE as ::core::ffi::c_int
    }) as zend_result;
}
#[no_mangle]
pub unsafe extern "C" fn array_set_zval_key(
    mut ht: *mut HashTable,
    mut key: *mut zval,
    mut value: *mut zval,
) -> zend_result {
    let mut result: *mut zval = ::core::ptr::null_mut::<zval>();
    match zval_get_type(key) as ::core::ffi::c_int {
        IS_STRING => {
            result = zend_symtable_update(
                ht,
                (*key).value.str_0 as *mut zend_string,
                value as *mut zval,
            ) as *mut zval;
        }
        IS_RESOURCE => {
            zend_use_resource_as_offset(key);
            if crate::zend_type_core::ptr_is_present(executor_globals.exception.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                return FAILURE;
            }
            result = zend_hash_index_update(
                ht,
                (*(*key).value.res).handle as zend_ulong,
                value as *mut zval,
            ) as *mut zval;
        }
        IS_FALSE => {
            result = zend_hash_index_update(ht, 0 as zend_ulong, value as *mut zval) as *mut zval;
        }
        IS_TRUE => {
            result = zend_hash_index_update(ht, 1 as zend_ulong, value as *mut zval) as *mut zval;
        }
        IS_LONG => {
            result = zend_hash_index_update(ht, (*key).value.lval as zend_ulong, value as *mut zval)
                as *mut zval;
        }
        IS_DOUBLE => {
            let mut lval: zend_long = zend_dval_to_lval_safe((*key).value.dval);
            if crate::zend_type_core::ptr_is_present(executor_globals.exception.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                return FAILURE;
            }
            result =
                zend_hash_index_update(ht, lval as zend_ulong, value as *mut zval) as *mut zval;
        }
        IS_NULL => {
            zend_error(
                E_DEPRECATED,
                b"Using null as an array offset is deprecated, use an empty string instead\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            if crate::zend_type_core::ptr_is_present(executor_globals.exception.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                return FAILURE;
            }
            result = zend_hash_update(ht, zend_empty_string, value as *mut zval) as *mut zval;
        }
        _ => {
            zend_illegal_container_offset(
                *zend_known_strings.offset(ZEND_STR_ARRAY as ::core::ffi::c_int as isize),
                key,
                BP_VAR_W,
            );
            result = ::core::ptr::null_mut::<zval>();
        }
    }
    if crate::zend_type_core::ptr_is_present(result.is_null()) {
        let mut _pz: *mut zval = result;
        if crate::zend_type_core::value_is_nonzero((*_pz).u1.v.type_flags as ::core::ffi::c_int) {
            zval_addref_p(_pz as *mut zval);
        }
        return SUCCESS;
    } else {
        return FAILURE;
    };
}
#[no_mangle]
pub unsafe extern "C" fn add_property_long_ex(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut key_len: size_t,
    mut n: zend_long,
) {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z: *mut zval = &raw mut tmp;
    (*__z).value.lval = n;
    (*__z).u1.type_info = IS_LONG as uint32_t;
    add_property_zval_ex(arg, key, key_len, &raw mut tmp);
}
#[no_mangle]
pub unsafe extern "C" fn add_property_bool_ex(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut key_len: size_t,
    mut b: zend_long,
) {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    tmp.u1.type_info = (if crate::zend_type_core::value_is_nonzero(b) { IS_TRUE } else { IS_FALSE }) as uint32_t;
    add_property_zval_ex(arg, key, key_len, &raw mut tmp);
}
#[no_mangle]
pub unsafe extern "C" fn add_property_null_ex(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut key_len: size_t,
) {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    tmp.u1.type_info = IS_NULL as uint32_t;
    add_property_zval_ex(arg, key, key_len, &raw mut tmp);
}
#[no_mangle]
pub unsafe extern "C" fn add_property_resource_ex(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut key_len: size_t,
    mut r: *mut zend_resource,
) {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z: *mut zval = &raw mut tmp;
    (*__z).value.res = r;
    (*__z).u1.type_info = IS_RESOURCE_EX as uint32_t;
    add_property_zval_ex(arg, key, key_len, &raw mut tmp);
    zval_ptr_dtor(&raw mut tmp);
}
#[no_mangle]
pub unsafe extern "C" fn add_property_double_ex(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut key_len: size_t,
    mut d: ::core::ffi::c_double,
) {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z: *mut zval = &raw mut tmp;
    (*__z).value.dval = d;
    (*__z).u1.type_info = IS_DOUBLE as uint32_t;
    add_property_zval_ex(arg, key, key_len, &raw mut tmp);
}
#[no_mangle]
pub unsafe extern "C" fn add_property_str_ex(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut key_len: size_t,
    mut str: *mut zend_string,
) {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z: *mut zval = &raw mut tmp;
    let mut __s: *mut zend_string = str;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info =
        (if crate::zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
            IS_INTERNED_STRING_EX
        } else {
            IS_STRING_EX
        }) as uint32_t;
    add_property_zval_ex(arg, key, key_len, &raw mut tmp);
    zval_ptr_dtor(&raw mut tmp);
}
#[no_mangle]
pub unsafe extern "C" fn add_property_string_ex(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut key_len: size_t,
    mut str: *const ::core::ffi::c_char,
) {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut _s: *const ::core::ffi::c_char = str;
    let mut __z: *mut zval = &raw mut tmp;
    let mut __s: *mut zend_string =
        zend_string_init(_s, strlen(_s), 0 as ::core::ffi::c_int != 0) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    add_property_zval_ex(arg, key, key_len, &raw mut tmp);
    zval_ptr_dtor(&raw mut tmp);
}
#[no_mangle]
pub unsafe extern "C" fn add_property_stringl_ex(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut key_len: size_t,
    mut str: *const ::core::ffi::c_char,
    mut length: size_t,
) {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z: *mut zval = &raw mut tmp;
    let mut __s: *mut zend_string =
        zend_string_init(str, length, 0 as ::core::ffi::c_int != 0) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    add_property_zval_ex(arg, key, key_len, &raw mut tmp);
    zval_ptr_dtor(&raw mut tmp);
}
#[no_mangle]
pub unsafe extern "C" fn add_property_array_ex(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut key_len: size_t,
    mut arr: *mut zend_array,
) {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __arr: *mut zend_array = arr;
    let mut __z: *mut zval = &raw mut tmp;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    add_property_zval_ex(arg, key, key_len, &raw mut tmp);
    zval_ptr_dtor(&raw mut tmp);
}
#[no_mangle]
pub unsafe extern "C" fn add_property_object_ex(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut key_len: size_t,
    mut obj: *mut zend_object,
) {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z: *mut zval = &raw mut tmp;
    (*__z).value.obj = obj as *mut zend_object;
    (*__z).u1.type_info = IS_OBJECT_EX as uint32_t;
    add_property_zval_ex(arg, key, key_len, &raw mut tmp);
    zval_ptr_dtor(&raw mut tmp);
}
#[no_mangle]
pub unsafe extern "C" fn add_property_reference_ex(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut key_len: size_t,
    mut ref_0: *mut zend_reference,
) {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z: *mut zval = &raw mut tmp;
    (*__z).value.ref_0 = ref_0;
    (*__z).u1.type_info = IS_REFERENCE_EX as uint32_t;
    add_property_zval_ex(arg, key, key_len, &raw mut tmp);
    zval_ptr_dtor(&raw mut tmp);
}
#[no_mangle]
pub unsafe extern "C" fn add_property_zval_ex(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut key_len: size_t,
    mut value: *mut zval,
) {
    let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    str = zend_string_init(key, key_len, 0 as ::core::ffi::c_int != 0) as *mut zend_string;
    (*(*(*arg).value.obj).handlers)
        .write_property
        .expect("non-null function pointer")(
        (*arg).value.obj as *mut zend_object,
        str,
        value as *mut zval,
        ::core::ptr::null_mut::<*mut ::core::ffi::c_void>(),
    );
    zend_string_release_ex(str as *mut zend_string, 0 as ::core::ffi::c_int != 0);
}
#[no_mangle]
pub unsafe extern "C" fn zend_startup_module_ex(mut module: *mut zend_module_entry) -> zend_result {
    let mut name_len: size_t = 0;
    let mut lcname: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if crate::zend_type_core::value_is_nonzero((*module).module_started) {
        return SUCCESS;
    }
    (*module).module_started = 1 as ::core::ffi::c_int;
    if crate::zend_type_core::ptr_is_present((*module).deps.is_null()) {
        let mut dep: *const zend_module_dep = (*module).deps as *const zend_module_dep;
        while crate::zend_type_core::ptr_is_present((*dep).name.is_null()) {
            if (*dep).type_0 as ::core::ffi::c_int == MODULE_DEP_REQUIRED {
                let mut req_mod: *mut zend_module_entry =
                    ::core::ptr::null_mut::<zend_module_entry>();
                name_len = strlen((*dep).name);
                lcname =
                    zend_string_alloc(name_len, 0 as ::core::ffi::c_int != 0) as *mut zend_string;
                zend_str_tolower_copy(
                    &raw mut (*lcname).val as *mut ::core::ffi::c_char,
                    (*dep).name,
                    name_len,
                );
                req_mod = zend_hash_find_ptr(&raw mut module_registry, lcname as *mut zend_string)
                    as *mut zend_module_entry;
                if crate::zend_type_core::ptr_is_absent(req_mod.is_null()) || crate::zend_type_core::value_is_zero((*req_mod).module_started) {
                    zend_string_efree(lcname as *mut zend_string);
                    zend_error(
                        E_CORE_WARNING,
                        b"Cannot load module \"%s\" because required module \"%s\" is not loaded\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        (*module).name,
                        (*dep).name,
                    );
                    (*module).module_started = 0 as ::core::ffi::c_int;
                    return FAILURE;
                }
                zend_string_efree(lcname as *mut zend_string);
            }
            dep = dep.offset(1);
        }
    }
    if crate::zend_type_core::value_is_nonzero((*module).globals_size) {
        if (*module).globals_ctor.is_some() {
            (*module).globals_ctor.expect("non-null function pointer")((*module).globals_ptr);
        }
    }
    if (*module).module_startup_func.is_some() {
        executor_globals.current_module = module as *mut _zend_module_entry;
        if (*module)
            .module_startup_func
            .expect("non-null function pointer")(
            (*module).type_0 as ::core::ffi::c_int,
            (*module).module_number,
        ) as ::core::ffi::c_int
            == FAILURE as ::core::ffi::c_int
        {
            zend_error_noreturn(
                E_CORE_ERROR,
                b"Unable to start %s module\0" as *const u8 as *const ::core::ffi::c_char,
                (*module).name,
            );
        }
        executor_globals.current_module = ::core::ptr::null_mut::<_zend_module_entry>();
    }
    return SUCCESS;
}
unsafe extern "C" fn zend_startup_module_zval(mut zv: *mut zval) -> ::core::ffi::c_int {
    let mut module: *mut zend_module_entry = (*zv).value.ptr as *mut zend_module_entry;
    return if zend_startup_module_ex(module) as ::core::ffi::c_int == SUCCESS as ::core::ffi::c_int
    {
        ZEND_HASH_APPLY_KEEP
    } else {
        ZEND_HASH_APPLY_REMOVE
    };
}
unsafe extern "C" fn zend_sort_modules(
    mut base: *mut ::core::ffi::c_void,
    mut count: size_t,
    mut siz: size_t,
    mut compare: compare_func_t,
    mut swp: swap_func_t,
) {
    let mut b1: *mut Bucket = base as *mut Bucket;
    let mut b2: *mut Bucket = ::core::ptr::null_mut::<Bucket>();
    let mut end: *mut Bucket = b1.offset(count as isize);
    let mut tmp: Bucket = _Bucket {
        val: _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        },
        h: 0,
        key: ::core::ptr::null_mut::<zend_string>(),
    };
    let mut m: *mut zend_module_entry = ::core::ptr::null_mut::<zend_module_entry>();
    let mut r: *mut zend_module_entry = ::core::ptr::null_mut::<zend_module_entry>();
    while b1 < end {
        '_try_again: loop {
            m = (*b1).val.value.ptr as *mut zend_module_entry;
            if !(crate::zend_type_core::value_is_zero((*m).module_started) && crate::zend_type_core::ptr_is_present((*m).deps.is_null())) {
                break;
            }
            let mut dep: *const zend_module_dep = (*m).deps as *const zend_module_dep;
            's_25: loop {
                if crate::zend_type_core::ptr_is_absent((*dep).name.is_null()) {
                    break '_try_again;
                }
                if (*dep).type_0 as ::core::ffi::c_int == MODULE_DEP_REQUIRED
                    || (*dep).type_0 as ::core::ffi::c_int == MODULE_DEP_OPTIONAL
                {
                    b2 = b1.offset(1 as ::core::ffi::c_int as isize);
                    while b2 < end {
                        r = (*b2).val.value.ptr as *mut zend_module_entry;
                        if strcasecmp((*dep).name, (*r).name) == 0 as ::core::ffi::c_int {
                            tmp = *b1;
                            *b1 = *b2;
                            *b2 = tmp;
                            break 's_25;
                        } else {
                            b2 = b2.offset(1);
                        }
                    }
                }
                dep = dep.offset(1);
            }
        }
        b1 = b1.offset(1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_collect_module_handlers() {
    let mut module: *mut zend_module_entry = ::core::ptr::null_mut::<zend_module_entry>();
    let mut startup_count: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut shutdown_count: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut post_deactivate_count: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut dl_loaded_count: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut ce: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
    let mut class_count: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut __ht: *const HashTable = &raw mut module_registry;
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
        if 0 as ::core::ffi::c_int != 0 && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT {
            _z = (*_z).value.zv as *mut zval;
        }
        if !((crate::zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0)
        {
            module = (*_z).value.ptr as *mut zend_module_entry;
            if (*module).request_startup_func.is_some() {
                startup_count += 1;
            }
            if (*module).request_shutdown_func.is_some() {
                shutdown_count += 1;
            }
            if (*module).post_deactivate_func.is_some() {
                post_deactivate_count += 1;
            }
            if crate::zend_type_core::ptr_is_present((*module).handle.is_null()) {
                dl_loaded_count += 1;
            }
        }
        _p = _p.offset(1);
    }
    module_request_startup_handlers = realloc(
        module_request_startup_handlers as *mut ::core::ffi::c_void,
        (::core::mem::size_of::<*mut zend_module_entry>() as size_t).wrapping_mul(
            (startup_count
                + 1 as ::core::ffi::c_int
                + shutdown_count
                + 1 as ::core::ffi::c_int
                + post_deactivate_count
                + 1 as ::core::ffi::c_int) as size_t,
        ),
    ) as *mut *mut zend_module_entry;
    let ref mut fresh24 = *module_request_startup_handlers.offset(startup_count as isize);
    *fresh24 = ::core::ptr::null_mut::<zend_module_entry>();
    module_request_shutdown_handlers = module_request_startup_handlers
        .offset(startup_count as isize)
        .offset(1 as ::core::ffi::c_int as isize);
    let ref mut fresh25 = *module_request_shutdown_handlers.offset(shutdown_count as isize);
    *fresh25 = ::core::ptr::null_mut::<zend_module_entry>();
    module_post_deactivate_handlers = module_request_shutdown_handlers
        .offset(shutdown_count as isize)
        .offset(1 as ::core::ffi::c_int as isize);
    let ref mut fresh26 = *module_post_deactivate_handlers.offset(post_deactivate_count as isize);
    *fresh26 = ::core::ptr::null_mut::<zend_module_entry>();
    modules_dl_loaded = realloc(
        modules_dl_loaded as *mut ::core::ffi::c_void,
        (::core::mem::size_of::<*mut zend_module_entry>() as size_t)
            .wrapping_mul((dl_loaded_count + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut zend_module_entry;
    let ref mut fresh27 = *modules_dl_loaded.offset(dl_loaded_count as isize);
    *fresh27 = ::core::ptr::null_mut::<zend_module_entry>();
    startup_count = 0 as ::core::ffi::c_int;
    let mut __ht_0: *const HashTable = &raw mut module_registry;
    let mut _p_0: *mut Bucket = (*__ht_0)
        .c2rust_unnamed
        .arData
        .offset(0 as ::core::ffi::c_int as isize);
    let mut _end_0: *const Bucket = (*__ht_0)
        .c2rust_unnamed
        .arData
        .offset((*__ht_0).nNumUsed as isize);
    while _p_0 != _end_0 as *mut Bucket {
        let mut _z_0: *mut zval = &raw mut (*_p_0).val;
        if 0 as ::core::ffi::c_int != 0 && zval_get_type(_z_0) as ::core::ffi::c_int == IS_INDIRECT
        {
            _z_0 = (*_z_0).value.zv as *mut zval;
        }
        if !((crate::zend_type_core::value_is_zero(zval_get_type(_z_0) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0)
        {
            module = (*_z_0).value.ptr as *mut zend_module_entry;
            if (*module).request_startup_func.is_some() {
                let fresh28 = startup_count;
                startup_count = startup_count + 1;
                let ref mut fresh29 = *module_request_startup_handlers.offset(fresh28 as isize);
                *fresh29 = module;
            }
            if (*module).request_shutdown_func.is_some() {
                shutdown_count -= 1;
                let ref mut fresh30 =
                    *module_request_shutdown_handlers.offset(shutdown_count as isize);
                *fresh30 = module;
            }
            if (*module).post_deactivate_func.is_some() {
                post_deactivate_count -= 1;
                let ref mut fresh31 =
                    *module_post_deactivate_handlers.offset(post_deactivate_count as isize);
                *fresh31 = module;
            }
            if crate::zend_type_core::ptr_is_present((*module).handle.is_null()) {
                dl_loaded_count -= 1;
                let ref mut fresh32 = *modules_dl_loaded.offset(dl_loaded_count as isize);
                *fresh32 = module;
            }
        }
        _p_0 = _p_0.offset(1);
    }
    let mut __ht_1: *const HashTable = compiler_globals.class_table;
    let mut _p_1: *mut Bucket = (*__ht_1)
        .c2rust_unnamed
        .arData
        .offset(0 as ::core::ffi::c_int as isize);
    let mut _end_1: *const Bucket = (*__ht_1)
        .c2rust_unnamed
        .arData
        .offset((*__ht_1).nNumUsed as isize);
    while _p_1 != _end_1 as *mut Bucket {
        let mut _z_1: *mut zval = &raw mut (*_p_1).val;
        if 0 as ::core::ffi::c_int != 0 && zval_get_type(_z_1) as ::core::ffi::c_int == IS_INDIRECT
        {
            _z_1 = (*_z_1).value.zv as *mut zval;
        }
        if !((crate::zend_type_core::value_is_zero(zval_get_type(_z_1) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0)
        {
            ce = (*_z_1).value.ptr as *mut zend_class_entry;
            if (*ce).type_0 as ::core::ffi::c_int == ZEND_INTERNAL_CLASS
                && (*ce).default_static_members_count > 0 as ::core::ffi::c_int
            {
                class_count += 1;
            }
        }
        _p_1 = _p_1.offset(1);
    }
    class_cleanup_handlers = realloc(
        class_cleanup_handlers as *mut ::core::ffi::c_void,
        (::core::mem::size_of::<*mut zend_class_entry>() as size_t)
            .wrapping_mul((class_count + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut zend_class_entry;
    let ref mut fresh33 = *class_cleanup_handlers.offset(class_count as isize);
    *fresh33 = ::core::ptr::null_mut::<zend_class_entry>();
    if crate::zend_type_core::value_is_nonzero(class_count) {
        let mut __ht_2: *const HashTable = compiler_globals.class_table;
        let mut _p_2: *mut Bucket = (*__ht_2)
            .c2rust_unnamed
            .arData
            .offset(0 as ::core::ffi::c_int as isize);
        let mut _end_2: *const Bucket = (*__ht_2)
            .c2rust_unnamed
            .arData
            .offset((*__ht_2).nNumUsed as isize);
        while _p_2 != _end_2 as *mut Bucket {
            let mut _z_2: *mut zval = &raw mut (*_p_2).val;
            if 0 as ::core::ffi::c_int != 0
                && zval_get_type(_z_2) as ::core::ffi::c_int == IS_INDIRECT
            {
                _z_2 = (*_z_2).value.zv as *mut zval;
            }
            if !((crate::zend_type_core::value_is_zero(zval_get_type(_z_2) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0)
            {
                ce = (*_z_2).value.ptr as *mut zend_class_entry;
                if (*ce).type_0 as ::core::ffi::c_int == ZEND_INTERNAL_CLASS
                    && (*ce).default_static_members_count > 0 as ::core::ffi::c_int
                {
                    class_count -= 1;
                    let ref mut fresh34 = *class_cleanup_handlers.offset(class_count as isize);
                    *fresh34 = ce;
                }
            }
            _p_2 = _p_2.offset(1);
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_startup_modules() {
    zend_hash_sort_ex(
        &raw mut module_registry,
        Some(
            zend_sort_modules
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    size_t,
                    size_t,
                    compare_func_t,
                    swap_func_t,
                ) -> (),
        ),
        None,
        0 as ::core::ffi::c_int != 0,
    );
    zend_hash_apply(
        &raw mut module_registry,
        Some(zend_startup_module_zval as unsafe extern "C" fn(*mut zval) -> ::core::ffi::c_int),
    );
}
#[no_mangle]
pub unsafe extern "C" fn zend_destroy_modules() {
    free(class_cleanup_handlers as *mut ::core::ffi::c_void);
    class_cleanup_handlers = ::core::ptr::null_mut::<*mut zend_class_entry>();
    free(module_request_startup_handlers as *mut ::core::ffi::c_void);
    module_request_startup_handlers = ::core::ptr::null_mut::<*mut zend_module_entry>();
    zend_hash_graceful_reverse_destroy(&raw mut module_registry);
}
#[no_mangle]
pub unsafe extern "C" fn zend_register_module_ex(
    mut module: *mut zend_module_entry,
    mut module_type: ::core::ffi::c_int,
) -> *mut zend_module_entry {
    let mut name_len: size_t = 0;
    let mut lcname: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut module_ptr: *mut zend_module_entry = ::core::ptr::null_mut::<zend_module_entry>();
    if crate::zend_type_core::ptr_is_absent(module.is_null()) {
        return ::core::ptr::null_mut::<zend_module_entry>();
    }
    if crate::zend_type_core::ptr_is_present((*module).deps.is_null()) {
        let mut dep: *const zend_module_dep = (*module).deps as *const zend_module_dep;
        while crate::zend_type_core::ptr_is_present((*dep).name.is_null()) {
            if (*dep).type_0 as ::core::ffi::c_int == MODULE_DEP_CONFLICTS {
                name_len = strlen((*dep).name);
                lcname =
                    zend_string_alloc(name_len, 0 as ::core::ffi::c_int != 0) as *mut zend_string;
                zend_str_tolower_copy(
                    &raw mut (*lcname).val as *mut ::core::ffi::c_char,
                    (*dep).name,
                    name_len,
                );
                if zend_hash_exists(&raw mut module_registry, lcname as *mut zend_string)
                    as ::core::ffi::c_int
                    != 0
                    || !zend_get_extension((*dep).name).is_null()
                {
                    zend_string_efree(lcname as *mut zend_string);
                    zend_error(
                        E_CORE_WARNING,
                        b"Cannot load module \"%s\" because conflicting module \"%s\" is already loaded\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        (*module).name,
                        (*dep).name,
                    );
                    return ::core::ptr::null_mut::<zend_module_entry>();
                }
                zend_string_efree(lcname as *mut zend_string);
            }
            dep = dep.offset(1);
        }
    }
    name_len = strlen((*module).name);
    lcname = zend_string_alloc(name_len, module_type == MODULE_PERSISTENT) as *mut zend_string;
    zend_str_tolower_copy(
        &raw mut (*lcname).val as *mut ::core::ffi::c_char,
        (*module).name,
        name_len,
    );
    let mut module_number: ::core::ffi::c_int = zend_next_free_module();
    lcname =
        zend_new_interned_string.expect("non-null function pointer")(lcname as *mut zend_string)
            as *mut zend_string;
    module_ptr = zend_hash_add_ptr(
        &raw mut module_registry,
        lcname as *mut zend_string,
        module as *mut ::core::ffi::c_void,
    ) as *mut zend_module_entry;
    if crate::zend_type_core::ptr_is_absent(module_ptr.is_null()) {
        zend_error(
            E_CORE_WARNING,
            b"Module \"%s\" is already loaded\0" as *const u8 as *const ::core::ffi::c_char,
            (*module).name,
        );
        zend_string_release(lcname as *mut zend_string);
        return ::core::ptr::null_mut::<zend_module_entry>();
    }
    module = module_ptr;
    executor_globals.current_module = module as *mut _zend_module_entry;
    (*module).module_number = module_number;
    (*module).type_0 = module_type as ::core::ffi::c_uchar;
    if crate::zend_type_core::ptr_is_present((*module).functions.is_null())
        && zend_register_functions(
            ::core::ptr::null_mut::<zend_class_entry>(),
            (*module).functions as *const zend_function_entry,
            ::core::ptr::null_mut::<HashTable>(),
            module_type,
        ) as ::core::ffi::c_int
            == FAILURE as ::core::ffi::c_int
    {
        zend_hash_del(&raw mut module_registry, lcname as *mut zend_string);
        zend_string_release(lcname as *mut zend_string);
        executor_globals.current_module = ::core::ptr::null_mut::<_zend_module_entry>();
        zend_error(
            E_CORE_WARNING,
            b"%s: Unable to register functions, unable to load\0" as *const u8
                as *const ::core::ffi::c_char,
            (*module).name,
        );
        return ::core::ptr::null_mut::<zend_module_entry>();
    }
    executor_globals.current_module = ::core::ptr::null_mut::<_zend_module_entry>();
    zend_string_release(lcname as *mut zend_string);
    return module;
}
#[no_mangle]
pub unsafe extern "C" fn zend_register_internal_module(
    mut module: *mut zend_module_entry,
) -> *mut zend_module_entry {
    return zend_register_module_ex(module, MODULE_PERSISTENT);
}
unsafe extern "C" fn zend_check_magic_method_args(
    mut num_args: uint32_t,
    mut ce: *const zend_class_entry,
    mut fptr: *const zend_function,
    mut error_type: ::core::ffi::c_int,
) {
    if (*fptr).common.num_args != num_args {
        if crate::zend_type_core::value_is_zero(num_args) {
            zend_error(
                error_type,
                b"Method %s::%s() cannot take arguments\0" as *const u8
                    as *const ::core::ffi::c_char,
                &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
                &raw mut (*(*fptr).common.function_name).val as *mut ::core::ffi::c_char,
            );
        } else if crate::zend_type_core::value_is_one(num_args) {
            zend_error(
                error_type,
                b"Method %s::%s() must take exactly 1 argument\0" as *const u8
                    as *const ::core::ffi::c_char,
                &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
                &raw mut (*(*fptr).common.function_name).val as *mut ::core::ffi::c_char,
            );
        } else {
            zend_error(
                error_type,
                b"Method %s::%s() must take exactly %u arguments\0" as *const u8
                    as *const ::core::ffi::c_char,
                &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
                &raw mut (*(*fptr).common.function_name).val as *mut ::core::ffi::c_char,
                num_args,
            );
        }
        return;
    }
    let mut i: uint32_t = 0 as uint32_t;
    while i < num_args {
        if (*fptr).quick_arg_flags
            >> i.wrapping_add(1 as uint32_t)
                .wrapping_add(3 as uint32_t)
                .wrapping_mul(2 as uint32_t)
            & (1 as uint32_t | 2 as uint32_t)
            != 0
        {
            zend_error(
                error_type,
                b"Method %s::%s() cannot take arguments by reference\0" as *const u8
                    as *const ::core::ffi::c_char,
                &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
                &raw mut (*(*fptr).common.function_name).val as *mut ::core::ffi::c_char,
            );
            return;
        }
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn zend_check_magic_method_arg_type(
    mut arg_num: uint32_t,
    mut ce: *const zend_class_entry,
    mut fptr: *const zend_function,
    mut error_type: ::core::ffi::c_int,
    mut arg_type: ::core::ffi::c_int,
) {
    if (*(*fptr).common.arg_info.offset(arg_num as isize))
        .type_0
        .type_mask
        & _ZEND_TYPE_MASK as uint32_t
        != 0 as uint32_t
        && (*(*fptr).common.arg_info.offset(arg_num as isize))
            .type_0
            .type_mask
            & arg_type as uint32_t
            == 0
    {
        let mut fresh23: zend_type = zend_type {
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            type_mask: arg_type as uint32_t,
        };
        zend_error(
            error_type,
            b"%s::%s(): Parameter #%d ($%s) must be of type %s when declared\0" as *const u8
                as *const ::core::ffi::c_char,
            &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
            &raw mut (*(*fptr).common.function_name).val as *mut ::core::ffi::c_char,
            arg_num.wrapping_add(1 as uint32_t),
            &raw mut (*(*(*fptr).common.arg_info.offset(arg_num as isize)).name).val
                as *mut ::core::ffi::c_char,
            &raw mut (*(zend_type_to_string as unsafe extern "C" fn(zend_type) -> *mut zend_string)(
                fresh23,
            ))
            .val as *mut ::core::ffi::c_char,
        );
    }
}
unsafe extern "C" fn zend_check_magic_method_return_type(
    mut ce: *const zend_class_entry,
    mut fptr: *const zend_function,
    mut error_type: ::core::ffi::c_int,
    mut return_type: ::core::ffi::c_int,
) {
    if return_type == MAY_BE_VOID {
        if crate::zend_type_core::flags_any_set((*fptr).common.fn_flags, ZEND_ACC_NODISCARD as uint32_t) {
            zend_error_noreturn(
                error_type,
                b"Method %s::%s cannot be #[\\NoDiscard]\0" as *const u8
                    as *const ::core::ffi::c_char,
                &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
                &raw mut (*(*fptr).common.function_name).val as *mut ::core::ffi::c_char,
            );
        }
    }
    if crate::zend_type_core::flags_are_clear((*fptr).common.fn_flags, ZEND_ACC_HAS_RETURN_TYPE as uint32_t) {
        return;
    }
    if (*(*fptr)
        .common
        .arg_info
        .offset(-(1 as ::core::ffi::c_int) as isize))
    .type_0
    .type_mask
        & _ZEND_TYPE_MAY_BE_MASK as uint32_t & MAY_BE_NEVER as uint32_t != 0
    {
        return;
    }
    let mut is_complex_type: bool = (*(*fptr)
        .common
        .arg_info
        .offset(-(1 as ::core::ffi::c_int) as isize))
    .type_0
    .type_mask
        & _ZEND_TYPE_KIND_MASK as uint32_t
        != 0 as uint32_t;
    let mut extra_types: uint32_t = (*(*fptr)
        .common
        .arg_info
        .offset(-(1 as ::core::ffi::c_int) as isize))
    .type_0
    .type_mask
        & _ZEND_TYPE_MAY_BE_MASK as uint32_t
        & !return_type as uint32_t;
    if crate::zend_type_core::flags_any_set(extra_types, MAY_BE_STATIC as uint32_t) {
        extra_types &= !MAY_BE_STATIC as uint32_t;
        is_complex_type = true_0 != 0;
    }
    if crate::zend_type_core::value_is_nonzero(extra_types)
        || crate::zend_type_core::value_is_nonzero(is_complex_type as ::core::ffi::c_int) && return_type != MAY_BE_OBJECT
    {
        let mut fresh22: zend_type = zend_type {
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            type_mask: return_type as uint32_t,
        };
        zend_error(
            error_type,
            b"%s::%s(): Return type must be %s when declared\0" as *const u8
                as *const ::core::ffi::c_char,
            &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
            &raw mut (*(*fptr).common.function_name).val as *mut ::core::ffi::c_char,
            &raw mut (*(zend_type_to_string as unsafe extern "C" fn(zend_type) -> *mut zend_string)(
                fresh22,
            ))
            .val as *mut ::core::ffi::c_char,
        );
    }
}
unsafe extern "C" fn zend_check_magic_method_non_static(
    mut ce: *const zend_class_entry,
    mut fptr: *const zend_function,
    mut error_type: ::core::ffi::c_int,
) {
    if crate::zend_type_core::flags_any_set((*fptr).common.fn_flags, ZEND_ACC_STATIC as uint32_t) {
        zend_error(
            error_type,
            b"Method %s::%s() cannot be static\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
            &raw mut (*(*fptr).common.function_name).val as *mut ::core::ffi::c_char,
        );
    }
}
unsafe extern "C" fn zend_check_magic_method_static(
    mut ce: *const zend_class_entry,
    mut fptr: *const zend_function,
    mut error_type: ::core::ffi::c_int,
) {
    if crate::zend_type_core::flags_are_clear((*fptr).common.fn_flags, ZEND_ACC_STATIC as uint32_t) {
        zend_error(
            error_type,
            b"Method %s::%s() must be static\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
            &raw mut (*(*fptr).common.function_name).val as *mut ::core::ffi::c_char,
        );
    }
}
unsafe extern "C" fn zend_check_magic_method_public(
    mut ce: *const zend_class_entry,
    mut fptr: *const zend_function,
    mut error_type: ::core::ffi::c_int,
) {
    if crate::zend_type_core::flags_are_clear((*fptr).common.fn_flags, ZEND_ACC_PUBLIC as uint32_t) {
        zend_error(
            E_WARNING,
            b"The magic method %s::%s() must have public visibility\0" as *const u8
                as *const ::core::ffi::c_char,
            &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
            &raw mut (*(*fptr).common.function_name).val as *mut ::core::ffi::c_char,
        );
    }
}
unsafe extern "C" fn zend_check_magic_method_no_return_type(
    mut ce: *const zend_class_entry,
    mut fptr: *const zend_function,
    mut error_type: ::core::ffi::c_int,
) {
    if crate::zend_type_core::flags_any_set((*fptr).common.fn_flags, ZEND_ACC_HAS_RETURN_TYPE as uint32_t) {
        zend_error_noreturn(
            error_type,
            b"Method %s::%s() cannot declare a return type\0" as *const u8
                as *const ::core::ffi::c_char,
            &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
            &raw mut (*(*fptr).common.function_name).val as *mut ::core::ffi::c_char,
        );
    }
    if crate::zend_type_core::flags_any_set((*fptr).common.fn_flags, ZEND_ACC_NODISCARD as uint32_t) {
        zend_error_noreturn(
            error_type,
            b"Method %s::%s cannot be #[\\NoDiscard]\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
            &raw mut (*(*fptr).common.function_name).val as *mut ::core::ffi::c_char,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_check_magic_method_implementation(
    mut ce: *const zend_class_entry,
    mut fptr: *const zend_function,
    mut lcname: *mut zend_string,
    mut error_type: ::core::ffi::c_int,
) {
    if *(&raw mut (*lcname).val as *mut ::core::ffi::c_char)
        .offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
        != '_' as i32
        || *(&raw mut (*lcname).val as *mut ::core::ffi::c_char)
            .offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            != '_' as i32
    {
        return;
    }
    if zend_string_equals_cstr(
        lcname,
        b"__construct\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t).wrapping_sub(1 as size_t),
    ) {
        zend_check_magic_method_non_static(ce, fptr, error_type);
        zend_check_magic_method_no_return_type(ce, fptr, error_type);
    } else if zend_string_equals_cstr(
        lcname,
        b"__destruct\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t).wrapping_sub(1 as size_t),
    ) {
        zend_check_magic_method_args(0 as uint32_t, ce, fptr, error_type);
        zend_check_magic_method_non_static(ce, fptr, error_type);
        zend_check_magic_method_no_return_type(ce, fptr, error_type);
    } else if zend_string_equals_cstr(
        lcname,
        b"__clone\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t).wrapping_sub(1 as size_t),
    ) {
        zend_check_magic_method_args(0 as uint32_t, ce, fptr, error_type);
        zend_check_magic_method_non_static(ce, fptr, error_type);
        zend_check_magic_method_return_type(ce, fptr, error_type, MAY_BE_VOID);
    } else if zend_string_equals_cstr(
        lcname,
        b"__get\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t).wrapping_sub(1 as size_t),
    ) {
        zend_check_magic_method_args(1 as uint32_t, ce, fptr, error_type);
        zend_check_magic_method_non_static(ce, fptr, error_type);
        zend_check_magic_method_public(ce, fptr, error_type);
        zend_check_magic_method_arg_type(0 as uint32_t, ce, fptr, error_type, MAY_BE_STRING);
    } else if zend_string_equals_cstr(
        lcname,
        b"__set\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t).wrapping_sub(1 as size_t),
    ) {
        zend_check_magic_method_args(2 as uint32_t, ce, fptr, error_type);
        zend_check_magic_method_non_static(ce, fptr, error_type);
        zend_check_magic_method_public(ce, fptr, error_type);
        zend_check_magic_method_arg_type(0 as uint32_t, ce, fptr, error_type, MAY_BE_STRING);
        zend_check_magic_method_return_type(ce, fptr, error_type, MAY_BE_VOID);
    } else if zend_string_equals_cstr(
        lcname,
        b"__unset\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t).wrapping_sub(1 as size_t),
    ) {
        zend_check_magic_method_args(1 as uint32_t, ce, fptr, error_type);
        zend_check_magic_method_non_static(ce, fptr, error_type);
        zend_check_magic_method_public(ce, fptr, error_type);
        zend_check_magic_method_arg_type(0 as uint32_t, ce, fptr, error_type, MAY_BE_STRING);
        zend_check_magic_method_return_type(ce, fptr, error_type, MAY_BE_VOID);
    } else if zend_string_equals_cstr(
        lcname,
        b"__isset\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t).wrapping_sub(1 as size_t),
    ) {
        zend_check_magic_method_args(1 as uint32_t, ce, fptr, error_type);
        zend_check_magic_method_non_static(ce, fptr, error_type);
        zend_check_magic_method_public(ce, fptr, error_type);
        zend_check_magic_method_arg_type(0 as uint32_t, ce, fptr, error_type, MAY_BE_STRING);
        zend_check_magic_method_return_type(ce, fptr, error_type, MAY_BE_BOOL);
    } else if zend_string_equals_cstr(
        lcname,
        b"__call\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t).wrapping_sub(1 as size_t),
    ) {
        zend_check_magic_method_args(2 as uint32_t, ce, fptr, error_type);
        zend_check_magic_method_non_static(ce, fptr, error_type);
        zend_check_magic_method_public(ce, fptr, error_type);
        zend_check_magic_method_arg_type(0 as uint32_t, ce, fptr, error_type, MAY_BE_STRING);
        zend_check_magic_method_arg_type(1 as uint32_t, ce, fptr, error_type, MAY_BE_ARRAY);
    } else if zend_string_equals_cstr(
        lcname,
        b"__callstatic\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t).wrapping_sub(1 as size_t),
    ) {
        zend_check_magic_method_args(2 as uint32_t, ce, fptr, error_type);
        zend_check_magic_method_static(ce, fptr, error_type);
        zend_check_magic_method_public(ce, fptr, error_type);
        zend_check_magic_method_arg_type(0 as uint32_t, ce, fptr, error_type, MAY_BE_STRING);
        zend_check_magic_method_arg_type(1 as uint32_t, ce, fptr, error_type, MAY_BE_ARRAY);
    } else if zend_string_equals_cstr(
        lcname,
        b"__tostring\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t).wrapping_sub(1 as size_t),
    ) {
        zend_check_magic_method_args(0 as uint32_t, ce, fptr, error_type);
        zend_check_magic_method_non_static(ce, fptr, error_type);
        zend_check_magic_method_public(ce, fptr, error_type);
        zend_check_magic_method_return_type(ce, fptr, error_type, MAY_BE_STRING);
    } else if zend_string_equals_cstr(
        lcname,
        b"__debuginfo\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t).wrapping_sub(1 as size_t),
    ) {
        zend_check_magic_method_args(0 as uint32_t, ce, fptr, error_type);
        zend_check_magic_method_non_static(ce, fptr, error_type);
        zend_check_magic_method_public(ce, fptr, error_type);
        zend_check_magic_method_return_type(ce, fptr, error_type, MAY_BE_ARRAY | MAY_BE_NULL);
    } else if zend_string_equals_cstr(
        lcname,
        b"__serialize\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t).wrapping_sub(1 as size_t),
    ) {
        zend_check_magic_method_args(0 as uint32_t, ce, fptr, error_type);
        zend_check_magic_method_non_static(ce, fptr, error_type);
        zend_check_magic_method_public(ce, fptr, error_type);
        zend_check_magic_method_return_type(ce, fptr, error_type, MAY_BE_ARRAY);
    } else if zend_string_equals_cstr(
        lcname,
        b"__unserialize\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t).wrapping_sub(1 as size_t),
    ) {
        zend_check_magic_method_args(1 as uint32_t, ce, fptr, error_type);
        zend_check_magic_method_non_static(ce, fptr, error_type);
        zend_check_magic_method_public(ce, fptr, error_type);
        zend_check_magic_method_arg_type(0 as uint32_t, ce, fptr, error_type, MAY_BE_ARRAY);
        zend_check_magic_method_return_type(ce, fptr, error_type, MAY_BE_VOID);
    } else if zend_string_equals_cstr(
        lcname,
        b"__set_state\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t).wrapping_sub(1 as size_t),
    ) {
        zend_check_magic_method_args(1 as uint32_t, ce, fptr, error_type);
        zend_check_magic_method_static(ce, fptr, error_type);
        zend_check_magic_method_public(ce, fptr, error_type);
        zend_check_magic_method_arg_type(0 as uint32_t, ce, fptr, error_type, MAY_BE_ARRAY);
        zend_check_magic_method_return_type(ce, fptr, error_type, MAY_BE_OBJECT);
    } else if zend_string_equals(
        lcname,
        *zend_known_strings.offset(ZEND_STR_MAGIC_INVOKE as ::core::ffi::c_int as isize),
    ) {
        zend_check_magic_method_non_static(ce, fptr, error_type);
        zend_check_magic_method_public(ce, fptr, error_type);
    } else if zend_string_equals(
        lcname,
        *zend_known_strings.offset(ZEND_STR_SLEEP as ::core::ffi::c_int as isize),
    ) {
        zend_check_magic_method_args(0 as uint32_t, ce, fptr, error_type);
        zend_check_magic_method_non_static(ce, fptr, error_type);
        zend_check_magic_method_public(ce, fptr, error_type);
        zend_check_magic_method_return_type(ce, fptr, error_type, MAY_BE_ARRAY);
    } else if zend_string_equals(
        lcname,
        *zend_known_strings.offset(ZEND_STR_WAKEUP as ::core::ffi::c_int as isize),
    ) {
        zend_check_magic_method_args(0 as uint32_t, ce, fptr, error_type);
        zend_check_magic_method_non_static(ce, fptr, error_type);
        zend_check_magic_method_public(ce, fptr, error_type);
        zend_check_magic_method_return_type(ce, fptr, error_type, MAY_BE_VOID);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_add_magic_method(
    mut ce: *mut zend_class_entry,
    mut fptr: *mut zend_function,
    mut lcname: *mut zend_string,
) {
    if !(*(&raw mut (*lcname).val as *mut ::core::ffi::c_char)
        .offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
        != '_' as i32
        || *(&raw mut (*lcname).val as *mut ::core::ffi::c_char)
            .offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            != '_' as i32)
    {
        if zend_string_equals_cstr(
            lcname,
            b"__clone\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) {
            (*ce).clone = fptr as *mut zend_function;
        } else if zend_string_equals_cstr(
            lcname,
            b"__construct\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) {
            (*ce).constructor = fptr as *mut zend_function;
            (*(*ce).constructor).common.fn_flags |= ZEND_ACC_CTOR as uint32_t;
        } else if zend_string_equals_cstr(
            lcname,
            b"__destruct\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) {
            (*ce).destructor = fptr as *mut zend_function;
        } else if zend_string_equals_cstr(
            lcname,
            b"__get\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) {
            (*ce).__get = fptr as *mut zend_function;
            (*ce).ce_flags |= ZEND_ACC_USE_GUARDS as uint32_t;
        } else if zend_string_equals_cstr(
            lcname,
            b"__set\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) {
            (*ce).__set = fptr as *mut zend_function;
            (*ce).ce_flags |= ZEND_ACC_USE_GUARDS as uint32_t;
        } else if zend_string_equals_cstr(
            lcname,
            b"__call\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) {
            (*ce).__call = fptr as *mut zend_function;
        } else if zend_string_equals_cstr(
            lcname,
            b"__unset\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) {
            (*ce).__unset = fptr as *mut zend_function;
            (*ce).ce_flags |= ZEND_ACC_USE_GUARDS as uint32_t;
        } else if zend_string_equals_cstr(
            lcname,
            b"__isset\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) {
            (*ce).__isset = fptr as *mut zend_function;
            (*ce).ce_flags |= ZEND_ACC_USE_GUARDS as uint32_t;
        } else if zend_string_equals_cstr(
            lcname,
            b"__callstatic\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) {
            (*ce).__callstatic = fptr as *mut zend_function;
        } else if zend_string_equals_cstr(
            lcname,
            b"__tostring\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) {
            (*ce).__tostring = fptr as *mut zend_function;
        } else if zend_string_equals_cstr(
            lcname,
            b"__debuginfo\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) {
            (*ce).__debugInfo = fptr as *mut zend_function;
            (*ce).ce_flags |= ZEND_ACC_USE_GUARDS as uint32_t;
        } else if zend_string_equals_cstr(
            lcname,
            b"__serialize\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) {
            (*ce).__serialize = fptr as *mut zend_function;
        } else if zend_string_equals_cstr(
            lcname,
            b"__unserialize\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) {
            (*ce).__unserialize = fptr as *mut zend_function;
        }
    }
}
static mut arg_info_toString: [zend_internal_arg_info; 1] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 1];
#[inline(always)]
unsafe extern "C" fn zend_normalize_internal_type(mut type_0: *mut zend_type) {
    (*type_0).type_mask & _ZEND_TYPE_MAY_BE_MASK as uint32_t != MAY_BE_ANY as uint32_t;
    let mut current: *mut zend_type = ::core::ptr::null_mut::<zend_type>();
    let mut _cur: *mut zend_type = ::core::ptr::null_mut::<zend_type>();
    let mut _end: *const zend_type = ::core::ptr::null::<zend_type>();
    if (*type_0).type_mask & _ZEND_TYPE_LIST_BIT as uint32_t != 0 as uint32_t {
        let mut _list: *mut zend_type_list = (*type_0).ptr as *mut zend_type_list;
        _cur = &raw mut (*_list).types as *mut zend_type;
        _end = _cur.offset((*_list).num_types as isize);
    } else {
        _cur = type_0;
        _end = _cur.offset(1 as ::core::ffi::c_int as isize);
    }
    loop {
        current = _cur;
        if (*current).type_mask & _ZEND_TYPE_NAME_BIT as uint32_t != 0 as uint32_t {
            let mut name: *mut zend_string = zend_new_interned_string
                .expect("non-null function pointer")(
                (*current).ptr as *mut zend_string
            ) as *mut zend_string;
            zend_alloc_ce_cache(name as *mut zend_string);
            (*current).ptr = name as *mut ::core::ffi::c_void;
        } else if (*current).type_mask & _ZEND_TYPE_LIST_BIT as uint32_t != 0 as uint32_t {
            let mut inner: *mut zend_type = ::core::ptr::null_mut::<zend_type>();
            let mut _cur_0: *mut zend_type = ::core::ptr::null_mut::<zend_type>();
            let mut _end_0: *const zend_type = ::core::ptr::null::<zend_type>();
            if (*current).type_mask & _ZEND_TYPE_LIST_BIT as uint32_t != 0 as uint32_t {
                let mut _list_0: *mut zend_type_list = (*current).ptr as *mut zend_type_list;
                _cur_0 = &raw mut (*_list_0).types as *mut zend_type;
                _end_0 = _cur_0.offset((*_list_0).num_types as isize);
            } else {
                _cur_0 = current;
                _end_0 = _cur_0.offset(1 as ::core::ffi::c_int as isize);
            }
            loop {
                inner = _cur_0;
                if (*inner).type_mask & _ZEND_TYPE_NAME_BIT as uint32_t != 0 as uint32_t {
                    let mut name_0: *mut zend_string = zend_new_interned_string
                        .expect("non-null function pointer")(
                        (*inner).ptr as *mut zend_string
                    ) as *mut zend_string;
                    zend_alloc_ce_cache(name_0 as *mut zend_string);
                    (*inner).ptr = name_0 as *mut ::core::ffi::c_void;
                }
                _cur_0 = _cur_0.offset(1);
                if !(_cur_0 < _end_0 as *mut zend_type) {
                    break;
                }
            }
        }
        _cur = _cur.offset(1);
        if !(_cur < _end as *mut zend_type) {
            break;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_register_functions(
    mut scope: *mut zend_class_entry,
    mut functions: *const zend_function_entry,
    mut function_table: *mut HashTable,
    mut type_0: ::core::ffi::c_int,
) -> zend_result {
    let mut ptr: *const zend_function_entry = functions;
    let mut function: zend_function = _zend_function { type_0: 0 };
    let mut reg_function: *mut zend_internal_function =
        ::core::ptr::null_mut::<zend_internal_function>();
    let mut internal_function: *mut zend_internal_function =
        &raw mut function as *mut zend_internal_function;
    let mut count: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut unload: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut target_function_table: *mut HashTable = function_table;
    let mut error_type: ::core::ffi::c_int = 0;
    let mut lowercase_name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut fname_len: size_t = 0;
    if type_0 == MODULE_PERSISTENT {
        error_type = E_CORE_WARNING;
    } else {
        error_type = E_WARNING;
    }
    if crate::zend_type_core::ptr_is_absent(target_function_table.is_null()) {
        target_function_table = compiler_globals.function_table;
    }
    (*internal_function).type_0 = ZEND_INTERNAL_FUNCTION as uint8_t;
    (*internal_function).module = executor_globals.current_module;
    if crate::zend_type_core::value_is_nonzero(executor_globals.active as ::core::ffi::c_int)
        && zend_observer_fcall_op_array_extension != -(1 as ::core::ffi::c_int)
    {
        (*internal_function).T = 1 as uint32_t;
    } else {
        (*internal_function).T = 0 as uint32_t;
    }
    memset(
        &raw mut (*internal_function).reserved as *mut *mut ::core::ffi::c_void
            as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        (ZEND_MAX_RESERVED_RESOURCES as size_t)
            .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t),
    );
    while crate::zend_type_core::ptr_is_present((*ptr).fname.is_null()) {
        fname_len = strlen((*ptr).fname);
        (*internal_function).handler = (*ptr).handler;
        (*internal_function).doc_comment = (if crate::zend_type_core::ptr_is_present((*ptr).doc_comment.is_null()) {
            zend_string_init_interned.expect("non-null function pointer")(
                (*ptr).doc_comment,
                strlen((*ptr).doc_comment),
                1 as ::core::ffi::c_int != 0,
            )
        } else {
            ::core::ptr::null_mut::<zend_string>()
        }) as *mut zend_string;
        (*internal_function).function_name = zend_string_init_interned
            .expect("non-null function pointer")(
            (*ptr).fname,
            fname_len,
            1 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        (*internal_function).scope = scope;
        (*internal_function).prototype = ::core::ptr::null_mut::<zend_function>();
        (*internal_function).prop_info = ::core::ptr::null::<zend_property_info>();
        (*internal_function).attributes = ::core::ptr::null_mut::<HashTable>();
        if type_0 == MODULE_TEMPORARY {
            (*internal_function).frameless_function_infos =
                ::core::ptr::null::<zend_frameless_function_info>();
        } else {
            (*internal_function).frameless_function_infos = (*ptr).frameless_function_infos;
        }
        if executor_globals.active {
            (*internal_function).run_time_cache__ptr = zend_arena_calloc(
                &raw mut compiler_globals.arena,
                1 as size_t,
                zend_internal_run_time_cache_reserved_size(),
            )
                as *mut *mut ::core::ffi::c_void;
        } else {
            (*internal_function).run_time_cache__ptr =
                ::core::ptr::null_mut::<*mut ::core::ffi::c_void>();
        }
        if crate::zend_type_core::value_is_nonzero((*ptr).flags) {
            if crate::zend_type_core::flags_are_clear((*ptr).flags, ZEND_ACC_PPP_MASK as uint32_t) {
                if (*ptr).flags != ZEND_ACC_DEPRECATED as uint32_t && crate::zend_type_core::ptr_is_present(scope.is_null()) {
                    zend_error(
                        error_type,
                        b"Invalid access level for %s::%s() - access must be exactly one of public, protected or private\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        &raw mut (*(*scope).name).val as *mut ::core::ffi::c_char,
                        (*ptr).fname,
                    );
                }
                (*internal_function).fn_flags = ZEND_ACC_PUBLIC as uint32_t | (*ptr).flags;
            } else {
                (*internal_function).fn_flags = (*ptr).flags;
            }
        } else {
            (*internal_function).fn_flags = ZEND_ACC_PUBLIC as uint32_t;
        }
        if crate::zend_type_core::ptr_is_present((*ptr).arg_info.is_null()) {
            let mut info: *mut zend_internal_function_info =
                (*ptr).arg_info as *mut zend_internal_function_info;
            (*internal_function).arg_info = ((*ptr).arg_info as *mut zend_internal_arg_info)
                .offset(1 as ::core::ffi::c_int as isize);
            (*internal_function).num_args = (*ptr).num_args;
            if (*info).required_num_args == -(1 as ::core::ffi::c_int) as uintptr_t {
                (*internal_function).required_num_args = (*ptr).num_args;
            } else {
                (*internal_function).required_num_args = (*info).required_num_args as uint32_t;
            }
            if (*info).type_0.type_mask >> _ZEND_SEND_MODE_SHIFT & 3 as uint32_t != 0 {
                (*internal_function).fn_flags |= ZEND_ACC_RETURN_REFERENCE as uint32_t;
            }
            if (*(*ptr).arg_info.offset((*ptr).num_args as isize))
                .type_0
                .type_mask
                & _ZEND_IS_VARIADIC_BIT as uint32_t
                != 0 as uint32_t
            {
                (*internal_function).fn_flags |= ZEND_ACC_VARIADIC as uint32_t;
                (*internal_function).num_args = (*internal_function).num_args.wrapping_sub(1);
            }
            if (*info).type_0.type_mask & _ZEND_TYPE_MASK as uint32_t != 0 as uint32_t {
                if (*info).type_0.type_mask & _ZEND_TYPE_NAME_BIT as uint32_t != 0 as uint32_t {
                    let mut type_name: *const ::core::ffi::c_char =
                        (*info).type_0.ptr as *const ::core::ffi::c_char;
                    if crate::zend_type_core::ptr_is_absent(scope.is_null())
                        && (strcasecmp(
                            type_name,
                            b"self\0" as *const u8 as *const ::core::ffi::c_char,
                        ) == 0
                            || strcasecmp(
                                type_name,
                                b"parent\0" as *const u8 as *const ::core::ffi::c_char,
                            ) == 0)
                    {
                        zend_error_noreturn(
                            E_CORE_ERROR,
                            b"Cannot declare a return type of %s outside of a class scope\0"
                                as *const u8
                                as *const ::core::ffi::c_char,
                            type_name,
                        );
                    }
                }
                (*internal_function).fn_flags |= ZEND_ACC_HAS_RETURN_TYPE as uint32_t;
            }
        } else {
            zend_error(
                E_CORE_WARNING,
                b"Missing arginfo for %s%s%s()\0" as *const u8 as *const ::core::ffi::c_char,
                if crate::zend_type_core::ptr_is_present(scope.is_null()) {
                    &raw mut (*(*scope).name).val as *mut ::core::ffi::c_char
                        as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
                if crate::zend_type_core::ptr_is_present(scope.is_null()) {
                    b"::\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
                (*ptr).fname,
            );
            (*internal_function).arg_info = ::core::ptr::null_mut::<zend_internal_arg_info>();
            (*internal_function).num_args = 0 as uint32_t;
            (*internal_function).required_num_args = 0 as uint32_t;
        }
        if crate::zend_type_core::ptr_is_present(scope.is_null())
            && ((*(*internal_function).function_name).len
                == (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as usize)
                    .wrapping_sub(1 as usize)
                && zend_binary_strcasecmp(
                    &raw mut (*(*internal_function).function_name).val as *mut ::core::ffi::c_char,
                    (*(*internal_function).function_name).len,
                    b"__tostring\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
                        .wrapping_sub(1 as size_t),
                ) == 0)
            && crate::zend_type_core::flags_are_clear((*internal_function).fn_flags, ZEND_ACC_HAS_RETURN_TYPE as uint32_t)
        {
            zend_error(
                E_CORE_WARNING,
                b"%s::__toString() implemented without string return type\0" as *const u8
                    as *const ::core::ffi::c_char,
                &raw mut (*(*scope).name).val as *mut ::core::ffi::c_char,
            );
            (*internal_function).arg_info = (&raw const arg_info_toString
                as *const zend_internal_arg_info
                as *mut zend_internal_arg_info)
                .offset(1 as ::core::ffi::c_int as isize);
            (*internal_function).fn_flags |= ZEND_ACC_HAS_RETURN_TYPE as uint32_t;
            (*internal_function).required_num_args = 0 as uint32_t;
            (*internal_function).num_args = (*internal_function).required_num_args;
        }
        zend_set_function_arg_flags(internal_function as *mut zend_function);
        if crate::zend_type_core::flags_any_set((*ptr).flags, ZEND_ACC_ABSTRACT as uint32_t) {
            if crate::zend_type_core::ptr_is_present(scope.is_null()) {
                (*scope).ce_flags |= ZEND_ACC_IMPLICIT_ABSTRACT_CLASS as uint32_t;
                if crate::zend_type_core::flags_are_clear((*scope).ce_flags, ZEND_ACC_INTERFACE as uint32_t) {
                    (*scope).ce_flags |= ZEND_ACC_EXPLICIT_ABSTRACT_CLASS as uint32_t;
                }
            }
            if crate::zend_type_core::flags_any_set((*ptr).flags, ZEND_ACC_STATIC as uint32_t)
                && (crate::zend_type_core::ptr_is_absent(scope.is_null()) || crate::zend_type_core::flags_are_clear((*scope).ce_flags, ZEND_ACC_INTERFACE as uint32_t))
            {
                zend_error(
                    error_type,
                    b"Static function %s%s%s() cannot be abstract\0" as *const u8
                        as *const ::core::ffi::c_char,
                    if crate::zend_type_core::ptr_is_present(scope.is_null()) {
                        &raw mut (*(*scope).name).val as *mut ::core::ffi::c_char
                            as *const ::core::ffi::c_char
                    } else {
                        b"\0" as *const u8 as *const ::core::ffi::c_char
                    },
                    if crate::zend_type_core::ptr_is_present(scope.is_null()) {
                        b"::\0" as *const u8 as *const ::core::ffi::c_char
                    } else {
                        b"\0" as *const u8 as *const ::core::ffi::c_char
                    },
                    (*ptr).fname,
                );
            }
        } else {
            if crate::zend_type_core::ptr_is_present(scope.is_null()) && crate::zend_type_core::flags_any_set((*scope).ce_flags, ZEND_ACC_INTERFACE as uint32_t) {
                zend_error(
                    error_type,
                    b"Interface %s cannot contain non abstract method %s()\0" as *const u8
                        as *const ::core::ffi::c_char,
                    &raw mut (*(*scope).name).val as *mut ::core::ffi::c_char,
                    (*ptr).fname,
                );
                return FAILURE;
            }
            if (*internal_function).handler.is_none() {
                zend_error(
                    error_type,
                    b"Method %s%s%s() cannot be a NULL function\0" as *const u8
                        as *const ::core::ffi::c_char,
                    if crate::zend_type_core::ptr_is_present(scope.is_null()) {
                        &raw mut (*(*scope).name).val as *mut ::core::ffi::c_char
                            as *const ::core::ffi::c_char
                    } else {
                        b"\0" as *const u8 as *const ::core::ffi::c_char
                    },
                    if crate::zend_type_core::ptr_is_present(scope.is_null()) {
                        b"::\0" as *const u8 as *const ::core::ffi::c_char
                    } else {
                        b"\0" as *const u8 as *const ::core::ffi::c_char
                    },
                    (*ptr).fname,
                );
                zend_unregister_functions(functions, count, target_function_table);
                return FAILURE;
            }
        }
        lowercase_name = zend_string_tolower_ex(
            (*internal_function).function_name,
            type_0 == MODULE_PERSISTENT,
        );
        lowercase_name = zend_new_interned_string.expect("non-null function pointer")(
            lowercase_name as *mut zend_string,
        ) as *mut zend_string;
        reg_function = malloc(::core::mem::size_of::<zend_internal_function>() as size_t)
            as *mut zend_internal_function;
        memcpy(
            reg_function as *mut ::core::ffi::c_void,
            &raw mut function as *const ::core::ffi::c_void,
            ::core::mem::size_of::<zend_internal_function>() as size_t,
        );
        if zend_hash_add_ptr(
            target_function_table,
            lowercase_name as *mut zend_string,
            reg_function as *mut ::core::ffi::c_void,
        )
        .is_null()
        {
            unload = 1 as ::core::ffi::c_int;
            free(reg_function as *mut ::core::ffi::c_void);
            zend_string_release(lowercase_name as *mut zend_string);
            break;
        } else {
            if crate::zend_type_core::ptr_is_present((*reg_function).frameless_function_infos.is_null()) {
                let mut flf_info: *const zend_frameless_function_info =
                    (*reg_function).frameless_function_infos;
                while crate::zend_type_core::ptr_is_present((*flf_info).handler.is_null()) {
                    if zend_flf_count == zend_flf_capacity {
                        if crate::zend_type_core::value_is_zero(zend_flf_capacity) {
                            zend_flf_capacity = 8 as size_t;
                        } else {
                            zend_flf_capacity = zend_flf_capacity.wrapping_mul(2 as size_t);
                        }
                        zend_flf_handlers = realloc(
                            zend_flf_handlers as *mut ::core::ffi::c_void,
                            zend_flf_capacity.wrapping_add(1 as size_t).wrapping_mul(
                                ::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t,
                            ),
                        )
                            as *mut *mut ::core::ffi::c_void;
                        zend_flf_functions = realloc(
                            zend_flf_functions as *mut ::core::ffi::c_void,
                            zend_flf_capacity.wrapping_add(1 as size_t).wrapping_mul(
                                ::core::mem::size_of::<*mut zend_function>() as size_t,
                            ),
                        ) as *mut *mut zend_function;
                    }
                    let ref mut fresh11 = *zend_flf_handlers.offset(zend_flf_count as isize);
                    *fresh11 = (*flf_info).handler;
                    let ref mut fresh12 = *zend_flf_functions.offset(zend_flf_count as isize);
                    *fresh12 = reg_function as *mut zend_function;
                    zend_flf_count = zend_flf_count.wrapping_add(1);
                    flf_info = flf_info.offset(1);
                }
                let ref mut fresh13 = *zend_flf_handlers.offset(zend_flf_count as isize);
                *fresh13 = NULL;
                let ref mut fresh14 = *zend_flf_functions.offset(zend_flf_count as isize);
                *fresh14 = ::core::ptr::null_mut::<zend_function>();
            }
            let mut num_args: uint32_t = (*reg_function).num_args;
            if crate::zend_type_core::flags_any_set((*reg_function).fn_flags, ZEND_ACC_VARIADIC as uint32_t) {
                num_args = num_args.wrapping_add(1);
            }
            if crate::zend_type_core::ptr_is_present((*reg_function).arg_info.is_null()) && crate::zend_type_core::value_is_nonzero(num_args) {
                let mut i: uint32_t = 0;
                i = 0 as uint32_t;
                while i < num_args {
                    let mut arg_info: *mut zend_internal_arg_info =
                        (*reg_function).arg_info.offset(i as isize) as *mut zend_internal_arg_info;
                    if (*arg_info).type_0.type_mask & _ZEND_TYPE_MASK as uint32_t != 0 as uint32_t {
                        (*reg_function).fn_flags |= ZEND_ACC_HAS_TYPE_HINTS as uint32_t;
                    }
                    i = i.wrapping_add(1);
                }
            }
            if crate::zend_type_core::ptr_is_present((*reg_function).arg_info.is_null())
                && (*reg_function).fn_flags
                    & (ZEND_ACC_HAS_RETURN_TYPE | ZEND_ACC_HAS_TYPE_HINTS) as uint32_t
                    != 0
            {
                let mut i_0: uint32_t = 0;
                let mut arg_info_0: *mut zend_internal_arg_info = (*reg_function)
                    .arg_info
                    .offset(-(1 as ::core::ffi::c_int as isize));
                let mut new_arg_info: *mut zend_internal_arg_info =
                    ::core::ptr::null_mut::<zend_internal_arg_info>();
                num_args = num_args.wrapping_add(1);
                new_arg_info = malloc(
                    (::core::mem::size_of::<zend_internal_arg_info>() as size_t)
                        .wrapping_mul(num_args as size_t),
                ) as *mut zend_internal_arg_info;
                memcpy(
                    new_arg_info as *mut ::core::ffi::c_void,
                    arg_info_0 as *const ::core::ffi::c_void,
                    (::core::mem::size_of::<zend_internal_arg_info>() as size_t)
                        .wrapping_mul(num_args as size_t),
                );
                (*reg_function).arg_info = new_arg_info.offset(1 as ::core::ffi::c_int as isize);
                i_0 = 0 as uint32_t;
                while i_0 < num_args {
                    if (*new_arg_info.offset(i_0 as isize)).type_0.type_mask
                        & _ZEND_TYPE_LITERAL_NAME_BIT as uint32_t
                        != 0 as uint32_t
                    {
                        let mut class_name: *const ::core::ffi::c_char =
                            (*new_arg_info.offset(i_0 as isize)).type_0.ptr
                                as *const ::core::ffi::c_char;
                        let ref mut fresh15 = (*new_arg_info.offset(i_0 as isize)).type_0.type_mask;
                        *fresh15 = (*fresh15 as ::core::ffi::c_uint & !_ZEND_TYPE_LITERAL_NAME_BIT)
                            as uint32_t;
                        let mut num_types: size_t = 1 as size_t;
                        let mut p: *const ::core::ffi::c_char = class_name;
                        loop {
                            p = strchr(p, '|' as i32);
                            if crate::zend_type_core::ptr_is_absent(p.is_null()) {
                                break;
                            }
                            num_types = num_types.wrapping_add(1);
                            p = p.offset(1);
                        }
                        if crate::zend_type_core::value_is_one(num_types) {
                            let mut str: *mut zend_string =
                                zend_string_init_interned.expect("non-null function pointer")(
                                    class_name,
                                    strlen(class_name),
                                    1 as ::core::ffi::c_int != 0,
                                ) as *mut zend_string;
                            zend_alloc_ce_cache(str as *mut zend_string);
                            let ref mut fresh16 = (*new_arg_info.offset(i_0 as isize)).type_0.ptr;
                            *fresh16 = str as *mut ::core::ffi::c_void;
                            let ref mut fresh17 =
                                (*new_arg_info.offset(i_0 as isize)).type_0.type_mask;
                            *fresh17 =
                                (*fresh17 as ::core::ffi::c_uint | _ZEND_TYPE_NAME_BIT) as uint32_t;
                        } else {
                            let mut list: *mut zend_type_list =
                                malloc(
                                    (::core::mem::size_of::<zend_type_list>() as size_t)
                                        .wrapping_add(
                                            num_types.wrapping_sub(1 as size_t).wrapping_mul(
                                                ::core::mem::size_of::<zend_type>() as size_t,
                                            ),
                                        ),
                                ) as *mut zend_type_list;
                            (*list).num_types = num_types as uint32_t;
                            let ref mut fresh18 = (*new_arg_info.offset(i_0 as isize)).type_0.ptr;
                            *fresh18 = list as *mut ::core::ffi::c_void;
                            let ref mut fresh19 =
                                (*new_arg_info.offset(i_0 as isize)).type_0.type_mask;
                            *fresh19 = (*fresh19 as ::core::ffi::c_uint & !_ZEND_TYPE_KIND_MASK)
                                as uint32_t;
                            let ref mut fresh20 =
                                (*new_arg_info.offset(i_0 as isize)).type_0.type_mask;
                            *fresh20 = (*fresh20 as ::core::ffi::c_uint
                                | (1 as ::core::ffi::c_uint) << 22 as ::core::ffi::c_int)
                                as uint32_t;
                            let ref mut fresh21 =
                                (*new_arg_info.offset(i_0 as isize)).type_0.type_mask;
                            *fresh21 = (*fresh21 as ::core::ffi::c_uint | _ZEND_TYPE_UNION_BIT)
                                as uint32_t;
                            let mut start: *const ::core::ffi::c_char = class_name;
                            let mut j: uint32_t = 0 as uint32_t;
                            loop {
                                let mut end: *const ::core::ffi::c_char = strchr(start, '|' as i32);
                                let mut str_0: *mut zend_string =
                                    zend_string_init_interned.expect("non-null function pointer")(
                                        start,
                                        if crate::zend_type_core::ptr_is_present(end.is_null()) {
                                            end.offset_from(start) as ::core::ffi::c_long as size_t
                                        } else {
                                            strlen(start)
                                        },
                                        1 as ::core::ffi::c_int != 0,
                                    ) as *mut zend_string;
                                zend_alloc_ce_cache(str_0 as *mut zend_string);
                                *(&raw mut (*list).types as *mut zend_type).offset(j as isize) =
                                    zend_type {
                                        ptr: str_0 as *mut ::core::ffi::c_void,
                                        type_mask: (1 as uint32_t) << 24 as ::core::ffi::c_int
                                            | (if 0 as ::core::ffi::c_int != 0 {
                                                _ZEND_TYPE_NULLABLE_BIT as uint32_t
                                            } else {
                                                0 as uint32_t
                                            })
                                            | 0 as uint32_t,
                                    };
                                if crate::zend_type_core::ptr_is_absent(end.is_null()) {
                                    break;
                                }
                                start = end.offset(1 as ::core::ffi::c_int as isize);
                                j = j.wrapping_add(1);
                            }
                        }
                    }
                    if (*new_arg_info.offset(i_0 as isize)).type_0.type_mask
                        & _ZEND_TYPE_ITERABLE_BIT as uint32_t
                        != 0 as uint32_t
                    {
                        let mut legacy_iterable: zend_type = zend_type {
                            ptr: *zend_known_strings
                                .offset(ZEND_STR_TRAVERSABLE as ::core::ffi::c_int as isize)
                                as *mut ::core::ffi::c_void,
                            type_mask: (1 as uint32_t) << 24 as ::core::ffi::c_int
                                | ((*new_arg_info.offset(i_0 as isize)).type_0.type_mask
                                    | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int)
                                        as uint32_t),
                        };
                        (*new_arg_info.offset(i_0 as isize)).type_0 = legacy_iterable;
                    }
                    zend_normalize_internal_type(
                        &raw mut (*new_arg_info.offset(i_0 as isize)).type_0,
                    );
                    i_0 = i_0.wrapping_add(1);
                }
            }
            if crate::zend_type_core::ptr_is_present(scope.is_null()) {
                zend_check_magic_method_implementation(
                    scope,
                    reg_function as *mut zend_function,
                    lowercase_name,
                    E_CORE_ERROR,
                );
                zend_add_magic_method(scope, reg_function as *mut zend_function, lowercase_name);
            }
            ptr = ptr.offset(1);
            count += 1;
            zend_string_release(lowercase_name as *mut zend_string);
        }
    }
    if crate::zend_type_core::value_is_nonzero(unload) {
        while crate::zend_type_core::ptr_is_present((*ptr).fname.is_null()) {
            fname_len = strlen((*ptr).fname);
            lowercase_name =
                zend_string_alloc(fname_len, 0 as ::core::ffi::c_int != 0) as *mut zend_string;
            zend_str_tolower_copy(
                &raw mut (*lowercase_name).val as *mut ::core::ffi::c_char,
                (*ptr).fname,
                fname_len,
            );
            if zend_hash_exists(target_function_table, lowercase_name as *mut zend_string) {
                zend_error(
                    error_type,
                    b"Function registration failed - duplicate name - %s%s%s\0" as *const u8
                        as *const ::core::ffi::c_char,
                    if crate::zend_type_core::ptr_is_present(scope.is_null()) {
                        &raw mut (*(*scope).name).val as *mut ::core::ffi::c_char
                            as *const ::core::ffi::c_char
                    } else {
                        b"\0" as *const u8 as *const ::core::ffi::c_char
                    },
                    if crate::zend_type_core::ptr_is_present(scope.is_null()) {
                        b"::\0" as *const u8 as *const ::core::ffi::c_char
                    } else {
                        b"\0" as *const u8 as *const ::core::ffi::c_char
                    },
                    (*ptr).fname,
                );
            }
            zend_string_efree(lowercase_name as *mut zend_string);
            ptr = ptr.offset(1);
        }
        zend_unregister_functions(functions, count, target_function_table);
        return FAILURE;
    }
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn zend_unregister_functions(
    mut functions: *const zend_function_entry,
    mut count: ::core::ffi::c_int,
    mut function_table: *mut HashTable,
) {
    let mut ptr: *const zend_function_entry = functions;
    let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut target_function_table: *mut HashTable = function_table;
    let mut lowercase_name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut fname_len: size_t = 0;
    if crate::zend_type_core::ptr_is_absent(target_function_table.is_null()) {
        target_function_table = compiler_globals.function_table;
    }
    while crate::zend_type_core::ptr_is_present((*ptr).fname.is_null()) {
        if count != -(1 as ::core::ffi::c_int) && i >= count {
            break;
        }
        fname_len = strlen((*ptr).fname);
        lowercase_name =
            zend_string_alloc(fname_len, 0 as ::core::ffi::c_int != 0) as *mut zend_string;
        zend_str_tolower_copy(
            &raw mut (*lowercase_name).val as *mut ::core::ffi::c_char,
            (*ptr).fname,
            fname_len,
        );
        zend_hash_del(target_function_table, lowercase_name as *mut zend_string);
        zend_string_efree(lowercase_name as *mut zend_string);
        ptr = ptr.offset(1);
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_startup_module(mut module: *mut zend_module_entry) -> zend_result {
    module = zend_register_internal_module(module);
    if crate::zend_type_core::ptr_is_present(module.is_null())
        && zend_startup_module_ex(module) as ::core::ffi::c_int == SUCCESS as ::core::ffi::c_int
    {
        return SUCCESS;
    }
    return FAILURE;
}
#[no_mangle]
pub unsafe extern "C" fn zend_get_module_started(
    mut module_name: *const ::core::ffi::c_char,
) -> zend_result {
    let mut module: *mut zend_module_entry = ::core::ptr::null_mut::<zend_module_entry>();
    module = zend_hash_str_find_ptr(&raw mut module_registry, module_name, strlen(module_name))
        as *mut zend_module_entry;
    return (if crate::zend_type_core::ptr_is_present(module.is_null()) && crate::zend_type_core::value_is_nonzero((*module).module_started) {
        SUCCESS as ::core::ffi::c_int
    } else {
        FAILURE as ::core::ffi::c_int
    }) as zend_result;
}
unsafe extern "C" fn clean_module_classes(mut module_number: ::core::ffi::c_int) {
    let mut bucket: *mut Bucket = ::core::ptr::null_mut::<Bucket>();
    let mut __ht: *mut HashTable = executor_globals.class_table;
    let mut _idx: uint32_t = (*__ht).nNumUsed;
    let mut _p: *mut Bucket = (*__ht).c2rust_unnamed.arData.offset(_idx as isize);
    let mut _z: *mut zval = ::core::ptr::null_mut::<zval>();
    _idx = (*__ht).nNumUsed;
    while crate::zend_type_core::value_is_positive(_idx) {
        _p = _p.offset(-1);
        _z = &raw mut (*_p).val as *mut zval;
        if 0 as ::core::ffi::c_int != 0 && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT {
            _z = (*_z).value.zv as *mut zval;
        }
        if !((crate::zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0)
        {
            bucket = _p;
            let mut ce: *mut zend_class_entry = (*bucket).val.value.ce as *mut zend_class_entry;
            if (*ce).type_0 as ::core::ffi::c_int == ZEND_INTERNAL_CLASS
                && (*(*ce).info.internal.module).module_number == module_number
            {
                zend_hash_del_bucket(executor_globals.class_table, bucket);
            }
        }
        _idx = _idx.wrapping_sub(1);
    }
}
unsafe extern "C" fn clean_module_function(
    mut el: *mut zval,
    mut arg: *mut ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut fe: *mut zend_function = (*el).value.ptr as *mut zend_function;
    let mut module: *mut zend_module_entry = arg as *mut zend_module_entry;
    if (*fe).common.type_0 as ::core::ffi::c_int == ZEND_INTERNAL_FUNCTION
        && (*fe).internal_function.module == module
    {
        return ZEND_HASH_APPLY_REMOVE;
    } else {
        return ZEND_HASH_APPLY_KEEP;
    };
}
unsafe extern "C" fn clean_module_functions(mut module: *mut zend_module_entry) {
    zend_hash_apply_with_argument(
        compiler_globals.function_table,
        Some(
            clean_module_function
                as unsafe extern "C" fn(*mut zval, *mut ::core::ffi::c_void) -> ::core::ffi::c_int,
        ),
        module as *mut ::core::ffi::c_void,
    );
}
#[no_mangle]
pub unsafe extern "C" fn module_destructor(mut module: *mut zend_module_entry) {
    if (*module).type_0 as ::core::ffi::c_int == MODULE_TEMPORARY {
        zend_clean_module_rsrc_dtors((*module).module_number);
        clean_module_constants((*module).module_number);
        clean_module_classes((*module).module_number);
    }
    if crate::zend_type_core::value_is_nonzero((*module).module_started) && (*module).module_shutdown_func.is_some() {
        (*module)
            .module_shutdown_func
            .expect("non-null function pointer")(
            (*module).type_0 as ::core::ffi::c_int,
            (*module).module_number,
        );
    }
    if crate::zend_type_core::value_is_nonzero((*module).module_started)
        && (*module).module_shutdown_func.is_none()
        && (*module).type_0 as ::core::ffi::c_int == MODULE_TEMPORARY
    {
        zend_unregister_ini_entries_ex(
            (*module).module_number,
            (*module).type_0 as ::core::ffi::c_int,
        );
    }
    if crate::zend_type_core::value_is_nonzero((*module).globals_size) {
        if (*module).globals_dtor.is_some() {
            (*module).globals_dtor.expect("non-null function pointer")((*module).globals_ptr);
        }
    }
    (*module).module_started = 0 as ::core::ffi::c_int;
    if (*module).type_0 as ::core::ffi::c_int == MODULE_TEMPORARY && crate::zend_type_core::ptr_is_present((*module).functions.is_null())
    {
        zend_unregister_functions(
            (*module).functions as *const zend_function_entry,
            -(1 as ::core::ffi::c_int),
            ::core::ptr::null_mut::<HashTable>(),
        );
        clean_module_functions(module);
    }
}
#[no_mangle]
pub unsafe extern "C" fn module_registry_unload(mut module: *const zend_module_entry) {
    if getenv(b"ZEND_DONT_UNLOAD_MODULES\0" as *const u8 as *const ::core::ffi::c_char).is_null() {
        dlclose((*module).handle);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_activate_modules() {
    let mut p: *mut *mut zend_module_entry = module_request_startup_handlers;
    while crate::zend_type_core::ptr_is_present((*p).is_null()) {
        let mut module: *mut zend_module_entry = *p;
        if (*module)
            .request_startup_func
            .expect("non-null function pointer")(
            (*module).type_0 as ::core::ffi::c_int,
            (*module).module_number,
        ) as ::core::ffi::c_int
            == FAILURE as ::core::ffi::c_int
        {
            zend_error(
                E_WARNING,
                b"request_startup() for %s module failed\0" as *const u8
                    as *const ::core::ffi::c_char,
                (*module).name,
            );
            exit(1 as ::core::ffi::c_int);
        }
        p = p.offset(1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_deactivate_modules() {
    executor_globals.current_execute_data = ::core::ptr::null_mut::<_zend_execute_data>();
    if executor_globals.full_tables_cleanup {
        let mut module: *mut zend_module_entry = ::core::ptr::null_mut::<zend_module_entry>();
        let mut __ht: *mut HashTable = &raw mut module_registry;
        let mut _idx: uint32_t = (*__ht).nNumUsed;
        let mut _p: *mut Bucket = (*__ht).c2rust_unnamed.arData.offset(_idx as isize);
        let mut _z: *mut zval = ::core::ptr::null_mut::<zval>();
        _idx = (*__ht).nNumUsed;
        while crate::zend_type_core::value_is_positive(_idx) {
            _p = _p.offset(-1);
            _z = &raw mut (*_p).val as *mut zval;
            if 0 as ::core::ffi::c_int != 0
                && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT
            {
                _z = (*_z).value.zv as *mut zval;
            }
            if !((crate::zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0)
            {
                module = (*_z).value.ptr as *mut zend_module_entry;
                if (*module).request_shutdown_func.is_some() {
                    let mut __orig_bailout: *mut sigjmp_buf = executor_globals.bailout;
                    let mut __bailout: sigjmp_buf = [__jmp_buf_tag {
                        __jmpbuf: [0; 8],
                        __mask_was_saved: 0,
                        __saved_mask: __sigset_t { __val: [0; 16] },
                    }; 1];
                    executor_globals.bailout = &raw mut __bailout;
                    if __sigsetjmp(
                        &raw mut __bailout as *mut __jmp_buf_tag,
                        0 as ::core::ffi::c_int,
                    ) == 0 as ::core::ffi::c_int
                    {
                        (*module)
                            .request_shutdown_func
                            .expect("non-null function pointer")(
                            (*module).type_0 as ::core::ffi::c_int,
                            (*module).module_number,
                        );
                    } else {
                        executor_globals.bailout = __orig_bailout;
                        _exit(1 as ::core::ffi::c_int);
                    }
                    executor_globals.bailout = __orig_bailout;
                }
            }
            _idx = _idx.wrapping_sub(1);
        }
    } else {
        let mut p: *mut *mut zend_module_entry = module_request_shutdown_handlers;
        while crate::zend_type_core::ptr_is_present((*p).is_null()) {
            let mut module_0: *mut zend_module_entry = *p;
            let mut __orig_bailout_0: *mut sigjmp_buf = executor_globals.bailout;
            let mut __bailout_0: sigjmp_buf = [__jmp_buf_tag {
                __jmpbuf: [0; 8],
                __mask_was_saved: 0,
                __saved_mask: __sigset_t { __val: [0; 16] },
            }; 1];
            executor_globals.bailout = &raw mut __bailout_0;
            if __sigsetjmp(
                &raw mut __bailout_0 as *mut __jmp_buf_tag,
                0 as ::core::ffi::c_int,
            ) == 0 as ::core::ffi::c_int
            {
                (*module_0)
                    .request_shutdown_func
                    .expect("non-null function pointer")(
                    (*module_0).type_0 as ::core::ffi::c_int,
                    (*module_0).module_number,
                );
            } else {
                executor_globals.bailout = __orig_bailout_0;
                _exit(1 as ::core::ffi::c_int);
            }
            executor_globals.bailout = __orig_bailout_0;
            p = p.offset(1);
        }
    };
}
// Round 548 (hand-written, not in upstream): the harness mirrors
// zend_deactivate_modules by calling the built-in modules'
// RSHUTDOWN functions individually, so it cannot call the
// translated zend_deactivate_modules (that would double-run
// them). Temporary modules loaded with dl() this request are
// not in that hand list; this runs only their
// request_shutdown_func, in the same reverse-registry order
// C's full-tables-cleanup branch uses (zend_API.c
// zend_deactivate_modules). Their removal from the registry
// is zend_post_deactivate_modules' tail cleanup, called by
// the harness when EG(full_tables_cleanup) is set (dl() sets
// it, ext/standard/dl.c).
// Round 549: process-exit MSHUTDOWN for shared (dlopen'd)
// modules. C runs every module's MSHUTDOWN in module_destructor
// (zend_API.c) during zend_shutdown; the harness mirrors builtin
// lifecycles by hand and never called any MSHUTDOWN, so a shared
// extension's shutdown output/cleanup never ran (ext/zend_test
// gh8575: "[zend_test] MSHUTDOWN" on stderr). Scope to modules
// with a dlopen handle that started and are persistent:
// builtins (handle NULL, harness-mirrored) and temporary dl()
// modules (already cleaned per request, round 548) are skipped.
// Reverse registry order, like zend_hash_destroy's reverse walk
// in C. Called by the php/php-cgi bins at process exit, after
// output is printed, so stderr ordering matches C.
pub unsafe fn zend_shutdown_shared_modules() {
    let ht: *mut HashTable = &raw mut module_registry;
    if crate::zend_type_core::ptr_is_absent((*ht).c2rust_unnamed.arData.is_null()) {
        return;
    }
    let mut idx: uint32_t = (*ht).nNumUsed;
    while crate::zend_type_core::value_is_positive(idx) {
        idx -= 1;
        let bucket = (*ht).c2rust_unnamed.arData.offset(idx as isize);
        let zv = &raw mut (*bucket).val as *mut zval;
        if crate::zend_type_core::value_is_zero(zval_get_type(zv) as ::core::ffi::c_int) {
            continue;
        }
        let module = (*zv).value.ptr as *mut zend_module_entry;
        if crate::zend_type_core::ptr_is_absent(module.is_null())
            || crate::zend_type_core::ptr_is_absent((*module).handle.is_null())
            || crate::zend_type_core::value_is_zero((*module).module_started)
            || (*module).type_0 as ::core::ffi::c_int == MODULE_TEMPORARY
        {
            continue;
        }
        if let Some(f) = (*module).module_shutdown_func {
            f(
                (*module).type_0 as ::core::ffi::c_int,
                (*module).module_number,
            );
        }
        if crate::zend_type_core::value_is_nonzero((*module).globals_size) {
            if let Some(dtor) = (*module).globals_dtor {
                dtor((*module).globals_ptr);
            }
        }
        (*module).module_started = 0;
    }
}
pub unsafe fn zend_deactivate_temporary_modules() {
    let ht: *mut HashTable = &raw mut module_registry;
    let mut idx: uint32_t = (*ht).nNumUsed;
    while crate::zend_type_core::value_is_positive(idx) {
        idx -= 1;
        let bucket = (*ht).c2rust_unnamed.arData.offset(idx as isize);
        let zv = &raw mut (*bucket).val as *mut zval;
        if crate::zend_type_core::value_is_zero(zval_get_type(zv) as ::core::ffi::c_int) {
            continue;
        }
        let module = (*zv).value.ptr as *mut zend_module_entry;
        if (*module).type_0 as ::core::ffi::c_int != MODULE_TEMPORARY {
            continue;
        }
        if let Some(f) = (*module).request_shutdown_func {
            f(
                (*module).type_0 as ::core::ffi::c_int,
                (*module).module_number,
            );
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_unload_modules() {
    let mut modules: *mut *mut zend_module_entry = modules_dl_loaded;
    while crate::zend_type_core::ptr_is_present((*modules).is_null()) {
        module_registry_unload(*modules);
        modules = modules.offset(1);
    }
    free(modules_dl_loaded as *mut ::core::ffi::c_void);
    modules_dl_loaded = ::core::ptr::null_mut::<*mut zend_module_entry>();
}
#[no_mangle]
pub unsafe extern "C" fn zend_post_deactivate_modules() {
    if executor_globals.full_tables_cleanup {
        let mut module: *mut zend_module_entry = ::core::ptr::null_mut::<zend_module_entry>();
        let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
        let mut key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        let mut __ht: *const HashTable = &raw mut module_registry;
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
                module = (*_z).value.ptr as *mut zend_module_entry;
                if (*module).post_deactivate_func.is_some() {
                    (*module)
                        .post_deactivate_func
                        .expect("non-null function pointer")();
                }
            }
            _p = _p.offset(1);
        }
        let mut __ht_0: *mut HashTable = &raw mut module_registry;
        let mut _idx: uint32_t = (*__ht_0).nNumUsed;
        let mut _p_0: *mut Bucket = (*__ht_0).c2rust_unnamed.arData.offset(_idx as isize);
        let mut _z_0: *mut zval = ::core::ptr::null_mut::<zval>();
        _idx = (*__ht_0).nNumUsed;
        while crate::zend_type_core::value_is_positive(_idx) {
            _p_0 = _p_0.offset(-1);
            _z_0 = &raw mut (*_p_0).val as *mut zval;
            if 0 as ::core::ffi::c_int != 0
                && zval_get_type(_z_0) as ::core::ffi::c_int == IS_INDIRECT
            {
                _z_0 = (*_z_0).value.zv as *mut zval;
            }
            if !((crate::zend_type_core::value_is_zero(zval_get_type(_z_0) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0)
            {
                key = (*_p_0).key as *mut zend_string;
                zv = _z_0;
                module = (*zv).value.ptr as *mut zend_module_entry;
                if (*module).type_0 as ::core::ffi::c_int != MODULE_TEMPORARY {
                    break;
                }
                module_destructor(module);
                if crate::zend_type_core::ptr_is_present((*module).handle.is_null()) {
                    module_registry_unload(module);
                }
                zend_string_release_ex(key as *mut zend_string, 0 as ::core::ffi::c_int != 0);
                (*__ht_0).nNumOfElements = (*__ht_0).nNumOfElements.wrapping_sub(1);
                let mut j: uint32_t = _idx.wrapping_sub(1 as uint32_t);
                let mut nIndex: uint32_t =
                    ((*_p_0).h | (*__ht_0).nTableMask as zend_ulong) as uint32_t;
                let mut i: uint32_t = *(*__ht_0)
                    .c2rust_unnamed
                    .arHash
                    .offset(nIndex as int32_t as isize);
                if (j != i) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                    let mut prev: *mut Bucket = (*__ht_0).c2rust_unnamed.arData.offset(i as isize);
                    while (*prev).val.u2.next != j {
                        i = (*prev).val.u2.next;
                        prev = (*__ht_0).c2rust_unnamed.arData.offset(i as isize);
                    }
                    (*prev).val.u2.next = (*_p_0).val.u2.next;
                } else {
                    *(*__ht_0)
                        .c2rust_unnamed
                        .arHash
                        .offset(nIndex as int32_t as isize) = (*_p_0).val.u2.next;
                }
            }
            _idx = _idx.wrapping_sub(1);
        }
        (*__ht_0).nNumUsed = _idx;
    } else {
        let mut p: *mut *mut zend_module_entry = module_post_deactivate_handlers;
        while crate::zend_type_core::ptr_is_present((*p).is_null()) {
            let mut module_0: *mut zend_module_entry = *p;
            (*module_0)
                .post_deactivate_func
                .expect("non-null function pointer")();
            p = p.offset(1);
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn zend_next_free_module() -> ::core::ffi::c_int {
    return zend_hash_num_elements(&raw mut module_registry) as ::core::ffi::c_int;
}
unsafe extern "C" fn do_register_internal_class(
    mut orig_class_entry: *mut zend_class_entry,
    mut ce_flags: uint32_t,
) -> *mut zend_class_entry {
    let mut class_entry: *mut zend_class_entry =
        malloc(::core::mem::size_of::<zend_class_entry>() as size_t) as *mut zend_class_entry;
    let mut lowercase_name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    *class_entry = *orig_class_entry;
    (*class_entry).type_0 = ZEND_INTERNAL_CLASS as ::core::ffi::c_char;
    zend_initialize_class_data(class_entry, 0 as ::core::ffi::c_int != 0);
    zend_alloc_ce_cache((*class_entry).name as *mut zend_string);
    // NOTE (round 9): refresh the ce cache slot for this class name.
    // The harness re-registers internal classes on every
    // request_startup (it has no real MINIT/request lifecycle and
    // rebuilds the class table fresh each time), but the ce cache
    // slot stored in the interned class-name string survives across
    // requests: the first `new DateTimeZone` fills it with the first
    // entry, and `zend_alloc_ce_cache` returns early on
    // re-registration (zstr_has_ce_cache is already true), so the
    // slot keeps pointing at the stale first entry while the class
    // table and the `date_ce_timezone` global move on to the new
    // entry. `new DateTimeZone` then returns the stale entry and the
    // ZPP check in DateTime::__construct fails with "must be of type
    // ?DateTimeZone, DateTimeZone given". Writing the new entry into
    // the slot here (ZSTR_SET_CE_CACHE, validated as in
    // zend_types.h) is what a fresh lookup would store. Real PHP
    // never re-registers, so this is a no-op there; it only repairs
    // the harness's repeated registration. This covers every
    // internal class, not just the date ones.
    if zstr_has_ce_cache((*class_entry).name as *const zend_string)
        && (zend_gc_refcount(&raw mut (*(*class_entry).name).gc)
            .wrapping_sub(1 as uint32_t) as usize)
            .wrapping_div(::core::mem::size_of::<*mut ::core::ffi::c_void>() as usize)
            < compiler_globals.map_ptr_last
    {
        *((compiler_globals.map_ptr_base as *mut ::core::ffi::c_char)
            .offset(zend_gc_refcount(&raw mut (*(*class_entry).name).gc) as isize)
            as *mut *mut ::core::ffi::c_void as *mut *mut zend_class_entry) = class_entry;
    }
    (*class_entry).ce_flags = (*orig_class_entry).ce_flags
        | ce_flags
        | ZEND_ACC_CONSTANTS_UPDATED as uint32_t
        | ZEND_ACC_LINKED as uint32_t
        | ZEND_ACC_RESOLVED_PARENT as uint32_t
        | ZEND_ACC_RESOLVED_INTERFACES as uint32_t;
    (*class_entry).info.internal.module =
        executor_globals.current_module as *mut _zend_module_entry;
    if crate::zend_type_core::ptr_is_present((*class_entry).info.internal.builtin_functions.is_null()) {
        zend_register_functions(
            class_entry,
            (*class_entry).info.internal.builtin_functions as *const zend_function_entry,
            &raw mut (*class_entry).function_table,
            (*executor_globals.current_module).type_0 as ::core::ffi::c_int,
        );
    }
    lowercase_name = zend_string_tolower_ex(
        (*orig_class_entry).name,
        (*executor_globals.current_module).type_0 as ::core::ffi::c_int == MODULE_PERSISTENT,
    );
    lowercase_name = zend_new_interned_string.expect("non-null function pointer")(
        lowercase_name as *mut zend_string,
    ) as *mut zend_string;
    zend_hash_update_ptr(
        compiler_globals.class_table,
        lowercase_name as *mut zend_string,
        class_entry as *mut ::core::ffi::c_void,
    );
    zend_string_release_ex(
        lowercase_name as *mut zend_string,
        1 as ::core::ffi::c_int != 0,
    );
    if crate::zend_type_core::ptr_is_present((*class_entry).__tostring.is_null())
        && !zend_string_equals_cstr(
            (*class_entry).name,
            b"Stringable\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
                .wrapping_sub(1 as size_t),
        )
        && crate::zend_type_core::flags_are_clear((*class_entry).ce_flags, ZEND_ACC_TRAIT as uint32_t)
    {
        zend_do_implement_interface(class_entry, zend_ce_stringable);
    }
    return class_entry;
}
#[no_mangle]
pub unsafe extern "C" fn zend_register_internal_class_ex(
    mut class_entry: *mut zend_class_entry,
    mut parent_ce: *mut zend_class_entry,
) -> *mut zend_class_entry {
    return zend_register_internal_class_with_flags(class_entry, parent_ce, 0 as uint32_t);
}
#[no_mangle]
pub unsafe extern "C" fn zend_register_internal_class_with_flags(
    mut class_entry: *mut zend_class_entry,
    mut parent_ce: *mut zend_class_entry,
    mut ce_flags: uint32_t,
) -> *mut zend_class_entry {
    let mut register_class: *mut zend_class_entry =
        do_register_internal_class(class_entry, ce_flags);
    if crate::zend_type_core::ptr_is_present(parent_ce.is_null()) {
        zend_do_inheritance(register_class, parent_ce);
        zend_build_properties_info_table(register_class);
    }
    return register_class;
}
#[no_mangle]
pub unsafe extern "C" fn zend_class_implements(
    mut class_entry: *mut zend_class_entry,
    mut num_interfaces: ::core::ffi::c_int,
    mut args: ...
) {
    let mut interface_entry: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
    let mut interface_list: VaListImpl;
    interface_list = VaListImpl::from_va_list(args.clone());
    loop {
        let fresh35 = num_interfaces;
        num_interfaces = num_interfaces - 1;
        if !(crate::zend_type_core::value_is_nonzero(fresh35)) {
            break;
        }
        interface_entry = interface_list.arg::<*mut zend_class_entry>();
        if interface_entry == zend_ce_stringable
            && zend_class_implements_interface(class_entry, zend_ce_stringable)
                as ::core::ffi::c_int
                != 0
        {
            continue;
        }
        zend_do_implement_interface(class_entry, interface_entry);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_register_internal_class(
    mut orig_class_entry: *mut zend_class_entry,
) -> *mut zend_class_entry {
    return do_register_internal_class(orig_class_entry, 0 as uint32_t);
}
#[no_mangle]
pub unsafe extern "C" fn zend_register_internal_interface(
    mut orig_class_entry: *mut zend_class_entry,
) -> *mut zend_class_entry {
    return do_register_internal_class(orig_class_entry, ZEND_ACC_INTERFACE as uint32_t);
}
#[no_mangle]
pub unsafe extern "C" fn zend_register_class_alias_ex(
    mut name: *const ::core::ffi::c_char,
    mut name_len: size_t,
    mut ce: *mut zend_class_entry,
    mut persistent: bool,
) -> zend_result {
    let mut lcname: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut zv: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut ret: *mut zval = ::core::ptr::null_mut::<zval>();
    if crate::zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int)
        && crate::zend_type_core::ptr_is_present(executor_globals.current_module.is_null())
        && (*executor_globals.current_module).type_0 as ::core::ffi::c_int == MODULE_TEMPORARY
    {
        persistent = 0 as ::core::ffi::c_int != 0;
    }
    if *name.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int == '\\' as i32 {
        lcname =
            zend_string_alloc(name_len.wrapping_sub(1 as size_t), persistent) as *mut zend_string;
        zend_str_tolower_copy(
            &raw mut (*lcname).val as *mut ::core::ffi::c_char,
            name.offset(1 as ::core::ffi::c_int as isize),
            name_len.wrapping_sub(1 as size_t),
        );
    } else {
        lcname = zend_string_alloc(name_len, persistent) as *mut zend_string;
        zend_str_tolower_copy(
            &raw mut (*lcname).val as *mut ::core::ffi::c_char,
            name,
            name_len,
        );
    }
    zend_assert_valid_class_name(
        lcname,
        b"a class alias\0" as *const u8 as *const ::core::ffi::c_char,
    );
    lcname =
        zend_new_interned_string.expect("non-null function pointer")(lcname as *mut zend_string)
            as *mut zend_string;
    zv.value.ptr = ce as *mut ::core::ffi::c_void;
    zv.u1.type_info = IS_ALIAS_PTR as uint32_t;
    ret = zend_hash_add(
        compiler_globals.class_table,
        lcname as *mut zend_string,
        &raw mut zv,
    ) as *mut zval;
    zend_string_release_ex(lcname as *mut zend_string, 0 as ::core::ffi::c_int != 0);
    if crate::zend_type_core::ptr_is_present(ret.is_null()) {
        if (*ce).type_0 as ::core::ffi::c_int == ZEND_USER_CLASS {
            zend_observer_class_linked_notify(ce, lcname);
        }
        return SUCCESS;
    }
    return FAILURE;
}
#[no_mangle]
pub unsafe extern "C" fn zend_set_hash_symbol(
    mut symbol: *mut zval,
    mut name: *const ::core::ffi::c_char,
    mut name_length: size_t,
    mut is_ref: bool,
    mut num_symbol_tables: ::core::ffi::c_int,
    mut args: ...
) -> zend_result {
    let mut symbol_table: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut symbol_table_list: VaListImpl;
    if num_symbol_tables <= 0 as ::core::ffi::c_int {
        return FAILURE;
    }
    if is_ref {
        let mut __zv: *mut zval = symbol;
        if !(zval_get_type(__zv) as ::core::ffi::c_int == IS_REFERENCE) {
            let mut _ref: *mut zend_reference = (if 0 != 0 {
                if ::core::mem::size_of::<zend_reference>() as usize <= 8 as usize {
                    _emalloc_8()
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 16 as usize {
                    _emalloc_16()
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 24 as usize {
                    _emalloc_24()
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 32 as usize {
                    _emalloc_32()
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 40 as usize {
                    _emalloc_40()
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 48 as usize {
                    _emalloc_48()
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 56 as usize {
                    _emalloc_56()
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 64 as usize {
                    _emalloc_64()
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 80 as usize {
                    _emalloc_80()
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 96 as usize {
                    _emalloc_96()
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 112 as usize {
                    _emalloc_112()
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 128 as usize {
                    _emalloc_128()
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 160 as usize {
                    _emalloc_160()
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 192 as usize {
                    _emalloc_192()
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 224 as usize {
                    _emalloc_224()
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 256 as usize {
                    _emalloc_256()
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 320 as usize {
                    _emalloc_320()
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 384 as usize {
                    _emalloc_384()
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 448 as usize {
                    _emalloc_448()
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 512 as usize {
                    _emalloc_512()
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 640 as usize {
                    _emalloc_640()
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 768 as usize {
                    _emalloc_768()
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 896 as usize {
                    _emalloc_896()
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 1024 as usize {
                    _emalloc_1024()
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 1280 as usize {
                    _emalloc_1280()
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 1536 as usize {
                    _emalloc_1536()
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 1792 as usize {
                    _emalloc_1792()
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 2048 as usize {
                    _emalloc_2048()
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 2560 as usize {
                    _emalloc_2560()
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 3072 as usize {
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
    }
    symbol_table_list = VaListImpl::from_va_list(args.clone());
    loop {
        let fresh39 = num_symbol_tables;
        num_symbol_tables = num_symbol_tables - 1;
        if !(fresh39 > 0 as ::core::ffi::c_int) {
            break;
        }
        symbol_table = symbol_table_list.arg::<*mut HashTable>();
        zend_hash_str_update(symbol_table, name, name_length, symbol as *mut zval);
        let mut _pz: *mut zval = symbol;
        if crate::zend_type_core::value_is_nonzero((*_pz).u1.v.type_flags as ::core::ffi::c_int) {
            zval_addref_p(_pz as *mut zval);
        }
    }
    return SUCCESS;
}
unsafe extern "C" fn zend_disable_function(
    mut function_name: *const ::core::ffi::c_char,
    mut function_name_length: size_t,
) {
    if (function_name_length == strlen(b"exit\0" as *const u8 as *const ::core::ffi::c_char)
        && memcmp(
            function_name as *const ::core::ffi::c_void,
            b"exit\0" as *const u8 as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
            strlen(b"exit\0" as *const u8 as *const ::core::ffi::c_char),
        ) == 0
        || function_name_length == strlen(b"die\0" as *const u8 as *const ::core::ffi::c_char)
            && memcmp(
                function_name as *const ::core::ffi::c_void,
                b"die\0" as *const u8 as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
                strlen(b"die\0" as *const u8 as *const ::core::ffi::c_char),
            ) == 0
        || function_name_length == strlen(b"clone\0" as *const u8 as *const ::core::ffi::c_char)
            && memcmp(
                function_name as *const ::core::ffi::c_void,
                b"clone\0" as *const u8 as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
                strlen(b"clone\0" as *const u8 as *const ::core::ffi::c_char),
            ) == 0) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        zend_error(
            E_WARNING,
            b"Cannot disable function %s()\0" as *const u8 as *const ::core::ffi::c_char,
            function_name,
        );
        return;
    }
    zend_hash_str_del(
        compiler_globals.function_table,
        function_name,
        function_name_length,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zend_disable_functions(mut function_list: *const ::core::ffi::c_char) {
    if crate::zend_type_core::ptr_is_absent(function_list.is_null()) || *function_list == 0 {
        return;
    }
    let mut s: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut e: *const ::core::ffi::c_char = function_list;
    while *e != 0 {
        match *e as ::core::ffi::c_int {
            32 | 44 => {
                if crate::zend_type_core::ptr_is_present(s.is_null()) {
                    zend_disable_function(s, e.offset_from(s) as ::core::ffi::c_long as size_t);
                    s = ::core::ptr::null::<::core::ffi::c_char>();
                }
            }
            _ => {
                if crate::zend_type_core::ptr_is_absent(s.is_null()) {
                    s = e;
                }
            }
        }
        e = e.offset(1);
    }
    if crate::zend_type_core::ptr_is_present(s.is_null()) {
        zend_disable_function(s, e.offset_from(s) as ::core::ffi::c_long as size_t);
    }
    zend_hash_rehash(compiler_globals.function_table);
}
#[inline(always)]
unsafe extern "C" fn get_scope(mut frame: *mut zend_execute_data) -> *mut zend_class_entry {
    return if crate::zend_type_core::ptr_is_present(frame.is_null()) && crate::zend_type_core::ptr_is_present((*frame).func.is_null()) {
        (*(*frame).func).common.scope
    } else {
        ::core::ptr::null_mut::<zend_class_entry>()
    };
}
unsafe extern "C" fn zend_is_callable_check_class(
    mut name: *mut zend_string,
    mut scope: *mut zend_class_entry,
    mut frame: *mut zend_execute_data,
    mut fcc: *mut zend_fcall_info_cache,
    mut strict_class: *mut bool,
    mut error: *mut *mut ::core::ffi::c_char,
    mut suppress_deprecation: bool,
) -> bool {
    let mut alloca_allocations: Vec<Vec<u8>> = Vec::new();
    let mut ret: bool = false_0 != 0;
    let mut ce: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
    let mut name_len: size_t = (*name).len;
    let mut lcname: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut use_heap: bool = false;
    use_heap = ((24 as size_t)
        .wrapping_add(name_len)
        .wrapping_add(1 as size_t)
        .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
        & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
        > (32 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0;
    lcname = (if crate::zend_type_core::value_is_nonzero(use_heap as ::core::ffi::c_int) {
        if 0 != 0 {
            if (24 as size_t)
                .wrapping_add(name_len)
                .wrapping_add(1 as size_t)
                .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                <= 8 as size_t
            {
                _emalloc_8()
            } else if (24 as size_t)
                .wrapping_add(name_len)
                .wrapping_add(1 as size_t)
                .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                <= 16 as size_t
            {
                _emalloc_16()
            } else if (24 as size_t)
                .wrapping_add(name_len)
                .wrapping_add(1 as size_t)
                .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                <= 24 as size_t
            {
                _emalloc_24()
            } else if (24 as size_t)
                .wrapping_add(name_len)
                .wrapping_add(1 as size_t)
                .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                <= 32 as size_t
            {
                _emalloc_32()
            } else if (24 as size_t)
                .wrapping_add(name_len)
                .wrapping_add(1 as size_t)
                .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                <= 40 as size_t
            {
                _emalloc_40()
            } else if (24 as size_t)
                .wrapping_add(name_len)
                .wrapping_add(1 as size_t)
                .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                <= 48 as size_t
            {
                _emalloc_48()
            } else if (24 as size_t)
                .wrapping_add(name_len)
                .wrapping_add(1 as size_t)
                .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                <= 56 as size_t
            {
                _emalloc_56()
            } else if (24 as size_t)
                .wrapping_add(name_len)
                .wrapping_add(1 as size_t)
                .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                <= 64 as size_t
            {
                _emalloc_64()
            } else if (24 as size_t)
                .wrapping_add(name_len)
                .wrapping_add(1 as size_t)
                .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                <= 80 as size_t
            {
                _emalloc_80()
            } else if (24 as size_t)
                .wrapping_add(name_len)
                .wrapping_add(1 as size_t)
                .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                <= 96 as size_t
            {
                _emalloc_96()
            } else if (24 as size_t)
                .wrapping_add(name_len)
                .wrapping_add(1 as size_t)
                .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                <= 112 as size_t
            {
                _emalloc_112()
            } else if (24 as size_t)
                .wrapping_add(name_len)
                .wrapping_add(1 as size_t)
                .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                <= 128 as size_t
            {
                _emalloc_128()
            } else if (24 as size_t)
                .wrapping_add(name_len)
                .wrapping_add(1 as size_t)
                .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                <= 160 as size_t
            {
                _emalloc_160()
            } else if (24 as size_t)
                .wrapping_add(name_len)
                .wrapping_add(1 as size_t)
                .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                <= 192 as size_t
            {
                _emalloc_192()
            } else if (24 as size_t)
                .wrapping_add(name_len)
                .wrapping_add(1 as size_t)
                .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                <= 224 as size_t
            {
                _emalloc_224()
            } else if (24 as size_t)
                .wrapping_add(name_len)
                .wrapping_add(1 as size_t)
                .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                <= 256 as size_t
            {
                _emalloc_256()
            } else if (24 as size_t)
                .wrapping_add(name_len)
                .wrapping_add(1 as size_t)
                .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                <= 320 as size_t
            {
                _emalloc_320()
            } else if (24 as size_t)
                .wrapping_add(name_len)
                .wrapping_add(1 as size_t)
                .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                <= 384 as size_t
            {
                _emalloc_384()
            } else if (24 as size_t)
                .wrapping_add(name_len)
                .wrapping_add(1 as size_t)
                .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                <= 448 as size_t
            {
                _emalloc_448()
            } else if (24 as size_t)
                .wrapping_add(name_len)
                .wrapping_add(1 as size_t)
                .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                <= 512 as size_t
            {
                _emalloc_512()
            } else if (24 as size_t)
                .wrapping_add(name_len)
                .wrapping_add(1 as size_t)
                .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                <= 640 as size_t
            {
                _emalloc_640()
            } else if (24 as size_t)
                .wrapping_add(name_len)
                .wrapping_add(1 as size_t)
                .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                <= 768 as size_t
            {
                _emalloc_768()
            } else if (24 as size_t)
                .wrapping_add(name_len)
                .wrapping_add(1 as size_t)
                .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                <= 896 as size_t
            {
                _emalloc_896()
            } else if (24 as size_t)
                .wrapping_add(name_len)
                .wrapping_add(1 as size_t)
                .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                <= 1024 as size_t
            {
                _emalloc_1024()
            } else if (24 as size_t)
                .wrapping_add(name_len)
                .wrapping_add(1 as size_t)
                .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                <= 1280 as size_t
            {
                _emalloc_1280()
            } else if (24 as size_t)
                .wrapping_add(name_len)
                .wrapping_add(1 as size_t)
                .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                <= 1536 as size_t
            {
                _emalloc_1536()
            } else if (24 as size_t)
                .wrapping_add(name_len)
                .wrapping_add(1 as size_t)
                .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                <= 1792 as size_t
            {
                _emalloc_1792()
            } else if (24 as size_t)
                .wrapping_add(name_len)
                .wrapping_add(1 as size_t)
                .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                <= 2048 as size_t
            {
                _emalloc_2048()
            } else if (24 as size_t)
                .wrapping_add(name_len)
                .wrapping_add(1 as size_t)
                .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                <= 2560 as size_t
            {
                _emalloc_2560()
            } else if (24 as size_t)
                .wrapping_add(name_len)
                .wrapping_add(1 as size_t)
                .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                <= 3072 as size_t
            {
                _emalloc_3072()
            } else if (24 as size_t)
                .wrapping_add(name_len)
                .wrapping_add(1 as size_t)
                .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(
                    (24 as size_t)
                        .wrapping_add(name_len)
                        .wrapping_add(1 as size_t)
                        .wrapping_add(
                            (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t,
                        )
                        & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t,
                )
            } else {
                _emalloc_huge(
                    (24 as size_t)
                        .wrapping_add(name_len)
                        .wrapping_add(1 as size_t)
                        .wrapping_add(
                            (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t,
                        )
                        & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t,
                )
            }
        } else {
            _emalloc(
                (24 as size_t)
                    .wrapping_add(name_len)
                    .wrapping_add(1 as size_t)
                    .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                    & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t,
            )
        }
    } else {
        alloca_allocations.push(::std::vec::from_elem(
            0,
            ((24 as size_t)
                .wrapping_add(name_len)
                .wrapping_add(1 as size_t)
                .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                as usize,
        ));
        alloca_allocations.last_mut().unwrap().as_mut_ptr() as *mut ::core::ffi::c_void
    }) as *mut zend_string;
    zend_gc_set_refcount(&raw mut (*lcname).gc, 1 as uint32_t);
    (*lcname).gc.u.type_info = GC_STRING as uint32_t;
    (*lcname).h = 0 as zend_ulong;
    (*lcname).len = name_len;
    zend_str_tolower_copy(
        &raw mut (*lcname).val as *mut ::core::ffi::c_char,
        &raw mut (*name).val as *mut ::core::ffi::c_char,
        name_len,
    );
    *strict_class = 0 as ::core::ffi::c_int != 0;
    if zend_string_equals(
        lcname,
        *zend_known_strings.offset(ZEND_STR_SELF as ::core::ffi::c_int as isize),
    ) {
        if crate::zend_type_core::ptr_is_absent(scope.is_null()) {
            if crate::zend_type_core::ptr_is_present(error.is_null()) {
                *error = _estrdup(
                    b"cannot access \"self\" when no class scope is active\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
        } else {
            if !suppress_deprecation {
                zend_error(
                    E_DEPRECATED,
                    b"Use of \"self\" in callables is deprecated\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
            (*fcc).called_scope = zend_get_called_scope(frame);
            if crate::zend_type_core::ptr_is_absent((*fcc).called_scope.is_null()) || !instanceof_function((*fcc).called_scope, scope) {
                (*fcc).called_scope = scope;
            }
            (*fcc).calling_scope = scope;
            if crate::zend_type_core::ptr_is_absent((*fcc).object.is_null()) {
                (*fcc).object = zend_get_this_object(frame);
            }
            ret = true_0 != 0;
        }
    } else if zend_string_equals(
        lcname,
        *zend_known_strings.offset(ZEND_STR_PARENT as ::core::ffi::c_int as isize),
    ) {
        if crate::zend_type_core::ptr_is_absent(scope.is_null()) {
            if crate::zend_type_core::ptr_is_present(error.is_null()) {
                *error = _estrdup(
                    b"cannot access \"parent\" when no class scope is active\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
        } else if crate::zend_type_core::ptr_is_absent((*scope).c2rust_unnamed.parent.is_null()) {
            if crate::zend_type_core::ptr_is_present(error.is_null()) {
                *error = _estrdup(
                    b"cannot access \"parent\" when current class scope has no parent\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        } else {
            if !suppress_deprecation {
                zend_error(
                    E_DEPRECATED,
                    b"Use of \"parent\" in callables is deprecated\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
            (*fcc).called_scope = zend_get_called_scope(frame);
            if crate::zend_type_core::ptr_is_absent((*fcc).called_scope.is_null())
                || !instanceof_function((*fcc).called_scope, (*scope).c2rust_unnamed.parent)
            {
                (*fcc).called_scope = (*scope).c2rust_unnamed.parent as *mut zend_class_entry;
            }
            (*fcc).calling_scope = (*scope).c2rust_unnamed.parent as *mut zend_class_entry;
            if crate::zend_type_core::ptr_is_absent((*fcc).object.is_null()) {
                (*fcc).object = zend_get_this_object(frame);
            }
            *strict_class = 1 as ::core::ffi::c_int != 0;
            ret = true_0 != 0;
        }
    } else if zend_string_equals(
        lcname,
        *zend_known_strings.offset(ZEND_STR_STATIC as ::core::ffi::c_int as isize),
    ) {
        let mut called_scope: *mut zend_class_entry = zend_get_called_scope(frame);
        if crate::zend_type_core::ptr_is_absent(called_scope.is_null()) {
            if crate::zend_type_core::ptr_is_present(error.is_null()) {
                *error = _estrdup(
                    b"cannot access \"static\" when no class scope is active\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
        } else {
            if !suppress_deprecation {
                zend_error(
                    E_DEPRECATED,
                    b"Use of \"static\" in callables is deprecated\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
            (*fcc).called_scope = called_scope;
            (*fcc).calling_scope = called_scope;
            if crate::zend_type_core::ptr_is_absent((*fcc).object.is_null()) {
                (*fcc).object = zend_get_this_object(frame);
            }
            *strict_class = 1 as ::core::ffi::c_int != 0;
            ret = true_0 != 0;
        }
    } else {
        ce = zend_lookup_class(name);
        if crate::zend_type_core::ptr_is_present(ce.is_null()) {
            let mut scope_0: *mut zend_class_entry = get_scope(frame);
            (*fcc).calling_scope = ce;
            if crate::zend_type_core::ptr_is_present(scope_0.is_null()) && crate::zend_type_core::ptr_is_absent((*fcc).object.is_null()) {
                let mut object: *mut zend_object = zend_get_this_object(frame);
                if crate::zend_type_core::ptr_is_present(object.is_null())
                    && crate::zend_type_core::value_is_nonzero(instanceof_function((*object).ce, scope_0) as ::core::ffi::c_int)
                    && crate::zend_type_core::value_is_nonzero(instanceof_function(scope_0, ce) as ::core::ffi::c_int)
                {
                    (*fcc).object = object;
                    (*fcc).called_scope = (*object).ce as *mut zend_class_entry;
                } else {
                    (*fcc).called_scope = ce;
                }
            } else {
                (*fcc).called_scope = if crate::zend_type_core::ptr_is_present((*fcc).object.is_null()) {
                    (*(*fcc).object).ce as *mut zend_class_entry
                } else {
                    ce
                };
            }
            *strict_class = 1 as ::core::ffi::c_int != 0;
            ret = true_0 != 0;
        } else if crate::zend_type_core::ptr_is_present(error.is_null()) {
            zend_spprintf(
                error,
                0 as size_t,
                b"class \"%.*s\" not found\0" as *const u8 as *const ::core::ffi::c_char,
                name_len as ::core::ffi::c_int,
                &raw mut (*name).val as *mut ::core::ffi::c_char,
            );
        }
    }
    if use_heap as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        _efree(lcname as *mut ::core::ffi::c_void);
    }
    if crate::zend_type_core::ptr_is_present(executor_globals.exception.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return false_0 != 0;
    }
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn zend_release_fcall_info_cache(mut fcc: *mut zend_fcall_info_cache) {
    if crate::zend_type_core::ptr_is_present((*fcc).function_handler.is_null())
        && crate::zend_type_core::flags_any_set((*(*fcc).function_handler).common.fn_flags, ZEND_ACC_CALL_VIA_TRAMPOLINE as uint32_t)
    {
        if !(*(*fcc).function_handler).common.function_name.is_null() {
            zend_string_release_ex(
                (*(*fcc).function_handler).common.function_name as *mut zend_string,
                0 as ::core::ffi::c_int != 0,
            );
        }
        if (*fcc).function_handler == &raw mut executor_globals.trampoline {
            executor_globals.trampoline.common.attributes = ::core::ptr::null_mut::<HashTable>();
            executor_globals.trampoline.common.function_name =
                ::core::ptr::null_mut::<zend_string>();
        } else {
            _efree((*fcc).function_handler as *mut ::core::ffi::c_void);
        }
        (*fcc).function_handler = ::core::ptr::null_mut::<zend_function>();
    }
}
#[inline(always)]
unsafe extern "C" fn zend_is_callable_check_func(
    mut callable: *mut zval,
    mut frame: *mut zend_execute_data,
    mut fcc: *mut zend_fcall_info_cache,
    mut strict_class: bool,
    mut error: *mut *mut ::core::ffi::c_char,
    mut suppress_deprecation: bool,
) -> bool {
    let mut alloca_allocations: Vec<Vec<u8>> = Vec::new();
    let mut ce_org: *mut zend_class_entry = (*fcc).calling_scope;
    let mut retval: bool = 0 as ::core::ffi::c_int != 0;
    let mut mname: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut cname: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut lmname: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut colon: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut clen: size_t = 0;
    let mut ftable: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut call_via_handler: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut scope: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut use_heap: bool = false;
    (*fcc).calling_scope = ::core::ptr::null_mut::<zend_class_entry>();
    if crate::zend_type_core::ptr_is_absent(ce_org.is_null()) {
        let mut func: *mut zend_function = ::core::ptr::null_mut::<zend_function>();
        let mut lmname_0: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        if (*(&raw mut (*(*callable).value.str_0).val as *mut ::core::ffi::c_char)
            .offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == '\\' as i32) as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            use_heap = ((24 as size_t)
                .wrapping_add((*(*callable).value.str_0).len)
                .wrapping_sub(1 as size_t)
                .wrapping_add(1 as size_t)
                .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                > (32 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t)
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0;
            lmname_0 = (if crate::zend_type_core::value_is_nonzero(use_heap as ::core::ffi::c_int) {
                if 0 != 0 {
                    if (24 as size_t)
                        .wrapping_add((*(*callable).value.str_0).len)
                        .wrapping_sub(1 as size_t)
                        .wrapping_add(1 as size_t)
                        .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                        & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                        <= 8 as size_t
                    {
                        _emalloc_8()
                    } else if (24 as size_t)
                        .wrapping_add((*(*callable).value.str_0).len)
                        .wrapping_sub(1 as size_t)
                        .wrapping_add(1 as size_t)
                        .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                        & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                        <= 16 as size_t
                    {
                        _emalloc_16()
                    } else if (24 as size_t)
                        .wrapping_add((*(*callable).value.str_0).len)
                        .wrapping_sub(1 as size_t)
                        .wrapping_add(1 as size_t)
                        .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                        & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                        <= 24 as size_t
                    {
                        _emalloc_24()
                    } else if (24 as size_t)
                        .wrapping_add((*(*callable).value.str_0).len)
                        .wrapping_sub(1 as size_t)
                        .wrapping_add(1 as size_t)
                        .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                        & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                        <= 32 as size_t
                    {
                        _emalloc_32()
                    } else if (24 as size_t)
                        .wrapping_add((*(*callable).value.str_0).len)
                        .wrapping_sub(1 as size_t)
                        .wrapping_add(1 as size_t)
                        .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                        & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                        <= 40 as size_t
                    {
                        _emalloc_40()
                    } else if (24 as size_t)
                        .wrapping_add((*(*callable).value.str_0).len)
                        .wrapping_sub(1 as size_t)
                        .wrapping_add(1 as size_t)
                        .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                        & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                        <= 48 as size_t
                    {
                        _emalloc_48()
                    } else if (24 as size_t)
                        .wrapping_add((*(*callable).value.str_0).len)
                        .wrapping_sub(1 as size_t)
                        .wrapping_add(1 as size_t)
                        .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                        & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                        <= 56 as size_t
                    {
                        _emalloc_56()
                    } else if (24 as size_t)
                        .wrapping_add((*(*callable).value.str_0).len)
                        .wrapping_sub(1 as size_t)
                        .wrapping_add(1 as size_t)
                        .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                        & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                        <= 64 as size_t
                    {
                        _emalloc_64()
                    } else if (24 as size_t)
                        .wrapping_add((*(*callable).value.str_0).len)
                        .wrapping_sub(1 as size_t)
                        .wrapping_add(1 as size_t)
                        .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                        & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                        <= 80 as size_t
                    {
                        _emalloc_80()
                    } else if (24 as size_t)
                        .wrapping_add((*(*callable).value.str_0).len)
                        .wrapping_sub(1 as size_t)
                        .wrapping_add(1 as size_t)
                        .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                        & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                        <= 96 as size_t
                    {
                        _emalloc_96()
                    } else if (24 as size_t)
                        .wrapping_add((*(*callable).value.str_0).len)
                        .wrapping_sub(1 as size_t)
                        .wrapping_add(1 as size_t)
                        .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                        & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                        <= 112 as size_t
                    {
                        _emalloc_112()
                    } else if (24 as size_t)
                        .wrapping_add((*(*callable).value.str_0).len)
                        .wrapping_sub(1 as size_t)
                        .wrapping_add(1 as size_t)
                        .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                        & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                        <= 128 as size_t
                    {
                        _emalloc_128()
                    } else if (24 as size_t)
                        .wrapping_add((*(*callable).value.str_0).len)
                        .wrapping_sub(1 as size_t)
                        .wrapping_add(1 as size_t)
                        .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                        & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                        <= 160 as size_t
                    {
                        _emalloc_160()
                    } else if (24 as size_t)
                        .wrapping_add((*(*callable).value.str_0).len)
                        .wrapping_sub(1 as size_t)
                        .wrapping_add(1 as size_t)
                        .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                        & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                        <= 192 as size_t
                    {
                        _emalloc_192()
                    } else if (24 as size_t)
                        .wrapping_add((*(*callable).value.str_0).len)
                        .wrapping_sub(1 as size_t)
                        .wrapping_add(1 as size_t)
                        .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                        & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                        <= 224 as size_t
                    {
                        _emalloc_224()
                    } else if (24 as size_t)
                        .wrapping_add((*(*callable).value.str_0).len)
                        .wrapping_sub(1 as size_t)
                        .wrapping_add(1 as size_t)
                        .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                        & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                        <= 256 as size_t
                    {
                        _emalloc_256()
                    } else if (24 as size_t)
                        .wrapping_add((*(*callable).value.str_0).len)
                        .wrapping_sub(1 as size_t)
                        .wrapping_add(1 as size_t)
                        .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                        & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                        <= 320 as size_t
                    {
                        _emalloc_320()
                    } else if (24 as size_t)
                        .wrapping_add((*(*callable).value.str_0).len)
                        .wrapping_sub(1 as size_t)
                        .wrapping_add(1 as size_t)
                        .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                        & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                        <= 384 as size_t
                    {
                        _emalloc_384()
                    } else if (24 as size_t)
                        .wrapping_add((*(*callable).value.str_0).len)
                        .wrapping_sub(1 as size_t)
                        .wrapping_add(1 as size_t)
                        .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                        & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                        <= 448 as size_t
                    {
                        _emalloc_448()
                    } else if (24 as size_t)
                        .wrapping_add((*(*callable).value.str_0).len)
                        .wrapping_sub(1 as size_t)
                        .wrapping_add(1 as size_t)
                        .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                        & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                        <= 512 as size_t
                    {
                        _emalloc_512()
                    } else if (24 as size_t)
                        .wrapping_add((*(*callable).value.str_0).len)
                        .wrapping_sub(1 as size_t)
                        .wrapping_add(1 as size_t)
                        .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                        & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                        <= 640 as size_t
                    {
                        _emalloc_640()
                    } else if (24 as size_t)
                        .wrapping_add((*(*callable).value.str_0).len)
                        .wrapping_sub(1 as size_t)
                        .wrapping_add(1 as size_t)
                        .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                        & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                        <= 768 as size_t
                    {
                        _emalloc_768()
                    } else if (24 as size_t)
                        .wrapping_add((*(*callable).value.str_0).len)
                        .wrapping_sub(1 as size_t)
                        .wrapping_add(1 as size_t)
                        .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                        & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                        <= 896 as size_t
                    {
                        _emalloc_896()
                    } else if (24 as size_t)
                        .wrapping_add((*(*callable).value.str_0).len)
                        .wrapping_sub(1 as size_t)
                        .wrapping_add(1 as size_t)
                        .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                        & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                        <= 1024 as size_t
                    {
                        _emalloc_1024()
                    } else if (24 as size_t)
                        .wrapping_add((*(*callable).value.str_0).len)
                        .wrapping_sub(1 as size_t)
                        .wrapping_add(1 as size_t)
                        .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                        & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                        <= 1280 as size_t
                    {
                        _emalloc_1280()
                    } else if (24 as size_t)
                        .wrapping_add((*(*callable).value.str_0).len)
                        .wrapping_sub(1 as size_t)
                        .wrapping_add(1 as size_t)
                        .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                        & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                        <= 1536 as size_t
                    {
                        _emalloc_1536()
                    } else if (24 as size_t)
                        .wrapping_add((*(*callable).value.str_0).len)
                        .wrapping_sub(1 as size_t)
                        .wrapping_add(1 as size_t)
                        .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                        & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                        <= 1792 as size_t
                    {
                        _emalloc_1792()
                    } else if (24 as size_t)
                        .wrapping_add((*(*callable).value.str_0).len)
                        .wrapping_sub(1 as size_t)
                        .wrapping_add(1 as size_t)
                        .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                        & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                        <= 2048 as size_t
                    {
                        _emalloc_2048()
                    } else if (24 as size_t)
                        .wrapping_add((*(*callable).value.str_0).len)
                        .wrapping_sub(1 as size_t)
                        .wrapping_add(1 as size_t)
                        .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                        & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                        <= 2560 as size_t
                    {
                        _emalloc_2560()
                    } else if (24 as size_t)
                        .wrapping_add((*(*callable).value.str_0).len)
                        .wrapping_sub(1 as size_t)
                        .wrapping_add(1 as size_t)
                        .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                        & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                        <= 3072 as size_t
                    {
                        _emalloc_3072()
                    } else if (24 as size_t)
                        .wrapping_add((*(*callable).value.str_0).len)
                        .wrapping_sub(1 as size_t)
                        .wrapping_add(1 as size_t)
                        .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                        & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                        <= ZEND_MM_MAX_LARGE_SIZE
                    {
                        _emalloc_large(
                            (24 as size_t)
                                .wrapping_add((*(*callable).value.str_0).len)
                                .wrapping_sub(1 as size_t)
                                .wrapping_add(1 as size_t)
                                .wrapping_add(
                                    (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t,
                                )
                                & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t,
                        )
                    } else {
                        _emalloc_huge(
                            (24 as size_t)
                                .wrapping_add((*(*callable).value.str_0).len)
                                .wrapping_sub(1 as size_t)
                                .wrapping_add(1 as size_t)
                                .wrapping_add(
                                    (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t,
                                )
                                & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t,
                        )
                    }
                } else {
                    _emalloc(
                        (24 as size_t)
                            .wrapping_add((*(*callable).value.str_0).len)
                            .wrapping_sub(1 as size_t)
                            .wrapping_add(1 as size_t)
                            .wrapping_add(
                                (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t,
                            )
                            & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t,
                    )
                }
            } else {
                alloca_allocations.push(::std::vec::from_elem(
                    0,
                    ((24 as size_t)
                        .wrapping_add((*(*callable).value.str_0).len)
                        .wrapping_sub(1 as size_t)
                        .wrapping_add(1 as size_t)
                        .wrapping_add(
                            (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t,
                        )
                        & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                        as usize,
                ));
                alloca_allocations.last_mut().unwrap().as_mut_ptr() as *mut ::core::ffi::c_void
            }) as *mut zend_string;
            zend_gc_set_refcount(&raw mut (*lmname_0).gc, 1 as uint32_t);
            (*lmname_0).gc.u.type_info = GC_STRING as uint32_t;
            (*lmname_0).h = 0 as zend_ulong;
            (*lmname_0).len = (*(*callable).value.str_0).len.wrapping_sub(1 as size_t);
            zend_str_tolower_copy(
                &raw mut (*lmname_0).val as *mut ::core::ffi::c_char,
                (&raw mut (*(*callable).value.str_0).val as *mut ::core::ffi::c_char)
                    .offset(1 as ::core::ffi::c_int as isize),
                (*(*callable).value.str_0).len.wrapping_sub(1 as size_t),
            );
            func = zend_fetch_function(lmname_0);
            if use_heap as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                _efree(lmname_0 as *mut ::core::ffi::c_void);
            }
        } else {
            lmname_0 = (*callable).value.str_0 as *mut zend_string;
            func = zend_fetch_function(lmname_0);
            if crate::zend_type_core::ptr_is_absent(func.is_null()) {
                use_heap = ((24 as size_t)
                    .wrapping_add((*(*callable).value.str_0).len)
                    .wrapping_add(1 as size_t)
                    .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                    & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                    > (32 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0;
                lmname_0 = (if crate::zend_type_core::value_is_nonzero(use_heap as ::core::ffi::c_int) {
                    if 0 != 0 {
                        if (24 as size_t)
                            .wrapping_add((*(*callable).value.str_0).len)
                            .wrapping_add(1 as size_t)
                            .wrapping_add(
                                (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t,
                            )
                            & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                            <= 8 as size_t
                        {
                            _emalloc_8()
                        } else if (24 as size_t)
                            .wrapping_add((*(*callable).value.str_0).len)
                            .wrapping_add(1 as size_t)
                            .wrapping_add(
                                (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t,
                            )
                            & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                            <= 16 as size_t
                        {
                            _emalloc_16()
                        } else if (24 as size_t)
                            .wrapping_add((*(*callable).value.str_0).len)
                            .wrapping_add(1 as size_t)
                            .wrapping_add(
                                (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t,
                            )
                            & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                            <= 24 as size_t
                        {
                            _emalloc_24()
                        } else if (24 as size_t)
                            .wrapping_add((*(*callable).value.str_0).len)
                            .wrapping_add(1 as size_t)
                            .wrapping_add(
                                (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t,
                            )
                            & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                            <= 32 as size_t
                        {
                            _emalloc_32()
                        } else if (24 as size_t)
                            .wrapping_add((*(*callable).value.str_0).len)
                            .wrapping_add(1 as size_t)
                            .wrapping_add(
                                (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t,
                            )
                            & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                            <= 40 as size_t
                        {
                            _emalloc_40()
                        } else if (24 as size_t)
                            .wrapping_add((*(*callable).value.str_0).len)
                            .wrapping_add(1 as size_t)
                            .wrapping_add(
                                (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t,
                            )
                            & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                            <= 48 as size_t
                        {
                            _emalloc_48()
                        } else if (24 as size_t)
                            .wrapping_add((*(*callable).value.str_0).len)
                            .wrapping_add(1 as size_t)
                            .wrapping_add(
                                (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t,
                            )
                            & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                            <= 56 as size_t
                        {
                            _emalloc_56()
                        } else if (24 as size_t)
                            .wrapping_add((*(*callable).value.str_0).len)
                            .wrapping_add(1 as size_t)
                            .wrapping_add(
                                (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t,
                            )
                            & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                            <= 64 as size_t
                        {
                            _emalloc_64()
                        } else if (24 as size_t)
                            .wrapping_add((*(*callable).value.str_0).len)
                            .wrapping_add(1 as size_t)
                            .wrapping_add(
                                (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t,
                            )
                            & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                            <= 80 as size_t
                        {
                            _emalloc_80()
                        } else if (24 as size_t)
                            .wrapping_add((*(*callable).value.str_0).len)
                            .wrapping_add(1 as size_t)
                            .wrapping_add(
                                (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t,
                            )
                            & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                            <= 96 as size_t
                        {
                            _emalloc_96()
                        } else if (24 as size_t)
                            .wrapping_add((*(*callable).value.str_0).len)
                            .wrapping_add(1 as size_t)
                            .wrapping_add(
                                (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t,
                            )
                            & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                            <= 112 as size_t
                        {
                            _emalloc_112()
                        } else if (24 as size_t)
                            .wrapping_add((*(*callable).value.str_0).len)
                            .wrapping_add(1 as size_t)
                            .wrapping_add(
                                (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t,
                            )
                            & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                            <= 128 as size_t
                        {
                            _emalloc_128()
                        } else if (24 as size_t)
                            .wrapping_add((*(*callable).value.str_0).len)
                            .wrapping_add(1 as size_t)
                            .wrapping_add(
                                (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t,
                            )
                            & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                            <= 160 as size_t
                        {
                            _emalloc_160()
                        } else if (24 as size_t)
                            .wrapping_add((*(*callable).value.str_0).len)
                            .wrapping_add(1 as size_t)
                            .wrapping_add(
                                (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t,
                            )
                            & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                            <= 192 as size_t
                        {
                            _emalloc_192()
                        } else if (24 as size_t)
                            .wrapping_add((*(*callable).value.str_0).len)
                            .wrapping_add(1 as size_t)
                            .wrapping_add(
                                (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t,
                            )
                            & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                            <= 224 as size_t
                        {
                            _emalloc_224()
                        } else if (24 as size_t)
                            .wrapping_add((*(*callable).value.str_0).len)
                            .wrapping_add(1 as size_t)
                            .wrapping_add(
                                (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t,
                            )
                            & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                            <= 256 as size_t
                        {
                            _emalloc_256()
                        } else if (24 as size_t)
                            .wrapping_add((*(*callable).value.str_0).len)
                            .wrapping_add(1 as size_t)
                            .wrapping_add(
                                (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t,
                            )
                            & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                            <= 320 as size_t
                        {
                            _emalloc_320()
                        } else if (24 as size_t)
                            .wrapping_add((*(*callable).value.str_0).len)
                            .wrapping_add(1 as size_t)
                            .wrapping_add(
                                (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t,
                            )
                            & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                            <= 384 as size_t
                        {
                            _emalloc_384()
                        } else if (24 as size_t)
                            .wrapping_add((*(*callable).value.str_0).len)
                            .wrapping_add(1 as size_t)
                            .wrapping_add(
                                (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t,
                            )
                            & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                            <= 448 as size_t
                        {
                            _emalloc_448()
                        } else if (24 as size_t)
                            .wrapping_add((*(*callable).value.str_0).len)
                            .wrapping_add(1 as size_t)
                            .wrapping_add(
                                (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t,
                            )
                            & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                            <= 512 as size_t
                        {
                            _emalloc_512()
                        } else if (24 as size_t)
                            .wrapping_add((*(*callable).value.str_0).len)
                            .wrapping_add(1 as size_t)
                            .wrapping_add(
                                (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t,
                            )
                            & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                            <= 640 as size_t
                        {
                            _emalloc_640()
                        } else if (24 as size_t)
                            .wrapping_add((*(*callable).value.str_0).len)
                            .wrapping_add(1 as size_t)
                            .wrapping_add(
                                (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t,
                            )
                            & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                            <= 768 as size_t
                        {
                            _emalloc_768()
                        } else if (24 as size_t)
                            .wrapping_add((*(*callable).value.str_0).len)
                            .wrapping_add(1 as size_t)
                            .wrapping_add(
                                (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t,
                            )
                            & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                            <= 896 as size_t
                        {
                            _emalloc_896()
                        } else if (24 as size_t)
                            .wrapping_add((*(*callable).value.str_0).len)
                            .wrapping_add(1 as size_t)
                            .wrapping_add(
                                (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t,
                            )
                            & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                            <= 1024 as size_t
                        {
                            _emalloc_1024()
                        } else if (24 as size_t)
                            .wrapping_add((*(*callable).value.str_0).len)
                            .wrapping_add(1 as size_t)
                            .wrapping_add(
                                (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t,
                            )
                            & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                            <= 1280 as size_t
                        {
                            _emalloc_1280()
                        } else if (24 as size_t)
                            .wrapping_add((*(*callable).value.str_0).len)
                            .wrapping_add(1 as size_t)
                            .wrapping_add(
                                (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t,
                            )
                            & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                            <= 1536 as size_t
                        {
                            _emalloc_1536()
                        } else if (24 as size_t)
                            .wrapping_add((*(*callable).value.str_0).len)
                            .wrapping_add(1 as size_t)
                            .wrapping_add(
                                (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t,
                            )
                            & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                            <= 1792 as size_t
                        {
                            _emalloc_1792()
                        } else if (24 as size_t)
                            .wrapping_add((*(*callable).value.str_0).len)
                            .wrapping_add(1 as size_t)
                            .wrapping_add(
                                (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t,
                            )
                            & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                            <= 2048 as size_t
                        {
                            _emalloc_2048()
                        } else if (24 as size_t)
                            .wrapping_add((*(*callable).value.str_0).len)
                            .wrapping_add(1 as size_t)
                            .wrapping_add(
                                (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t,
                            )
                            & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                            <= 2560 as size_t
                        {
                            _emalloc_2560()
                        } else if (24 as size_t)
                            .wrapping_add((*(*callable).value.str_0).len)
                            .wrapping_add(1 as size_t)
                            .wrapping_add(
                                (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t,
                            )
                            & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                            <= 3072 as size_t
                        {
                            _emalloc_3072()
                        } else if (24 as size_t)
                            .wrapping_add((*(*callable).value.str_0).len)
                            .wrapping_add(1 as size_t)
                            .wrapping_add(
                                (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t,
                            )
                            & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t
                            <= ZEND_MM_MAX_LARGE_SIZE
                        {
                            _emalloc_large(
                                (24 as size_t)
                                    .wrapping_add((*(*callable).value.str_0).len)
                                    .wrapping_add(1 as size_t)
                                    .wrapping_add(
                                        (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
                                            as size_t,
                                    )
                                    & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
                                        as size_t,
                            )
                        } else {
                            _emalloc_huge(
                                (24 as size_t)
                                    .wrapping_add((*(*callable).value.str_0).len)
                                    .wrapping_add(1 as size_t)
                                    .wrapping_add(
                                        (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
                                            as size_t,
                                    )
                                    & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
                                        as size_t,
                            )
                        }
                    } else {
                        _emalloc(
                            (24 as size_t)
                                .wrapping_add((*(*callable).value.str_0).len)
                                .wrapping_add(1 as size_t)
                                .wrapping_add(
                                    (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t,
                                )
                                & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t,
                        )
                    }
                } else {
                    alloca_allocations.push(::std::vec::from_elem(
                        0,
                        ((24 as size_t)
                            .wrapping_add((*(*callable).value.str_0).len)
                            .wrapping_add(1 as size_t)
                            .wrapping_add(
                                (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t,
                            )
                            & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                            as usize,
                    ));
                    alloca_allocations.last_mut().unwrap().as_mut_ptr() as *mut ::core::ffi::c_void
                }) as *mut zend_string;
                zend_gc_set_refcount(&raw mut (*lmname_0).gc, 1 as uint32_t);
                (*lmname_0).gc.u.type_info = GC_STRING as uint32_t;
                (*lmname_0).h = 0 as zend_ulong;
                (*lmname_0).len = (*(*callable).value.str_0).len;
                zend_str_tolower_copy(
                    &raw mut (*lmname_0).val as *mut ::core::ffi::c_char,
                    &raw mut (*(*callable).value.str_0).val as *mut ::core::ffi::c_char,
                    (*(*callable).value.str_0).len,
                );
                func = zend_fetch_function(lmname_0);
                if use_heap as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                    _efree(lmname_0 as *mut ::core::ffi::c_void);
                }
            }
        }
        if crate::zend_type_core::ptr_is_present(func.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            (*fcc).function_handler = func;
            return 1 as ::core::ffi::c_int != 0;
        }
    }
    colon = zend_memrchr(
        &raw mut (*(*callable).value.str_0).val as *mut ::core::ffi::c_char
            as *const ::core::ffi::c_void,
        ':' as i32,
        (*(*callable).value.str_0).len,
    ) as *const ::core::ffi::c_char;
    if crate::zend_type_core::ptr_is_present(colon.is_null())
        && colon
            > &raw mut (*(*callable).value.str_0).val as *mut ::core::ffi::c_char
                as *const ::core::ffi::c_char
        && *colon.offset(-(1 as ::core::ffi::c_int as isize)) as ::core::ffi::c_int == ':' as i32
    {
        let mut mlen: size_t = 0;
        colon = colon.offset(-1);
        clen = colon
            .offset_from(&raw mut (*(*callable).value.str_0).val as *mut ::core::ffi::c_char)
            as ::core::ffi::c_long as size_t;
        mlen = (*(*callable).value.str_0)
            .len
            .wrapping_sub(clen)
            .wrapping_sub(2 as size_t);
        if colon
            == &raw mut (*(*callable).value.str_0).val as *mut ::core::ffi::c_char
                as *const ::core::ffi::c_char
        {
            if crate::zend_type_core::ptr_is_present(error.is_null()) {
                *error =
                    _estrdup(b"invalid function name\0" as *const u8 as *const ::core::ffi::c_char);
            }
            return 0 as ::core::ffi::c_int != 0;
        }
        if crate::zend_type_core::ptr_is_present(ce_org.is_null()) {
            scope = ce_org;
        } else {
            scope = get_scope(frame);
        }
        cname = zend_string_init_interned.expect("non-null function pointer")(
            &raw mut (*(*callable).value.str_0).val as *mut ::core::ffi::c_char,
            clen,
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        if crate::zend_type_core::value_is_nonzero(zstr_has_ce_cache(cname) as ::core::ffi::c_int)
            && !(if 1 as ::core::ffi::c_int == 0
                || ((zend_gc_refcount(&raw mut (*cname).gc).wrapping_sub(1 as uint32_t) as usize)
                    .wrapping_div(::core::mem::size_of::<*mut ::core::ffi::c_void>() as usize)
                    < compiler_globals.map_ptr_last) as ::core::ffi::c_int
                    as ::core::ffi::c_long
                    != 0
            {
                *((compiler_globals.map_ptr_base as *mut ::core::ffi::c_char)
                    .offset(zend_gc_refcount(&raw mut (*cname).gc) as isize)
                    as *mut *mut ::core::ffi::c_void
                    as *mut *mut zend_class_entry)
            } else {
                ::core::ptr::null_mut::<zend_class_entry>()
            })
            .is_null()
        {
            (*fcc).calling_scope = if 1 as ::core::ffi::c_int == 0
                || ((zend_gc_refcount(&raw mut (*cname).gc).wrapping_sub(1 as uint32_t) as usize)
                    .wrapping_div(::core::mem::size_of::<*mut ::core::ffi::c_void>() as usize)
                    < compiler_globals.map_ptr_last) as ::core::ffi::c_int
                    as ::core::ffi::c_long
                    != 0
            {
                *((compiler_globals.map_ptr_base as *mut ::core::ffi::c_char)
                    .offset(zend_gc_refcount(&raw mut (*cname).gc) as isize)
                    as *mut *mut ::core::ffi::c_void
                    as *mut *mut zend_class_entry)
            } else {
                ::core::ptr::null_mut::<zend_class_entry>()
            };
            if crate::zend_type_core::ptr_is_present(scope.is_null()) && crate::zend_type_core::ptr_is_absent((*fcc).object.is_null()) {
                let mut object: *mut zend_object = zend_get_this_object(frame);
                if crate::zend_type_core::ptr_is_present(object.is_null())
                    && crate::zend_type_core::value_is_nonzero(instanceof_function((*object).ce, scope) as ::core::ffi::c_int)
                    && crate::zend_type_core::value_is_nonzero(instanceof_function(scope, (*fcc).calling_scope) as ::core::ffi::c_int)
                {
                    (*fcc).object = object;
                    (*fcc).called_scope = (*object).ce as *mut zend_class_entry;
                } else {
                    (*fcc).called_scope = (*fcc).calling_scope;
                }
            } else {
                (*fcc).called_scope = if crate::zend_type_core::ptr_is_present((*fcc).object.is_null()) {
                    (*(*fcc).object).ce as *mut zend_class_entry
                } else {
                    (*fcc).calling_scope
                };
            }
            strict_class = 1 as ::core::ffi::c_int != 0;
        } else if !zend_is_callable_check_class(
            cname,
            scope,
            frame,
            fcc,
            &raw mut strict_class,
            error,
            suppress_deprecation as ::core::ffi::c_int != 0 || crate::zend_type_core::ptr_is_present(ce_org.is_null()),
        ) {
            zend_string_release_ex(cname as *mut zend_string, 0 as ::core::ffi::c_int != 0);
            return 0 as ::core::ffi::c_int != 0;
        }
        zend_string_release_ex(cname as *mut zend_string, 0 as ::core::ffi::c_int != 0);
        ftable = &raw mut (*(*fcc).calling_scope).function_table;
        if crate::zend_type_core::ptr_is_present(ce_org.is_null()) && !instanceof_function(ce_org, (*fcc).calling_scope) {
            if crate::zend_type_core::ptr_is_present(error.is_null()) {
                zend_spprintf(
                    error,
                    0 as size_t,
                    b"class %s is not a subclass of %s\0" as *const u8
                        as *const ::core::ffi::c_char,
                    &raw mut (*(*ce_org).name).val as *mut ::core::ffi::c_char,
                    &raw mut (*(*(*fcc).calling_scope).name).val as *mut ::core::ffi::c_char,
                );
            }
            return 0 as ::core::ffi::c_int != 0;
        }
        if crate::zend_type_core::ptr_is_present(ce_org.is_null()) && !suppress_deprecation {
            zend_error(
                E_DEPRECATED,
                b"Callables of the form [\"%s\", \"%s\"] are deprecated\0" as *const u8
                    as *const ::core::ffi::c_char,
                &raw mut (*(*ce_org).name).val as *mut ::core::ffi::c_char,
                &raw mut (*(*callable).value.str_0).val as *mut ::core::ffi::c_char,
            );
        }
        mname = zend_string_init(
            (&raw mut (*(*callable).value.str_0).val as *mut ::core::ffi::c_char)
                .offset(clen as isize)
                .offset(2 as ::core::ffi::c_int as isize),
            mlen,
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
    } else if crate::zend_type_core::ptr_is_present(ce_org.is_null()) {
        mname = (*callable).value.str_0 as *mut zend_string;
        zend_string_addref(mname as *mut zend_string);
        ftable = &raw mut (*ce_org).function_table;
        (*fcc).calling_scope = ce_org;
    } else {
        if crate::zend_type_core::ptr_is_present(error.is_null()) {
            zend_spprintf(
                error,
                0 as size_t,
                b"function \"%s\" not found or invalid function name\0" as *const u8
                    as *const ::core::ffi::c_char,
                &raw mut (*(*callable).value.str_0).val as *mut ::core::ffi::c_char,
            );
        }
        return 0 as ::core::ffi::c_int != 0;
    }
    lmname = zend_string_tolower(mname);
    if crate::zend_type_core::value_is_nonzero(strict_class as ::core::ffi::c_int)
        && crate::zend_type_core::ptr_is_present((*fcc).calling_scope.is_null())
        && zend_string_equals_cstr(
            lmname,
            b"__construct\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int
            != 0
    {
        (*fcc).function_handler = (*(*fcc).calling_scope).constructor as *mut zend_function;
        if crate::zend_type_core::ptr_is_present((*fcc).function_handler.is_null()) {
            retval = 1 as ::core::ffi::c_int != 0;
        }
    } else {
        let mut current_block_151: u64;
        zv = zend_hash_find(ftable, lmname as *mut zend_string) as *mut zval;
        if crate::zend_type_core::ptr_is_present(zv.is_null()) {
            (*fcc).function_handler = (*zv).value.ptr as *mut zend_function;
            retval = 1 as ::core::ffi::c_int != 0;
            if crate::zend_type_core::flags_any_set((*(*fcc).function_handler).op_array.fn_flags, ZEND_ACC_CHANGED as uint32_t)
                && !strict_class
            {
                scope = get_scope(frame);
                if crate::zend_type_core::ptr_is_present(scope.is_null())
                    && instanceof_function((*(*fcc).function_handler).common.scope, scope)
                        as ::core::ffi::c_int
                        != 0
                {
                    zv = zend_hash_find(
                        &raw mut (*scope).function_table,
                        lmname as *mut zend_string,
                    ) as *mut zval;
                    if crate::zend_type_core::ptr_is_present(zv.is_null()) {
                        let mut priv_fbc: *mut zend_function =
                            (*zv).value.ptr as *mut zend_function;
                        if crate::zend_type_core::flags_any_set((*priv_fbc).common.fn_flags, ZEND_ACC_PRIVATE as uint32_t)
                            && (*priv_fbc).common.scope == scope
                        {
                            (*fcc).function_handler = priv_fbc;
                        }
                    }
                }
            }
            if crate::zend_type_core::flags_are_clear((*(*fcc).function_handler).common.fn_flags, ZEND_ACC_PUBLIC as uint32_t)
                && (crate::zend_type_core::ptr_is_present((*fcc).calling_scope.is_null())
                    && (crate::zend_type_core::ptr_is_present((*fcc).object.is_null()) && !(*(*fcc).calling_scope).__call.is_null()
                        || crate::zend_type_core::ptr_is_absent((*fcc).object.is_null())
                            && !(*(*fcc).calling_scope).__callstatic.is_null()))
            {
                scope = get_scope(frame);
                if !zend_check_method_accessible((*fcc).function_handler, scope) {
                    retval = 0 as ::core::ffi::c_int != 0;
                    (*fcc).function_handler = ::core::ptr::null_mut::<zend_function>();
                    current_block_151 = 3898080542600356367;
                } else {
                    current_block_151 = 6584656659744957450;
                }
            } else {
                current_block_151 = 6584656659744957450;
            }
        } else {
            current_block_151 = 3898080542600356367;
        }
        match current_block_151 {
            3898080542600356367 => {
                if crate::zend_type_core::ptr_is_present((*fcc).object.is_null()) && (*fcc).calling_scope == ce_org {
                    if crate::zend_type_core::value_is_nonzero(strict_class as ::core::ffi::c_int) && crate::zend_type_core::ptr_is_present((*ce_org).__call.is_null()) {
                        (*fcc).function_handler = zend_get_call_trampoline_func(
                            ce_org,
                            mname,
                            0 as ::core::ffi::c_int != 0,
                        ) as *mut zend_function;
                        call_via_handler = 1 as ::core::ffi::c_int;
                        retval = 1 as ::core::ffi::c_int != 0;
                    } else {
                        (*fcc).function_handler = (*(*(*fcc).object).handlers)
                            .get_method
                            .expect("non-null function pointer")(
                            &raw mut (*fcc).object,
                            mname,
                            ::core::ptr::null::<zval>(),
                        ) as *mut zend_function;
                        if crate::zend_type_core::ptr_is_present((*fcc).function_handler.is_null()) {
                            if crate::zend_type_core::value_is_nonzero(strict_class as ::core::ffi::c_int)
                                && ((*(*fcc).function_handler).common.scope.is_null()
                                    || !instanceof_function(
                                        ce_org,
                                        (*(*fcc).function_handler).common.scope,
                                    ))
                            {
                                zend_release_fcall_info_cache(fcc);
                            } else {
                                retval = 1 as ::core::ffi::c_int != 0;
                                call_via_handler = (crate::zend_type_core::flags_any_set((*(*fcc).function_handler).common.fn_flags, ZEND_ACC_CALL_VIA_TRAMPOLINE as uint32_t))
                                    as ::core::ffi::c_int;
                            }
                        }
                    }
                } else if crate::zend_type_core::ptr_is_present((*fcc).calling_scope.is_null()) {
                    if (*(*fcc).calling_scope).get_static_method.is_some() {
                        (*fcc).function_handler = (*(*fcc).calling_scope)
                            .get_static_method
                            .expect("non-null function pointer")(
                            (*fcc).calling_scope as *mut zend_class_entry,
                            mname,
                        ) as *mut zend_function;
                    } else {
                        (*fcc).function_handler = zend_std_get_static_method(
                            (*fcc).calling_scope,
                            mname,
                            ::core::ptr::null::<zval>(),
                        ) as *mut zend_function;
                    }
                    if crate::zend_type_core::ptr_is_present((*fcc).function_handler.is_null()) {
                        retval = 1 as ::core::ffi::c_int != 0;
                        call_via_handler = (crate::zend_type_core::flags_any_set((*(*fcc).function_handler).common.fn_flags, ZEND_ACC_CALL_VIA_TRAMPOLINE as uint32_t))
                            as ::core::ffi::c_int;
                        if crate::zend_type_core::value_is_nonzero(call_via_handler) && crate::zend_type_core::ptr_is_absent((*fcc).object.is_null()) {
                            let mut object_0: *mut zend_object = zend_get_this_object(frame);
                            if crate::zend_type_core::ptr_is_present(object_0.is_null())
                                && instanceof_function((*object_0).ce, (*fcc).calling_scope)
                                    as ::core::ffi::c_int
                                    != 0
                            {
                                (*fcc).object = object_0;
                            }
                        }
                    }
                }
            }
            _ => {}
        }
    }
    if retval {
        if crate::zend_type_core::ptr_is_present((*fcc).calling_scope.is_null()) && crate::zend_type_core::value_is_zero(call_via_handler) {
            if crate::zend_type_core::flags_any_set((*(*fcc).function_handler).common.fn_flags, ZEND_ACC_ABSTRACT as uint32_t) {
                retval = 0 as ::core::ffi::c_int != 0;
                if crate::zend_type_core::ptr_is_present(error.is_null()) {
                    zend_spprintf(
                        error,
                        0 as size_t,
                        b"cannot call abstract method %s::%s()\0" as *const u8
                            as *const ::core::ffi::c_char,
                        &raw mut (*(*(*fcc).calling_scope).name).val as *mut ::core::ffi::c_char,
                        &raw mut (*(*(*fcc).function_handler).common.function_name).val
                            as *mut ::core::ffi::c_char,
                    );
                }
            } else if crate::zend_type_core::ptr_is_absent((*fcc).object.is_null())
                && crate::zend_type_core::flags_are_clear((*(*fcc).function_handler).common.fn_flags, ZEND_ACC_STATIC as uint32_t)
            {
                retval = 0 as ::core::ffi::c_int != 0;
                if crate::zend_type_core::ptr_is_present(error.is_null()) {
                    zend_spprintf(
                        error,
                        0 as size_t,
                        b"non-static method %s::%s() cannot be called statically\0" as *const u8
                            as *const ::core::ffi::c_char,
                        &raw mut (*(*(*fcc).calling_scope).name).val as *mut ::core::ffi::c_char,
                        &raw mut (*(*(*fcc).function_handler).common.function_name).val
                            as *mut ::core::ffi::c_char,
                    );
                }
            }
            if crate::zend_type_core::value_is_nonzero(retval as ::core::ffi::c_int)
                && crate::zend_type_core::flags_are_clear((*(*fcc).function_handler).common.fn_flags, ZEND_ACC_PUBLIC as uint32_t)
            {
                scope = get_scope(frame);
                if !zend_check_method_accessible((*fcc).function_handler, scope) {
                    if crate::zend_type_core::ptr_is_present(error.is_null()) {
                        if crate::zend_type_core::ptr_is_present((*error).is_null()) {
                            _efree(*error as *mut ::core::ffi::c_void);
                        }
                        zend_spprintf(
                            error,
                            0 as size_t,
                            b"cannot access %s method %s::%s()\0" as *const u8
                                as *const ::core::ffi::c_char,
                            zend_visibility_string((*(*fcc).function_handler).common.fn_flags),
                            &raw mut (*(*(*fcc).calling_scope).name).val
                                as *mut ::core::ffi::c_char,
                            &raw mut (*(*(*fcc).function_handler).common.function_name).val
                                as *mut ::core::ffi::c_char,
                        );
                    }
                    retval = 0 as ::core::ffi::c_int != 0;
                }
            }
        }
    } else if crate::zend_type_core::ptr_is_present(error.is_null()) {
        if crate::zend_type_core::ptr_is_present((*fcc).calling_scope.is_null()) {
            zend_spprintf(
                error,
                0 as size_t,
                b"class %s does not have a method \"%s\"\0" as *const u8
                    as *const ::core::ffi::c_char,
                &raw mut (*(*(*fcc).calling_scope).name).val as *mut ::core::ffi::c_char,
                &raw mut (*mname).val as *mut ::core::ffi::c_char,
            );
        } else {
            zend_spprintf(
                error,
                0 as size_t,
                b"function %s() does not exist\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut (*mname).val as *mut ::core::ffi::c_char,
            );
        }
    }
    zend_string_release_ex(lmname as *mut zend_string, 0 as ::core::ffi::c_int != 0);
    zend_string_release_ex(mname as *mut zend_string, 0 as ::core::ffi::c_int != 0);
    if crate::zend_type_core::ptr_is_present((*fcc).object.is_null()) {
        (*fcc).called_scope = (*(*fcc).object).ce as *mut zend_class_entry;
        if crate::zend_type_core::ptr_is_present((*fcc).function_handler.is_null())
            && crate::zend_type_core::flags_any_set((*(*fcc).function_handler).common.fn_flags, ZEND_ACC_STATIC as uint32_t)
        {
            (*fcc).object = ::core::ptr::null_mut::<zend_object>();
        }
    }
    return retval;
}
#[no_mangle]
pub unsafe extern "C" fn zend_get_callable_name(mut callable: *mut zval) -> *mut zend_string {
    return zend_get_callable_name_ex(callable, ::core::ptr::null_mut::<zend_object>());
}
#[no_mangle]
pub unsafe extern "C" fn zend_is_callable_at_frame(
    mut callable: *mut zval,
    mut object: *mut zend_object,
    mut frame: *mut zend_execute_data,
    mut check_flags: uint32_t,
    mut fcc: *mut zend_fcall_info_cache,
    mut error: *mut *mut ::core::ffi::c_char,
) -> bool {
    let mut ret: bool = false;
    let mut fcc_local: zend_fcall_info_cache = _zend_fcall_info_cache {
        function_handler: ::core::ptr::null_mut::<zend_function>(),
        calling_scope: ::core::ptr::null_mut::<zend_class_entry>(),
        called_scope: ::core::ptr::null_mut::<zend_class_entry>(),
        object: ::core::ptr::null_mut::<zend_object>(),
        closure: ::core::ptr::null_mut::<zend_object>(),
    };
    let mut strict_class: bool = 0 as ::core::ffi::c_int != 0;
    if crate::zend_type_core::ptr_is_absent(fcc.is_null()) {
        fcc = &raw mut fcc_local;
    }
    if crate::zend_type_core::ptr_is_present(error.is_null()) {
        *error = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    (*fcc).calling_scope = ::core::ptr::null_mut::<zend_class_entry>();
    (*fcc).called_scope = ::core::ptr::null_mut::<zend_class_entry>();
    (*fcc).function_handler = ::core::ptr::null_mut::<zend_function>();
    (*fcc).object = ::core::ptr::null_mut::<zend_object>();
    (*fcc).closure = ::core::ptr::null_mut::<zend_object>();
    loop {
        match zval_get_type(callable) as ::core::ffi::c_int {
            IS_STRING => {
                if crate::zend_type_core::ptr_is_present(object.is_null()) {
                    (*fcc).object = object;
                    (*fcc).calling_scope = (*object).ce as *mut zend_class_entry;
                }
                if crate::zend_type_core::flags_any_set(check_flags, IS_CALLABLE_CHECK_SYNTAX_ONLY as uint32_t) {
                    (*fcc).called_scope = (*fcc).calling_scope;
                    return 1 as ::core::ffi::c_int != 0;
                }
                break;
            }
            IS_ARRAY => {
                if zend_hash_num_elements((*callable).value.arr) != 2 as uint32_t {
                    if crate::zend_type_core::ptr_is_present(error.is_null()) {
                        *error = _estrdup(
                            b"array callback must have exactly two members\0" as *const u8
                                as *const ::core::ffi::c_char,
                        );
                    }
                    return 0 as ::core::ffi::c_int != 0;
                }
                let mut obj: *mut zval =
                    zend_hash_index_find((*callable).value.arr, 0 as zend_ulong) as *mut zval;
                let mut method: *mut zval =
                    zend_hash_index_find((*callable).value.arr, 1 as zend_ulong) as *mut zval;
                if crate::zend_type_core::ptr_is_absent(obj.is_null()) || crate::zend_type_core::ptr_is_absent(method.is_null()) {
                    if crate::zend_type_core::ptr_is_present(error.is_null()) {
                        *error = _estrdup(
                            b"array callback has to contain indices 0 and 1\0" as *const u8
                                as *const ::core::ffi::c_char,
                        );
                    }
                    return 0 as ::core::ffi::c_int != 0;
                }
                if (zval_get_type(obj) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    obj = &raw mut (*(*obj).value.ref_0).val as *mut zval;
                }
                if zval_get_type(obj) as ::core::ffi::c_int != IS_STRING
                    && zval_get_type(obj) as ::core::ffi::c_int != IS_OBJECT
                {
                    if crate::zend_type_core::ptr_is_present(error.is_null()) {
                        *error = _estrdup(
                            b"first array member is not a valid class name or object\0" as *const u8
                                as *const ::core::ffi::c_char,
                        );
                    }
                    return 0 as ::core::ffi::c_int != 0;
                }
                if (zval_get_type(method) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    method = &raw mut (*(*method).value.ref_0).val as *mut zval;
                }
                if zval_get_type(method) as ::core::ffi::c_int != IS_STRING {
                    if crate::zend_type_core::ptr_is_present(error.is_null()) {
                        *error = _estrdup(
                            b"second array member is not a valid method\0" as *const u8
                                as *const ::core::ffi::c_char,
                        );
                    }
                    return 0 as ::core::ffi::c_int != 0;
                }
                if zval_get_type(obj) as ::core::ffi::c_int == IS_STRING {
                    if crate::zend_type_core::flags_any_set(check_flags, IS_CALLABLE_CHECK_SYNTAX_ONLY as uint32_t) {
                        return 1 as ::core::ffi::c_int != 0;
                    }
                    if !zend_is_callable_check_class(
                        (*obj).value.str_0 as *mut zend_string,
                        get_scope(frame),
                        frame,
                        fcc,
                        &raw mut strict_class,
                        error,
                        crate::zend_type_core::flags_any_set(check_flags, IS_CALLABLE_SUPPRESS_DEPRECATIONS as uint32_t),
                    ) {
                        return 0 as ::core::ffi::c_int != 0;
                    }
                } else {
                    (*fcc).calling_scope = (*(*obj).value.obj).ce as *mut zend_class_entry;
                    (*fcc).object = (*obj).value.obj as *mut zend_object;
                    if crate::zend_type_core::flags_any_set(check_flags, IS_CALLABLE_CHECK_SYNTAX_ONLY as uint32_t) {
                        (*fcc).called_scope = (*fcc).calling_scope;
                        return 1 as ::core::ffi::c_int != 0;
                    }
                }
                callable = method;
                break;
            }
            IS_OBJECT => {
                if (*(*(*callable).value.obj).handlers).get_closure.is_some()
                    && (*(*(*callable).value.obj).handlers)
                        .get_closure
                        .expect("non-null function pointer")(
                        (*callable).value.obj as *mut zend_object,
                        &raw mut (*fcc).calling_scope,
                        &raw mut (*fcc).function_handler,
                        &raw mut (*fcc).object,
                        1 as ::core::ffi::c_int != 0,
                    ) as ::core::ffi::c_int
                        == SUCCESS as ::core::ffi::c_int
                {
                    (*fcc).called_scope = (*fcc).calling_scope;
                    (*fcc).closure = (*callable).value.obj as *mut zend_object;
                    if fcc == &raw mut fcc_local {
                        zend_release_fcall_info_cache(fcc);
                    }
                    return 1 as ::core::ffi::c_int != 0;
                }
                if crate::zend_type_core::ptr_is_present(error.is_null()) {
                    *error = _estrdup(
                        b"no array or string given\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                }
                return 0 as ::core::ffi::c_int != 0;
            }
            IS_REFERENCE => {
                callable = &raw mut (*(*callable).value.ref_0).val as *mut zval;
            }
            _ => {
                if crate::zend_type_core::ptr_is_present(error.is_null()) {
                    *error = _estrdup(
                        b"no array or string given\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                }
                return 0 as ::core::ffi::c_int != 0;
            }
        }
    }
    ret = zend_is_callable_check_func(
        callable,
        frame,
        fcc,
        strict_class,
        error,
        crate::zend_type_core::flags_any_set(check_flags, IS_CALLABLE_SUPPRESS_DEPRECATIONS as uint32_t),
    );
    if fcc == &raw mut fcc_local {
        zend_release_fcall_info_cache(fcc);
    }
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn zend_is_callable_ex(
    mut callable: *mut zval,
    mut object: *mut zend_object,
    mut check_flags: uint32_t,
    mut callable_name: *mut *mut zend_string,
    mut fcc: *mut zend_fcall_info_cache,
    mut error: *mut *mut ::core::ffi::c_char,
) -> bool {
    let mut frame: *mut zend_execute_data =
        executor_globals.current_execute_data as *mut zend_execute_data;
    while crate::zend_type_core::ptr_is_present(frame.is_null())
        && (crate::zend_type_core::ptr_is_absent((*frame).func.is_null())
            || !((*(*frame).func).type_0 as ::core::ffi::c_int != ZEND_INTERNAL_FUNCTION))
    {
        frame = (*frame).prev_execute_data;
    }
    let mut ret: bool = zend_is_callable_at_frame(callable, object, frame, check_flags, fcc, error);
    if crate::zend_type_core::ptr_is_present(callable_name.is_null()) {
        *callable_name = zend_get_callable_name_ex(callable, object);
    }
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn zend_is_callable(
    mut callable: *mut zval,
    mut check_flags: uint32_t,
    mut callable_name: *mut *mut zend_string,
) -> bool {
    return zend_is_callable_ex(
        callable,
        ::core::ptr::null_mut::<zend_object>(),
        check_flags,
        callable_name,
        ::core::ptr::null_mut::<zend_fcall_info_cache>(),
        ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
    );
}
#[no_mangle]
pub unsafe extern "C" fn zend_make_callable(
    mut callable: *mut zval,
    mut callable_name: *mut *mut zend_string,
) -> bool {
    let mut fcc: zend_fcall_info_cache = _zend_fcall_info_cache {
        function_handler: ::core::ptr::null_mut::<zend_function>(),
        calling_scope: ::core::ptr::null_mut::<zend_class_entry>(),
        called_scope: ::core::ptr::null_mut::<zend_class_entry>(),
        object: ::core::ptr::null_mut::<zend_object>(),
        closure: ::core::ptr::null_mut::<zend_object>(),
    };
    if zend_is_callable_ex(
        callable,
        ::core::ptr::null_mut::<zend_object>(),
        IS_CALLABLE_SUPPRESS_DEPRECATIONS as uint32_t,
        callable_name,
        &raw mut fcc,
        ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
    ) {
        if zval_get_type(callable) as ::core::ffi::c_int == IS_STRING
            && crate::zend_type_core::ptr_is_present(fcc.calling_scope.is_null())
        {
            zval_ptr_dtor_str(callable as *mut zval);
            let mut __arr: *mut zend_array = if 0 != 0 {
                if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                    _zend_new_array_0() as *mut zend_array
                } else {
                    _zend_new_array(0 as uint32_t) as *mut zend_array
                }
            } else {
                _zend_new_array(0 as uint32_t) as *mut zend_array
            };
            let mut __z: *mut zval = callable;
            (*__z).value.arr = __arr as *mut zend_array;
            (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
            add_next_index_str(
                callable,
                zend_string_copy((*fcc.calling_scope).name as *mut zend_string) as *mut zend_string,
            );
            add_next_index_str(
                callable,
                zend_string_copy((*fcc.function_handler).common.function_name as *mut zend_string)
                    as *mut zend_string,
            );
        }
        zend_release_fcall_info_cache(&raw mut fcc);
        return 1 as ::core::ffi::c_int != 0;
    }
    return 0 as ::core::ffi::c_int != 0;
}
#[no_mangle]
pub unsafe extern "C" fn zend_fcall_info_init(
    mut callable: *mut zval,
    mut check_flags: uint32_t,
    mut fci: *mut zend_fcall_info,
    mut fcc: *mut zend_fcall_info_cache,
    mut callable_name: *mut *mut zend_string,
    mut error: *mut *mut ::core::ffi::c_char,
) -> zend_result {
    if !zend_is_callable_ex(
        callable,
        ::core::ptr::null_mut::<zend_object>(),
        check_flags,
        callable_name,
        fcc,
        error,
    ) {
        return FAILURE;
    }
    (*fci).size = ::core::mem::size_of::<zend_fcall_info>() as usize as size_t;
    (*fci).object = (*fcc).object;
    let mut _z1: *mut zval = &raw mut (*fci).function_name;
    let mut _z2: *const zval = callable;
    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
    let mut _t: uint32_t = (*_z2).u1.type_info;
    (*_z1).value.counted = _gc;
    (*_z1).u1.type_info = _t;
    (*fci).retval = ::core::ptr::null_mut::<zval>();
    (*fci).param_count = 0 as uint32_t;
    (*fci).params = ::core::ptr::null_mut::<zval>();
    (*fci).named_params = ::core::ptr::null_mut::<HashTable>();
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn zend_fcall_info_args_clear(
    mut fci: *mut zend_fcall_info,
    mut free_mem: bool,
) {
    if crate::zend_type_core::ptr_is_present((*fci).params.is_null()) {
        let mut p: *mut zval = (*fci).params;
        let mut end: *mut zval = p.offset((*fci).param_count as isize);
        while p != end {
            i_zval_ptr_dtor(p as *mut zval);
            p = p.offset(1);
        }
        if free_mem {
            _efree((*fci).params as *mut ::core::ffi::c_void);
            (*fci).params = ::core::ptr::null_mut::<zval>();
        }
    }
    (*fci).param_count = 0 as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zend_fcall_info_args_save(
    mut fci: *mut zend_fcall_info,
    mut param_count: *mut uint32_t,
    mut params: *mut *mut zval,
) {
    *param_count = (*fci).param_count;
    *params = (*fci).params;
    (*fci).param_count = 0 as uint32_t;
    (*fci).params = ::core::ptr::null_mut::<zval>();
}
#[no_mangle]
pub unsafe extern "C" fn zend_fcall_info_args_restore(
    mut fci: *mut zend_fcall_info,
    mut param_count: uint32_t,
    mut params: *mut zval,
) {
    zend_fcall_info_args_clear(fci, 1 as ::core::ffi::c_int != 0);
    (*fci).param_count = param_count;
    (*fci).params = params;
}
#[no_mangle]
pub unsafe extern "C" fn zend_fcall_info_args_ex(
    mut fci: *mut zend_fcall_info,
    mut func: *mut zend_function,
    mut args: *mut zval,
) -> zend_result {
    let mut arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut params: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut n: uint32_t = 1 as uint32_t;
    zend_fcall_info_args_clear(fci, crate::zend_type_core::ptr_is_absent(args.is_null()));
    if crate::zend_type_core::ptr_is_absent(args.is_null()) {
        return SUCCESS;
    }
    if zval_get_type(args) as ::core::ffi::c_int != IS_ARRAY {
        return FAILURE;
    }
    (*fci).param_count = zend_hash_num_elements((*args).value.arr);
    params = _erealloc(
        (*fci).params as *mut ::core::ffi::c_void,
        ((*fci).param_count as size_t).wrapping_mul(::core::mem::size_of::<zval>() as size_t),
    ) as *mut zval;
    (*fci).params = params;
    let mut __ht: *const HashTable = (*args).value.arr;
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
            arg = _z;
            if crate::zend_type_core::ptr_is_present(func.is_null())
                && !(zval_get_type(arg) as ::core::ffi::c_int == IS_REFERENCE)
                && zend_check_arg_send_type(
                    func,
                    n,
                    ZEND_SEND_BY_REF as uint32_t | ZEND_SEND_PREFER_REF as uint32_t,
                ) as ::core::ffi::c_int
                    != 0
            {
                let mut _ref: *mut zend_reference = (if 0 != 0 {
                    if ::core::mem::size_of::<zend_reference>() as usize <= 8 as usize {
                        _emalloc_8()
                    } else if ::core::mem::size_of::<zend_reference>() as usize <= 16 as usize {
                        _emalloc_16()
                    } else if ::core::mem::size_of::<zend_reference>() as usize <= 24 as usize {
                        _emalloc_24()
                    } else if ::core::mem::size_of::<zend_reference>() as usize <= 32 as usize {
                        _emalloc_32()
                    } else if ::core::mem::size_of::<zend_reference>() as usize <= 40 as usize {
                        _emalloc_40()
                    } else if ::core::mem::size_of::<zend_reference>() as usize <= 48 as usize {
                        _emalloc_48()
                    } else if ::core::mem::size_of::<zend_reference>() as usize <= 56 as usize {
                        _emalloc_56()
                    } else if ::core::mem::size_of::<zend_reference>() as usize <= 64 as usize {
                        _emalloc_64()
                    } else if ::core::mem::size_of::<zend_reference>() as usize <= 80 as usize {
                        _emalloc_80()
                    } else if ::core::mem::size_of::<zend_reference>() as usize <= 96 as usize {
                        _emalloc_96()
                    } else if ::core::mem::size_of::<zend_reference>() as usize <= 112 as usize {
                        _emalloc_112()
                    } else if ::core::mem::size_of::<zend_reference>() as usize <= 128 as usize {
                        _emalloc_128()
                    } else if ::core::mem::size_of::<zend_reference>() as usize <= 160 as usize {
                        _emalloc_160()
                    } else if ::core::mem::size_of::<zend_reference>() as usize <= 192 as usize {
                        _emalloc_192()
                    } else if ::core::mem::size_of::<zend_reference>() as usize <= 224 as usize {
                        _emalloc_224()
                    } else if ::core::mem::size_of::<zend_reference>() as usize <= 256 as usize {
                        _emalloc_256()
                    } else if ::core::mem::size_of::<zend_reference>() as usize <= 320 as usize {
                        _emalloc_320()
                    } else if ::core::mem::size_of::<zend_reference>() as usize <= 384 as usize {
                        _emalloc_384()
                    } else if ::core::mem::size_of::<zend_reference>() as usize <= 448 as usize {
                        _emalloc_448()
                    } else if ::core::mem::size_of::<zend_reference>() as usize <= 512 as usize {
                        _emalloc_512()
                    } else if ::core::mem::size_of::<zend_reference>() as usize <= 640 as usize {
                        _emalloc_640()
                    } else if ::core::mem::size_of::<zend_reference>() as usize <= 768 as usize {
                        _emalloc_768()
                    } else if ::core::mem::size_of::<zend_reference>() as usize <= 896 as usize {
                        _emalloc_896()
                    } else if ::core::mem::size_of::<zend_reference>() as usize <= 1024 as usize {
                        _emalloc_1024()
                    } else if ::core::mem::size_of::<zend_reference>() as usize <= 1280 as usize {
                        _emalloc_1280()
                    } else if ::core::mem::size_of::<zend_reference>() as usize <= 1536 as usize {
                        _emalloc_1536()
                    } else if ::core::mem::size_of::<zend_reference>() as usize <= 1792 as usize {
                        _emalloc_1792()
                    } else if ::core::mem::size_of::<zend_reference>() as usize <= 2048 as usize {
                        _emalloc_2048()
                    } else if ::core::mem::size_of::<zend_reference>() as usize <= 2560 as usize {
                        _emalloc_2560()
                    } else if ::core::mem::size_of::<zend_reference>() as usize <= 3072 as usize {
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
                zend_gc_set_refcount(&raw mut (*_ref).gc, 1 as uint32_t);
                (*_ref).gc.u.type_info = GC_REFERENCE as uint32_t;
                let mut _z1: *mut zval = &raw mut (*_ref).val;
                let mut _z2: *const zval = arg;
                let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
                let mut _t: uint32_t = (*_z2).u1.type_info;
                (*_z1).value.counted = _gc;
                (*_z1).u1.type_info = _t;
                (*_ref).sources.ptr = ::core::ptr::null_mut::<_zend_property_info>();
                (*params).value.ref_0 = _ref;
                (*params).u1.type_info = IS_REFERENCE_EX as uint32_t;
                let mut _pz: *mut zval = arg;
                if crate::zend_type_core::value_is_nonzero((*_pz).u1.v.type_flags as ::core::ffi::c_int) {
                    zval_addref_p(_pz as *mut zval);
                }
            } else {
                let mut _z1_0: *mut zval = params;
                let mut _z2_0: *const zval = arg;
                let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
                let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
                (*_z1_0).value.counted = _gc_0;
                (*_z1_0).u1.type_info = _t_0;
                if crate::zend_type_core::flags_any_set(_t_0, Z_TYPE_FLAGS_MASK as uint32_t) {
                    zend_gc_addref(&raw mut (*_gc_0).gc);
                }
            }
            params = params.offset(1);
            n = n.wrapping_add(1);
        }
        _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize) as *mut zval;
        _count = _count.wrapping_sub(1);
    }
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn zend_fcall_info_args(
    mut fci: *mut zend_fcall_info,
    mut args: *mut zval,
) -> zend_result {
    return zend_fcall_info_args_ex(fci, ::core::ptr::null_mut::<zend_function>(), args);
}
#[no_mangle]
pub unsafe extern "C" fn zend_fcall_info_argp(
    mut fci: *mut zend_fcall_info,
    mut argc: uint32_t,
    mut argv: *mut zval,
) {
    zend_fcall_info_args_clear(fci, crate::zend_type_core::value_is_zero(argc));
    if crate::zend_type_core::value_is_nonzero(argc) {
        (*fci).param_count = argc;
        (*fci).params = _erealloc(
            (*fci).params as *mut ::core::ffi::c_void,
            ((*fci).param_count as size_t).wrapping_mul(::core::mem::size_of::<zval>() as size_t),
        ) as *mut zval;
        let mut i: uint32_t = 0 as uint32_t;
        while i < argc {
            let mut _z1: *mut zval = (*fci).params.offset(i as isize) as *mut zval;
            let mut _z2: *const zval = argv.offset(i as isize) as *mut zval;
            let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
            let mut _t: uint32_t = (*_z2).u1.type_info;
            (*_z1).value.counted = _gc;
            (*_z1).u1.type_info = _t;
            if crate::zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
                zend_gc_addref(&raw mut (*_gc).gc);
            }
            i = i.wrapping_add(1);
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_fcall_info_argv(
    mut fci: *mut zend_fcall_info,
    mut argc: uint32_t,
    mut argv: *mut VaListImpl,
) {
    zend_fcall_info_args_clear(fci, crate::zend_type_core::value_is_zero(argc));
    if crate::zend_type_core::value_is_nonzero(argc) {
        let mut arg: *mut zval = ::core::ptr::null_mut::<zval>();
        (*fci).param_count = argc;
        (*fci).params = _erealloc(
            (*fci).params as *mut ::core::ffi::c_void,
            ((*fci).param_count as size_t).wrapping_mul(::core::mem::size_of::<zval>() as size_t),
        ) as *mut zval;
        let mut i: uint32_t = 0 as uint32_t;
        while i < argc {
            arg = (*argv).arg::<*mut zval>();
            let mut _z1: *mut zval = (*fci).params.offset(i as isize) as *mut zval;
            let mut _z2: *const zval = arg;
            let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
            let mut _t: uint32_t = (*_z2).u1.type_info;
            (*_z1).value.counted = _gc;
            (*_z1).u1.type_info = _t;
            if crate::zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
                zend_gc_addref(&raw mut (*_gc).gc);
            }
            i = i.wrapping_add(1);
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_fcall_info_argn(
    mut fci: *mut zend_fcall_info,
    mut argc: uint32_t,
    mut args: ...
) {
    let mut argv: VaListImpl;
    argv = VaListImpl::from_va_list(args.clone());
    zend_fcall_info_argv(fci, argc, &raw mut argv);
}
#[no_mangle]
pub unsafe extern "C" fn zend_fcall_info_call(
    mut fci: *mut zend_fcall_info,
    mut fcc: *mut zend_fcall_info_cache,
    mut retval_ptr: *mut zval,
    mut args: *mut zval,
) -> zend_result {
    let mut retval: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut org_params: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut org_count: uint32_t = 0 as uint32_t;
    let mut result: zend_result = SUCCESS;
    (*fci).retval = if crate::zend_type_core::ptr_is_present(retval_ptr.is_null()) {
        retval_ptr
    } else {
        &raw mut retval
    };
    if crate::zend_type_core::ptr_is_present(args.is_null()) {
        zend_fcall_info_args_save(fci, &raw mut org_count, &raw mut org_params);
        zend_fcall_info_args(fci, args);
    }
    result = zend_call_function(fci, fcc);
    if crate::zend_type_core::ptr_is_absent(retval_ptr.is_null()) && zval_get_type(&raw mut retval) as ::core::ffi::c_int != IS_UNDEF {
        zval_ptr_dtor(&raw mut retval);
    }
    if crate::zend_type_core::ptr_is_present(args.is_null()) {
        zend_fcall_info_args_restore(fci, org_count, org_params);
    }
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn zend_get_callable_zval_from_fcc(
    mut fcc: *const zend_fcall_info_cache,
    mut callable: *mut zval,
) {
    if crate::zend_type_core::ptr_is_present((*fcc).closure.is_null()) {
        let mut __z: *mut zval = callable;
        let mut __o: *mut zend_object = (*fcc).closure;
        zend_gc_addref(&raw mut (*__o).gc);
        (*__z).value.obj = __o as *mut zend_object;
        (*__z).u1.type_info = IS_OBJECT_EX as uint32_t;
    } else if !(*(*fcc).function_handler).common.scope.is_null() {
        let mut __arr: *mut zend_array = if 0 != 0 {
            if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                _zend_new_array_0() as *mut zend_array
            } else {
                _zend_new_array(0 as uint32_t) as *mut zend_array
            }
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        };
        let mut __z_0: *mut zval = callable;
        (*__z_0).value.arr = __arr as *mut zend_array;
        (*__z_0).u1.type_info = IS_ARRAY_EX as uint32_t;
        if crate::zend_type_core::ptr_is_present((*fcc).object.is_null()) {
            zend_gc_addref(&raw mut (*(*fcc).object).gc);
            add_next_index_object(callable, (*fcc).object);
        } else {
            add_next_index_str(
                callable,
                zend_string_copy((*(*fcc).calling_scope).name as *mut zend_string)
                    as *mut zend_string,
            );
        }
        add_next_index_str(
            callable,
            zend_string_copy((*(*fcc).function_handler).common.function_name as *mut zend_string)
                as *mut zend_string,
        );
    } else {
        let mut __z_1: *mut zval = callable;
        let mut __s: *mut zend_string = (*(*fcc).function_handler).common.function_name;
        (*__z_1).value.str_0 = __s as *mut zend_string;
        if crate::zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
            (*__z_1).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
        } else {
            zend_gc_addref(&raw mut (*__s).gc);
            (*__z_1).u1.type_info = IS_STRING_EX as uint32_t;
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn zend_get_module_version(
    mut module_name: *const ::core::ffi::c_char,
) -> *const ::core::ffi::c_char {
    let mut lname: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut name_len: size_t = strlen(module_name);
    let mut module: *mut zend_module_entry = ::core::ptr::null_mut::<zend_module_entry>();
    lname = zend_string_alloc(name_len, 0 as ::core::ffi::c_int != 0) as *mut zend_string;
    zend_str_tolower_copy(
        &raw mut (*lname).val as *mut ::core::ffi::c_char,
        module_name,
        name_len,
    );
    module = zend_hash_find_ptr(&raw mut module_registry, lname as *mut zend_string)
        as *mut zend_module_entry;
    zend_string_efree(lname as *mut zend_string);
    return if crate::zend_type_core::ptr_is_present(module.is_null()) {
        (*module).version
    } else {
        ::core::ptr::null::<::core::ffi::c_char>()
    };
}
#[inline(always)]
unsafe extern "C" fn is_persistent_class(mut ce: *mut zend_class_entry) -> bool {
    return crate::zend_type_core::flags_any_set((*ce).type_0 as ::core::ffi::c_int, ZEND_INTERNAL_CLASS)
        && (*(*ce).info.internal.module).type_0 as ::core::ffi::c_int == MODULE_PERSISTENT;
}
#[no_mangle]
pub unsafe extern "C" fn zend_declare_typed_property(
    mut ce: *mut zend_class_entry,
    mut name: *mut zend_string,
    mut property: *mut zval,
    mut access_type: ::core::ffi::c_int,
    mut doc_comment: *mut zend_string,
    mut type_0: zend_type,
) -> *mut zend_property_info {
    let mut current_block: u64;
    let mut property_info: *mut zend_property_info = ::core::ptr::null_mut::<zend_property_info>();
    let mut property_info_ptr: *mut zend_property_info =
        ::core::ptr::null_mut::<zend_property_info>();
    if type_0.type_mask & _ZEND_TYPE_MASK as uint32_t != 0 as uint32_t {
        (*ce).ce_flags |= ZEND_ACC_HAS_TYPE_HINTS as uint32_t;
        if crate::zend_type_core::flags_any_set(access_type, ZEND_ACC_READONLY) {
            (*ce).ce_flags |= ZEND_ACC_HAS_READONLY_PROPS as uint32_t;
        }
    }
    if (*ce).type_0 as ::core::ffi::c_int == ZEND_INTERNAL_CLASS {
        property_info = (if 1 as ::core::ffi::c_int != 0 {
            __zend_malloc(::core::mem::size_of::<zend_property_info>() as size_t)
        } else if 0 != 0 {
            if ::core::mem::size_of::<zend_property_info>() as usize <= 8 as usize {
                _emalloc_8()
            } else if ::core::mem::size_of::<zend_property_info>() as usize <= 16 as usize {
                _emalloc_16()
            } else if ::core::mem::size_of::<zend_property_info>() as usize <= 24 as usize {
                _emalloc_24()
            } else if ::core::mem::size_of::<zend_property_info>() as usize <= 32 as usize {
                _emalloc_32()
            } else if ::core::mem::size_of::<zend_property_info>() as usize <= 40 as usize {
                _emalloc_40()
            } else if ::core::mem::size_of::<zend_property_info>() as usize <= 48 as usize {
                _emalloc_48()
            } else if ::core::mem::size_of::<zend_property_info>() as usize <= 56 as usize {
                _emalloc_56()
            } else if ::core::mem::size_of::<zend_property_info>() as usize <= 64 as usize {
                _emalloc_64()
            } else if ::core::mem::size_of::<zend_property_info>() as usize <= 80 as usize {
                _emalloc_80()
            } else if ::core::mem::size_of::<zend_property_info>() as usize <= 96 as usize {
                _emalloc_96()
            } else if ::core::mem::size_of::<zend_property_info>() as usize <= 112 as usize {
                _emalloc_112()
            } else if ::core::mem::size_of::<zend_property_info>() as usize <= 128 as usize {
                _emalloc_128()
            } else if ::core::mem::size_of::<zend_property_info>() as usize <= 160 as usize {
                _emalloc_160()
            } else if ::core::mem::size_of::<zend_property_info>() as usize <= 192 as usize {
                _emalloc_192()
            } else if ::core::mem::size_of::<zend_property_info>() as usize <= 224 as usize {
                _emalloc_224()
            } else if ::core::mem::size_of::<zend_property_info>() as usize <= 256 as usize {
                _emalloc_256()
            } else if ::core::mem::size_of::<zend_property_info>() as usize <= 320 as usize {
                _emalloc_320()
            } else if ::core::mem::size_of::<zend_property_info>() as usize <= 384 as usize {
                _emalloc_384()
            } else if ::core::mem::size_of::<zend_property_info>() as usize <= 448 as usize {
                _emalloc_448()
            } else if ::core::mem::size_of::<zend_property_info>() as usize <= 512 as usize {
                _emalloc_512()
            } else if ::core::mem::size_of::<zend_property_info>() as usize <= 640 as usize {
                _emalloc_640()
            } else if ::core::mem::size_of::<zend_property_info>() as usize <= 768 as usize {
                _emalloc_768()
            } else if ::core::mem::size_of::<zend_property_info>() as usize <= 896 as usize {
                _emalloc_896()
            } else if ::core::mem::size_of::<zend_property_info>() as usize <= 1024 as usize {
                _emalloc_1024()
            } else if ::core::mem::size_of::<zend_property_info>() as usize <= 1280 as usize {
                _emalloc_1280()
            } else if ::core::mem::size_of::<zend_property_info>() as usize <= 1536 as usize {
                _emalloc_1536()
            } else if ::core::mem::size_of::<zend_property_info>() as usize <= 1792 as usize {
                _emalloc_1792()
            } else if ::core::mem::size_of::<zend_property_info>() as usize <= 2048 as usize {
                _emalloc_2048()
            } else if ::core::mem::size_of::<zend_property_info>() as usize <= 2560 as usize {
                _emalloc_2560()
            } else if ::core::mem::size_of::<zend_property_info>() as usize <= 3072 as usize {
                _emalloc_3072()
            } else if ::core::mem::size_of::<zend_property_info>() as usize
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(::core::mem::size_of::<zend_property_info>() as size_t)
            } else {
                _emalloc_huge(::core::mem::size_of::<zend_property_info>() as size_t)
            }
        } else {
            _emalloc(::core::mem::size_of::<zend_property_info>() as size_t)
        }) as *mut zend_property_info;
    } else {
        property_info = zend_arena_alloc(
            &raw mut compiler_globals.arena,
            ::core::mem::size_of::<zend_property_info>() as size_t,
        ) as *mut zend_property_info;
        if zval_get_type(property) as ::core::ffi::c_int == IS_CONSTANT_AST {
            (*ce).ce_flags &= !ZEND_ACC_CONSTANTS_UPDATED as uint32_t;
            if crate::zend_type_core::flags_any_set(access_type, ZEND_ACC_STATIC) {
                (*ce).ce_flags |= ZEND_ACC_HAS_AST_STATICS as uint32_t;
            } else {
                (*ce).ce_flags |= ZEND_ACC_HAS_AST_PROPERTIES as uint32_t;
            }
        }
    }
    if zval_get_type(property) as ::core::ffi::c_int == IS_STRING
        && crate::zend_type_core::flags_are_clear(zval_gc_flags((*(*property).value.str_0).gc.u.type_info), IS_STR_INTERNED as uint32_t)
    {
        zval_make_interned_string(property);
    }
    if crate::zend_type_core::flags_are_clear(access_type, ZEND_ACC_PPP_MASK) {
        access_type |= ZEND_ACC_PUBLIC;
    }
    if access_type & (ZEND_ACC_PUBLIC | ZEND_ACC_READONLY | ZEND_ACC_PPP_SET_MASK)
        == ZEND_ACC_PUBLIC | ZEND_ACC_READONLY
    {
        access_type |= ZEND_ACC_PROTECTED_SET;
    } else if (access_type
        & ((1 as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
            | (1 as ::core::ffi::c_int) << 11 as ::core::ffi::c_int
            | (1 as ::core::ffi::c_int) << 12 as ::core::ffi::c_int)
        != 0) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        if !(type_0.type_mask & _ZEND_TYPE_MASK as uint32_t != 0 as uint32_t) {
            zend_error_noreturn(
                if (*ce).type_0 as ::core::ffi::c_int == ZEND_INTERNAL_CLASS {
                    E_CORE_ERROR
                } else {
                    E_COMPILE_ERROR
                },
                b"Property with asymmetric visibility %s::$%s must have type\0" as *const u8
                    as *const ::core::ffi::c_char,
                &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
                &raw mut (*name).val as *mut ::core::ffi::c_char,
            );
        }
        let mut get_visibility: uint32_t =
            zend_visibility_to_set_visibility((access_type & ZEND_ACC_PPP_MASK) as uint32_t);
        let mut set_visibility: uint32_t = (access_type & ZEND_ACC_PPP_SET_MASK) as uint32_t;
        if get_visibility > set_visibility {
            zend_error_noreturn(
                if (*ce).type_0 as ::core::ffi::c_int == ZEND_INTERNAL_CLASS {
                    E_CORE_ERROR
                } else {
                    E_COMPILE_ERROR
                },
                b"Visibility of property %s::$%s must not be weaker than set visibility\0"
                    as *const u8 as *const ::core::ffi::c_char,
                &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
                &raw mut (*name).val as *mut ::core::ffi::c_char,
            );
        }
        if access_type & (ZEND_ACC_PUBLIC | ZEND_ACC_PUBLIC_SET)
            == ZEND_ACC_PUBLIC | ZEND_ACC_PUBLIC_SET
            || access_type & (ZEND_ACC_PROTECTED | ZEND_ACC_PROTECTED_SET)
                == ZEND_ACC_PROTECTED | ZEND_ACC_PROTECTED_SET
            || access_type & (ZEND_ACC_PRIVATE | ZEND_ACC_PRIVATE_SET)
                == ZEND_ACC_PRIVATE | ZEND_ACC_PRIVATE_SET
        {
            access_type &= !ZEND_ACC_PPP_SET_MASK;
        }
        if crate::zend_type_core::flags_any_set(access_type, ZEND_ACC_PRIVATE_SET) {
            access_type |= ZEND_ACC_FINAL;
        }
    }
    if crate::zend_type_core::flags_any_set(access_type, ZEND_ACC_VIRTUAL) {
        if zval_get_type(property) as ::core::ffi::c_int == IS_UNDEF {
            (*property_info).offset = -(1 as ::core::ffi::c_int) as uint32_t;
            current_block = 7509704684845524800;
        } else {
            current_block = 15597372965620363352;
        }
    } else {
        current_block = 15597372965620363352;
    }
    match current_block {
        15597372965620363352 => {
            if crate::zend_type_core::flags_any_set(access_type, ZEND_ACC_STATIC) {
                property_info_ptr =
                    zend_hash_find_ptr(&raw mut (*ce).properties_info, name as *mut zend_string)
                        as *mut zend_property_info;
                if crate::zend_type_core::ptr_is_present(property_info_ptr.is_null()) {
                    (*property_info).offset = (*property_info_ptr).offset;
                    zval_ptr_dtor(
                        (*ce)
                            .default_static_members_table
                            .offset((*property_info).offset as isize)
                            as *mut zval,
                    );
                    if crate::zend_type_core::ptr_is_present((*property_info_ptr).doc_comment.is_null()) && (*property_info_ptr).ce == ce
                    {
                        zend_string_release((*property_info_ptr).doc_comment as *mut zend_string);
                    }
                    zend_hash_del(&raw mut (*ce).properties_info, name as *mut zend_string);
                } else {
                    let fresh36 = (*ce).default_static_members_count;
                    (*ce).default_static_members_count = (*ce).default_static_members_count + 1;
                    (*property_info).offset = fresh36 as uint32_t;
                    (*ce).default_static_members_table =
                        (if crate::zend_type_core::value_is_one((*ce).type_0 as ::core::ffi::c_int) {
                            __zend_realloc(
                                (*ce).default_static_members_table as *mut ::core::ffi::c_void,
                                (::core::mem::size_of::<zval>() as size_t)
                                    .wrapping_mul((*ce).default_static_members_count as size_t),
                            )
                        } else {
                            _erealloc(
                                (*ce).default_static_members_table as *mut ::core::ffi::c_void,
                                (::core::mem::size_of::<zval>() as size_t)
                                    .wrapping_mul((*ce).default_static_members_count as size_t),
                            )
                        }) as *mut zval;
                }
                let mut _z1: *mut zval = (*ce)
                    .default_static_members_table
                    .offset((*property_info).offset as isize)
                    as *mut zval;
                let mut _z2: *const zval = property;
                let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
                let mut _t: uint32_t = (*_z2).u1.type_info;
                (*_z1).value.counted = _gc;
                (*_z1).u1.type_info = _t;
                if crate::zend_type_core::ptr_is_absent((*ce).static_members_table__ptr.is_null()) {
                    if (*ce).type_0 as ::core::ffi::c_int == ZEND_INTERNAL_CLASS
                        && (*(*ce).info.internal.module).type_0 as ::core::ffi::c_int
                            == MODULE_PERSISTENT
                    {
                        (*ce).static_members_table__ptr = zend_map_ptr_new() as *mut zval;
                    }
                }
            } else {
                let mut property_default_ptr: *mut zval = ::core::ptr::null_mut::<zval>();
                property_info_ptr =
                    zend_hash_find_ptr(&raw mut (*ce).properties_info, name as *mut zend_string)
                        as *mut zend_property_info;
                if crate::zend_type_core::ptr_is_present(property_info_ptr.is_null()) {
                    (*property_info).offset = (*property_info_ptr).offset;
                    zval_ptr_dtor(
                        (*ce).default_properties_table.offset(
                            ((*property_info)
                                .offset
                                .wrapping_sub(
                                    (40 as usize).wrapping_add(
                                        (::core::mem::size_of::<zval>() as usize)
                                            .wrapping_mul(0 as usize),
                                    ) as uint32_t,
                                ) as usize)
                                .wrapping_div(::core::mem::size_of::<zval>() as usize)
                                as isize,
                        ) as *mut zval,
                    );
                    if crate::zend_type_core::ptr_is_present((*property_info_ptr).doc_comment.is_null()) && (*property_info_ptr).ce == ce
                    {
                        zend_string_release_ex(
                            (*property_info_ptr).doc_comment as *mut zend_string,
                            1 as ::core::ffi::c_int != 0,
                        );
                    }
                    zend_hash_del(&raw mut (*ce).properties_info, name as *mut zend_string);
                    let ref mut fresh37 = *(*ce).properties_info_table.offset(
                        ((*property_info)
                            .offset
                            .wrapping_sub((40 as usize).wrapping_add(
                                (::core::mem::size_of::<zval>() as usize).wrapping_mul(0 as usize),
                            ) as uint32_t) as usize)
                            .wrapping_div(::core::mem::size_of::<zval>() as usize)
                            as isize,
                    );
                    *fresh37 = property_info as *mut _zend_property_info;
                } else {
                    (*property_info).offset = (40 as usize).wrapping_add(
                        (::core::mem::size_of::<zval>() as usize)
                            .wrapping_mul((*ce).default_properties_count as usize),
                    ) as uint32_t;
                    (*ce).default_properties_count += 1;
                    (*ce).default_properties_table =
                        (if crate::zend_type_core::value_is_one((*ce).type_0 as ::core::ffi::c_int) {
                            __zend_realloc(
                                (*ce).default_properties_table as *mut ::core::ffi::c_void,
                                (::core::mem::size_of::<zval>() as size_t)
                                    .wrapping_mul((*ce).default_properties_count as size_t),
                            )
                        } else {
                            _erealloc(
                                (*ce).default_properties_table as *mut ::core::ffi::c_void,
                                (::core::mem::size_of::<zval>() as size_t)
                                    .wrapping_mul((*ce).default_properties_count as size_t),
                            )
                        }) as *mut zval;
                    if (*ce).type_0 as ::core::ffi::c_int == ZEND_INTERNAL_CLASS {
                        (*ce).properties_info_table = (if 1 as ::core::ffi::c_int != 0 {
                            __zend_realloc(
                                (*ce).properties_info_table as *mut ::core::ffi::c_void,
                                (::core::mem::size_of::<*mut zend_property_info>() as size_t)
                                    .wrapping_mul((*ce).default_properties_count as size_t),
                            )
                        } else {
                            _erealloc(
                                (*ce).properties_info_table as *mut ::core::ffi::c_void,
                                (::core::mem::size_of::<*mut zend_property_info>() as size_t)
                                    .wrapping_mul((*ce).default_properties_count as size_t),
                            )
                        })
                            as *mut *mut _zend_property_info;
                        let ref mut fresh38 = *(*ce).properties_info_table.offset(
                            ((*ce).default_properties_count - 1 as ::core::ffi::c_int) as isize,
                        );
                        *fresh38 = property_info as *mut _zend_property_info;
                    }
                }
                property_default_ptr = (*ce).default_properties_table.offset(
                    ((*property_info)
                        .offset
                        .wrapping_sub((40 as usize).wrapping_add(
                            (::core::mem::size_of::<zval>() as usize).wrapping_mul(0 as usize),
                        ) as uint32_t) as usize)
                        .wrapping_div(::core::mem::size_of::<zval>() as usize)
                        as isize,
                ) as *mut zval as *mut zval;
                let mut _z1_0: *mut zval = property_default_ptr;
                let mut _z2_0: *const zval = property;
                let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
                let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
                (*_z1_0).value.counted = _gc_0;
                (*_z1_0).u1.type_info = _t_0;
                (*property_default_ptr).u2.extra =
                    (if zval_get_type(property) as ::core::ffi::c_int == IS_UNDEF {
                        IS_PROP_UNINIT
                    } else {
                        0 as ::core::ffi::c_int
                    }) as uint32_t;
            }
        }
        _ => {}
    }
    if crate::zend_type_core::flags_any_set((*ce).type_0 as ::core::ffi::c_int, ZEND_INTERNAL_CLASS) {
        if is_persistent_class(ce) {
            name = zend_new_interned_string.expect("non-null function pointer")(zend_string_copy(
                name as *mut zend_string,
            )) as *mut zend_string;
        }
        if crate::zend_type_core::value_is_nonzero((*property).u1.v.type_flags as ::core::ffi::c_int) {
            zend_error_noreturn(
                E_CORE_ERROR,
                b"Internal zvals cannot be refcounted\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
    }
    if crate::zend_type_core::flags_any_set(access_type, ZEND_ACC_PUBLIC) {
        (*property_info).name = zend_string_copy(name as *mut zend_string) as *mut zend_string;
    } else if crate::zend_type_core::flags_any_set(access_type, ZEND_ACC_PRIVATE) {
        (*property_info).name = zend_mangle_property_name(
            &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
            (*(*ce).name).len,
            &raw mut (*name).val as *mut ::core::ffi::c_char,
            (*name).len,
            is_persistent_class(ce),
        );
    } else {
        (*property_info).name = zend_mangle_property_name(
            b"*\0" as *const u8 as *const ::core::ffi::c_char,
            1 as size_t,
            &raw mut (*name).val as *mut ::core::ffi::c_char,
            (*name).len,
            is_persistent_class(ce),
        );
    }
    (*property_info).name = zend_new_interned_string.expect("non-null function pointer")(
        (*property_info).name as *mut zend_string,
    ) as *mut zend_string;
    (*property_info).flags = access_type as uint32_t;
    (*property_info).doc_comment = doc_comment;
    (*property_info).attributes = ::core::ptr::null_mut::<HashTable>();
    (*property_info).prototype = property_info;
    (*property_info).hooks = ::core::ptr::null_mut::<*mut zend_function>();
    (*property_info).ce = ce;
    (*property_info).type_0 = type_0;
    if is_persistent_class(ce) {
        zend_normalize_internal_type(&raw mut (*property_info).type_0);
    }
    zend_hash_update_ptr(
        &raw mut (*ce).properties_info,
        name as *mut zend_string,
        property_info as *mut ::core::ffi::c_void,
    );
    return property_info;
}
#[no_mangle]
pub unsafe extern "C" fn zend_try_assign_typed_ref_ex(
    mut ref_0: *mut zend_reference,
    mut val: *mut zval,
    mut strict: bool,
) -> zend_result {
    if !zend_verify_ref_assignable_zval(ref_0, val, strict) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        zval_ptr_dtor(val as *mut zval);
        return FAILURE;
    } else {
        zend_safe_assign_to_variable_noref(&raw mut (*ref_0).val, val);
        return SUCCESS;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zend_try_assign_typed_ref(
    mut ref_0: *mut zend_reference,
    mut val: *mut zval,
) -> zend_result {
    return zend_try_assign_typed_ref_ex(
        ref_0,
        val,
        !(*executor_globals.current_execute_data)
            .prev_execute_data
            .is_null()
            && !(*(*executor_globals.current_execute_data).prev_execute_data)
                .func
                .is_null()
            && crate::zend_type_core::flags_any_set((*(*(*executor_globals.current_execute_data).prev_execute_data).func).common.fn_flags, ZEND_ACC_STRICT_TYPES as uint32_t),
    );
}
#[no_mangle]
pub unsafe extern "C" fn zend_try_assign_typed_ref_null(
    mut ref_0: *mut zend_reference,
) -> zend_result {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    tmp.u1.type_info = IS_NULL as uint32_t;
    return zend_try_assign_typed_ref(ref_0, &raw mut tmp);
}
#[no_mangle]
pub unsafe extern "C" fn zend_try_assign_typed_ref_bool(
    mut ref_0: *mut zend_reference,
    mut val: bool,
) -> zend_result {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    tmp.u1.type_info = (if crate::zend_type_core::value_is_nonzero(val as ::core::ffi::c_int) {
        IS_TRUE
    } else {
        IS_FALSE
    }) as uint32_t;
    return zend_try_assign_typed_ref(ref_0, &raw mut tmp);
}
#[no_mangle]
pub unsafe extern "C" fn zend_try_assign_typed_ref_long(
    mut ref_0: *mut zend_reference,
    mut lval: zend_long,
) -> zend_result {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z: *mut zval = &raw mut tmp;
    (*__z).value.lval = lval;
    (*__z).u1.type_info = IS_LONG as uint32_t;
    return zend_try_assign_typed_ref(ref_0, &raw mut tmp);
}
#[no_mangle]
pub unsafe extern "C" fn zend_try_assign_typed_ref_double(
    mut ref_0: *mut zend_reference,
    mut dval: ::core::ffi::c_double,
) -> zend_result {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z: *mut zval = &raw mut tmp;
    (*__z).value.dval = dval;
    (*__z).u1.type_info = IS_DOUBLE as uint32_t;
    return zend_try_assign_typed_ref(ref_0, &raw mut tmp);
}
#[no_mangle]
pub unsafe extern "C" fn zend_try_assign_typed_ref_empty_string(
    mut ref_0: *mut zend_reference,
) -> zend_result {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z: *mut zval = &raw mut tmp;
    let mut __s: *mut zend_string = zend_empty_string as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
    return zend_try_assign_typed_ref(ref_0, &raw mut tmp);
}
#[no_mangle]
pub unsafe extern "C" fn zend_try_assign_typed_ref_str(
    mut ref_0: *mut zend_reference,
    mut str: *mut zend_string,
) -> zend_result {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z: *mut zval = &raw mut tmp;
    let mut __s: *mut zend_string = str;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info =
        (if crate::zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
            IS_INTERNED_STRING_EX
        } else {
            IS_STRING_EX
        }) as uint32_t;
    return zend_try_assign_typed_ref(ref_0, &raw mut tmp);
}
#[no_mangle]
pub unsafe extern "C" fn zend_try_assign_typed_ref_string(
    mut ref_0: *mut zend_reference,
    mut string: *const ::core::ffi::c_char,
) -> zend_result {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut _s: *const ::core::ffi::c_char = string;
    let mut __z: *mut zval = &raw mut tmp;
    let mut __s: *mut zend_string =
        zend_string_init(_s, strlen(_s), 0 as ::core::ffi::c_int != 0) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    return zend_try_assign_typed_ref(ref_0, &raw mut tmp);
}
#[no_mangle]
pub unsafe extern "C" fn zend_try_assign_typed_ref_stringl(
    mut ref_0: *mut zend_reference,
    mut string: *const ::core::ffi::c_char,
    mut len: size_t,
) -> zend_result {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z: *mut zval = &raw mut tmp;
    let mut __s: *mut zend_string =
        zend_string_init(string, len, 0 as ::core::ffi::c_int != 0) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    return zend_try_assign_typed_ref(ref_0, &raw mut tmp);
}
#[no_mangle]
pub unsafe extern "C" fn zend_try_assign_typed_ref_arr(
    mut ref_0: *mut zend_reference,
    mut arr: *mut zend_array,
) -> zend_result {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __arr: *mut zend_array = arr;
    let mut __z: *mut zval = &raw mut tmp;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    return zend_try_assign_typed_ref(ref_0, &raw mut tmp);
}
#[no_mangle]
pub unsafe extern "C" fn zend_try_assign_typed_ref_res(
    mut ref_0: *mut zend_reference,
    mut res: *mut zend_resource,
) -> zend_result {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z: *mut zval = &raw mut tmp;
    (*__z).value.res = res;
    (*__z).u1.type_info = IS_RESOURCE_EX as uint32_t;
    return zend_try_assign_typed_ref(ref_0, &raw mut tmp);
}
#[no_mangle]
pub unsafe extern "C" fn zend_try_assign_typed_ref_zval(
    mut ref_0: *mut zend_reference,
    mut zv: *mut zval,
) -> zend_result {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut _z1: *mut zval = &raw mut tmp;
    let mut _z2: *const zval = zv;
    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
    let mut _t: uint32_t = (*_z2).u1.type_info;
    (*_z1).value.counted = _gc;
    (*_z1).u1.type_info = _t;
    return zend_try_assign_typed_ref(ref_0, &raw mut tmp);
}
#[no_mangle]
pub unsafe extern "C" fn zend_try_assign_typed_ref_zval_ex(
    mut ref_0: *mut zend_reference,
    mut zv: *mut zval,
    mut strict: bool,
) -> zend_result {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut _z1: *mut zval = &raw mut tmp;
    let mut _z2: *const zval = zv;
    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
    let mut _t: uint32_t = (*_z2).u1.type_info;
    (*_z1).value.counted = _gc;
    (*_z1).u1.type_info = _t;
    return zend_try_assign_typed_ref_ex(ref_0, &raw mut tmp, strict);
}
#[no_mangle]
pub unsafe extern "C" fn zend_declare_property_ex(
    mut ce: *mut zend_class_entry,
    mut name: *mut zend_string,
    mut property: *mut zval,
    mut access_type: ::core::ffi::c_int,
    mut doc_comment: *mut zend_string,
) {
    zend_declare_typed_property(
        ce,
        name,
        property,
        access_type,
        doc_comment,
        zend_type {
            ptr: NULL,
            type_mask: 0 as uint32_t,
        },
    );
}
#[no_mangle]
pub unsafe extern "C" fn zend_declare_property(
    mut ce: *mut zend_class_entry,
    mut name: *const ::core::ffi::c_char,
    mut name_length: size_t,
    mut property: *mut zval,
    mut access_type: ::core::ffi::c_int,
) {
    let mut key: *mut zend_string =
        zend_string_init(name, name_length, is_persistent_class(ce)) as *mut zend_string;
    zend_declare_property_ex(
        ce,
        key,
        property,
        access_type,
        ::core::ptr::null_mut::<zend_string>(),
    );
    zend_string_release(key as *mut zend_string);
}
#[no_mangle]
pub unsafe extern "C" fn zend_declare_property_null(
    mut ce: *mut zend_class_entry,
    mut name: *const ::core::ffi::c_char,
    mut name_length: size_t,
    mut access_type: ::core::ffi::c_int,
) {
    let mut property: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    property.u1.type_info = IS_NULL as uint32_t;
    zend_declare_property(ce, name, name_length, &raw mut property, access_type);
}
#[no_mangle]
pub unsafe extern "C" fn zend_declare_property_bool(
    mut ce: *mut zend_class_entry,
    mut name: *const ::core::ffi::c_char,
    mut name_length: size_t,
    mut value: zend_long,
    mut access_type: ::core::ffi::c_int,
) {
    let mut property: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    property.u1.type_info = (if crate::zend_type_core::value_is_nonzero(value) { IS_TRUE } else { IS_FALSE }) as uint32_t;
    zend_declare_property(ce, name, name_length, &raw mut property, access_type);
}
#[no_mangle]
pub unsafe extern "C" fn zend_declare_property_long(
    mut ce: *mut zend_class_entry,
    mut name: *const ::core::ffi::c_char,
    mut name_length: size_t,
    mut value: zend_long,
    mut access_type: ::core::ffi::c_int,
) {
    let mut property: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z: *mut zval = &raw mut property;
    (*__z).value.lval = value;
    (*__z).u1.type_info = IS_LONG as uint32_t;
    zend_declare_property(ce, name, name_length, &raw mut property, access_type);
}
#[no_mangle]
pub unsafe extern "C" fn zend_declare_property_double(
    mut ce: *mut zend_class_entry,
    mut name: *const ::core::ffi::c_char,
    mut name_length: size_t,
    mut value: ::core::ffi::c_double,
    mut access_type: ::core::ffi::c_int,
) {
    let mut property: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z: *mut zval = &raw mut property;
    (*__z).value.dval = value;
    (*__z).u1.type_info = IS_DOUBLE as uint32_t;
    zend_declare_property(ce, name, name_length, &raw mut property, access_type);
}
#[no_mangle]
pub unsafe extern "C" fn zend_declare_property_string(
    mut ce: *mut zend_class_entry,
    mut name: *const ::core::ffi::c_char,
    mut name_length: size_t,
    mut value: *const ::core::ffi::c_char,
    mut access_type: ::core::ffi::c_int,
) {
    let mut property: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z: *mut zval = &raw mut property;
    let mut __s: *mut zend_string = zend_string_init(
        value,
        strlen(value),
        (*ce).type_0 as ::core::ffi::c_int & 1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    zend_declare_property(ce, name, name_length, &raw mut property, access_type);
}
#[no_mangle]
pub unsafe extern "C" fn zend_declare_property_stringl(
    mut ce: *mut zend_class_entry,
    mut name: *const ::core::ffi::c_char,
    mut name_length: size_t,
    mut value: *const ::core::ffi::c_char,
    mut value_len: size_t,
    mut access_type: ::core::ffi::c_int,
) {
    let mut property: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z: *mut zval = &raw mut property;
    let mut __s: *mut zend_string = zend_string_init(
        value,
        value_len,
        (*ce).type_0 as ::core::ffi::c_int & 1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    zend_declare_property(ce, name, name_length, &raw mut property, access_type);
}
#[no_mangle]
pub unsafe extern "C" fn zend_declare_typed_class_constant(
    mut ce: *mut zend_class_entry,
    mut name: *mut zend_string,
    mut value: *mut zval,
    mut flags: ::core::ffi::c_int,
    mut doc_comment: *mut zend_string,
    mut type_0: zend_type,
) -> *mut zend_class_constant {
    let mut c: *mut zend_class_constant = ::core::ptr::null_mut::<zend_class_constant>();
    if crate::zend_type_core::flags_any_set((*ce).ce_flags, ZEND_ACC_INTERFACE as uint32_t) {
        if crate::zend_type_core::flags_are_clear(flags, ZEND_ACC_PUBLIC) {
            zend_error_noreturn(
                E_COMPILE_ERROR,
                b"Access type for interface constant %s::%s must be public\0" as *const u8
                    as *const ::core::ffi::c_char,
                &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
                &raw mut (*name).val as *mut ::core::ffi::c_char,
            );
        }
    }
    if (*name).len
        == (**zend_known_strings.offset(ZEND_STR_CLASS as ::core::ffi::c_int as isize)).len
        && zend_binary_strcasecmp(
            &raw mut (*name).val as *mut ::core::ffi::c_char,
            (*name).len,
            &raw mut (**zend_known_strings.offset(ZEND_STR_CLASS as ::core::ffi::c_int as isize))
                .val as *mut ::core::ffi::c_char,
            (**zend_known_strings.offset(ZEND_STR_CLASS as ::core::ffi::c_int as isize)).len,
        ) == 0
    {
        zend_error_noreturn(
            if (*ce).type_0 as ::core::ffi::c_int == ZEND_INTERNAL_CLASS {
                E_CORE_ERROR
            } else {
                E_COMPILE_ERROR
            },
            b"A class constant must not be called 'class'; it is reserved for class name fetching\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
    }
    if zval_get_type(value) as ::core::ffi::c_int == IS_STRING
        && crate::zend_type_core::flags_are_clear(zval_gc_flags((*(*value).value.str_0).gc.u.type_info), IS_STR_INTERNED as uint32_t)
    {
        zval_make_interned_string(value);
    }
    if (*ce).type_0 as ::core::ffi::c_int == ZEND_INTERNAL_CLASS {
        c = (if 1 as ::core::ffi::c_int != 0 {
            __zend_malloc(::core::mem::size_of::<zend_class_constant>() as size_t)
        } else if 0 != 0 {
            if ::core::mem::size_of::<zend_class_constant>() as usize <= 8 as usize {
                _emalloc_8()
            } else if ::core::mem::size_of::<zend_class_constant>() as usize <= 16 as usize {
                _emalloc_16()
            } else if ::core::mem::size_of::<zend_class_constant>() as usize <= 24 as usize {
                _emalloc_24()
            } else if ::core::mem::size_of::<zend_class_constant>() as usize <= 32 as usize {
                _emalloc_32()
            } else if ::core::mem::size_of::<zend_class_constant>() as usize <= 40 as usize {
                _emalloc_40()
            } else if ::core::mem::size_of::<zend_class_constant>() as usize <= 48 as usize {
                _emalloc_48()
            } else if ::core::mem::size_of::<zend_class_constant>() as usize <= 56 as usize {
                _emalloc_56()
            } else if ::core::mem::size_of::<zend_class_constant>() as usize <= 64 as usize {
                _emalloc_64()
            } else if ::core::mem::size_of::<zend_class_constant>() as usize <= 80 as usize {
                _emalloc_80()
            } else if ::core::mem::size_of::<zend_class_constant>() as usize <= 96 as usize {
                _emalloc_96()
            } else if ::core::mem::size_of::<zend_class_constant>() as usize <= 112 as usize {
                _emalloc_112()
            } else if ::core::mem::size_of::<zend_class_constant>() as usize <= 128 as usize {
                _emalloc_128()
            } else if ::core::mem::size_of::<zend_class_constant>() as usize <= 160 as usize {
                _emalloc_160()
            } else if ::core::mem::size_of::<zend_class_constant>() as usize <= 192 as usize {
                _emalloc_192()
            } else if ::core::mem::size_of::<zend_class_constant>() as usize <= 224 as usize {
                _emalloc_224()
            } else if ::core::mem::size_of::<zend_class_constant>() as usize <= 256 as usize {
                _emalloc_256()
            } else if ::core::mem::size_of::<zend_class_constant>() as usize <= 320 as usize {
                _emalloc_320()
            } else if ::core::mem::size_of::<zend_class_constant>() as usize <= 384 as usize {
                _emalloc_384()
            } else if ::core::mem::size_of::<zend_class_constant>() as usize <= 448 as usize {
                _emalloc_448()
            } else if ::core::mem::size_of::<zend_class_constant>() as usize <= 512 as usize {
                _emalloc_512()
            } else if ::core::mem::size_of::<zend_class_constant>() as usize <= 640 as usize {
                _emalloc_640()
            } else if ::core::mem::size_of::<zend_class_constant>() as usize <= 768 as usize {
                _emalloc_768()
            } else if ::core::mem::size_of::<zend_class_constant>() as usize <= 896 as usize {
                _emalloc_896()
            } else if ::core::mem::size_of::<zend_class_constant>() as usize <= 1024 as usize {
                _emalloc_1024()
            } else if ::core::mem::size_of::<zend_class_constant>() as usize <= 1280 as usize {
                _emalloc_1280()
            } else if ::core::mem::size_of::<zend_class_constant>() as usize <= 1536 as usize {
                _emalloc_1536()
            } else if ::core::mem::size_of::<zend_class_constant>() as usize <= 1792 as usize {
                _emalloc_1792()
            } else if ::core::mem::size_of::<zend_class_constant>() as usize <= 2048 as usize {
                _emalloc_2048()
            } else if ::core::mem::size_of::<zend_class_constant>() as usize <= 2560 as usize {
                _emalloc_2560()
            } else if ::core::mem::size_of::<zend_class_constant>() as usize <= 3072 as usize {
                _emalloc_3072()
            } else if ::core::mem::size_of::<zend_class_constant>() as usize
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(::core::mem::size_of::<zend_class_constant>() as size_t)
            } else {
                _emalloc_huge(::core::mem::size_of::<zend_class_constant>() as size_t)
            }
        } else {
            _emalloc(::core::mem::size_of::<zend_class_constant>() as size_t)
        }) as *mut zend_class_constant;
        type_0.type_mask & _ZEND_TYPE_MAY_BE_MASK as uint32_t != MAY_BE_ANY as uint32_t;
    } else {
        c = zend_arena_alloc(
            &raw mut compiler_globals.arena,
            ::core::mem::size_of::<zend_class_constant>() as size_t,
        ) as *mut zend_class_constant;
    }
    let mut _z1: *mut zval = &raw mut (*c).value;
    let mut _z2: *const zval = value;
    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
    let mut _t: uint32_t = (*_z2).u1.type_info;
    (*_z1).value.counted = _gc;
    (*_z1).u1.type_info = _t;
    (*c).value.u2.constant_flags = flags as uint32_t;
    (*c).doc_comment = doc_comment;
    (*c).attributes = ::core::ptr::null_mut::<HashTable>();
    (*c).ce = ce;
    (*c).type_0 = type_0;
    if zval_get_type(value) as ::core::ffi::c_int == IS_CONSTANT_AST {
        (*ce).ce_flags &= !ZEND_ACC_CONSTANTS_UPDATED as uint32_t;
        (*ce).ce_flags |= ZEND_ACC_HAS_AST_CONSTANTS as uint32_t;
        if (*ce).type_0 as ::core::ffi::c_int == ZEND_INTERNAL_CLASS
            && crate::zend_type_core::ptr_is_absent((*ce).mutable_data__ptr.is_null())
        {
            (*ce).mutable_data__ptr = zend_map_ptr_new() as *mut zend_class_mutable_data;
        }
    }
    if zend_hash_add_ptr(
        &raw mut (*ce).constants_table,
        name as *mut zend_string,
        c as *mut ::core::ffi::c_void,
    )
    .is_null()
    {
        zend_error_noreturn(
            if (*ce).type_0 as ::core::ffi::c_int == ZEND_INTERNAL_CLASS {
                E_CORE_ERROR
            } else {
                E_COMPILE_ERROR
            },
            b"Cannot redefine class constant %s::%s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
            &raw mut (*name).val as *mut ::core::ffi::c_char,
        );
    }
    return c;
}
#[no_mangle]
pub unsafe extern "C" fn zend_declare_class_constant_ex(
    mut ce: *mut zend_class_entry,
    mut name: *mut zend_string,
    mut value: *mut zval,
    mut flags: ::core::ffi::c_int,
    mut doc_comment: *mut zend_string,
) -> *mut zend_class_constant {
    return zend_declare_typed_class_constant(
        ce,
        name,
        value,
        flags,
        doc_comment,
        zend_type {
            ptr: NULL,
            type_mask: 0 as uint32_t,
        },
    );
}
#[no_mangle]
pub unsafe extern "C" fn zend_declare_class_constant(
    mut ce: *mut zend_class_entry,
    mut name: *const ::core::ffi::c_char,
    mut name_length: size_t,
    mut value: *mut zval,
) {
    let mut key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if (*ce).type_0 as ::core::ffi::c_int == ZEND_INTERNAL_CLASS {
        key = zend_string_init_interned.expect("non-null function pointer")(
            name,
            name_length,
            1 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
    } else {
        key = zend_string_init(name, name_length, 0 as ::core::ffi::c_int != 0) as *mut zend_string;
    }
    zend_declare_class_constant_ex(
        ce,
        key,
        value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
    );
    zend_string_release(key as *mut zend_string);
}
#[no_mangle]
pub unsafe extern "C" fn zend_declare_class_constant_null(
    mut ce: *mut zend_class_entry,
    mut name: *const ::core::ffi::c_char,
    mut name_length: size_t,
) {
    let mut constant: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    constant.u1.type_info = IS_NULL as uint32_t;
    zend_declare_class_constant(ce, name, name_length, &raw mut constant);
}
#[no_mangle]
pub unsafe extern "C" fn zend_declare_class_constant_long(
    mut ce: *mut zend_class_entry,
    mut name: *const ::core::ffi::c_char,
    mut name_length: size_t,
    mut value: zend_long,
) {
    let mut constant: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z: *mut zval = &raw mut constant;
    (*__z).value.lval = value;
    (*__z).u1.type_info = IS_LONG as uint32_t;
    zend_declare_class_constant(ce, name, name_length, &raw mut constant);
}
#[no_mangle]
pub unsafe extern "C" fn zend_declare_class_constant_bool(
    mut ce: *mut zend_class_entry,
    mut name: *const ::core::ffi::c_char,
    mut name_length: size_t,
    mut value: bool,
) {
    let mut constant: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    constant.u1.type_info = (if crate::zend_type_core::value_is_nonzero(value as ::core::ffi::c_int) {
        IS_TRUE
    } else {
        IS_FALSE
    }) as uint32_t;
    zend_declare_class_constant(ce, name, name_length, &raw mut constant);
}
#[no_mangle]
pub unsafe extern "C" fn zend_declare_class_constant_double(
    mut ce: *mut zend_class_entry,
    mut name: *const ::core::ffi::c_char,
    mut name_length: size_t,
    mut value: ::core::ffi::c_double,
) {
    let mut constant: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z: *mut zval = &raw mut constant;
    (*__z).value.dval = value;
    (*__z).u1.type_info = IS_DOUBLE as uint32_t;
    zend_declare_class_constant(ce, name, name_length, &raw mut constant);
}
#[no_mangle]
pub unsafe extern "C" fn zend_declare_class_constant_stringl(
    mut ce: *mut zend_class_entry,
    mut name: *const ::core::ffi::c_char,
    mut name_length: size_t,
    mut value: *const ::core::ffi::c_char,
    mut value_length: size_t,
) {
    let mut constant: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z: *mut zval = &raw mut constant;
    let mut __s: *mut zend_string = zend_string_init(
        value,
        value_length,
        (*ce).type_0 as ::core::ffi::c_int & 1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    zend_declare_class_constant(ce, name, name_length, &raw mut constant);
}
#[no_mangle]
pub unsafe extern "C" fn zend_declare_class_constant_string(
    mut ce: *mut zend_class_entry,
    mut name: *const ::core::ffi::c_char,
    mut name_length: size_t,
    mut value: *const ::core::ffi::c_char,
) {
    zend_declare_class_constant_stringl(ce, name, name_length, value, strlen(value));
}
#[no_mangle]
pub unsafe extern "C" fn zend_update_property_ex(
    mut scope: *const zend_class_entry,
    mut object: *mut zend_object,
    mut name: *mut zend_string,
    mut value: *mut zval,
) {
    let mut old_scope: *const zend_class_entry = executor_globals.fake_scope;
    executor_globals.fake_scope = scope;
    (*(*object).handlers)
        .write_property
        .expect("non-null function pointer")(
        object,
        name,
        value as *mut zval,
        ::core::ptr::null_mut::<*mut ::core::ffi::c_void>(),
    );
    executor_globals.fake_scope = old_scope;
}
#[no_mangle]
pub unsafe extern "C" fn zend_update_property(
    mut scope: *const zend_class_entry,
    mut object: *mut zend_object,
    mut name: *const ::core::ffi::c_char,
    mut name_length: size_t,
    mut value: *mut zval,
) {
    let mut property: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut old_scope: *const zend_class_entry = executor_globals.fake_scope;
    executor_globals.fake_scope = scope;
    property =
        zend_string_init(name, name_length, 0 as ::core::ffi::c_int != 0) as *mut zend_string;
    (*(*object).handlers)
        .write_property
        .expect("non-null function pointer")(
        object,
        property,
        value as *mut zval,
        ::core::ptr::null_mut::<*mut ::core::ffi::c_void>(),
    );
    zend_string_release_ex(property as *mut zend_string, 0 as ::core::ffi::c_int != 0);
    executor_globals.fake_scope = old_scope;
}
#[no_mangle]
pub unsafe extern "C" fn zend_update_property_null(
    mut scope: *const zend_class_entry,
    mut object: *mut zend_object,
    mut name: *const ::core::ffi::c_char,
    mut name_length: size_t,
) {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    tmp.u1.type_info = IS_NULL as uint32_t;
    zend_update_property(scope, object, name, name_length, &raw mut tmp);
}
#[no_mangle]
pub unsafe extern "C" fn zend_unset_property(
    mut scope: *const zend_class_entry,
    mut object: *mut zend_object,
    mut name: *const ::core::ffi::c_char,
    mut name_length: size_t,
) {
    let mut property: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut old_scope: *const zend_class_entry = executor_globals.fake_scope;
    executor_globals.fake_scope = scope;
    property =
        zend_string_init(name, name_length, 0 as ::core::ffi::c_int != 0) as *mut zend_string;
    (*(*object).handlers)
        .unset_property
        .expect("non-null function pointer")(
        object,
        property,
        ::core::ptr::null_mut::<*mut ::core::ffi::c_void>(),
    );
    zend_string_release_ex(property as *mut zend_string, 0 as ::core::ffi::c_int != 0);
    executor_globals.fake_scope = old_scope;
}
#[no_mangle]
pub unsafe extern "C" fn zend_update_property_bool(
    mut scope: *const zend_class_entry,
    mut object: *mut zend_object,
    mut name: *const ::core::ffi::c_char,
    mut name_length: size_t,
    mut value: zend_long,
) {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    tmp.u1.type_info = (if crate::zend_type_core::value_is_nonzero(value) { IS_TRUE } else { IS_FALSE }) as uint32_t;
    zend_update_property(scope, object, name, name_length, &raw mut tmp);
}
#[no_mangle]
pub unsafe extern "C" fn zend_update_property_long(
    mut scope: *const zend_class_entry,
    mut object: *mut zend_object,
    mut name: *const ::core::ffi::c_char,
    mut name_length: size_t,
    mut value: zend_long,
) {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z: *mut zval = &raw mut tmp;
    (*__z).value.lval = value;
    (*__z).u1.type_info = IS_LONG as uint32_t;
    zend_update_property(scope, object, name, name_length, &raw mut tmp);
}
#[no_mangle]
pub unsafe extern "C" fn zend_update_property_double(
    mut scope: *const zend_class_entry,
    mut object: *mut zend_object,
    mut name: *const ::core::ffi::c_char,
    mut name_length: size_t,
    mut value: ::core::ffi::c_double,
) {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z: *mut zval = &raw mut tmp;
    (*__z).value.dval = value;
    (*__z).u1.type_info = IS_DOUBLE as uint32_t;
    zend_update_property(scope, object, name, name_length, &raw mut tmp);
}
#[no_mangle]
pub unsafe extern "C" fn zend_update_property_str(
    mut scope: *const zend_class_entry,
    mut object: *mut zend_object,
    mut name: *const ::core::ffi::c_char,
    mut name_length: size_t,
    mut value: *mut zend_string,
) {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z: *mut zval = &raw mut tmp;
    let mut __s: *mut zend_string = value;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info =
        (if crate::zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
            IS_INTERNED_STRING_EX
        } else {
            IS_STRING_EX
        }) as uint32_t;
    zend_update_property(scope, object, name, name_length, &raw mut tmp);
}
#[no_mangle]
pub unsafe extern "C" fn zend_update_property_string(
    mut scope: *const zend_class_entry,
    mut object: *mut zend_object,
    mut name: *const ::core::ffi::c_char,
    mut name_length: size_t,
    mut value: *const ::core::ffi::c_char,
) {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut _s: *const ::core::ffi::c_char = value;
    let mut __z: *mut zval = &raw mut tmp;
    let mut __s: *mut zend_string =
        zend_string_init(_s, strlen(_s), 0 as ::core::ffi::c_int != 0) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    zval_set_refcount_p(&raw mut tmp, 0 as uint32_t);
    zend_update_property(scope, object, name, name_length, &raw mut tmp);
}
#[no_mangle]
pub unsafe extern "C" fn zend_update_property_stringl(
    mut scope: *const zend_class_entry,
    mut object: *mut zend_object,
    mut name: *const ::core::ffi::c_char,
    mut name_length: size_t,
    mut value: *const ::core::ffi::c_char,
    mut value_len: size_t,
) {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z: *mut zval = &raw mut tmp;
    let mut __s: *mut zend_string =
        zend_string_init(value, value_len, 0 as ::core::ffi::c_int != 0) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    zval_set_refcount_p(&raw mut tmp, 0 as uint32_t);
    zend_update_property(scope, object, name, name_length, &raw mut tmp);
}
#[no_mangle]
pub unsafe extern "C" fn zend_update_static_property_ex(
    mut scope: *mut zend_class_entry,
    mut name: *mut zend_string,
    mut value: *mut zval,
) -> zend_result {
    let mut property: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut prop_info: *mut zend_property_info = ::core::ptr::null_mut::<zend_property_info>();
    if ((*scope).ce_flags & ((1 as ::core::ffi::c_int) << 12 as ::core::ffi::c_int) as uint32_t
        == 0) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        if (zend_update_class_constants(scope) as ::core::ffi::c_int
            != SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
            as ::core::ffi::c_long
            != 0
        {
            return FAILURE;
        }
    }
    let mut old_scope: *const zend_class_entry = executor_globals.fake_scope;
    executor_globals.fake_scope = scope;
    property = zend_std_get_static_property_with_info(scope, name, BP_VAR_W, &raw mut prop_info)
        as *mut zval;
    executor_globals.fake_scope = old_scope;
    if crate::zend_type_core::ptr_is_absent(property.is_null()) {
        return FAILURE;
    }
    let mut _pz: *mut zval = value;
    if crate::zend_type_core::value_is_nonzero((*_pz).u1.v.type_flags as ::core::ffi::c_int) {
        zval_addref_p(_pz as *mut zval);
    }
    if (*prop_info).type_0.type_mask & _ZEND_TYPE_MASK as uint32_t != 0 as uint32_t {
        let mut _z1: *mut zval = &raw mut tmp;
        let mut _z2: *const zval = value;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
        if !zend_verify_property_type(prop_info, &raw mut tmp, 0 as ::core::ffi::c_int != 0) {
            let mut _pz_0: *mut zval = value;
            if crate::zend_type_core::value_is_nonzero((*_pz_0).u1.v.type_flags as ::core::ffi::c_int) {
                zval_delref_p(_pz_0 as *mut zval);
            }
            return FAILURE;
        }
        value = &raw mut tmp;
    }
    zend_assign_to_variable(
        property,
        value,
        IS_TMP_VAR as uint8_t,
        0 as ::core::ffi::c_int != 0,
    );
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn zend_update_static_property(
    mut scope: *mut zend_class_entry,
    mut name: *const ::core::ffi::c_char,
    mut name_length: size_t,
    mut value: *mut zval,
) -> zend_result {
    let mut key: *mut zend_string =
        zend_string_init(name, name_length, 0 as ::core::ffi::c_int != 0) as *mut zend_string;
    let mut retval: zend_result = zend_update_static_property_ex(scope, key, value);
    zend_string_efree(key as *mut zend_string);
    return retval;
}
#[no_mangle]
pub unsafe extern "C" fn zend_update_static_property_null(
    mut scope: *mut zend_class_entry,
    mut name: *const ::core::ffi::c_char,
    mut name_length: size_t,
) -> zend_result {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    tmp.u1.type_info = IS_NULL as uint32_t;
    return zend_update_static_property(scope, name, name_length, &raw mut tmp);
}
#[no_mangle]
pub unsafe extern "C" fn zend_update_static_property_bool(
    mut scope: *mut zend_class_entry,
    mut name: *const ::core::ffi::c_char,
    mut name_length: size_t,
    mut value: zend_long,
) -> zend_result {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    tmp.u1.type_info = (if crate::zend_type_core::value_is_nonzero(value) { IS_TRUE } else { IS_FALSE }) as uint32_t;
    return zend_update_static_property(scope, name, name_length, &raw mut tmp);
}
#[no_mangle]
pub unsafe extern "C" fn zend_update_static_property_long(
    mut scope: *mut zend_class_entry,
    mut name: *const ::core::ffi::c_char,
    mut name_length: size_t,
    mut value: zend_long,
) -> zend_result {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z: *mut zval = &raw mut tmp;
    (*__z).value.lval = value;
    (*__z).u1.type_info = IS_LONG as uint32_t;
    return zend_update_static_property(scope, name, name_length, &raw mut tmp);
}
#[no_mangle]
pub unsafe extern "C" fn zend_update_static_property_double(
    mut scope: *mut zend_class_entry,
    mut name: *const ::core::ffi::c_char,
    mut name_length: size_t,
    mut value: ::core::ffi::c_double,
) -> zend_result {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z: *mut zval = &raw mut tmp;
    (*__z).value.dval = value;
    (*__z).u1.type_info = IS_DOUBLE as uint32_t;
    return zend_update_static_property(scope, name, name_length, &raw mut tmp);
}
#[no_mangle]
pub unsafe extern "C" fn zend_update_static_property_string(
    mut scope: *mut zend_class_entry,
    mut name: *const ::core::ffi::c_char,
    mut name_length: size_t,
    mut value: *const ::core::ffi::c_char,
) -> zend_result {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut _s: *const ::core::ffi::c_char = value;
    let mut __z: *mut zval = &raw mut tmp;
    let mut __s: *mut zend_string =
        zend_string_init(_s, strlen(_s), 0 as ::core::ffi::c_int != 0) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    zval_set_refcount_p(&raw mut tmp, 0 as uint32_t);
    return zend_update_static_property(scope, name, name_length, &raw mut tmp);
}
#[no_mangle]
pub unsafe extern "C" fn zend_update_static_property_stringl(
    mut scope: *mut zend_class_entry,
    mut name: *const ::core::ffi::c_char,
    mut name_length: size_t,
    mut value: *const ::core::ffi::c_char,
    mut value_len: size_t,
) -> zend_result {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z: *mut zval = &raw mut tmp;
    let mut __s: *mut zend_string =
        zend_string_init(value, value_len, 0 as ::core::ffi::c_int != 0) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    zval_set_refcount_p(&raw mut tmp, 0 as uint32_t);
    return zend_update_static_property(scope, name, name_length, &raw mut tmp);
}
#[no_mangle]
pub unsafe extern "C" fn zend_read_property_ex(
    mut scope: *mut zend_class_entry,
    mut object: *mut zend_object,
    mut name: *mut zend_string,
    mut silent: bool,
    mut rv: *mut zval,
) -> *mut zval {
    let mut value: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut old_scope: *const zend_class_entry = executor_globals.fake_scope;
    executor_globals.fake_scope = scope;
    value = (*(*object).handlers)
        .read_property
        .expect("non-null function pointer")(
        object,
        name,
        if crate::zend_type_core::value_is_nonzero(silent as ::core::ffi::c_int) {
            BP_VAR_IS
        } else {
            BP_VAR_R
        },
        ::core::ptr::null_mut::<*mut ::core::ffi::c_void>(),
        rv as *mut zval,
    ) as *mut zval;
    executor_globals.fake_scope = old_scope;
    return value;
}
#[no_mangle]
pub unsafe extern "C" fn zend_read_property(
    mut scope: *mut zend_class_entry,
    mut object: *mut zend_object,
    mut name: *const ::core::ffi::c_char,
    mut name_length: size_t,
    mut silent: bool,
    mut rv: *mut zval,
) -> *mut zval {
    let mut value: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    str = zend_string_init(name, name_length, 0 as ::core::ffi::c_int != 0) as *mut zend_string;
    value = zend_read_property_ex(scope, object, str, silent, rv);
    zend_string_release_ex(str as *mut zend_string, 0 as ::core::ffi::c_int != 0);
    return value;
}
#[no_mangle]
pub unsafe extern "C" fn zend_read_static_property_ex(
    mut scope: *mut zend_class_entry,
    mut name: *mut zend_string,
    mut silent: bool,
) -> *mut zval {
    let mut property: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut old_scope: *const zend_class_entry = executor_globals.fake_scope;
    executor_globals.fake_scope = scope;
    property = zend_std_get_static_property(
        scope,
        name,
        if crate::zend_type_core::value_is_nonzero(silent as ::core::ffi::c_int) {
            BP_VAR_IS
        } else {
            BP_VAR_R
        },
    ) as *mut zval;
    executor_globals.fake_scope = old_scope;
    return property;
}
#[no_mangle]
pub unsafe extern "C" fn zend_read_static_property(
    mut scope: *mut zend_class_entry,
    mut name: *const ::core::ffi::c_char,
    mut name_length: size_t,
    mut silent: bool,
) -> *mut zval {
    let mut key: *mut zend_string =
        zend_string_init(name, name_length, 0 as ::core::ffi::c_int != 0) as *mut zend_string;
    let mut property: *mut zval = zend_read_static_property_ex(scope, key, silent);
    zend_string_efree(key as *mut zend_string);
    return property;
}
#[no_mangle]
pub unsafe extern "C" fn zend_save_error_handling(mut current: *mut zend_error_handling) {
    (*current).handling = executor_globals.error_handling;
    (*current).exception = executor_globals.exception_class as *mut zend_class_entry;
}
#[no_mangle]
pub unsafe extern "C" fn zend_replace_error_handling(
    mut error_handling: zend_error_handling_t,
    mut exception_class: *mut zend_class_entry,
    mut current: *mut zend_error_handling,
) {
    if crate::zend_type_core::ptr_is_present(current.is_null()) {
        zend_save_error_handling(current);
    }
    executor_globals.error_handling = error_handling;
    executor_globals.exception_class = exception_class;
}
#[no_mangle]
pub unsafe extern "C" fn zend_restore_error_handling(mut saved: *mut zend_error_handling) {
    executor_globals.error_handling = (*saved).handling;
    executor_globals.exception_class = (*saved).exception as *mut zend_class_entry;
}
#[no_mangle]
pub unsafe extern "C" fn zend_get_object_type_case(
    mut ce: *const zend_class_entry,
    mut upper_case: bool,
) -> *const ::core::ffi::c_char {
    if crate::zend_type_core::flags_any_set((*ce).ce_flags, ZEND_ACC_TRAIT as uint32_t) {
        return if crate::zend_type_core::value_is_nonzero(upper_case as ::core::ffi::c_int) {
            b"Trait\0" as *const u8 as *const ::core::ffi::c_char
        } else {
            b"trait\0" as *const u8 as *const ::core::ffi::c_char
        };
    } else if crate::zend_type_core::flags_any_set((*ce).ce_flags, ZEND_ACC_INTERFACE as uint32_t) {
        return if crate::zend_type_core::value_is_nonzero(upper_case as ::core::ffi::c_int) {
            b"Interface\0" as *const u8 as *const ::core::ffi::c_char
        } else {
            b"interface\0" as *const u8 as *const ::core::ffi::c_char
        };
    } else if crate::zend_type_core::flags_any_set((*ce).ce_flags, ZEND_ACC_ENUM as uint32_t) {
        return if crate::zend_type_core::value_is_nonzero(upper_case as ::core::ffi::c_int) {
            b"Enum\0" as *const u8 as *const ::core::ffi::c_char
        } else {
            b"enum\0" as *const u8 as *const ::core::ffi::c_char
        };
    } else {
        return if crate::zend_type_core::value_is_nonzero(upper_case as ::core::ffi::c_int) {
            b"Class\0" as *const u8 as *const ::core::ffi::c_char
        } else {
            b"class\0" as *const u8 as *const ::core::ffi::c_char
        };
    };
}
#[no_mangle]
pub unsafe extern "C" fn zend_is_iterable(mut iterable: *const zval) -> bool {
    match zval_get_type(iterable) as ::core::ffi::c_int {
        IS_ARRAY => return 1 as ::core::ffi::c_int != 0,
        IS_OBJECT => {
            return zend_class_implements_interface(
                (*(*iterable).value.obj).ce,
                zend_ce_traversable,
            );
        }
        _ => return 0 as ::core::ffi::c_int != 0,
    };
}
#[no_mangle]
pub unsafe extern "C" fn zend_is_countable(mut countable: *const zval) -> bool {
    match zval_get_type(countable) as ::core::ffi::c_int {
        IS_ARRAY => return 1 as ::core::ffi::c_int != 0,
        IS_OBJECT => {
            if (*(*(*countable).value.obj).handlers)
                .count_elements
                .is_some()
            {
                return 1 as ::core::ffi::c_int != 0;
            }
            return zend_class_implements_interface(
                (*(*countable).value.obj).ce,
                zend_ce_countable,
            );
        }
        _ => return 0 as ::core::ffi::c_int != 0,
    };
}
unsafe extern "C" fn get_default_via_ast(
    mut default_value_zval: *mut zval,
    mut default_value: *const ::core::ffi::c_char,
) -> zend_result {
    let mut ast: *mut zend_ast = ::core::ptr::null_mut::<zend_ast>();
    let mut ast_arena: *mut zend_arena = ::core::ptr::null_mut::<zend_arena>();
    let mut code: *mut zend_string = zend_string_concat3(
        b"<?php \0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t).wrapping_sub(1 as size_t),
        default_value,
        strlen(default_value),
        b";\0" as *const u8 as *const ::core::ffi::c_char,
        1 as size_t,
    ) as *mut zend_string;
    ast = zend_compile_string_to_ast(
        code,
        &raw mut ast_arena,
        zend_empty_string as *mut zend_string,
    );
    zend_string_release(code as *mut zend_string);
    if crate::zend_type_core::ptr_is_absent(ast.is_null()) {
        return FAILURE;
    }
    let mut statement_list: *mut zend_ast_list = zend_ast_get_list(ast);
    let mut const_expr_ast_ptr: *mut *mut zend_ast =
        (&raw mut (*statement_list).child as *mut *mut zend_ast)
            .offset(0 as ::core::ffi::c_int as isize) as *mut *mut zend_ast;
    let mut original_ast_arena: *mut zend_arena = compiler_globals.ast_arena;
    let mut original_compiler_options: uint32_t = compiler_globals.compiler_options;
    let mut original_file_context: zend_file_context = _zend_file_context {
        declarables: _zend_declarables { ticks: 0 },
        current_namespace: ::core::ptr::null::<zend_string>() as *mut zend_string,
        in_namespace: false,
        has_bracketed_namespaces: false,
        imports: ::core::ptr::null::<HashTable>() as *mut HashTable,
        imports_function: ::core::ptr::null::<HashTable>() as *mut HashTable,
        imports_const: ::core::ptr::null::<HashTable>() as *mut HashTable,
        seen_symbols: _zend_array {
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
    };
    compiler_globals.ast_arena = ast_arena;
    compiler_globals.compiler_options |= (ZEND_COMPILE_NO_CONSTANT_SUBSTITUTION
        | ZEND_COMPILE_NO_PERSISTENT_CONSTANT_SUBSTITUTION)
        as uint32_t;
    zend_file_context_begin(&raw mut original_file_context);
    zend_const_expr_to_zval(default_value_zval, const_expr_ast_ptr, true_0 != 0);
    compiler_globals.ast_arena = original_ast_arena;
    compiler_globals.compiler_options = original_compiler_options;
    zend_file_context_end(&raw mut original_file_context);
    zend_ast_destroy(ast);
    zend_arena_destroy(ast_arena);
    return SUCCESS;
}
unsafe extern "C" fn try_parse_string(
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut quote: ::core::ffi::c_char,
) -> *mut zend_string {
    if crate::zend_type_core::value_is_zero(len) {
        return zend_empty_string as *mut zend_string;
    }
    let mut i: size_t = 0 as size_t;
    while i < len {
        if *str.offset(i as isize) as ::core::ffi::c_int == '\\' as i32
            || *str.offset(i as isize) as ::core::ffi::c_int == quote as ::core::ffi::c_int
        {
            return ::core::ptr::null_mut::<zend_string>();
        }
        i = i.wrapping_add(1);
    }
    return zend_string_init(str, len, 0 as ::core::ffi::c_int != 0) as *mut zend_string;
}
#[no_mangle]
pub unsafe extern "C" fn zend_get_default_from_internal_arg_info(
    mut default_value_zval: *mut zval,
    mut arg_info: *mut zend_internal_arg_info,
) -> zend_result {
    let mut default_value: *const ::core::ffi::c_char = (*arg_info).default_value;
    if crate::zend_type_core::ptr_is_absent(default_value.is_null()) {
        return FAILURE;
    }
    let mut default_value_len: size_t = strlen(default_value);
    let mut lval: zend_ulong = 0;
    if default_value_len
        == (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize).wrapping_sub(1 as usize)
        && memcmp(
            default_value as *const ::core::ffi::c_void,
            b"null\0" as *const u8 as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
            (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) == 0
    {
        (*default_value_zval).u1.type_info = IS_NULL as uint32_t;
        return SUCCESS;
    } else if default_value_len
        == (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize).wrapping_sub(1 as usize)
        && memcmp(
            default_value as *const ::core::ffi::c_void,
            b"true\0" as *const u8 as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
            (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) == 0
    {
        (*default_value_zval).u1.type_info = IS_TRUE as uint32_t;
        return SUCCESS;
    } else if default_value_len
        == (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as usize).wrapping_sub(1 as usize)
        && memcmp(
            default_value as *const ::core::ffi::c_void,
            b"false\0" as *const u8 as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
            (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) == 0
    {
        (*default_value_zval).u1.type_info = IS_FALSE as uint32_t;
        return SUCCESS;
    } else if default_value_len >= 2 as size_t
        && (*default_value.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == '\'' as i32
            || *default_value.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                == '"' as i32)
        && *default_value.offset(default_value_len.wrapping_sub(1 as size_t) as isize)
            as ::core::ffi::c_int
            == *default_value.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
    {
        let mut str: *mut zend_string = try_parse_string(
            default_value.offset(1 as ::core::ffi::c_int as isize),
            default_value_len.wrapping_sub(2 as size_t),
            *default_value.offset(0 as ::core::ffi::c_int as isize),
        );
        if crate::zend_type_core::ptr_is_present(str.is_null()) {
            let mut __z: *mut zval = default_value_zval;
            let mut __s: *mut zend_string = str;
            (*__z).value.str_0 = __s as *mut zend_string;
            (*__z).u1.type_info =
                (if crate::zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
                    IS_INTERNED_STRING_EX
                } else {
                    IS_STRING_EX
                }) as uint32_t;
            return SUCCESS;
        }
    } else if default_value_len
        == (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as usize).wrapping_sub(1 as usize)
        && memcmp(
            default_value as *const ::core::ffi::c_void,
            b"[]\0" as *const u8 as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
            (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) == 0
    {
        let mut __z_0: *mut zval = default_value_zval;
        (*__z_0).value.arr = &raw const zend_empty_array as *mut zend_array as *mut zend_array;
        (*__z_0).u1.type_info = IS_ARRAY as uint32_t;
        return SUCCESS;
    } else if _zend_handle_numeric_str(default_value, default_value_len, &raw mut lval) {
        let mut __z_1: *mut zval = default_value_zval;
        (*__z_1).value.lval = lval as zend_long;
        (*__z_1).u1.type_info = IS_LONG as uint32_t;
        return SUCCESS;
    }
    return get_default_via_ast(default_value_zval, default_value);
}
#[inline(always)]
unsafe extern "C" fn zend_safe_address(
    mut nmemb: size_t,
    mut size: size_t,
    mut offset: size_t,
    mut overflow: *mut bool,
) -> size_t {
    // Faithful replacement for the x86-64 inline-asm version in
    // Zend/zend_multiply.h: res = nmemb * size + offset, with overflow
    // detected by the mul/adc carry chain. Checked arithmetic gives
    // exactly the same result (overflow iff the product or the sum wraps).
    match nmemb.checked_mul(size).and_then(|r| r.checked_add(offset)) {
        Some(res) => {
            *overflow = false;
            res
        }
        None => {
            *overflow = true;
            0
        }
    }
}
#[inline(always)]
unsafe extern "C" fn zend_arena_destroy(mut arena: *mut zend_arena) {
    loop {
        let mut prev: *mut zend_arena = (*arena).prev;
        _efree(arena as *mut ::core::ffi::c_void);
        arena = prev;
        if crate::zend_type_core::ptr_is_absent(arena.is_null()) {
            break;
        }
    }
}
#[inline(always)]
unsafe extern "C" fn zend_arena_alloc(
    mut arena_ptr: *mut *mut zend_arena,
    mut size: size_t,
) -> *mut ::core::ffi::c_void {
    let mut arena: *mut zend_arena = *arena_ptr;
    let mut ptr: *mut ::core::ffi::c_char = (*arena).ptr;
    size = size
        .wrapping_add(ZEND_MM_ALIGNMENT)
        .wrapping_sub(1 as size_t)
        & ZEND_MM_ALIGNMENT_MASK;
    if (size <= (*arena).end.offset_from(ptr) as ::core::ffi::c_long as size_t)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        (*arena).ptr = ptr.offset(size as isize);
    } else {
        let mut arena_size: size_t =
            if (size.wrapping_add(
                (::core::mem::size_of::<zend_arena>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            ) > (*arena).end.offset_from(arena as *mut ::core::ffi::c_char)
                as ::core::ffi::c_long as size_t) as ::core::ffi::c_int
                as ::core::ffi::c_long
                != 0
            {
                size.wrapping_add(
                    (::core::mem::size_of::<zend_arena>() as size_t)
                        .wrapping_add(ZEND_MM_ALIGNMENT)
                        .wrapping_sub(1 as size_t)
                        & ZEND_MM_ALIGNMENT_MASK,
                )
            } else {
                (*arena).end.offset_from(arena as *mut ::core::ffi::c_char) as ::core::ffi::c_long
                    as size_t
            };
        let mut new_arena: *mut zend_arena = (if 0 != 0 {
            if arena_size <= 8 as size_t {
                _emalloc_8()
            } else if arena_size <= 16 as size_t {
                _emalloc_16()
            } else if arena_size <= 24 as size_t {
                _emalloc_24()
            } else if arena_size <= 32 as size_t {
                _emalloc_32()
            } else if arena_size <= 40 as size_t {
                _emalloc_40()
            } else if arena_size <= 48 as size_t {
                _emalloc_48()
            } else if arena_size <= 56 as size_t {
                _emalloc_56()
            } else if arena_size <= 64 as size_t {
                _emalloc_64()
            } else if arena_size <= 80 as size_t {
                _emalloc_80()
            } else if arena_size <= 96 as size_t {
                _emalloc_96()
            } else if arena_size <= 112 as size_t {
                _emalloc_112()
            } else if arena_size <= 128 as size_t {
                _emalloc_128()
            } else if arena_size <= 160 as size_t {
                _emalloc_160()
            } else if arena_size <= 192 as size_t {
                _emalloc_192()
            } else if arena_size <= 224 as size_t {
                _emalloc_224()
            } else if arena_size <= 256 as size_t {
                _emalloc_256()
            } else if arena_size <= 320 as size_t {
                _emalloc_320()
            } else if arena_size <= 384 as size_t {
                _emalloc_384()
            } else if arena_size <= 448 as size_t {
                _emalloc_448()
            } else if arena_size <= 512 as size_t {
                _emalloc_512()
            } else if arena_size <= 640 as size_t {
                _emalloc_640()
            } else if arena_size <= 768 as size_t {
                _emalloc_768()
            } else if arena_size <= 896 as size_t {
                _emalloc_896()
            } else if arena_size <= 1024 as size_t {
                _emalloc_1024()
            } else if arena_size <= 1280 as size_t {
                _emalloc_1280()
            } else if arena_size <= 1536 as size_t {
                _emalloc_1536()
            } else if arena_size <= 1792 as size_t {
                _emalloc_1792()
            } else if arena_size <= 2048 as size_t {
                _emalloc_2048()
            } else if arena_size <= 2560 as size_t {
                _emalloc_2560()
            } else if arena_size <= 3072 as size_t {
                _emalloc_3072()
            } else if arena_size <= ZEND_MM_MAX_LARGE_SIZE {
                _emalloc_large(arena_size)
            } else {
                _emalloc_huge(arena_size)
            }
        } else {
            _emalloc(arena_size)
        }) as *mut zend_arena;
        ptr = (new_arena as *mut ::core::ffi::c_char).offset(
            ((::core::mem::size_of::<zend_arena>() as usize)
                .wrapping_add(ZEND_MM_ALIGNMENT)
                .wrapping_sub(1 as usize)
                & ZEND_MM_ALIGNMENT_MASK) as isize,
        );
        (*new_arena).ptr = (new_arena as *mut ::core::ffi::c_char)
            .offset(
                ((::core::mem::size_of::<zend_arena>() as usize)
                    .wrapping_add(ZEND_MM_ALIGNMENT)
                    .wrapping_sub(1 as usize)
                    & ZEND_MM_ALIGNMENT_MASK) as isize,
            )
            .offset(size as isize);
        (*new_arena).end = (new_arena as *mut ::core::ffi::c_char).offset(arena_size as isize);
        (*new_arena).prev = arena;
        *arena_ptr = new_arena;
    }
    return ptr as *mut ::core::ffi::c_void;
}
#[inline(always)]
unsafe extern "C" fn zend_arena_calloc(
    mut arena_ptr: *mut *mut zend_arena,
    mut count: size_t,
    mut unit_size: size_t,
) -> *mut ::core::ffi::c_void {
    let mut overflow: bool = false;
    let mut size: size_t = 0;
    let mut ret: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
    size = zend_safe_address(unit_size, count, 0 as size_t, &raw mut overflow);
    if overflow as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_error_noreturn(
            E_ERROR,
            b"Possible integer overflow in zend_arena_calloc() (%zu * %zu)\0" as *const u8
                as *const ::core::ffi::c_char,
            unit_size,
            count,
        );
    }
    ret = zend_arena_alloc(arena_ptr, size);
    memset(ret, 0 as ::core::ffi::c_int, size);
    return ret;
}
#[inline(always)]
unsafe extern "C" fn zend_copy_to_variable(
    mut variable_ptr: *mut zval,
    mut value: *mut zval,
    mut value_type: uint8_t,
) {
    let mut ref_0: *mut zend_refcounted = ::core::ptr::null_mut::<zend_refcounted>();
    if (if 0 != 0 {
        value_type as ::core::ffi::c_int
            & ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
    } else {
        1 as ::core::ffi::c_int
    }) != 0
        && zval_get_type(value) as ::core::ffi::c_int == IS_REFERENCE
    {
        ref_0 = (*value).value.counted;
        value = &raw mut (*(*value).value.ref_0).val as *mut zval;
    }
    let mut _z1: *mut zval = variable_ptr;
    let mut _z2: *const zval = value;
    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
    let mut _t: uint32_t = (*_z2).u1.type_info;
    (*_z1).value.counted = _gc;
    (*_z1).u1.type_info = _t;
    if if 0 != 0 {
        (value_type as ::core::ffi::c_int == (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int)
            as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    } != 0
    {
        if ((*variable_ptr).u1.type_info & 0xff00 as uint32_t != 0 as uint32_t)
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            zval_addref_p(variable_ptr as *mut zval);
        }
    } else if value_type as ::core::ffi::c_int & (IS_CONST | IS_CV) != 0 {
        if crate::zend_type_core::flags_any_set((*variable_ptr).u1.type_info, Z_TYPE_FLAGS_MASK as uint32_t) {
            zval_addref_p(variable_ptr as *mut zval);
        }
    } else if (if 0 != 0 {
        (value_type as ::core::ffi::c_int == (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
            as ::core::ffi::c_int
    } else {
        1 as ::core::ffi::c_int
    }) != 0
        && crate::zend_type_core::ptr_is_present(ref_0.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if (zend_gc_delref(&raw mut (*ref_0).gc) == 0 as uint32_t) as ::core::ffi::c_int
            as ::core::ffi::c_long
            != 0
        {
            if 0 != 0 {
                if ::core::mem::size_of::<zend_reference>() as usize <= 8 as usize {
                    _efree_8(ref_0 as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 16 as usize {
                    _efree_16(ref_0 as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 24 as usize {
                    _efree_24(ref_0 as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 32 as usize {
                    _efree_32(ref_0 as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 40 as usize {
                    _efree_40(ref_0 as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 48 as usize {
                    _efree_48(ref_0 as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 56 as usize {
                    _efree_56(ref_0 as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 64 as usize {
                    _efree_64(ref_0 as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 80 as usize {
                    _efree_80(ref_0 as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 96 as usize {
                    _efree_96(ref_0 as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 112 as usize {
                    _efree_112(ref_0 as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 128 as usize {
                    _efree_128(ref_0 as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 160 as usize {
                    _efree_160(ref_0 as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 192 as usize {
                    _efree_192(ref_0 as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 224 as usize {
                    _efree_224(ref_0 as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 256 as usize {
                    _efree_256(ref_0 as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 320 as usize {
                    _efree_320(ref_0 as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 384 as usize {
                    _efree_384(ref_0 as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 448 as usize {
                    _efree_448(ref_0 as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 512 as usize {
                    _efree_512(ref_0 as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 640 as usize {
                    _efree_640(ref_0 as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 768 as usize {
                    _efree_768(ref_0 as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 896 as usize {
                    _efree_896(ref_0 as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 1024 as usize {
                    _efree_1024(ref_0 as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 1280 as usize {
                    _efree_1280(ref_0 as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 1536 as usize {
                    _efree_1536(ref_0 as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 1792 as usize {
                    _efree_1792(ref_0 as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 2048 as usize {
                    _efree_2048(ref_0 as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 2560 as usize {
                    _efree_2560(ref_0 as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_reference>() as usize <= 3072 as usize {
                    _efree_3072(ref_0 as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_reference>() as usize
                    <= ZEND_MM_MAX_LARGE_SIZE
                {
                    _efree_large(
                        ref_0 as *mut ::core::ffi::c_void,
                        ::core::mem::size_of::<zend_reference>() as size_t,
                    );
                } else {
                    _efree_huge(
                        ref_0 as *mut ::core::ffi::c_void,
                        ::core::mem::size_of::<zend_reference>() as size_t,
                    );
                }
            } else {
                _efree(ref_0 as *mut ::core::ffi::c_void);
            }
        } else if crate::zend_type_core::flags_any_set((*variable_ptr).u1.type_info, Z_TYPE_FLAGS_MASK as uint32_t) {
            zval_addref_p(variable_ptr as *mut zval);
        }
    }
}
#[inline(always)]
unsafe extern "C" fn zend_assign_to_variable(
    mut variable_ptr: *mut zval,
    mut value: *mut zval,
    mut value_type: uint8_t,
    mut strict: bool,
) -> *mut zval {
    let mut current_block_13: u64;
    if (crate::zend_type_core::value_is_nonzero((*variable_ptr).u1.v.type_flags as ::core::ffi::c_int))
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        let mut garbage: *mut zend_refcounted = ::core::ptr::null_mut::<zend_refcounted>();
        if zval_get_type(variable_ptr) as ::core::ffi::c_int == IS_REFERENCE {
            if !(*(*variable_ptr).value.ref_0).sources.ptr.is_null() as ::core::ffi::c_int
                as ::core::ffi::c_long
                != 0
            {
                return zend_assign_to_typed_ref(variable_ptr, value, value_type, strict);
            }
            variable_ptr = &raw mut (*(*variable_ptr).value.ref_0).val as *mut zval;
            if !(crate::zend_type_core::value_is_nonzero((*variable_ptr).u1.v.type_flags as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                current_block_13 = 8831408221741692167;
            } else {
                current_block_13 = 10879442775620481940;
            }
        } else {
            current_block_13 = 10879442775620481940;
        }
        match current_block_13 {
            8831408221741692167 => {}
            _ => {
                garbage = (*variable_ptr).value.counted;
                zend_copy_to_variable(variable_ptr, value, value_type);
                let mut _p: *mut zend_refcounted_h = &raw mut (*garbage).gc;
                if zend_gc_delref(_p) == 0 as uint32_t {
                    rc_dtor_func(_p as *mut zend_refcounted);
                } else {
                    gc_check_possible_root_no_ref(_p as *mut zend_refcounted);
                }
                return variable_ptr;
            }
        }
    }
    zend_copy_to_variable(variable_ptr, value, value_type);
    return variable_ptr;
}
#[inline(always)]
unsafe extern "C" fn zend_safe_assign_to_variable_noref(
    mut variable_ptr: *mut zval,
    mut value: *mut zval,
) {
    if crate::zend_type_core::value_is_nonzero((*variable_ptr).u1.v.type_flags as ::core::ffi::c_int) {
        let mut ref_0: *mut zend_refcounted = (*variable_ptr).value.counted;
        let mut _z1: *mut zval = variable_ptr;
        let mut _z2: *const zval = value;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
        let mut _p: *mut zend_refcounted_h = &raw mut (*ref_0).gc;
        if zend_gc_delref(_p) == 0 as uint32_t {
            rc_dtor_func(_p as *mut zend_refcounted);
        } else {
            gc_check_possible_root_no_ref(_p as *mut zend_refcounted);
        }
    } else {
        let mut _z1_0: *mut zval = variable_ptr;
        let mut _z2_0: *const zval = value;
        let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
        let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
        (*_z1_0).value.counted = _gc_0;
        (*_z1_0).u1.type_info = _t_0;
    };
}
#[inline(always)]
unsafe extern "C" fn zend_active_function() -> *mut zend_function {
    let mut func: *mut zend_function = (*executor_globals.current_execute_data).func;
    if (*func).type_0 as ::core::ffi::c_int != ZEND_INTERNAL_FUNCTION {
        return zend_active_function_ex(
            executor_globals.current_execute_data as *mut zend_execute_data,
        );
    } else {
        return func;
    };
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
unsafe extern "C" fn zend_dval_to_lval(mut d: ::core::ffi::c_double) -> zend_long {
    // pure-Rust line: classification in forbid php-zend-numeric-core.
    match php_zend_numeric_core::dval_to_lval_classify(d) {
        php_zend_numeric_core::DvalClass::InRange(v) => v,
        php_zend_numeric_core::DvalClass::NonFinite => {
            zend_oob_double_to_long_error(d);
            0 as zend_long
        }
        php_zend_numeric_core::DvalClass::OutOfRange => {
            zend_oob_double_to_long_error(d);
            zend_dval_to_lval_slow(d)
        }
    }
}
#[inline(always)]
unsafe extern "C" fn zend_is_long_compatible(
    mut d: ::core::ffi::c_double,
    mut l: zend_long,
) -> bool {
    // pure-Rust line: logic in forbid php-zend-numeric-core.
    php_zend_numeric_core::is_long_compatible(d, l)
}
#[inline(always)]
unsafe extern "C" fn zend_dval_to_lval_safe(mut d: ::core::ffi::c_double) -> zend_long {
    let mut l: zend_long = zend_dval_to_lval(d);
    // pure-Rust line: warning condition in forbid php-zend-numeric-core.
    if php_zend_numeric_core::dval_incompatible(d, l) {
        zend_incompatible_double_to_long_error(d);
    }
    return l;
}
#[inline(always)]
unsafe extern "C" fn zend_memrchr(
    mut s: *const ::core::ffi::c_void,
    mut c: ::core::ffi::c_int,
    mut n: size_t,
) -> *const ::core::ffi::c_void {
    return memrchr(s, c, n) as *const ::core::ffi::c_void;
}
#[inline(always)]
unsafe extern "C" fn zval_get_tmp_string(
    mut op: *mut zval,
    mut tmp: *mut *mut zend_string,
) -> *mut zend_string {
    if (zval_get_type(op) as ::core::ffi::c_int == 6 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        *tmp = ::core::ptr::null_mut::<zend_string>();
        return (*op).value.str_0 as *mut zend_string;
    } else {
        *tmp = zval_get_string_func(op);
        return *tmp;
    };
}
#[inline(always)]
unsafe extern "C" fn zend_tmp_string_release(mut tmp: *mut zend_string) {
    if crate::zend_type_core::ptr_is_present(tmp.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_string_release_ex(tmp as *mut zend_string, 0 as ::core::ffi::c_int != 0);
    }
}
#[inline(always)]
unsafe extern "C" fn try_convert_to_string(mut op: *mut zval) -> bool {
    if zval_get_type(op) as ::core::ffi::c_int == IS_STRING {
        return 1 as ::core::ffi::c_int != 0;
    }
    return _try_convert_to_string(op);
}
#[inline(always)]
unsafe extern "C" fn zend_string_tolower(mut str: *mut zend_string) -> *mut zend_string {
    return zend_string_tolower_ex(str, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn zend_object_store_ctor_failed(mut obj: *mut zend_object) {
    (*obj).gc.u.type_info |=
        (((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int) << GC_FLAGS_SHIFT) as uint32_t;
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
unsafe extern "C" fn zend_do_inheritance(
    mut ce: *mut zend_class_entry,
    mut parent_ce: *mut zend_class_entry,
) {
    zend_do_inheritance_ex(ce, parent_ce, 0 as ::core::ffi::c_int != 0);
}
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn zend_observer_class_linked_notify(
    mut ce: *mut zend_class_entry,
    mut name: *mut zend_string,
) {
    if zend_observer_class_linked_observed as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        _zend_observer_class_linked_notify(ce, name);
    }
}
pub const ZEND_MM_ALIGNMENT: size_t = 8 as ::core::ffi::c_int as size_t;
pub const E_ERROR: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long;
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_long;
pub const E_CORE_ERROR: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_long;
pub const E_CORE_WARNING: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_long;
pub const E_COMPILE_ERROR: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_long;
pub const E_DEPRECATED: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 13 as ::core::ffi::c_long;
pub const ZEND_MM_CHUNK_SIZE: size_t =
    (2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int =
    4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t =
    ZEND_MM_CHUNK_SIZE.wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
pub const MAY_BE_NULL: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << IS_NULL;
pub const MAY_BE_FALSE: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << IS_FALSE;
pub const MAY_BE_TRUE: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << IS_TRUE;
pub const MAY_BE_BOOL: ::core::ffi::c_int = MAY_BE_FALSE | MAY_BE_TRUE;
pub const MAY_BE_LONG: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << IS_LONG;
pub const MAY_BE_DOUBLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << IS_DOUBLE;
pub const MAY_BE_STRING: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << IS_STRING;
pub const MAY_BE_ARRAY: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << IS_ARRAY;
pub const MAY_BE_OBJECT: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << IS_OBJECT;
pub const MAY_BE_RESOURCE: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << IS_RESOURCE;
pub const MAY_BE_ANY: ::core::ffi::c_int = MAY_BE_NULL
    | MAY_BE_FALSE
    | MAY_BE_TRUE
    | MAY_BE_LONG
    | MAY_BE_DOUBLE
    | MAY_BE_STRING
    | MAY_BE_ARRAY
    | MAY_BE_OBJECT
    | MAY_BE_RESOURCE;
pub const MAY_BE_VOID: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << IS_VOID;
pub const MAY_BE_NEVER: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << IS_NEVER;
pub const MAY_BE_STATIC: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << IS_STATIC;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const __ATOMIC_ACQUIRE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
unsafe extern "C" fn run_static_initializers() {
    arg_info_toString = [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: NULL,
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

// ---------------------------------------------------------------------------
// Fixups (hand-written, round 4).
// ---------------------------------------------------------------------------

// SysV AMD64 va_list, by value (24 bytes): gp_offset, fp_offset,
// overflow_arg_area, reg_save_area. Verified 2026-12-01 (probe in
// /tmp/vatest): Rust's `std::ffi::VaList` on this target is exactly this
// struct (sizeof == 24; gp_offset/fp_offset/overflow/reg_save_area at
// offsets 0/4/8/16; varargs found in the register save area at the
// offsets the SysV ABI predicts), so `from_va_list` transmutes a
// received `VaList` into this struct and `as_va_list` transmutes it back.
// This is x86_64 SysV-specific; it must be revisited if the crate ever
// targets another ABI. Copy+Clone (round 8): a va_list is a 24-byte
// value type in C and callers routinely va_copy it (e.g.
// ap_php_vasprintf probes the size with a copy, then formats with the
// original), so the Rust mirror must be copyable too.
#[cfg(not(all(target_arch = "aarch64", target_vendor = "apple")))]
#[repr(C)]
#[derive(Copy, Clone)]
pub struct VaListImpl {
    gp_offset: u32,
    fp_offset: u32,
    overflow_arg_area: *mut ::core::ffi::c_void,
    reg_save_area: *mut ::core::ffi::c_void,
}

#[cfg(not(all(target_arch = "aarch64", target_vendor = "apple")))]
fn va_list_align_up(x: usize, a: usize) -> usize {
    (x + a - 1) & !(a - 1)
}

#[cfg(not(all(target_arch = "aarch64", target_vendor = "apple")))]
impl VaListImpl {
    pub unsafe fn from_va_list(ap: ::core::ffi::VaList<'_>) -> VaListImpl {
        ::std::mem::transmute(ap)
    }

    pub unsafe fn as_va_list(&mut self) -> ::core::ffi::VaList<'_> {
        ::std::mem::transmute_copy(self)
    }

    // SysV AMD64 va_arg (System V ABI section 3.5.7). GP-class values
    // (integer / pointer, at most 8 bytes) come from the register save
    // area while gp_offset < 48, then from the overflow area; FP-class
    // values (f32/f64) come from the 16-byte xmm save slots while
    // fp_offset < 48 + 16*16, then from the overflow area. Every va_arg
    // in this TU is a pointer (GP class); the FP branch is implemented
    // for completeness. Types larger than 8 bytes are not used by this
    // TU and panic rather than silently misbehave.
    pub unsafe fn arg<T: 'static>(&mut self) -> T {
        let size = ::std::mem::size_of::<T>();
        assert!(
            size <= 8,
            "php-c2rust VaListImpl::arg: type larger than 8 bytes is unsupported"
        );
        let is_fp = ::std::any::TypeId::of::<T>() == ::std::any::TypeId::of::<f64>()
            || ::std::any::TypeId::of::<T>() == ::std::any::TypeId::of::<f32>();
        if is_fp {
            if self.fp_offset + 16 <= 48 + 16 * 16 {
                let ptr =
                    (self.reg_save_area as *mut u8).add(self.fp_offset as usize) as *const T;
                self.fp_offset += 16;
                return ::std::ptr::read_unaligned(ptr);
            }
            let ovf = va_list_align_up(self.overflow_arg_area as usize, 8);
            self.overflow_arg_area = (ovf + 8) as *mut ::core::ffi::c_void;
            return ::std::ptr::read_unaligned(ovf as *const T);
        }
        if self.gp_offset < 48 {
            let ptr = (self.reg_save_area as *mut u8).add(self.gp_offset as usize);
            self.gp_offset += 8;
            let mut out = ::std::mem::MaybeUninit::<T>::uninit();
            ::std::ptr::copy_nonoverlapping(ptr, out.as_mut_ptr() as *mut u8, size);
            return out.assume_init();
        }
        let ovf = va_list_align_up(self.overflow_arg_area as usize, 8);
        self.overflow_arg_area = (ovf + 8) as *mut ::core::ffi::c_void;
        let mut out = ::std::mem::MaybeUninit::<T>::uninit();
        ::std::ptr::copy_nonoverlapping(ovf as *const u8, out.as_mut_ptr() as *mut u8, size);
        out.assume_init()
    }

    // C `long double` (x87 80-bit extended, 16-byte storage) is SysV
    // MEMORY class: always in the overflow area, 16-byte aligned, so
    // it can never be read with arg<T> (which asserts size <= 8).
    // snprintf.c's %Lf reads it and immediately casts to double
    // ((double) va_arg(ap, long double)), so this returns the f64 the
    // C code would have produced. Layout: bytes 0..8 mantissa (64-bit,
    // explicit integer bit), bytes 8..10 sign (bit 15) + exponent
    // (bits 0..15, bias 16383); value = mantissa * 2^(exp-16383-63).
    // Added round 8 for main/snprintf.c.
    pub unsafe fn arg_long_double(&mut self) -> f64 {
        let ovf = va_list_align_up(self.overflow_arg_area as usize, 16);
        self.overflow_arg_area = (ovf + 16) as *mut ::core::ffi::c_void;
        let raw = ::std::ptr::read_unaligned(ovf as *const [u8; 16]);
        let mantissa = u64::from_le_bytes(raw[0..8].try_into().unwrap());
        let sign_exp = u16::from_le_bytes(raw[8..10].try_into().unwrap());
        let sign = (sign_exp >> 15) != 0;
        let exp = (sign_exp & 0x7fff) as i32;
        let value = if crate::zend_type_core::value_is_zero(exp) {
            // Zero (mantissa 0) or denormal: exponent -16382, no
            // implicit leading bit. Either way the value underflows
            // to 0.0 as an f64 (the smallest long-double denormal is
            // ~1e-4932); the powi() call yields 0.0 here.
            (mantissa as f64) * 2f64.powi(-16382 - 63)
        } else if exp == 0x7fff {
            // Inf (mantissa == integer-bit only) or NaN.
            if mantissa == 0x8000_0000_0000_0000 {
                f64::INFINITY
            } else {
                f64::NAN
            }
        } else {
            (mantissa as f64) * 2f64.powi(exp - 16383 - 63)
        };
        if sign {
            -value
        } else {
            value
        }
    }
}

// On Apple's AArch64 ABI a va_list is a pointer and C long double
// uses the same representation and calling convention as double.
// Keep the established x87 long-double decoder on SysV AMD64.
#[cfg(all(target_arch = "aarch64", target_vendor = "apple"))]
#[repr(transparent)]
#[derive(Clone)]
pub struct VaListImpl<'a>(::core::ffi::VaList<'a>);

#[cfg(all(target_arch = "aarch64", target_vendor = "apple"))]
impl<'a> VaListImpl<'a> {
    pub unsafe fn from_va_list(ap: ::core::ffi::VaList<'a>) -> Self {
        Self(ap)
    }

    pub unsafe fn as_va_list(&mut self) -> ::core::ffi::VaList<'a> {
        self.0.clone()
    }

    pub unsafe fn arg<T: apple_va_arg::Arg>(&mut self) -> T {
        unsafe { T::next(&mut self.0) }
    }

    pub unsafe fn arg_long_double(&mut self) -> f64 {
        unsafe { self.0.next_arg() }
    }
}

// Rust's generic VaArgSafe trait is unstable even though next_arg itself
// is stable. Provide only the concrete C-promoted types used here.
#[cfg(all(target_arch = "aarch64", target_vendor = "apple"))]
mod apple_va_arg {
    use core::ffi::VaList;

    pub trait Arg: Sized {
        unsafe fn next(args: &mut VaList<'_>) -> Self;
    }

    macro_rules! scalar_args {
        ($($t:ty),+ $(,)?) => {
            $(impl Arg for $t {
                unsafe fn next(args: &mut VaList<'_>) -> Self {
                    unsafe { args.next_arg::<$t>() }
                }
            })+
        };
    }

    scalar_args!(i32, i64, isize, u32, u64, usize, f64);

    impl<T> Arg for *mut T {
        unsafe fn next(args: &mut VaList<'_>) -> Self {
            unsafe { args.next_arg::<Self>() }
        }
    }

    impl<T> Arg for *const T {
        unsafe fn next(args: &mut VaList<'_>) -> Self {
            unsafe { args.next_arg::<Self>() }
        }
    }
}

// zend_ce_closure is defined in Zend/zend_closures.c (not translated
// yet); gen-shim.py provides a zeroed static for it. The closure branch
// of zend_get_callable_name_ex below is unreachable while it is NULL.
extern "C" {
    static mut zend_ce_closure: *mut zend_class_entry;
}

// zend_get_callable_name_ex() failed to translate (name not declared:
// `zend_ce_closure`). Faithful hand-written version of
// Zend/zend_API.c:4110-4167, using this module's own helpers
// (zend_string_copy, zend_string_concat2, zend_hash_num_elements,
// zend_hash_index_find_deref, zval_get_string_func,
// zend_create_member_string) and the zend_known_strings extern static.
#[no_mangle]
pub unsafe extern "C" fn zend_get_callable_name_ex(
    mut callable: *mut zval,
    mut object: *mut zend_object,
) -> *mut zend_string {
    // `try_again:` label in the C version (IS_REFERENCE deref).
    loop {
        match zval_get_type(callable) as ::core::ffi::c_int {
            IS_STRING => {
                if crate::zend_type_core::ptr_is_present(object.is_null()) {
                    return zend_create_member_string(
                        (*(*object).ce).name,
                        (*callable).value.str_0,
                    );
                }
                return zend_string_copy((*callable).value.str_0);
            }
            IS_ARRAY => {
                let mut method: *mut zval = ::core::ptr::null_mut::<zval>();
                let mut obj: *mut zval = ::core::ptr::null_mut::<zval>();
                if zend_hash_num_elements((*callable).value.arr as *const HashTable) == 2 {
                    obj = zend_hash_index_find_deref(
                        (*callable).value.arr as *const HashTable,
                        0,
                    );
                    method = zend_hash_index_find_deref(
                        (*callable).value.arr as *const HashTable,
                        1,
                    );
                }
                if crate::zend_type_core::ptr_is_absent(obj.is_null())
                    || crate::zend_type_core::ptr_is_absent(method.is_null())
                    || zval_get_type(method) as ::core::ffi::c_int != IS_STRING
                {
                    return *zend_known_strings
                        .offset(ZEND_STR_ARRAY_CAPITALIZED as ::core::ffi::c_int as isize);
                }
                if zval_get_type(obj) as ::core::ffi::c_int == IS_STRING {
                    return zend_create_member_string(
                        (*obj).value.str_0,
                        (*method).value.str_0,
                    );
                } else if zval_get_type(obj) as ::core::ffi::c_int == IS_OBJECT {
                    return zend_create_member_string(
                        (*(*(*obj).value.obj).ce).name,
                        (*method).value.str_0,
                    );
                } else {
                    return *zend_known_strings
                        .offset(ZEND_STR_ARRAY_CAPITALIZED as ::core::ffi::c_int as isize);
                }
            }
            IS_OBJECT => {
                let ce: *mut zend_class_entry = (*(*callable).value.obj).ce;
                if ce == zend_ce_closure {
                    let fn_: *const zend_function =
                        zend_get_closure_method_def((*callable).value.obj);
                    if crate::zend_type_core::flags_any_set((*fn_).common.fn_flags, ZEND_ACC_FAKE_CLOSURE as uint32_t)
                        && crate::zend_type_core::ptr_is_present((*fn_).common.scope.is_null())
                    {
                        return zend_create_member_string(
                            (*(*fn_).common.scope).name,
                            (*fn_).common.function_name,
                        );
                    }
                    return zend_string_copy((*fn_).common.function_name);
                }
                return zend_string_concat2(
                    &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
                    (*(*ce).name).len,
                    b"::__invoke\0" as *const u8 as *const ::core::ffi::c_char,
                    10 as size_t,
                );
            }
            IS_REFERENCE => {
                callable = &raw mut (*(*callable).value.ref_0).val;
                continue;
            }
            _ => {
                return zval_get_string_func(callable);
            }
        }
    }
}
