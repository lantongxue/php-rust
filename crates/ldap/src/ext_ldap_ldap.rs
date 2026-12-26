// Opaque forward declarations (c2rust emitted these as extern types,
// which are unstable on stable Rust; empty repr(C) structs are equivalent
// for the pointer-only uses in this translation).
pub type _zend_unserialize_data = php_zend_layout::ZendUnserializeData;
pub type _zend_serialize_data = php_zend_layout::ZendSerializeData;
pub type _zend_strtod_bigint = php_zend_layout::ZendStrtodBigint;
pub type _zend_encoding = php_zend_layout::ZendEncoding;
pub type _zend_fiber = php_zend_layout::ZendFiber;
pub type _zend_fiber_context = php_zend_layout::ZendFiberContext;
#[repr(C)]
pub struct berelement {
    _private: [u8; 0],
}
#[repr(C)]
pub struct ldapmsg {
    _private: [u8; 0],
}
#[repr(C)]
pub struct ldap {
    _private: [u8; 0],
}
extern "C" {
    fn free(__ptr: *mut ::core::ffi::c_void);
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
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn strncmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    static std_object_handlers: zend_object_handlers;
    fn zend_objects_not_comparable(o1: *mut zval, o2: *mut zval) -> ::core::ffi::c_int;
    fn zend_error(type_0: ::core::ffi::c_int, format: *const ::core::ffi::c_char, ...);
    fn zend_throw_error(
        exception_ce: *mut zend_class_entry,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn zend_type_error(format: *const ::core::ffi::c_char, ...);
    fn zend_value_error(format: *const ::core::ffi::c_char, ...);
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
    fn display_link_numbers(ini_entry: *mut zend_ini_entry, type_0: ::core::ffi::c_int);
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
    fn zend_register_internal_class_with_flags(
        class_entry: *mut zend_class_entry,
        parent_ce: *mut zend_class_entry,
        flags: uint32_t,
    ) -> *mut zend_class_entry;
    fn zend_release_fcall_info_cache(fcc: *mut zend_fcall_info_cache);
    fn object_init_ex(arg: *mut zval, ce: *mut zend_class_entry) -> zend_result;
    fn object_properties_init(
        object: *mut zend_object,
        class_type: *mut zend_class_entry,
    );
    fn add_assoc_long_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
        n: zend_long,
    );
    fn add_assoc_null_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
    );
    fn add_assoc_bool_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
        b: bool,
    );
    fn add_assoc_string_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
        str: *const ::core::ffi::c_char,
    );
    fn add_assoc_stringl_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
        str: *const ::core::ffi::c_char,
        length: size_t,
    );
    fn add_assoc_zval_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
        value: *mut zval,
    );
    fn add_index_string(
        arg: *mut zval,
        index: zend_ulong,
        str: *const ::core::ffi::c_char,
    );
    fn add_index_stringl(
        arg: *mut zval,
        index: zend_ulong,
        str: *const ::core::ffi::c_char,
        length: size_t,
    );
    fn add_next_index_bool(arg: *mut zval, b: bool) -> zend_result;
    fn add_next_index_string(
        arg: *mut zval,
        str: *const ::core::ffi::c_char,
    ) -> zend_result;
    fn add_next_index_stringl(
        arg: *mut zval,
        str: *const ::core::ffi::c_char,
        length: size_t,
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
    fn zend_try_assign_typed_ref_long(
        ref_0: *mut zend_reference,
        lval: zend_long,
    ) -> zend_result;
    fn zend_try_assign_typed_ref_empty_string(ref_0: *mut zend_reference) -> zend_result;
    fn zend_try_assign_typed_ref_string(
        ref_0: *mut zend_reference,
        string: *const ::core::ffi::c_char,
    ) -> zend_result;
    fn zend_try_assign_typed_ref_stringl(
        ref_0: *mut zend_reference,
        string: *const ::core::ffi::c_char,
        len: size_t,
    ) -> zend_result;
    fn zend_try_assign_typed_ref_arr(
        ref_0: *mut zend_reference,
        arr: *mut zend_array,
    ) -> zend_result;
    fn zend_wrong_parameters_count_error(min_num_args: uint32_t, max_num_args: uint32_t);
    fn zend_wrong_parameter_error(
        error_code: ::core::ffi::c_int,
        num: uint32_t,
        name: *mut ::core::ffi::c_char,
        expected_type: zend_expected_type,
        arg: *mut zval,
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
    fn zend_argument_must_not_be_empty_error(arg_num: uint32_t);
    fn zend_parse_arg_long_slow(
        arg: *const zval,
        dest: *mut zend_long,
        arg_num: uint32_t,
    ) -> bool;
    fn zend_parse_arg_str_slow(
        arg: *mut zval,
        dest: *mut *mut zend_string,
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
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _estrndup(
        s: *const ::core::ffi::c_char,
        length: size_t,
    ) -> *mut ::core::ffi::c_char;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    static mut zend_string_init_interned: zend_string_init_interned_func_t;
    static mut zend_empty_string: *mut zend_string;
    static mut zend_known_strings: *mut *mut zend_string;
    fn zend_hash_str_update(
        ht: *mut HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_index_update(
        ht: *mut HashTable,
        h: zend_ulong,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_next_index_insert(ht: *mut HashTable, pData: *mut zval) -> *mut zval;
    fn zend_hash_find(ht: *const HashTable, key: *mut zend_string) -> *mut zval;
    fn zend_hash_str_find(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
    ) -> *mut zval;
    fn zend_hash_index_find(ht: *const HashTable, h: zend_ulong) -> *mut zval;
    fn _zend_new_array_0() -> *mut HashTable;
    fn _zend_new_array(size: uint32_t) -> *mut HashTable;
    fn zend_array_dup(source: *const HashTable) -> *mut HashTable;
    fn zend_array_destroy(ht: *mut HashTable);
    fn zval_ptr_dtor(zval_ptr: *mut zval);
    fn zval_ptr_safe_dtor(zval_ptr: *mut zval);
    fn gc_possible_root(ref_0: *mut zend_refcounted);
    fn instanceof_function_slow(
        instance_ce: *const zend_class_entry,
        ce: *const zend_class_entry,
    ) -> bool;
    fn zval_get_long_func(op: *const zval, is_strict: bool) -> zend_long;
    fn zval_try_get_long(op: *const zval, failed: *mut bool) -> zend_long;
    fn zval_get_string_func(op: *mut zval) -> *mut zend_string;
    fn zval_try_get_string_func(op: *mut zval) -> *mut zend_string;
    fn zend_is_true(op: *const zval) -> bool;
    fn zend_str_tolower(str: *mut ::core::ffi::c_char, length: size_t);
    static mut compiler_globals: _zend_compiler_globals;
    static mut executor_globals: zend_executor_globals;
    fn get_active_function_name() -> *const ::core::ffi::c_char;
    fn zend_objects_store_del(object: *mut zend_object);
    fn zend_object_std_init(object: *mut zend_object, ce: *mut zend_class_entry);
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
    fn php_error_docref(
        docref: *const ::core::ffi::c_char,
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn ap_php_snprintf(
        _: *mut ::core::ffi::c_char,
        _: size_t,
        _: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn zend_add_attribute(
        attributes: *mut *mut HashTable,
        name: *mut zend_string,
        argc: uint32_t,
        flags: uint32_t,
        offset: uint32_t,
        lineno: uint32_t,
    ) -> *mut zend_attribute;
    static mut ber_pvt_opt_on: ::core::ffi::c_char;
    fn ber_scanf(
        ber: *mut BerElement,
        fmt: *const ::core::ffi::c_char,
        ...
    ) -> ber_tag_t;
    fn ber_printf(
        ber: *mut BerElement,
        fmt: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn ber_free(ber: *mut BerElement, freebuf: ::core::ffi::c_int);
    fn ber_alloc_t(beroptions: ::core::ffi::c_int) -> *mut BerElement;
    fn ber_init2(ber: *mut BerElement, bv: *mut berval, options: ::core::ffi::c_int);
    fn ber_init(bv: *mut berval) -> *mut BerElement;
    fn ber_flatten2(
        ber: *mut BerElement,
        bv: *mut berval,
        alloc: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn ber_memalloc(s: ber_len_t) -> *mut ::core::ffi::c_void;
    fn ber_memfree(p: *mut ::core::ffi::c_void);
    fn ber_bvfree(bv: *mut berval);
    fn ber_strdup(_: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn ber_bvarray_free(p: BerVarray);
    fn ldap_get_option(
        ld: *mut LDAP,
        option: ::core::ffi::c_int,
        outvalue: *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn ldap_set_option(
        ld: *mut LDAP,
        option: ::core::ffi::c_int,
        invalue: *const ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn ldap_set_rebind_proc(
        ld: *mut LDAP,
        rebind_proc: Option<LDAP_REBIND_PROC>,
        params: *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn ldap_control_create(
        requestOID: *const ::core::ffi::c_char,
        iscritical: ::core::ffi::c_int,
        value: *mut berval,
        dupval: ::core::ffi::c_int,
        ctrlp: *mut *mut LDAPControl,
    ) -> ::core::ffi::c_int;
    fn ldap_control_free(ctrl: *mut LDAPControl);
    fn ldap_controls_free(ctrls: *mut *mut LDAPControl);
    fn ldap_extended_operation(
        ld: *mut LDAP,
        reqoid: *const ::core::ffi::c_char,
        reqdata: *mut berval,
        serverctrls: *mut *mut LDAPControl,
        clientctrls: *mut *mut LDAPControl,
        msgidp: *mut ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn ldap_extended_operation_s(
        ld: *mut LDAP,
        reqoid: *const ::core::ffi::c_char,
        reqdata: *mut berval,
        serverctrls: *mut *mut LDAPControl,
        clientctrls: *mut *mut LDAPControl,
        retoidp: *mut *mut ::core::ffi::c_char,
        retdatap: *mut *mut berval,
    ) -> ::core::ffi::c_int;
    fn ldap_parse_extended_result(
        ld: *mut LDAP,
        res: *mut LDAPMessage,
        retoidp: *mut *mut ::core::ffi::c_char,
        retdatap: *mut *mut berval,
        freeit: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn ldap_add_ext(
        ld: *mut LDAP,
        dn: *const ::core::ffi::c_char,
        attrs: *mut *mut LDAPMod,
        serverctrls: *mut *mut LDAPControl,
        clientctrls: *mut *mut LDAPControl,
        msgidp: *mut ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn ldap_add_ext_s(
        ld: *mut LDAP,
        dn: *const ::core::ffi::c_char,
        attrs: *mut *mut LDAPMod,
        serverctrls: *mut *mut LDAPControl,
        clientctrls: *mut *mut LDAPControl,
    ) -> ::core::ffi::c_int;
    fn ldap_sasl_bind(
        ld: *mut LDAP,
        dn: *const ::core::ffi::c_char,
        mechanism: *const ::core::ffi::c_char,
        cred: *mut berval,
        serverctrls: *mut *mut LDAPControl,
        clientctrls: *mut *mut LDAPControl,
        msgidp: *mut ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn ldap_sasl_interactive_bind_s(
        ld: *mut LDAP,
        dn: *const ::core::ffi::c_char,
        saslMechanism: *const ::core::ffi::c_char,
        serverControls: *mut *mut LDAPControl,
        clientControls: *mut *mut LDAPControl,
        flags: ::core::ffi::c_uint,
        proc_0: Option<LDAP_SASL_INTERACT_PROC>,
        defaults: *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn ldap_sasl_bind_s(
        ld: *mut LDAP,
        dn: *const ::core::ffi::c_char,
        mechanism: *const ::core::ffi::c_char,
        cred: *mut berval,
        serverctrls: *mut *mut LDAPControl,
        clientctrls: *mut *mut LDAPControl,
        servercredp: *mut *mut berval,
    ) -> ::core::ffi::c_int;
    fn ldap_compare_ext_s(
        ld: *mut LDAP,
        dn: *const ::core::ffi::c_char,
        attr: *const ::core::ffi::c_char,
        bvalue: *mut berval,
        serverctrls: *mut *mut LDAPControl,
        clientctrls: *mut *mut LDAPControl,
    ) -> ::core::ffi::c_int;
    fn ldap_delete_ext(
        ld: *mut LDAP,
        dn: *const ::core::ffi::c_char,
        serverctrls: *mut *mut LDAPControl,
        clientctrls: *mut *mut LDAPControl,
        msgidp: *mut ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn ldap_delete_ext_s(
        ld: *mut LDAP,
        dn: *const ::core::ffi::c_char,
        serverctrls: *mut *mut LDAPControl,
        clientctrls: *mut *mut LDAPControl,
    ) -> ::core::ffi::c_int;
    fn ldap_parse_result(
        ld: *mut LDAP,
        res: *mut LDAPMessage,
        errcodep: *mut ::core::ffi::c_int,
        matcheddnp: *mut *mut ::core::ffi::c_char,
        diagmsgp: *mut *mut ::core::ffi::c_char,
        referralsp: *mut *mut *mut ::core::ffi::c_char,
        serverctrls: *mut *mut *mut LDAPControl,
        freeit: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn ldap_err2string(err: ::core::ffi::c_int) -> *mut ::core::ffi::c_char;
    fn ldap_modify_ext(
        ld: *mut LDAP,
        dn: *const ::core::ffi::c_char,
        mods: *mut *mut LDAPMod,
        serverctrls: *mut *mut LDAPControl,
        clientctrls: *mut *mut LDAPControl,
        msgidp: *mut ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn ldap_modify_ext_s(
        ld: *mut LDAP,
        dn: *const ::core::ffi::c_char,
        mods: *mut *mut LDAPMod,
        serverctrls: *mut *mut LDAPControl,
        clientctrls: *mut *mut LDAPControl,
    ) -> ::core::ffi::c_int;
    fn ldap_rename(
        ld: *mut LDAP,
        dn: *const ::core::ffi::c_char,
        newrdn: *const ::core::ffi::c_char,
        newSuperior: *const ::core::ffi::c_char,
        deleteoldrdn: ::core::ffi::c_int,
        sctrls: *mut *mut LDAPControl,
        cctrls: *mut *mut LDAPControl,
        msgidp: *mut ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn ldap_rename_s(
        ld: *mut LDAP,
        dn: *const ::core::ffi::c_char,
        newrdn: *const ::core::ffi::c_char,
        newSuperior: *const ::core::ffi::c_char,
        deleteoldrdn: ::core::ffi::c_int,
        sctrls: *mut *mut LDAPControl,
        cctrls: *mut *mut LDAPControl,
    ) -> ::core::ffi::c_int;
    fn ldap_initialize(
        ldp: *mut *mut LDAP,
        url: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn ldap_start_tls_s(
        ld: *mut LDAP,
        serverctrls: *mut *mut LDAPControl,
        clientctrls: *mut *mut LDAPControl,
    ) -> ::core::ffi::c_int;
    fn ldap_first_reference(ld: *mut LDAP, chain: *mut LDAPMessage) -> *mut LDAPMessage;
    fn ldap_next_reference(ld: *mut LDAP, ref_0: *mut LDAPMessage) -> *mut LDAPMessage;
    fn ldap_count_references(
        ld: *mut LDAP,
        chain: *mut LDAPMessage,
    ) -> ::core::ffi::c_int;
    fn ldap_parse_reference(
        ld: *mut LDAP,
        ref_0: *mut LDAPMessage,
        referralsp: *mut *mut *mut ::core::ffi::c_char,
        serverctrls: *mut *mut *mut LDAPControl,
        freeit: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn ldap_first_entry(ld: *mut LDAP, chain: *mut LDAPMessage) -> *mut LDAPMessage;
    fn ldap_next_entry(ld: *mut LDAP, entry: *mut LDAPMessage) -> *mut LDAPMessage;
    fn ldap_count_entries(ld: *mut LDAP, chain: *mut LDAPMessage) -> ::core::ffi::c_int;
    fn ldap_get_dn(ld: *mut LDAP, entry: *mut LDAPMessage) -> *mut ::core::ffi::c_char;
    fn ldap_dn2ufn(dn: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn ldap_explode_dn(
        dn: *const ::core::ffi::c_char,
        notypes: ::core::ffi::c_int,
    ) -> *mut *mut ::core::ffi::c_char;
    fn ldap_first_attribute(
        ld: *mut LDAP,
        entry: *mut LDAPMessage,
        ber: *mut *mut BerElement,
    ) -> *mut ::core::ffi::c_char;
    fn ldap_next_attribute(
        ld: *mut LDAP,
        entry: *mut LDAPMessage,
        ber: *mut BerElement,
    ) -> *mut ::core::ffi::c_char;
    fn ldap_get_values_len(
        ld: *mut LDAP,
        entry: *mut LDAPMessage,
        target: *const ::core::ffi::c_char,
    ) -> *mut *mut berval;
    fn ldap_count_values_len(vals: *mut *mut berval) -> ::core::ffi::c_int;
    fn ldap_value_free_len(vals: *mut *mut berval);
    fn ldap_result(
        ld: *mut LDAP,
        msgid: ::core::ffi::c_int,
        all: ::core::ffi::c_int,
        timeout: *mut timeval,
        result: *mut *mut LDAPMessage,
    ) -> ::core::ffi::c_int;
    fn ldap_msgfree(lm: *mut LDAPMessage) -> ::core::ffi::c_int;
    fn ldap_search_ext(
        ld: *mut LDAP,
        base: *const ::core::ffi::c_char,
        scope: ::core::ffi::c_int,
        filter: *const ::core::ffi::c_char,
        attrs: *mut *mut ::core::ffi::c_char,
        attrsonly: ::core::ffi::c_int,
        serverctrls: *mut *mut LDAPControl,
        clientctrls: *mut *mut LDAPControl,
        timeout: *mut timeval,
        sizelimit: ::core::ffi::c_int,
        msgidp: *mut ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn ldap_search_ext_s(
        ld: *mut LDAP,
        base: *const ::core::ffi::c_char,
        scope: ::core::ffi::c_int,
        filter: *const ::core::ffi::c_char,
        attrs: *mut *mut ::core::ffi::c_char,
        attrsonly: ::core::ffi::c_int,
        serverctrls: *mut *mut LDAPControl,
        clientctrls: *mut *mut LDAPControl,
        timeout: *mut timeval,
        sizelimit: ::core::ffi::c_int,
        res: *mut *mut LDAPMessage,
    ) -> ::core::ffi::c_int;
    fn ldap_destroy(ld: *mut LDAP) -> ::core::ffi::c_int;
    fn ldap_put_vrFilter(
        ber: *mut BerElement,
        vrf: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn ldap_memfree(p: *mut ::core::ffi::c_void);
    fn ldap_memvfree(v: *mut *mut ::core::ffi::c_void);
    fn ldap_is_ldap_url(url: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn ldap_create_page_control_value(
        ld: *mut LDAP,
        pagesize: ber_int_t,
        cookie: *mut berval,
        value: *mut berval,
    ) -> ::core::ffi::c_int;
    fn ldap_parse_pageresponse_control(
        ld: *mut LDAP,
        ctrl: *mut LDAPControl,
        count: *mut ber_int_t,
        cookie: *mut berval,
    ) -> ::core::ffi::c_int;
    fn ldap_create_sort_control_value(
        ld: *mut LDAP,
        keyList: *mut *mut LDAPSortKey,
        value: *mut berval,
    ) -> ::core::ffi::c_int;
    fn ldap_parse_sortresponse_control(
        ld: *mut LDAP,
        ctrl: *mut LDAPControl,
        result: *mut ber_int_t,
        attribute: *mut *mut ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn ldap_create_vlv_control_value(
        ld: *mut LDAP,
        ldvlistp: *mut LDAPVLVInfo,
        value: *mut berval,
    ) -> ::core::ffi::c_int;
    fn ldap_parse_vlvresponse_control(
        ld: *mut LDAP,
        ctrls: *mut LDAPControl,
        target_posp: *mut ber_int_t,
        list_countp: *mut ber_int_t,
        contextp: *mut *mut berval,
        errcodep: *mut ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn ldap_whoami_s(
        ld: *mut LDAP,
        authzid: *mut *mut berval,
        sctrls: *mut *mut LDAPControl,
        cctrls: *mut *mut LDAPControl,
    ) -> ::core::ffi::c_int;
    fn ldap_parse_passwd(
        ld: *mut LDAP,
        res: *mut LDAPMessage,
        newpasswd: *mut berval,
    ) -> ::core::ffi::c_int;
    fn ldap_passwd(
        ld: *mut LDAP,
        user: *mut berval,
        oldpw: *mut berval,
        newpw: *mut berval,
        sctrls: *mut *mut LDAPControl,
        cctrls: *mut *mut LDAPControl,
        msgidp: *mut ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn ldap_create_passwordpolicy_control(
        ld: *mut LDAP,
        ctrlp: *mut *mut LDAPControl,
    ) -> ::core::ffi::c_int;
    fn ldap_parse_passwordpolicy_control(
        ld: *mut LDAP,
        ctrl: *mut LDAPControl,
        expirep: *mut ber_int_t,
        gracep: *mut ber_int_t,
        errorp: *mut LDAPPasswordPolicyError,
    ) -> ::core::ffi::c_int;
    fn ldap_refresh_s(
        ld: *mut LDAP,
        dn: *mut berval,
        ttl: ber_int_t,
        newttl: *mut ber_int_t,
        sctrls: *mut *mut LDAPControl,
        cctrls: *mut *mut LDAPControl,
    ) -> ::core::ffi::c_int;
    fn ldap_create_assertion_control_value(
        ld: *mut LDAP,
        assertion: *mut ::core::ffi::c_char,
        value: *mut berval,
    ) -> ::core::ffi::c_int;
    fn php_info_print_table_row(num_cols: ::core::ffi::c_int, ...);
    fn php_info_print_table_start();
    fn php_info_print_table_end();
}
pub type size_t = usize;
pub type __uint8_t = u8;
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __uint64_t = u64;
pub type __time_t = ::core::ffi::c_long;
pub type __suseconds_t = ::core::ffi::c_long;
pub type int64_t = __int64_t;
pub type __sigset_t = php_zend_layout::Sigset;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct timeval {
    pub tv_sec: __time_t,
    pub tv_usec: __suseconds_t,
}
pub type uint8_t = __uint8_t;
pub type uint16_t = __uint16_t;
pub type uint32_t = __uint32_t;
pub type uint64_t = __uint64_t;
pub type uintptr_t = usize;
pub type zend_long = int64_t;
pub type zend_ulong = uint64_t;
pub type zend_atomic_bool_s = php_zend_layout::ZendAtomicBool;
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
pub type _zend_object = php_zend_layout::ZendObject<zend_class_entry, zend_object_handlers, HashTable, zval>;
pub type zval = _zval_struct;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zval_struct {
    pub value: zend_value,
    pub u1: C2RustUnnamed_0,
    pub u2: C2RustUnnamed,
}
pub type C2RustUnnamed = php_zend_layout::ZvalU2;
pub type C2RustUnnamed_0 = php_zend_layout::ZvalU1;
pub type C2RustUnnamed_1 = php_zend_layout::ZvalU1V;
pub type C2RustUnnamed_2 = php_zend_layout::ZvalU1Extra;
pub type zend_value = _zend_value;
pub type _zend_value = php_zend_layout::ZendValue<zend_refcounted, zend_string, zend_array, zend_object, zend_resource, zend_reference, zend_ast_ref, zval, zend_class_entry, zend_function>;
pub type C2RustUnnamed_3 = php_zend_layout::ZendValueWw;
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
pub type _zend_internal_function = php_zend_layout::ZendInternalFunction<zend_string, zend_class_entry, zend_function, zend_internal_arg_info, HashTable, zend_property_info, zif_handler, _zend_module_entry, zend_frameless_function_info>;
pub type zend_frameless_function_info = php_zend_layout::ZendFramelessFunctionInfo;
pub type _zend_module_entry = php_zend_layout::ZendModuleEntry<_zend_ini_entry, _zend_module_dep, _zend_function_entry, zend_result>;
pub type zend_module_entry = _zend_module_entry;
pub type _zend_function_entry = php_zend_layout::ZendFunctionEntry<zif_handler, _zend_internal_arg_info, zend_frameless_function_info>;
pub type _zend_internal_arg_info = php_zend_layout::ZendInternalArgInfo<zend_type>;
pub type zend_type = php_zend_layout::ZendType;
pub type zif_handler = Option<
    unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
>;
pub type zend_execute_data = _zend_execute_data;
pub type _zend_execute_data = php_zend_layout::ZendExecuteData<zend_op, zval, zend_function, zend_array>;
pub type zend_array = _zend_array;
pub type _zend_array = php_zend_layout::ZendArray<Bucket, zval>;
pub type dtor_func_t = Option<unsafe extern "C" fn(*mut zval) -> ()>;
pub type C2RustUnnamed_4 = php_zend_layout::ZendArrayData<Bucket, zval>;
pub type Bucket = _Bucket;
pub type _Bucket = php_zend_layout::ZendBucket<zval, zend_string>;
pub type zend_string = _zend_string;
pub type _zend_string = php_zend_layout::ZendString;
pub type zend_refcounted_h = _zend_refcounted_h;
pub type _zend_refcounted_h = php_zend_layout::ZendRefcountedH;
pub type C2RustUnnamed_5 = php_zend_layout::GcHeaderU;
pub type C2RustUnnamed_6 = php_zend_layout::ZendArrayU;
pub type C2RustUnnamed_7 = php_zend_layout::ZendArrayUV;
pub type zend_op = _zend_op;
pub type _zend_op = php_zend_layout::ZendOp<zend_vm_opcode_handler_t, znode_op>;
pub type znode_op = _znode_op;
pub type _znode_op = php_zend_layout::ZnodeOp;
pub type zend_vm_opcode_handler_t = *const ::core::ffi::c_void;
pub type _zend_module_dep = php_zend_layout::ZendModuleDep;
pub type _zend_ini_entry = php_zend_layout::ZendIniEntry<zend_string>;
pub type zend_ini_entry_def = _zend_ini_entry_def;
pub type _zend_ini_entry_def = php_zend_layout::ZendIniEntryDef<zend_ini_entry, zend_string>;
pub type zend_ini_entry = _zend_ini_entry;
pub type zend_property_info = _zend_property_info;
pub type _zend_property_info = php_zend_layout::ZendPropertyInfo<zend_string, HashTable, zend_class_entry, zend_type, zend_function>;
pub type zend_class_entry = _zend_class_entry;
pub type _zend_class_entry = php_zend_layout::ZendClassEntry<zend_string, zval, HashTable, zend_class_mutable_data, zend_error_info, zend_type, zend_function, zend_object_handlers, zend_class_iterator_funcs, zend_class_arrayaccess_funcs, zend_result, zend_serialize_data, zend_unserialize_data, zend_class_name, zend_trait_alias, zend_trait_precedence, _zend_function_entry, _zend_module_entry>;
pub type C2RustUnnamed_8 = php_zend_layout::ZendClassInfo<C2RustUnnamed_10, C2RustUnnamed_9>;
pub type C2RustUnnamed_9 = php_zend_layout::ZendClassInfoInternal<_zend_function_entry, _zend_module_entry>;
pub type C2RustUnnamed_10 = php_zend_layout::ZendClassInfoUser<zend_string>;
pub type HashTable = _zend_array;
pub type zend_trait_precedence = _zend_trait_precedence;
pub type _zend_trait_precedence = php_zend_layout::ZendTraitPrecedence<zend_string>;
pub type zend_trait_method_reference = _zend_trait_method_reference;
pub type _zend_trait_method_reference = php_zend_layout::ZendTraitMethodReference<zend_string>;
pub type zend_trait_alias = _zend_trait_alias;
pub type _zend_trait_alias = php_zend_layout::ZendTraitAlias<zend_string>;
pub type zend_class_name = _zend_class_name;
pub type _zend_class_name = php_zend_layout::ZendClassName<zend_string>;
pub type C2RustUnnamed_11 = php_zend_layout::ZendClassInterfaces<zend_class_entry, zend_class_name>;
pub type zend_unserialize_data = _zend_unserialize_data;
pub type zend_serialize_data = _zend_serialize_data;
pub type zend_object_iterator = _zend_object_iterator;
pub type _zend_object_iterator = php_zend_layout::ZendObjectIterator<zend_object, zval, zend_object_iterator_funcs>;
pub type zend_object_iterator_funcs = _zend_object_iterator_funcs;
pub type _zend_object_iterator_funcs = php_zend_layout::ZendObjectIteratorFuncs<zend_object, zval, HashTable, zend_result>;
pub type C2RustUnnamed_12 = php_zend_layout::ZendClassCreateObject<zend_class_entry, zend_object>;
pub type zend_class_arrayaccess_funcs = _zend_class_arrayaccess_funcs;
pub type _zend_class_arrayaccess_funcs = php_zend_layout::ZendClassArrayAccessFuncs<zend_function>;
pub type zend_class_iterator_funcs = _zend_class_iterator_funcs;
pub type _zend_class_iterator_funcs = php_zend_layout::ZendClassIteratorFuncs<zend_function>;
pub type zend_object_handlers = _zend_object_handlers;
pub type zend_inheritance_cache_entry = _zend_inheritance_cache_entry;
pub type _zend_inheritance_cache_entry = php_zend_layout::ZendInheritanceCacheEntry<zend_class_entry, zend_string, zend_error_info>;
pub type zend_error_info = _zend_error_info;
pub type _zend_error_info = php_zend_layout::ZendErrorInfo<zend_string>;
pub type zend_class_dependency = _zend_class_dependency;
pub type _zend_class_dependency = php_zend_layout::ZendClassDependency<zend_string, zend_class_entry>;
pub type zend_class_mutable_data = _zend_class_mutable_data;
pub type _zend_class_mutable_data = php_zend_layout::ZendClassMutableData<zval, HashTable>;
pub type C2RustUnnamed_13 = php_zend_layout::ZendClassParent<zend_class_entry, zend_string>;
pub type zend_internal_arg_info = _zend_internal_arg_info;
pub type zend_op_array = _zend_op_array;
pub type _zend_op_array = php_zend_layout::ZendOpArray<zend_string, zend_class_entry, zend_function, zend_arg_info, HashTable, zend_property_info, zend_op, zend_live_range, zend_try_catch_element, zval>;
pub type zend_try_catch_element = _zend_try_catch_element;
pub type _zend_try_catch_element = php_zend_layout::ZendTryCatchElement;
pub type zend_live_range = _zend_live_range;
pub type _zend_live_range = php_zend_layout::ZendLiveRange;
pub type zend_arg_info = _zend_arg_info;
pub type _zend_arg_info = php_zend_layout::ZendArgInfo<zend_string, zend_type>;
pub type C2RustUnnamed_14 = php_zend_layout::ZendFunctionCommon<zend_string, zend_class_entry, zend_function, zend_arg_info, HashTable, zend_property_info>;
pub type zend_ast_ref = _zend_ast_ref;
pub type _zend_ast_ref = php_zend_layout::ZendAstRef;
pub type zend_reference = _zend_reference;
pub type _zend_reference = php_zend_layout::ZendReference<zval, zend_property_info_source_list>;
pub type zend_property_info_source_list = php_zend_layout::ZendPropertyInfoSourceList<_zend_property_info>;
pub type zend_resource = _zend_resource;
pub type _zend_resource = php_zend_layout::ZendResource;
pub type zend_refcounted = _zend_refcounted;
pub type _zend_refcounted = php_zend_layout::ZendRefcounted;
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
pub type _zend_ast = php_zend_layout::ZendAst;
pub type zend_ast = _zend_ast;
pub type zend_ast_attr = uint16_t;
pub type zend_ast_kind = uint16_t;
pub type HashPosition = uint32_t;
pub type _HashTableIterator = php_zend_layout::HashTableIterator<HashTable>;
pub type HashTableIterator = _HashTableIterator;
pub type _zend_oom_state = ::core::ffi::c_uint;
pub const ZEND_OOM_STATE_HANDLED: _zend_oom_state = 3;
pub const ZEND_OOM_STATE_HANDLING: _zend_oom_state = 2;
pub const ZEND_OOM_STATE_PENDING: _zend_oom_state = 1;
pub const ZEND_OOM_STATE_NONE: _zend_oom_state = 0;
pub type zend_oom_state = _zend_oom_state;
pub type _zend_oom_info = php_zend_layout::ZendOomInfo<zend_string>;
pub type zend_oom_info = _zend_oom_info;
pub type _zend_llist_element = php_zend_layout::ZendLlistElement;
pub type zend_llist_element = _zend_llist_element;
pub type llist_dtor_func_t = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void) -> (),
>;
pub type _zend_llist = php_zend_layout::ZendLlist;
pub type zend_llist = _zend_llist;
pub type zend_get_gc_buffer = php_zend_layout::ZendGetGcBuffer<zval>;
pub type zend_string_init_interned_func_t = Option<
    unsafe extern "C" fn(*const ::core::ffi::c_char, size_t, bool) -> *mut zend_string,
>;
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
pub type zend_error_handling_t = ::core::ffi::c_uint;
pub const EH_THROW: zend_error_handling_t = 1;
pub const EH_NORMAL: zend_error_handling_t = 0;
pub type zend_property_hook_kind = ::core::ffi::c_uint;
pub const ZEND_PROPERTY_HOOK_SET: zend_property_hook_kind = 1;
pub const ZEND_PROPERTY_HOOK_GET: zend_property_hook_kind = 0;
pub type _zend_lazy_objects_store = php_zend_layout::ZendLazyObjectsStore<HashTable>;
pub type zend_lazy_objects_store = _zend_lazy_objects_store;
pub type _zend_fcall_info = php_zend_layout::ZendFcallInfo<zval, zend_object, HashTable>;
pub type zend_fcall_info = _zend_fcall_info;
pub type _zend_fcall_info_cache = php_zend_layout::ZendFcallInfoCache<zend_function, zend_class_entry, zend_object>;
pub type zend_fcall_info_cache = _zend_fcall_info_cache;
pub type zend_strtod_bigint = _zend_strtod_bigint;
pub type _zend_strtod_state = php_zend_layout::ZendStrtodState<zend_strtod_bigint>;
pub type zend_strtod_state = _zend_strtod_state;
pub type _zend_declarables = php_zend_layout::ZendDeclarables;
pub type zend_declarables = _zend_declarables;
pub type _zend_file_context = php_zend_layout::ZendFileContext<zend_string, HashTable>;
pub type zend_file_context = _zend_file_context;
pub type _zend_brk_cont_element = php_zend_layout::ZendBrkContElement;
pub type zend_brk_cont_element = _zend_brk_cont_element;
pub type _zend_oparray_context = php_zend_layout::ZendOparrayContext<zend_op_array, HashTable, zend_string>;
pub type zend_oparray_context = _zend_oparray_context;
pub type __jmp_buf = [::core::ffi::c_long; 8];
pub type __jmp_buf_tag = php_zend_layout::JmpBufTag;
pub type sigjmp_buf = [__jmp_buf_tag; 1];
pub type _zend_compiler_globals = php_zend_layout::ZendCompilerGlobals<zend_class_entry, zend_string, zend_op_array, HashTable, _zend_ini_parser_param>;
pub type zend_stack = _zend_stack;
pub type _zend_stack = php_zend_layout::ZendStack;
pub type zend_memoize_mode = ::core::ffi::c_uint;
pub const ZEND_MEMOIZE_FETCH: zend_memoize_mode = 2;
pub const ZEND_MEMOIZE_COMPILE: zend_memoize_mode = 1;
pub const ZEND_MEMOIZE_NONE: zend_memoize_mode = 0;
pub type zend_arena = _zend_arena;
pub type _zend_arena = php_zend_layout::ZendArena;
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
pub type _zend_executor_globals = php_zend_layout::ZendExecutorGlobals<zval, zend_array, HashTable, _zend_execute_data, zend_class_entry, zend_object, zend_op, _zend_module_entry, zend_ini_entry, zend_string, zend_error_info, zend_fiber_context, zend_fiber, zend_function, zend_strtod_bigint>;
pub type zend_call_stack = _zend_call_stack;
pub type _zend_call_stack = php_zend_layout::ZendCallStack;
pub type zend_fiber = _zend_fiber;
pub type zend_fiber_context = _zend_fiber_context;
pub type zend_objects_store = _zend_objects_store;
pub type _zend_objects_store = php_zend_layout::ZendObjectsStore<zend_object>;
pub type zend_vm_stack = *mut _zend_vm_stack;
pub type _zend_vm_stack = php_zend_layout::ZendVmStack<zval>;
pub type zend_executor_globals = _zend_executor_globals;
pub type _zend_constant = php_zend_layout::ZendConstant<zval, zend_string, HashTable>;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct zend_attribute_arg {
    pub name: *mut zend_string,
    pub value: zval,
}
pub type _zend_attribute = php_zend_layout::ZendAttribute<zend_string, zend_attribute_arg>;
pub type zend_attribute = _zend_attribute;
pub type ber_int_t = ::core::ffi::c_int;
pub type ber_tag_t = ::core::ffi::c_ulong;
pub type ber_len_t = ::core::ffi::c_ulong;
pub type BerElement = berelement;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct berval {
    pub bv_len: ber_len_t,
    pub bv_val: *mut ::core::ffi::c_char,
}
pub type BerValue = berval;
pub type BerVarray = *mut BerValue;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ldapcontrol {
    pub ldctl_oid: *mut ::core::ffi::c_char,
    pub ldctl_value: berval,
    pub ldctl_iscritical: ::core::ffi::c_char,
}
pub type LDAPControl = ldapcontrol;
pub type LDAPMessage = ldapmsg;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ldapmod {
    pub mod_op: ::core::ffi::c_int,
    pub mod_type: *mut ::core::ffi::c_char,
    pub mod_vals: mod_vals_u,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union mod_vals_u {
    pub modv_strvals: *mut *mut ::core::ffi::c_char,
    pub modv_bvals: *mut *mut berval,
}
pub type LDAPMod = ldapmod;
pub type LDAP = ldap;
pub type LDAP_REBIND_PROC = unsafe extern "C" fn(
    *mut LDAP,
    *const ::core::ffi::c_char,
    ber_tag_t,
    ber_int_t,
    *mut ::core::ffi::c_void,
) -> ::core::ffi::c_int;
pub type LDAP_SASL_INTERACT_PROC = unsafe extern "C" fn(
    *mut LDAP,
    ::core::ffi::c_uint,
    *mut ::core::ffi::c_void,
    *mut ::core::ffi::c_void,
) -> ::core::ffi::c_int;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ldapsortkey {
    pub attributeType: *mut ::core::ffi::c_char,
    pub orderingRule: *mut ::core::ffi::c_char,
    pub reverseOrder: ::core::ffi::c_int,
}
pub type LDAPSortKey = ldapsortkey;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ldapvlvinfo {
    pub ldvlv_version: ber_int_t,
    pub ldvlv_before_count: ber_int_t,
    pub ldvlv_after_count: ber_int_t,
    pub ldvlv_offset: ber_int_t,
    pub ldvlv_count: ber_int_t,
    pub ldvlv_attrvalue: *mut berval,
    pub ldvlv_context: *mut berval,
    pub ldvlv_extradata: *mut ::core::ffi::c_void,
}
pub type LDAPVLVInfo = ldapvlvinfo;
pub type passpolicyerror_enum = ::core::ffi::c_uint;
pub const PP_noError: passpolicyerror_enum = 65535;
pub const PP_passwordTooLong: passpolicyerror_enum = 9;
pub const PP_passwordInHistory: passpolicyerror_enum = 8;
pub const PP_passwordTooYoung: passpolicyerror_enum = 7;
pub const PP_passwordTooShort: passpolicyerror_enum = 6;
pub const PP_insufficientPasswordQuality: passpolicyerror_enum = 5;
pub const PP_mustSupplyOldPassword: passpolicyerror_enum = 4;
pub const PP_passwordModNotAllowed: passpolicyerror_enum = 3;
pub const PP_changeAfterReset: passpolicyerror_enum = 2;
pub const PP_accountLocked: passpolicyerror_enum = 1;
pub const PP_passwordExpired: passpolicyerror_enum = 0;
pub type LDAPPasswordPolicyError = passpolicyerror_enum;
pub type zend_ldap_globals = _zend_ldap_globals;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_ldap_globals {
    pub num_links: zend_long,
    pub max_links: zend_long,
    pub tls_newctx: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ldap_result_entry {
    pub data: *mut LDAPMessage,
    pub ber: *mut BerElement,
    pub res: zval,
    pub std: zend_object,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ldap_resultdata {
    pub result: *mut LDAPMessage,
    pub std: zend_object,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ldap_linkdata {
    pub link: *mut LDAP,
    pub rebind_proc_fcc: zend_fcall_info_cache,
    pub std: zend_object,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct php_ldap_bictx {
    pub mech: *mut ::core::ffi::c_char,
    pub realm: *mut ::core::ffi::c_char,
    pub authcid: *mut ::core::ffi::c_char,
    pub passwd: *mut ::core::ffi::c_char,
    pub authzid: *mut ::core::ffi::c_char,
}
pub type sasl_interact_t = sasl_interact;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sasl_interact {
    pub id: ::core::ffi::c_ulong,
    pub challenge: *const ::core::ffi::c_char,
    pub prompt: *const ::core::ffi::c_char,
    pub defresult: *const ::core::ffi::c_char,
    pub result: *const ::core::ffi::c_void,
    pub len: ::core::ffi::c_uint,
}
pub const SIZE_MAX: ::core::ffi::c_ulong = 18446744073709551615 as ::core::ffi::c_ulong;
pub const _ZEND_TYPE_NULLABLE_BIT: ::core::ffi::c_uint = 0x2 as ::core::ffi::c_uint;
pub const HT_MIN_SIZE: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_FALSE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const IS_TRUE: ::core::ffi::c_int = 3;
pub const IS_LONG: ::core::ffi::c_int = 4;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const IS_OBJECT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const IS_INDIRECT: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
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
pub const IS_INTERNED_STRING_EX: ::core::ffi::c_int = IS_STRING;
pub const IS_STRING_EX: ::core::ffi::c_int = IS_STRING
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT;
pub const IS_ARRAY_EX: ::core::ffi::c_int = IS_ARRAY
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
unsafe extern "C" fn zend_gc_addref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_add(1);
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
pub const ZEND_ACC_FINAL: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 5 as ::core::ffi::c_int;
pub const ZEND_ACC_USE_GUARDS: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 30 as ::core::ffi::c_int;
pub const ZEND_ACC_NO_DYNAMIC_PROPERTIES: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 13 as ::core::ffi::c_int;
pub const ZEND_ACC_NOT_SERIALIZABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 29 as ::core::ffi::c_int;
pub const ZEND_CALL_FRAME_SLOT: ::core::ffi::c_int = (::core::mem::size_of::<
    zend_execute_data,
>() as ::core::ffi::c_ulong)
    .wrapping_add(::core::mem::size_of::<zval>() as ::core::ffi::c_ulong)
    .wrapping_sub(1 as ::core::ffi::c_ulong)
    .wrapping_div(::core::mem::size_of::<zval>() as ::core::ffi::c_ulong)
    as ::core::ffi::c_int;
pub const ZEND_USER_FUNCTION: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const ZEND_MODULE_API_NO: ::core::ffi::c_int = 20250925 as ::core::ffi::c_int;
pub const USING_ZTS: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZEND_PARSE_PARAMS_QUIET: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn add_assoc_long(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut n: zend_long,
) {
    add_assoc_long_ex(arg, key, strlen(key), n);
}
#[inline(always)]
unsafe extern "C" fn add_assoc_null(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
) {
    add_assoc_null_ex(arg, key, strlen(key));
}
#[inline(always)]
unsafe extern "C" fn add_assoc_bool(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut b: bool,
) {
    add_assoc_bool_ex(arg, key, strlen(key), b);
}
#[inline(always)]
unsafe extern "C" fn add_assoc_string(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut str: *const ::core::ffi::c_char,
) {
    add_assoc_string_ex(arg, key, strlen(key), str);
}
#[inline(always)]
unsafe extern "C" fn add_assoc_stringl(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut str: *const ::core::ffi::c_char,
    mut length: size_t,
) {
    add_assoc_stringl_ex(arg, key, strlen(key), str, length);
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
pub const empty_fcall_info_cache: zend_fcall_info_cache = _zend_fcall_info_cache {
    function_handler: ::core::ptr::null_mut::<zend_function>(),
    calling_scope: ::core::ptr::null_mut::<zend_class_entry>(),
    called_scope: ::core::ptr::null_mut::<zend_class_entry>(),
    object: ::core::ptr::null_mut::<zend_object>(),
    closure: ::core::ptr::null_mut::<zend_object>(),
};
#[inline(always)]
unsafe extern "C" fn zend_fcc_addref(mut fcc: *mut zend_fcall_info_cache) {
    if ((*fcc).function_handler == &raw mut executor_globals.trampoline)
    {
        let mut copy: *mut zend_function = (if false {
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
            } else if ::core::mem::size_of::<zend_function>() as usize
                <= ZEND_MM_MAX_LARGE_SIZE
            {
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
        (*(*fcc).function_handler).common.function_name = ::core::ptr::null_mut::<
            zend_string,
        >();
        (*fcc).function_handler = copy;
    }
    if php_zend_type_core::ptr_is_present((*fcc).object.is_null()) {
        zend_gc_addref(&raw mut (*(*fcc).object).gc);
    }
    if php_zend_type_core::ptr_is_present((*fcc).closure.is_null()) {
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
    if php_zend_type_core::ptr_is_present((*fcc).object.is_null()) {
        zend_object_release((*fcc).object);
    }
    zend_release_fcall_info_cache(fcc);
    if php_zend_type_core::ptr_is_present((*fcc).closure.is_null()) {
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
        & ((1 as ::core::ffi::c_int) << 18 as ::core::ffi::c_int) as uint32_t != 0)
    {
        func = (if false {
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
            } else if ::core::mem::size_of::<zend_function>() as usize
                <= ZEND_MM_MAX_LARGE_SIZE
            {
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
unsafe extern "C" fn zend_str_has_nul_byte(mut str: *const zend_string) -> bool {
    return (*str).len != strlen(&raw const (*str).val as *const ::core::ffi::c_char);
}
#[inline(always)]
unsafe extern "C" fn zend_try_array_init_size(
    mut zv: *mut zval,
    mut size: uint32_t,
) -> *mut zval {
    let mut arr: *mut zend_array = if false {
        if size <= HT_MIN_SIZE as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(size) as *mut zend_array
        }
    } else {
        _zend_new_array(size) as *mut zend_array
    };
    if (zval_get_type(zv) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
    {
        let mut ref_0: *mut zend_reference = (*zv).value.ref_0;
        if php_zend_type_core::ptr_is_present((*ref_0).sources.ptr.is_null())
        {
            if zend_try_assign_typed_ref_arr(ref_0, arr) as ::core::ffi::c_int
                == FAILURE as ::core::ffi::c_int
            {
                return ::core::ptr::null_mut::<zval>();
            }
            return &raw mut (*ref_0).val;
        }
        zv = &raw mut (*ref_0).val as *mut zval;
    }
    zval_ptr_safe_dtor(zv as *mut zval);
    let mut __arr: *mut zend_array = arr;
    let mut __z: *mut zval = zv;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    return zv;
}
#[inline(always)]
unsafe extern "C" fn zend_try_array_init(mut zv: *mut zval) -> *mut zval {
    return zend_try_array_init_size(zv, 0 as uint32_t);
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
        *is_null = false;
    }
    if (zval_get_type(arg) as ::core::ffi::c_int == 4 as ::core::ffi::c_int)
    {
        *dest = (*arg).value.lval;
    } else if php_zend_type_core::value_is_nonzero(check_null as ::core::ffi::c_int)
        && zval_get_type(arg) as ::core::ffi::c_int == IS_NULL
    {
        *is_null = true;
        *dest = 0 as zend_long;
    } else if frameless {
        return zend_flf_parse_arg_long_slow(arg, dest, arg_num)
    } else {
        return zend_parse_arg_long_slow(arg, dest, arg_num)
    }
    return true;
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
unsafe extern "C" fn zend_parse_arg_array(
    mut arg: *mut zval,
    mut dest: *mut *mut zval,
    mut check_null: bool,
    mut or_object: bool,
) -> bool {
    if (zval_get_type(arg) as ::core::ffi::c_int == 7 as ::core::ffi::c_int)
        || php_zend_type_core::value_is_nonzero(or_object as ::core::ffi::c_int)
            && (zval_get_type(arg) as ::core::ffi::c_int == 8 as ::core::ffi::c_int)
    {
        *dest = arg;
    } else if php_zend_type_core::value_is_nonzero(check_null as ::core::ffi::c_int)
        && (php_zend_type_core::value_is_one(zval_get_type(arg) as ::core::ffi::c_int))
    {
        *dest = ::core::ptr::null_mut::<zval>();
    } else {
        return false
    }
    return true;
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
    {
        *dest = (*arg).value.arr as *mut HashTable;
    } else if php_zend_type_core::value_is_nonzero(or_object as ::core::ffi::c_int)
        && (zval_get_type(arg) as ::core::ffi::c_int == 8 as ::core::ffi::c_int)
    {
        let mut zobj: *mut zend_object = (*arg).value.obj as *mut zend_object;
        if php_zend_type_core::value_is_nonzero(separate as ::core::ffi::c_int) && php_zend_type_core::ptr_is_present((*zobj).properties.is_null())
            && (zend_gc_refcount(&raw mut (*(*zobj).properties).gc) > 1 as uint32_t)
        {
            if (zval_gc_flags((*(*zobj).properties).gc.u.type_info)
                & ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t
                == 0)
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
    {
        *dest = ::core::ptr::null_mut::<HashTable>();
    } else {
        return false
    }
    return true;
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_zval_deref(
    mut arg: *mut zval,
    mut dest: *mut *mut zval,
    mut check_null: bool,
) {
    *dest = if php_zend_type_core::value_is_nonzero(check_null as ::core::ffi::c_int)
        && (php_zend_type_core::value_is_one(zval_get_type(arg) as ::core::ffi::c_int))
    {
        ::core::ptr::null_mut::<zval>()
    } else {
        arg
    };
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_array_ht_or_str(
    mut arg: *mut zval,
    mut dest_ht: *mut *mut HashTable,
    mut dest_str: *mut *mut zend_string,
    mut allow_null: bool,
    mut arg_num: uint32_t,
) -> bool {
    if (zval_get_type(arg) as ::core::ffi::c_int == 6 as ::core::ffi::c_int)
    {
        *dest_ht = ::core::ptr::null_mut::<HashTable>();
        *dest_str = (*arg).value.str_0 as *mut zend_string;
    } else if (zval_get_type(arg) as ::core::ffi::c_int == 7 as ::core::ffi::c_int)
    {
        *dest_ht = (*arg).value.arr as *mut HashTable;
        *dest_str = ::core::ptr::null_mut::<zend_string>();
    } else if php_zend_type_core::value_is_nonzero(allow_null as ::core::ffi::c_int)
        && (php_zend_type_core::value_is_one(zval_get_type(arg) as ::core::ffi::c_int))
    {
        *dest_ht = ::core::ptr::null_mut::<HashTable>();
        *dest_str = ::core::ptr::null_mut::<zend_string>();
    } else {
        *dest_ht = ::core::ptr::null_mut::<HashTable>();
        return zend_parse_arg_str_slow(arg, dest_str, arg_num);
    }
    return true;
}
pub const ZEND_MM_ALIGNMENT_MASK: size_t = !ZEND_MM_ALIGNMENT.wrapping_sub(1 as size_t);
pub const ZSTR_MAX_OVERHEAD: size_t = (24 as size_t)
    .wrapping_add(1 as size_t)
    .wrapping_add(ZEND_MM_ALIGNMENT)
    .wrapping_sub(1 as size_t) & ZEND_MM_ALIGNMENT_MASK;
pub const ZSTR_MAX_LEN: size_t = (SIZE_MAX as size_t).wrapping_sub(ZSTR_MAX_OVERHEAD);
#[inline(always)]
unsafe extern "C" fn zend_string_addref(mut s: *mut zend_string) -> uint32_t {
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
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
    } else if false {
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
    if (if false { fallible as ::core::ffi::c_int } else { 1 as ::core::ffi::c_int })
        != 0 && php_zend_type_core::ptr_is_absent(ret.is_null())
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
unsafe extern "C" fn zend_string_copy(mut s: *mut zend_string) -> *mut zend_string {
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        zend_gc_addref(&raw mut (*s).gc);
    }
    return s;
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
#[inline(always)]
unsafe extern "C" fn zend_hash_num_elements(mut ht: *const HashTable) -> uint32_t {
    return (*ht).nNumOfElements;
}
#[inline(always)]
unsafe extern "C" fn zend_hash_str_find_ptr(
    mut ht: *const HashTable,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
) -> *mut ::core::ffi::c_void {
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    zv = zend_hash_str_find(ht, str, len);
    if php_zend_type_core::ptr_is_present(zv.is_null()) { return (*zv).value.ptr } else { return NULL };
}
#[inline(always)]
unsafe extern "C" fn zend_hash_str_find_deref(
    mut ht: *const HashTable,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
) -> *mut zval {
    let mut zv: *mut zval = zend_hash_str_find(ht, str, len);
    if php_zend_type_core::ptr_is_present(zv.is_null()) {
        if (zval_get_type(zv) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
        {
            zv = &raw mut (*(*zv).value.ref_0).val;
        }
    }
    return zv;
}
#[inline(always)]
unsafe extern "C" fn zend_array_is_list(mut array: *const zend_array) -> bool {
    let mut expected_idx: zend_ulong = 0 as zend_ulong;
    let mut num_idx: zend_ulong = 0;
    let mut str_idx: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if zend_hash_num_elements(array as *const HashTable) == 0 as uint32_t {
        return true;
    }
    if php_zend_type_core::flags_any_set((*array).u.flags, HASH_FLAG_PACKED as uint32_t) {
        if (*array).nNumUsed == (*array).nNumOfElements {
            return true;
        }
        let mut __ht: *const HashTable = array as *const HashTable;
        let mut _idx: zend_ulong = 0 as zend_ulong;
        let mut _z: *mut zval = (*__ht)
            .c2rust_unnamed
            .arPacked
            .offset(0 as ::core::ffi::c_int as isize);
        let mut _end: *mut zval = (*__ht)
            .c2rust_unnamed
            .arPacked
            .offset((*__ht).nNumUsed as isize);
        while _z != _end {
            if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int)))
            {
                num_idx = _idx;
                let fresh0 = expected_idx;
                expected_idx = expected_idx.wrapping_add(1);
                if num_idx != fresh0 {
                    return false;
                }
            }
            _z = _z.offset(1);
            _idx = _idx.wrapping_add(1);
        }
    } else {
        let mut __ht_0: *const HashTable = array as *const HashTable;
        let mut _p: *mut Bucket = (*__ht_0)
            .c2rust_unnamed
            .arData
            .offset(0 as ::core::ffi::c_int as isize);
        let mut _end_0: *const Bucket = (*__ht_0)
            .c2rust_unnamed
            .arData
            .offset((*__ht_0).nNumUsed as isize);
        while _p != _end_0 as *mut Bucket {
            let mut _z_0: *mut zval = &raw mut (*_p).val;
            if false
                && zval_get_type(_z_0) as ::core::ffi::c_int == IS_INDIRECT
            {
                _z_0 = (*_z_0).value.zv;
            }
            if !((php_zend_type_core::value_is_zero(zval_get_type(_z_0) as ::core::ffi::c_int)))
            {
                num_idx = (*_p).h;
                str_idx = (*_p).key as *mut zend_string;
                if php_zend_type_core::ptr_is_present(str_idx.is_null())
                    || {
                        let fresh1 = expected_idx;
                        expected_idx = expected_idx.wrapping_add(1);
                        num_idx != fresh1
                    }
                {
                    return false;
                }
            }
            _p = _p.offset(1);
        }
    }
    return true;
}
#[inline(always)]
unsafe extern "C" fn instanceof_function(
    mut instance_ce: *const zend_class_entry,
    mut ce: *const zend_class_entry,
) -> bool {
    return instance_ce == ce
        || php_zend_type_core::value_is_nonzero(instanceof_function_slow(instance_ce, ce) as ::core::ffi::c_int);
}
#[inline(always)]
unsafe extern "C" fn zval_get_long(mut op: *const zval) -> zend_long {
    return if (zval_get_type(op) as ::core::ffi::c_int == 4 as ::core::ffi::c_int)
    {
        (*op).value.lval
    } else {
        zval_get_long_func(op, false_0 != 0)
    };
}
#[inline(always)]
unsafe extern "C" fn zval_get_string(mut op: *mut zval) -> *mut zend_string {
    return if (zval_get_type(op) as ::core::ffi::c_int == 6 as ::core::ffi::c_int)
    {
        zend_string_copy((*op).value.str_0 as *mut zend_string) as *mut zend_string
    } else {
        zval_get_string_func(op)
    };
}
#[inline(always)]
unsafe extern "C" fn zval_try_get_string(mut op: *mut zval) -> *mut zend_string {
    if (zval_get_type(op) as ::core::ffi::c_int == 6 as ::core::ffi::c_int)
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
unsafe extern "C" fn zend_object_release(mut obj: *mut zend_object) {
    if zend_gc_delref(&raw mut (*obj).gc) == 0 as uint32_t {
        zend_objects_store_del(obj);
    } else if ((*(obj as *mut zend_refcounted)).gc.u.type_info
        & (0xfffffc00 as uint32_t
            | (((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
                << 0 as ::core::ffi::c_int) as uint32_t) == 0 as uint32_t)
    {
        gc_possible_root(obj as *mut zend_refcounted);
    }
}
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
    let mut obj: *mut ::core::ffi::c_void = if false {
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
pub const ZEND_ATTRIBUTE_PERSISTENT: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_add_parameter_attribute(
    mut func: *mut zend_function,
    mut offset: uint32_t,
    mut name: *mut zend_string,
    mut argc: uint32_t,
) -> *mut zend_attribute {
    let mut flags: uint32_t = (if (*func).common.type_0 as ::core::ffi::c_int
        != ZEND_USER_FUNCTION
    {
        ZEND_ATTRIBUTE_PERSISTENT
    } else {
        0 as ::core::ffi::c_int
    }) as uint32_t;
    return zend_add_attribute(
        &raw mut (*func).common.attributes,
        name,
        argc,
        flags,
        offset.wrapping_add(1 as uint32_t),
        0 as uint32_t,
    );
}
pub const LBER_ERROR: ber_tag_t = -(1 as ::core::ffi::c_int) as ber_tag_t;
pub const LBER_USE_DER: ::core::ffi::c_int = 0x1 as ::core::ffi::c_int;
pub const LDAP_VERSION3: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const LDAP_API_VERSION: ::core::ffi::c_int = 3001 as ::core::ffi::c_int;
pub const LDAP_VENDOR_NAME: [::core::ffi::c_char; 9] = unsafe {
    ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"OpenLDAP\0")
};
pub const LDAP_PORT: ::core::ffi::c_int = 389 as ::core::ffi::c_int;
pub const LDAP_OPT_DEREF: ::core::ffi::c_int = 0x2 as ::core::ffi::c_int;
pub const LDAP_OPT_SIZELIMIT: ::core::ffi::c_int = 0x3 as ::core::ffi::c_int;
pub const LDAP_OPT_TIMELIMIT: ::core::ffi::c_int = 0x4 as ::core::ffi::c_int;
pub const LDAP_OPT_REFERRALS: zend_long = 8 as zend_long;
pub const LDAP_OPT_RESTART: zend_long = 9 as zend_long;
pub const LDAP_OPT_PROTOCOL_VERSION: ::core::ffi::c_int = 0x11 as ::core::ffi::c_int;
pub const LDAP_OPT_SERVER_CONTROLS: ::core::ffi::c_int = 0x12 as ::core::ffi::c_int;
pub const LDAP_OPT_CLIENT_CONTROLS: zend_long = 19 as zend_long;
pub const LDAP_OPT_HOST_NAME: zend_long = 48 as zend_long;
pub const LDAP_OPT_RESULT_CODE: ::core::ffi::c_int = 0x31 as ::core::ffi::c_int;
pub const LDAP_OPT_ERROR_NUMBER: ::core::ffi::c_int = LDAP_OPT_RESULT_CODE;
pub const LDAP_OPT_DIAGNOSTIC_MESSAGE: zend_long = 50 as zend_long;
pub const LDAP_OPT_ERROR_STRING: zend_long = LDAP_OPT_DIAGNOSTIC_MESSAGE;
pub const LDAP_OPT_MATCHED_DN: zend_long = 51 as zend_long;
pub const LDAP_OPT_DEBUG_LEVEL: zend_long = 20481 as zend_long;
pub const LDAP_OPT_TIMEOUT: ::core::ffi::c_int = 0x5002 as ::core::ffi::c_int;
pub const LDAP_OPT_NETWORK_TIMEOUT: ::core::ffi::c_int = 0x5005 as ::core::ffi::c_int;
pub const LDAP_OPT_X_TLS_CACERTFILE: ::core::ffi::c_int = 0x6002 as ::core::ffi::c_int;
pub const LDAP_OPT_X_TLS_CACERTDIR: ::core::ffi::c_int = 0x6003 as ::core::ffi::c_int;
pub const LDAP_OPT_X_TLS_CERTFILE: ::core::ffi::c_int = 0x6004 as ::core::ffi::c_int;
pub const LDAP_OPT_X_TLS_KEYFILE: ::core::ffi::c_int = 0x6005 as ::core::ffi::c_int;
pub const LDAP_OPT_X_TLS_REQUIRE_CERT: zend_long = 24582 as zend_long;
pub const LDAP_OPT_X_TLS_PROTOCOL_MIN: ::core::ffi::c_int = 0x6007 as ::core::ffi::c_int;
pub const LDAP_OPT_X_TLS_CIPHER_SUITE: ::core::ffi::c_int = 0x6008 as ::core::ffi::c_int;
pub const LDAP_OPT_X_TLS_RANDOM_FILE: ::core::ffi::c_int = 0x6009 as ::core::ffi::c_int;
pub const LDAP_OPT_X_TLS_CRLCHECK: zend_long = 24587 as zend_long;
pub const LDAP_OPT_X_TLS_DHFILE: ::core::ffi::c_int = 0x600e as ::core::ffi::c_int;
pub const LDAP_OPT_X_TLS_NEWCTX: ::core::ffi::c_int = 0x600f as ::core::ffi::c_int;
pub const LDAP_OPT_X_TLS_CRLFILE: ::core::ffi::c_int = 0x6010 as ::core::ffi::c_int;
pub const LDAP_OPT_X_TLS_PACKAGE: zend_long = 24593 as zend_long;
pub const LDAP_OPT_X_TLS_ECNAME: ::core::ffi::c_int = 0x6012 as ::core::ffi::c_int;
pub const LDAP_OPT_X_TLS_PROTOCOL_MAX: ::core::ffi::c_int = 0x601b as ::core::ffi::c_int;
pub const LDAP_OPT_X_SASL_MECH: ::core::ffi::c_int = 0x6100 as ::core::ffi::c_int;
pub const LDAP_OPT_X_SASL_REALM: ::core::ffi::c_int = 0x6101 as ::core::ffi::c_int;
pub const LDAP_OPT_X_SASL_AUTHCID: ::core::ffi::c_int = 0x6102 as ::core::ffi::c_int;
pub const LDAP_OPT_X_SASL_AUTHZID: ::core::ffi::c_int = 0x6103 as ::core::ffi::c_int;
pub const LDAP_OPT_X_SASL_SECPROPS: ::core::ffi::c_int = 0x6106 as ::core::ffi::c_int;
pub const LDAP_OPT_X_SASL_NOCANON: zend_long = 24843 as zend_long;
pub const LDAP_OPT_X_SASL_USERNAME: zend_long = 24844 as zend_long;
pub const LDAP_OPT_X_KEEPALIVE_IDLE: zend_long = 25344 as zend_long;
pub const LDAP_OPT_X_KEEPALIVE_PROBES: zend_long = 25345 as zend_long;
pub const LDAP_OPT_X_KEEPALIVE_INTERVAL: zend_long = 25346 as zend_long;
pub const LDAP_OPT_SUCCESS: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const LDAP_OPT_OFF: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const LDAP_CONTROL_PRE_READ: [::core::ffi::c_char; 15] = unsafe {
    ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"1.3.6.1.1.13.1\0")
};
pub const LDAP_CONTROL_POST_READ: [::core::ffi::c_char; 15] = unsafe {
    ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"1.3.6.1.1.13.2\0")
};
pub const LDAP_CONTROL_SORTRESPONSE: [::core::ffi::c_char; 23] = unsafe {
    ::core::mem::transmute::<
        [u8; 23],
        [::core::ffi::c_char; 23],
    >(*b"1.2.840.113556.1.4.474\0")
};
pub const LDAP_CONTROL_PAGEDRESULTS: [::core::ffi::c_char; 23] = unsafe {
    ::core::mem::transmute::<
        [u8; 23],
        [::core::ffi::c_char; 23],
    >(*b"1.2.840.113556.1.4.319\0")
};
pub const LDAP_CONTROL_PASSWORDPOLICYRESPONSE: [::core::ffi::c_char; 26] = unsafe {
    ::core::mem::transmute::<
        [u8; 26],
        [::core::ffi::c_char; 26],
    >(*b"1.3.6.1.4.1.42.2.27.8.5.1\0")
};
pub const LDAP_CONTROL_VLVRESPONSE: [::core::ffi::c_char; 25] = unsafe {
    ::core::mem::transmute::<
        [u8; 25],
        [::core::ffi::c_char; 25],
    >(*b"2.16.840.1.113730.3.4.10\0")
};
pub const LDAP_RES_ANY: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
pub const LDAP_SASL_SIMPLE: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
    ::core::ffi::c_char,
>();
pub const LDAP_SCOPE_BASE: ber_int_t = 0 as ::core::ffi::c_int;
pub const LDAP_SCOPE_ONELEVEL: ber_int_t = 0x1 as ::core::ffi::c_int;
pub const LDAP_SCOPE_SUBTREE: ber_int_t = 0x2 as ::core::ffi::c_int;
pub const LDAP_SUCCESS: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const LDAP_SIZELIMIT_EXCEEDED: ::core::ffi::c_int = 0x4 as ::core::ffi::c_int;
pub const LDAP_COMPARE_FALSE: ::core::ffi::c_int = 5;
pub const LDAP_COMPARE_TRUE: ::core::ffi::c_int = 6;
pub const LDAP_REFERRAL: ::core::ffi::c_int = 0xa as ::core::ffi::c_int;
pub const LDAP_ADMINLIMIT_EXCEEDED: ::core::ffi::c_int = 0xb as ::core::ffi::c_int;
pub const LDAP_OTHER: ::core::ffi::c_int = 0x50 as ::core::ffi::c_int;
pub const LDAP_MOD_ADD: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const LDAP_MOD_DELETE: ::core::ffi::c_int = 0x1 as ::core::ffi::c_int;
pub const LDAP_MOD_REPLACE: ::core::ffi::c_int = 0x2 as ::core::ffi::c_int;
pub const LDAP_MOD_BVALUES: ::core::ffi::c_int = 0x80 as ::core::ffi::c_int;
pub const LDAP_SASL_QUIET: ::core::ffi::c_uint = 2 as ::core::ffi::c_uint;
pub const PHP_LDAP_ESCAPE_FILTER: ::core::ffi::c_int = 0x1 as ::core::ffi::c_int;
pub const PHP_LDAP_ESCAPE_DN: ::core::ffi::c_int = 0x2 as ::core::ffi::c_int;
#[no_mangle]
pub static mut ldap_globals: zend_ldap_globals = _zend_ldap_globals {
    num_links: 0,
    max_links: 0,
    tls_newctx: false,
};
static mut ldap_result_ce: *mut zend_class_entry = ::core::ptr::null::<
    zend_class_entry,
>() as *mut zend_class_entry;
static mut ldap_link_ce: *mut zend_class_entry = ::core::ptr::null::<zend_class_entry>()
    as *mut zend_class_entry;
static mut ldap_result_entry_ce: *mut zend_class_entry = ::core::ptr::null::<
    zend_class_entry,
>() as *mut zend_class_entry;
static mut ldap_link_object_handlers: zend_object_handlers = _zend_object_handlers {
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
static mut ldap_result_object_handlers: zend_object_handlers = _zend_object_handlers {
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
static mut ldap_result_entry_object_handlers: zend_object_handlers = _zend_object_handlers {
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
#[inline]
unsafe extern "C" fn ldap_link_from_obj(
    mut obj: *mut zend_object,
) -> *mut ldap_linkdata {
    return (obj as *mut ::core::ffi::c_char)
        .offset(-(48 as ::core::ffi::c_ulong as isize)) as *mut ldap_linkdata;
}
unsafe extern "C" fn ldap_link_create_object(
    mut class_type: *mut zend_class_entry,
) -> *mut zend_object {
    let mut intern: *mut ldap_linkdata = zend_object_alloc(
        ::core::mem::size_of::<ldap_linkdata>() as size_t,
        class_type,
    ) as *mut ldap_linkdata;
    zend_object_std_init(&raw mut (*intern).std, class_type);
    object_properties_init(&raw mut (*intern).std, class_type);
    return &raw mut (*intern).std;
}
unsafe extern "C" fn ldap_link_get_constructor(
    mut object: *mut zend_object,
) -> *mut zend_function {
    zend_throw_error(
        ::core::ptr::null_mut::<zend_class_entry>(),
        b"Cannot directly construct LDAP\\Connection, use ldap_connect() instead\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    return ::core::ptr::null_mut::<zend_function>();
}
unsafe extern "C" fn ldap_link_free(mut ld: *mut ldap_linkdata) {
    ldap_destroy((*ld).link);
    (*ld).link = ::core::ptr::null_mut::<LDAP>();
    if php_zend_type_core::ptr_is_present((*ld).rebind_proc_fcc.function_handler.is_null()) {
        zend_fcc_dtor(&raw mut (*ld).rebind_proc_fcc);
    }
    ldap_globals.num_links -= 1;
}
unsafe extern "C" fn ldap_link_free_obj(mut obj: *mut zend_object) {
    let mut ld: *mut ldap_linkdata = ldap_link_from_obj(obj);
    if php_zend_type_core::ptr_is_present((*ld).link.is_null()) {
        ldap_link_free(ld);
    }
    zend_object_std_dtor(&raw mut (*ld).std);
}
#[inline]
unsafe extern "C" fn ldap_result_from_obj(
    mut obj: *mut zend_object,
) -> *mut ldap_resultdata {
    return (obj as *mut ::core::ffi::c_char)
        .offset(-(8 as ::core::ffi::c_ulong as isize)) as *mut ldap_resultdata;
}
unsafe extern "C" fn ldap_result_create_object(
    mut class_type: *mut zend_class_entry,
) -> *mut zend_object {
    let mut intern: *mut ldap_resultdata = zend_object_alloc(
        ::core::mem::size_of::<ldap_resultdata>() as size_t,
        class_type,
    ) as *mut ldap_resultdata;
    zend_object_std_init(&raw mut (*intern).std, class_type);
    object_properties_init(&raw mut (*intern).std, class_type);
    return &raw mut (*intern).std;
}
unsafe extern "C" fn ldap_result_get_constructor(
    mut object: *mut zend_object,
) -> *mut zend_function {
    zend_throw_error(
        ::core::ptr::null_mut::<zend_class_entry>(),
        b"Cannot directly construct LDAP\\Result, use the dedicated functions instead\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    return ::core::ptr::null_mut::<zend_function>();
}
unsafe extern "C" fn ldap_result_free(mut result: *mut ldap_resultdata) {
    ldap_msgfree((*result).result);
    (*result).result = ::core::ptr::null_mut::<LDAPMessage>();
}
unsafe extern "C" fn ldap_result_free_obj(mut obj: *mut zend_object) {
    let mut result: *mut ldap_resultdata = ldap_result_from_obj(obj);
    if php_zend_type_core::ptr_is_present((*result).result.is_null()) {
        ldap_result_free(result);
    }
    zend_object_std_dtor(&raw mut (*result).std);
}
#[inline]
unsafe extern "C" fn ldap_result_entry_from_obj(
    mut obj: *mut zend_object,
) -> *mut ldap_result_entry {
    return (obj as *mut ::core::ffi::c_char)
        .offset(-(32 as ::core::ffi::c_ulong as isize)) as *mut ldap_result_entry;
}
unsafe extern "C" fn ldap_result_entry_create_object(
    mut class_type: *mut zend_class_entry,
) -> *mut zend_object {
    let mut intern: *mut ldap_result_entry = zend_object_alloc(
        ::core::mem::size_of::<ldap_result_entry>() as size_t,
        class_type,
    ) as *mut ldap_result_entry;
    zend_object_std_init(&raw mut (*intern).std, class_type);
    object_properties_init(&raw mut (*intern).std, class_type);
    return &raw mut (*intern).std;
}
unsafe extern "C" fn ldap_result_entry_get_constructor(
    mut obj: *mut zend_object,
) -> *mut zend_function {
    zend_throw_error(
        ::core::ptr::null_mut::<zend_class_entry>(),
        b"Cannot directly construct LDAP\\ResultEntry, use the dedicated functions instead\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    return ::core::ptr::null_mut::<zend_function>();
}
unsafe extern "C" fn ldap_result_entry_free_obj(mut obj: *mut zend_object) {
    let mut entry: *mut ldap_result_entry = ldap_result_entry_from_obj(obj);
    if php_zend_type_core::ptr_is_present((*entry).ber.is_null()) {
        ber_free((*entry).ber, 0 as ::core::ffi::c_int);
        (*entry).ber = ::core::ptr::null_mut::<BerElement>();
    }
    zval_ptr_dtor(&raw mut (*entry).res);
    zend_object_std_dtor(&raw mut (*entry).std);
}
unsafe extern "C" fn php_ldap_is_numerically_indexed_array(
    mut arr: *const zend_array,
) -> bool {
    if zend_hash_num_elements(arr as *const HashTable) == 0 as uint32_t
        || php_zend_type_core::flags_any_set((*arr).u.flags, HASH_FLAG_PACKED as uint32_t)
    {
        return true_0 != 0;
    }
    let mut str_key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut __ht: *const HashTable = arr as *const HashTable;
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
        if false
            && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT
        {
            _z = (*_z).value.zv as *mut zval;
        }
        if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int)))
        {
            str_key = (*_p).key as *mut zend_string;
            if php_zend_type_core::ptr_is_present(str_key.is_null()) {
                return false_0 != 0;
            }
        }
        _p = _p.offset(1);
    }
    return true_0 != 0;
}
unsafe extern "C" fn php_ldap_try_get_ldap_value_from_zval(
    mut zv: *mut zval,
) -> *mut zend_string {
    match zval_get_type(zv) as ::core::ffi::c_int {
        IS_STRING | IS_LONG | IS_OBJECT => return zval_try_get_string(zv as *mut zval),
        IS_TRUE => {
            return zend_string_init(
                b"TRUE\0" as *const u8 as *const ::core::ffi::c_char,
                strlen(b"TRUE\0" as *const u8 as *const ::core::ffi::c_char),
                false,
            ) as *mut zend_string;
        }
        IS_FALSE => {
            return zend_string_init(
                b"FALSE\0" as *const u8 as *const ::core::ffi::c_char,
                strlen(b"FALSE\0" as *const u8 as *const ::core::ffi::c_char),
                false,
            ) as *mut zend_string;
        }
        _ => {
            zend_type_error(
                b"LDAP value must be of type string|int|bool, %s given\0" as *const u8
                    as *const ::core::ffi::c_char,
                zend_zval_value_name(zv),
            );
            return ::core::ptr::null_mut::<zend_string>();
        }
    };
}
unsafe extern "C" fn php_ldap_zend_string_release_from_char_pointer(
    mut ptr: *mut ::core::ffi::c_char,
) {
    zend_string_release(
        ptr.offset(-(24 as ::core::ffi::c_ulong as isize)) as *mut zend_string,
    );
}
unsafe extern "C" fn _php_ldap_control_to_array(
    mut ld: *mut LDAP,
    mut ctrl: *mut LDAPControl,
    mut array: *mut zval,
    mut request: bool,
) {
    let mut __arr: *mut zend_array = if false {
        if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array(0 as uint32_t) as *mut zend_array
    };
    let mut __z: *mut zval = array;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    add_assoc_string(
        array,
        b"oid\0" as *const u8 as *const ::core::ffi::c_char,
        (*ctrl).ldctl_oid,
    );
    if request {
        add_assoc_bool(
            array,
            b"iscritical\0" as *const u8 as *const ::core::ffi::c_char,
            php_zend_type_core::value_is_nonzero((*ctrl).ldctl_iscritical as ::core::ffi::c_int),
        );
    }
    if strcmp((*ctrl).ldctl_oid, LDAP_CONTROL_PASSWORDPOLICYRESPONSE.as_ptr())
        == 0 as ::core::ffi::c_int
    {
        let mut expire: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        let mut grace: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        let mut rc: ::core::ffi::c_int = 0;
        let mut pperr: LDAPPasswordPolicyError = PP_passwordExpired;
        rc = ldap_parse_passwordpolicy_control(
            ld,
            ctrl,
            &raw mut expire,
            &raw mut grace,
            &raw mut pperr,
        );
        if rc == LDAP_SUCCESS {
            let mut value: zval = _zval_struct {
                value: _zend_value { lval: 0 },
                u1: C2RustUnnamed_0 { type_info: 0 },
                u2: C2RustUnnamed { next: 0 },
            };
            let mut __arr_0: *mut zend_array = if false {
                if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                    _zend_new_array_0() as *mut zend_array
                } else {
                    _zend_new_array(0 as uint32_t) as *mut zend_array
                }
            } else {
                _zend_new_array(0 as uint32_t) as *mut zend_array
            };
            let mut __z_0: *mut zval = &raw mut value;
            (*__z_0).value.arr = __arr_0 as *mut zend_array;
            (*__z_0).u1.type_info = IS_ARRAY_EX as uint32_t;
            add_assoc_long(
                &raw mut value,
                b"expire\0" as *const u8 as *const ::core::ffi::c_char,
                expire as zend_long,
            );
            add_assoc_long(
                &raw mut value,
                b"grace\0" as *const u8 as *const ::core::ffi::c_char,
                grace as zend_long,
            );
            if pperr as ::core::ffi::c_uint
                != PP_noError as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                add_assoc_long(
                    &raw mut value,
                    b"error\0" as *const u8 as *const ::core::ffi::c_char,
                    pperr as zend_long,
                );
            }
            add_assoc_zval(
                array,
                b"value\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut value,
            );
        } else {
            add_assoc_null(array, b"value\0" as *const u8 as *const ::core::ffi::c_char);
        }
    } else if strcmp((*ctrl).ldctl_oid, LDAP_CONTROL_PAGEDRESULTS.as_ptr())
        == 0 as ::core::ffi::c_int
    {
        let mut lestimated: ::core::ffi::c_int = 0;
        let mut rc_0: ::core::ffi::c_int = 0;
        let mut lcookie: berval = berval {
            bv_len: 0 as ber_len_t,
            bv_val: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        };
        if php_zend_type_core::value_is_nonzero((*ctrl).ldctl_value.bv_len) {
            rc_0 = ldap_parse_pageresponse_control(
                ld,
                ctrl,
                &raw mut lestimated,
                &raw mut lcookie,
            );
        } else {
            rc_0 = -(1 as ::core::ffi::c_int);
        }
        if rc_0 == LDAP_SUCCESS {
            let mut value_0: zval = _zval_struct {
                value: _zend_value { lval: 0 },
                u1: C2RustUnnamed_0 { type_info: 0 },
                u2: C2RustUnnamed { next: 0 },
            };
            let mut __arr_1: *mut zend_array = if false {
                if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                    _zend_new_array_0() as *mut zend_array
                } else {
                    _zend_new_array(0 as uint32_t) as *mut zend_array
                }
            } else {
                _zend_new_array(0 as uint32_t) as *mut zend_array
            };
            let mut __z_1: *mut zval = &raw mut value_0;
            (*__z_1).value.arr = __arr_1 as *mut zend_array;
            (*__z_1).u1.type_info = IS_ARRAY_EX as uint32_t;
            add_assoc_long(
                &raw mut value_0,
                b"size\0" as *const u8 as *const ::core::ffi::c_char,
                lestimated as zend_long,
            );
            add_assoc_stringl(
                &raw mut value_0,
                b"cookie\0" as *const u8 as *const ::core::ffi::c_char,
                lcookie.bv_val,
                lcookie.bv_len as size_t,
            );
            add_assoc_zval(
                array,
                b"value\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut value_0,
            );
        } else {
            add_assoc_null(array, b"value\0" as *const u8 as *const ::core::ffi::c_char);
        }
        if php_zend_type_core::ptr_is_present(lcookie.bv_val.is_null()) {
            ldap_memfree(lcookie.bv_val as *mut ::core::ffi::c_void);
        }
    } else if strcmp((*ctrl).ldctl_oid, LDAP_CONTROL_PRE_READ.as_ptr())
        == 0 as ::core::ffi::c_int
        || strcmp((*ctrl).ldctl_oid, LDAP_CONTROL_POST_READ.as_ptr())
            == 0 as ::core::ffi::c_int
    {
        let mut ber: *mut BerElement = ::core::ptr::null_mut::<BerElement>();
        let mut bv: berval = berval {
            bv_len: 0,
            bv_val: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        };
        ber = ber_init(&raw mut (*ctrl).ldctl_value);
        if php_zend_type_core::ptr_is_absent(ber.is_null()) {
            add_assoc_null(array, b"value\0" as *const u8 as *const ::core::ffi::c_char);
        } else if ber_scanf(
            ber,
            b"{m{\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut bv,
        ) == LBER_ERROR
        {
            add_assoc_null(array, b"value\0" as *const u8 as *const ::core::ffi::c_char);
        } else {
            let mut value_1: zval = _zval_struct {
                value: _zend_value { lval: 0 },
                u1: C2RustUnnamed_0 { type_info: 0 },
                u2: C2RustUnnamed { next: 0 },
            };
            let mut __arr_2: *mut zend_array = if false {
                if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                    _zend_new_array_0() as *mut zend_array
                } else {
                    _zend_new_array(0 as uint32_t) as *mut zend_array
                }
            } else {
                _zend_new_array(0 as uint32_t) as *mut zend_array
            };
            let mut __z_2: *mut zval = &raw mut value_1;
            (*__z_2).value.arr = __arr_2 as *mut zend_array;
            (*__z_2).u1.type_info = IS_ARRAY_EX as uint32_t;
            add_assoc_stringl(
                &raw mut value_1,
                b"dn\0" as *const u8 as *const ::core::ffi::c_char,
                bv.bv_val,
                bv.bv_len as size_t,
            );
            while ber_scanf(
                ber,
                b"{m\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut bv,
            ) != LBER_ERROR
            {
                let mut vals: BerVarray = ::core::ptr::null_mut::<BerValue>();
                let mut tmp: zval = _zval_struct {
                    value: _zend_value { lval: 0 },
                    u1: C2RustUnnamed_0 { type_info: 0 },
                    u2: C2RustUnnamed { next: 0 },
                };
                if ber_scanf(
                    ber,
                    b"[W]\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut vals,
                ) == LBER_ERROR || php_zend_type_core::ptr_is_absent(vals.is_null())
                {
                    break;
                }
                let mut __arr_3: *mut zend_array = if false {
                    if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                        _zend_new_array_0() as *mut zend_array
                    } else {
                        _zend_new_array(0 as uint32_t) as *mut zend_array
                    }
                } else {
                    _zend_new_array(0 as uint32_t) as *mut zend_array
                };
                let mut __z_3: *mut zval = &raw mut tmp;
                (*__z_3).value.arr = __arr_3 as *mut zend_array;
                (*__z_3).u1.type_info = IS_ARRAY_EX as uint32_t;
                let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
                while !(*vals.offset(i as isize)).bv_val.is_null() {
                    add_next_index_stringl(
                        &raw mut tmp,
                        (*vals.offset(i as isize)).bv_val,
                        (*vals.offset(i as isize)).bv_len as size_t,
                    );
                    i += 1;
                }
                add_assoc_zval(&raw mut value_1, bv.bv_val, &raw mut tmp);
                ber_bvarray_free(vals);
            }
            add_assoc_zval(
                array,
                b"value\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut value_1,
            );
        }
        if php_zend_type_core::ptr_is_present(ber.is_null()) {
            ber_free(ber, 1 as ::core::ffi::c_int);
        }
    } else if strcmp((*ctrl).ldctl_oid, LDAP_CONTROL_SORTRESPONSE.as_ptr())
        == 0 as ::core::ffi::c_int
    {
        let mut errcode: ::core::ffi::c_int = 0;
        let mut rc_1: ::core::ffi::c_int = 0;
        let mut attribute: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        if php_zend_type_core::value_is_nonzero((*ctrl).ldctl_value.bv_len) {
            rc_1 = ldap_parse_sortresponse_control(
                ld,
                ctrl,
                &raw mut errcode,
                &raw mut attribute,
            );
        } else {
            rc_1 = -(1 as ::core::ffi::c_int);
        }
        if rc_1 == LDAP_SUCCESS {
            let mut value_2: zval = _zval_struct {
                value: _zend_value { lval: 0 },
                u1: C2RustUnnamed_0 { type_info: 0 },
                u2: C2RustUnnamed { next: 0 },
            };
            let mut __arr_4: *mut zend_array = if false {
                if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                    _zend_new_array_0() as *mut zend_array
                } else {
                    _zend_new_array(0 as uint32_t) as *mut zend_array
                }
            } else {
                _zend_new_array(0 as uint32_t) as *mut zend_array
            };
            let mut __z_4: *mut zval = &raw mut value_2;
            (*__z_4).value.arr = __arr_4 as *mut zend_array;
            (*__z_4).u1.type_info = IS_ARRAY_EX as uint32_t;
            add_assoc_long(
                &raw mut value_2,
                b"errcode\0" as *const u8 as *const ::core::ffi::c_char,
                errcode as zend_long,
            );
            if php_zend_type_core::ptr_is_present(attribute.is_null()) {
                add_assoc_string(
                    &raw mut value_2,
                    b"attribute\0" as *const u8 as *const ::core::ffi::c_char,
                    attribute,
                );
                ldap_memfree(attribute as *mut ::core::ffi::c_void);
            }
            add_assoc_zval(
                array,
                b"value\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut value_2,
            );
        } else {
            add_assoc_null(array, b"value\0" as *const u8 as *const ::core::ffi::c_char);
        }
    } else if strcmp((*ctrl).ldctl_oid, LDAP_CONTROL_VLVRESPONSE.as_ptr())
        == 0 as ::core::ffi::c_int
    {
        let mut target: ::core::ffi::c_int = 0;
        let mut count: ::core::ffi::c_int = 0;
        let mut errcode_0: ::core::ffi::c_int = 0;
        let mut rc_2: ::core::ffi::c_int = 0;
        let mut context: *mut berval = ::core::ptr::null_mut::<berval>();
        if php_zend_type_core::value_is_nonzero((*ctrl).ldctl_value.bv_len) {
            rc_2 = ldap_parse_vlvresponse_control(
                ld,
                ctrl,
                &raw mut target,
                &raw mut count,
                &raw mut context,
                &raw mut errcode_0,
            );
        } else {
            rc_2 = -(1 as ::core::ffi::c_int);
        }
        if rc_2 == LDAP_SUCCESS {
            let mut value_3: zval = _zval_struct {
                value: _zend_value { lval: 0 },
                u1: C2RustUnnamed_0 { type_info: 0 },
                u2: C2RustUnnamed { next: 0 },
            };
            let mut __arr_5: *mut zend_array = if false {
                if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                    _zend_new_array_0() as *mut zend_array
                } else {
                    _zend_new_array(0 as uint32_t) as *mut zend_array
                }
            } else {
                _zend_new_array(0 as uint32_t) as *mut zend_array
            };
            let mut __z_5: *mut zval = &raw mut value_3;
            (*__z_5).value.arr = __arr_5 as *mut zend_array;
            (*__z_5).u1.type_info = IS_ARRAY_EX as uint32_t;
            add_assoc_long(
                &raw mut value_3,
                b"target\0" as *const u8 as *const ::core::ffi::c_char,
                target as zend_long,
            );
            add_assoc_long(
                &raw mut value_3,
                b"count\0" as *const u8 as *const ::core::ffi::c_char,
                count as zend_long,
            );
            add_assoc_long(
                &raw mut value_3,
                b"errcode\0" as *const u8 as *const ::core::ffi::c_char,
                errcode_0 as zend_long,
            );
            if php_zend_type_core::ptr_is_present(context.is_null()) {
                add_assoc_stringl(
                    &raw mut value_3,
                    b"context\0" as *const u8 as *const ::core::ffi::c_char,
                    (*context).bv_val,
                    (*context).bv_len as size_t,
                );
            }
            add_assoc_zval(
                array,
                b"value\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut value_3,
            );
            ber_bvfree(context);
        } else {
            add_assoc_null(array, b"value\0" as *const u8 as *const ::core::ffi::c_char);
        }
    } else if php_zend_type_core::value_is_nonzero((*ctrl).ldctl_value.bv_len) {
        add_assoc_stringl(
            array,
            b"value\0" as *const u8 as *const ::core::ffi::c_char,
            (*ctrl).ldctl_value.bv_val,
            (*ctrl).ldctl_value.bv_len as size_t,
        );
    } else {
        add_assoc_null(array, b"value\0" as *const u8 as *const ::core::ffi::c_char);
    };
}
unsafe extern "C" fn php_ldap_control_from_array(
    mut ld: *mut LDAP,
    mut ctrl: *mut *mut LDAPControl,
    mut control_ht: *const HashTable,
) -> ::core::ffi::c_int {
    let mut current_block: u64;
    let mut val: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut control_oid: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut ldap_attrs: *mut *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        *mut ::core::ffi::c_char,
    >();
    let mut sort_keys: *mut *mut LDAPSortKey = ::core::ptr::null_mut::<
        *mut LDAPSortKey,
    >();
    let mut tmpstring: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut tmpstrings1: *mut *mut zend_string = ::core::ptr::null_mut::<
        *mut zend_string,
    >();
    let mut tmpstrings2: *mut *mut zend_string = ::core::ptr::null_mut::<
        *mut zend_string,
    >();
    let mut num_tmpstrings1: size_t = 0 as size_t;
    let mut num_tmpstrings2: size_t = 0 as size_t;
    val = zend_hash_str_find(
        control_ht,
        b"oid\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) as *mut zval;
    if php_zend_type_core::ptr_is_absent(val.is_null()) {
        zend_value_error(
            b"%s(): Control must have an \"oid\" key\0" as *const u8
                as *const ::core::ffi::c_char,
            get_active_function_name(),
        );
        return -(1 as ::core::ffi::c_int);
    }
    control_oid = zval_get_string(val as *mut zval);
    if php_zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
        return -(1 as ::core::ffi::c_int);
    }
    let mut control_iscritical: bool = false_0 != 0;
    val = zend_hash_str_find(
        control_ht,
        b"iscritical\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) as *mut zval;
    if php_zend_type_core::ptr_is_present(val.is_null()) {
        control_iscritical = zend_is_true(val);
    }
    let mut ber: *mut BerElement = ::core::ptr::null_mut::<BerElement>();
    let mut control_value: berval = berval {
        bv_len: 0 as ber_len_t,
        bv_val: ::core::ptr::null_mut::<::core::ffi::c_char>(),
    };
    let mut control_value_alloc: bool = false_0 != 0;
    let mut rc: ::core::ffi::c_int = LDAP_SUCCESS;
    val = zend_hash_find(
        control_ht,
        *zend_known_strings.offset(ZEND_STR_VALUE as ::core::ffi::c_int as isize),
    ) as *mut zval;
    if php_zend_type_core::ptr_is_present(val.is_null()) {
        if zval_get_type(val) as ::core::ffi::c_int != IS_ARRAY {
            tmpstring = zval_get_string(val as *mut zval);
            if php_zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
                rc = -(1 as ::core::ffi::c_int);
                current_block = 11108253384268600595;
            } else {
                control_value.bv_val = &raw mut (*tmpstring).val
                    as *mut ::core::ffi::c_char;
                control_value.bv_len = (*tmpstring).len as ber_len_t;
                current_block = 10091327613172628239;
            }
        } else if zend_string_equals_cstr(
            control_oid,
            b"1.2.840.113556.1.4.319\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) {
            let mut tmp: *mut zval = ::core::ptr::null_mut::<zval>();
            let mut pagesize: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
            let mut cookie: berval = berval {
                bv_len: 0 as ber_len_t,
                bv_val: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            };
            tmp = zend_hash_str_find(
                (*val).value.arr,
                b"size\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) as *mut zval;
            if php_zend_type_core::ptr_is_present(tmp.is_null()) {
                pagesize = zval_get_long(tmp) as ::core::ffi::c_int;
            }
            tmp = zend_hash_str_find(
                (*val).value.arr,
                b"cookie\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) as *mut zval;
            if php_zend_type_core::ptr_is_present(tmp.is_null()) {
                tmpstring = zval_get_string(tmp as *mut zval);
                if php_zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
                    rc = -(1 as ::core::ffi::c_int);
                    current_block = 11108253384268600595;
                } else {
                    cookie.bv_val = &raw mut (*tmpstring).val
                        as *mut ::core::ffi::c_char;
                    cookie.bv_len = (*tmpstring).len as ber_len_t;
                    current_block = 15125582407903384992;
                }
            } else {
                current_block = 15125582407903384992;
            }
            match current_block {
                11108253384268600595 => {}
                _ => {
                    control_value_alloc = true;
                    rc = ldap_create_page_control_value(
                        ld,
                        pagesize as ber_int_t,
                        &raw mut cookie,
                        &raw mut control_value,
                    );
                    if rc != LDAP_SUCCESS {
                        php_error_docref(
                            ::core::ptr::null::<::core::ffi::c_char>(),
                            E_WARNING,
                            b"Failed to create paged result control value: %s (%d)\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            ldap_err2string(rc),
                            rc,
                        );
                    }
                    current_block = 10091327613172628239;
                }
            }
        } else if zend_string_equals_cstr(
            control_oid,
            b"1.3.6.1.1.12\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) {
            let mut tmp_0: *mut zval = ::core::ptr::null_mut::<zval>();
            tmp_0 = zend_hash_str_find(
                (*val).value.arr,
                b"filter\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) as *mut zval;
            if php_zend_type_core::ptr_is_absent(tmp_0.is_null()) {
                rc = -(1 as ::core::ffi::c_int);
                zend_value_error(
                    b"%s(): Control must have a \"filter\" key\0" as *const u8
                        as *const ::core::ffi::c_char,
                    get_active_function_name(),
                );
                current_block = 10091327613172628239;
            } else {
                let mut assert: *mut zend_string = zval_get_string(tmp_0 as *mut zval);
                if php_zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
                    rc = -(1 as ::core::ffi::c_int);
                    current_block = 11108253384268600595;
                } else {
                    let mut success: ::core::ffi::c_int = LDAP_SUCCESS;
                    ldap_set_option(
                        ld,
                        LDAP_OPT_RESULT_CODE,
                        &raw mut success as *const ::core::ffi::c_void,
                    );
                    control_value_alloc = true;
                    rc = ldap_create_assertion_control_value(
                        ld,
                        &raw mut (*assert).val as *mut ::core::ffi::c_char,
                        &raw mut control_value,
                    );
                    if rc != LDAP_SUCCESS {
                        php_error_docref(
                            ::core::ptr::null::<::core::ffi::c_char>(),
                            E_WARNING,
                            b"Failed to create assert control value: %s (%d)\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            ldap_err2string(rc),
                            rc,
                        );
                    }
                    zend_string_release(assert as *mut zend_string);
                    current_block = 10091327613172628239;
                }
            }
        } else if zend_string_equals_cstr(
            control_oid,
            b"1.2.826.0.1.3344810.2.3\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) {
            let mut tmp_1: *mut zval = ::core::ptr::null_mut::<zval>();
            tmp_1 = zend_hash_str_find(
                (*val).value.arr,
                b"filter\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) as *mut zval;
            if php_zend_type_core::ptr_is_absent(tmp_1.is_null()) {
                rc = -(1 as ::core::ffi::c_int);
                zend_value_error(
                    b"%s(): Control must have a \"filter\" key\0" as *const u8
                        as *const ::core::ffi::c_char,
                    get_active_function_name(),
                );
                current_block = 10091327613172628239;
            } else {
                ber = ber_alloc_t(LBER_USE_DER);
                if php_zend_type_core::ptr_is_absent(ber.is_null()) {
                    rc = -(1 as ::core::ffi::c_int);
                    php_error_docref(
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        E_WARNING,
                        b"Failed to allocate control value\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    current_block = 10091327613172628239;
                } else {
                    tmpstring = zval_get_string(tmp_1 as *mut zval);
                    if php_zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
                        rc = -(1 as ::core::ffi::c_int);
                        current_block = 11108253384268600595;
                    } else {
                        if ldap_put_vrFilter(
                            ber,
                            &raw mut (*tmpstring).val as *mut ::core::ffi::c_char,
                        ) == -(1 as ::core::ffi::c_int)
                        {
                            rc = -(1 as ::core::ffi::c_int);
                            php_error_docref(
                                ::core::ptr::null::<::core::ffi::c_char>(),
                                E_WARNING,
                                b"Failed to create control value: Bad ValuesReturnFilter: %s\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                &raw mut (*tmpstring).val as *mut ::core::ffi::c_char,
                            );
                        } else if ber_flatten2(
                            ber,
                            &raw mut control_value,
                            control_value_alloc as ::core::ffi::c_int,
                        ) == -(1 as ::core::ffi::c_int)
                        {
                            rc = -(1 as ::core::ffi::c_int);
                        }
                        current_block = 10091327613172628239;
                    }
                }
            }
        } else if zend_string_equals_cstr(
            control_oid,
            b"1.3.6.1.1.13.1\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int != 0
            || zend_string_equals_cstr(
                control_oid,
                b"1.3.6.1.1.13.2\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) as ::core::ffi::c_int != 0
        {
            let mut tmp_2: *mut zval = ::core::ptr::null_mut::<zval>();
            tmp_2 = zend_hash_str_find(
                (*val).value.arr,
                b"attrs\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) as *mut zval;
            if php_zend_type_core::ptr_is_absent(tmp_2.is_null()) {
                rc = -(1 as ::core::ffi::c_int);
                zend_value_error(
                    b"%s(): Control must have an \"attrs\" key\0" as *const u8
                        as *const ::core::ffi::c_char,
                    get_active_function_name(),
                );
                current_block = 10091327613172628239;
            } else {
                ber = ber_alloc_t(LBER_USE_DER);
                if php_zend_type_core::ptr_is_absent(ber.is_null()) {
                    rc = -(1 as ::core::ffi::c_int);
                    php_error_docref(
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        E_WARNING,
                        b"Failed to allocate control value\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    current_block = 10091327613172628239;
                } else {
                    let mut attr: *mut zval = ::core::ptr::null_mut::<zval>();
                    let mut num_attribs: uint32_t = zend_hash_num_elements(
                        (*tmp_2).value.arr,
                    );
                    ldap_attrs = _safe_emalloc(
                        num_attribs.wrapping_add(1 as uint32_t) as size_t,
                        ::core::mem::size_of::<*mut ::core::ffi::c_char>() as size_t,
                        0 as size_t,
                    ) as *mut *mut ::core::ffi::c_char;
                    tmpstrings1 = _safe_emalloc(
                        num_attribs as size_t,
                        ::core::mem::size_of::<*mut zend_string>() as size_t,
                        0 as size_t,
                    ) as *mut *mut zend_string;
                    num_tmpstrings1 = 0 as size_t;
                    let mut i: uint32_t = 0 as uint32_t;
                    loop {
                        if !(i < num_attribs) {
                            current_block = 17485376261910781866;
                            break;
                        }
                        attr = zend_hash_index_find((*tmp_2).value.arr, i as zend_ulong)
                            as *mut zval;
                        if php_zend_type_core::ptr_is_absent(attr.is_null()) {
                            rc = -(1 as ::core::ffi::c_int);
                            php_error_docref(
                                ::core::ptr::null::<::core::ffi::c_char>(),
                                E_WARNING,
                                b"Failed to encode attribute list\0" as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            current_block = 11108253384268600595;
                            break;
                        } else {
                            let ref mut fresh2 = *tmpstrings1
                                .offset(num_tmpstrings1 as isize);
                            *fresh2 = zval_get_string(attr as *mut zval);
                            if php_zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
                                rc = -(1 as ::core::ffi::c_int);
                                current_block = 11108253384268600595;
                                break;
                            } else {
                                let ref mut fresh3 = *ldap_attrs.offset(i as isize);
                                *fresh3 = &raw mut (**tmpstrings1
                                    .offset(num_tmpstrings1 as isize))
                                    .val as *mut ::core::ffi::c_char;
                                num_tmpstrings1 = num_tmpstrings1.wrapping_add(1);
                                i = i.wrapping_add(1);
                            }
                        }
                    }
                    match current_block {
                        11108253384268600595 => {}
                        _ => {
                            let ref mut fresh4 = *ldap_attrs
                                .offset(num_attribs as isize);
                            *fresh4 = ::core::ptr::null_mut::<::core::ffi::c_char>();
                            ber_init2(
                                ber,
                                ::core::ptr::null_mut::<berval>(),
                                LBER_USE_DER,
                            );
                            if ber_printf(
                                ber,
                                b"{v}\0" as *const u8 as *const ::core::ffi::c_char,
                                ldap_attrs,
                            ) == -(1 as ::core::ffi::c_int)
                            {
                                rc = -(1 as ::core::ffi::c_int);
                                php_error_docref(
                                    ::core::ptr::null::<::core::ffi::c_char>(),
                                    E_WARNING,
                                    b"Failed to encode attribute list\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                );
                            } else {
                                let mut err: ::core::ffi::c_int = 0;
                                err = ber_flatten2(
                                    ber,
                                    &raw mut control_value,
                                    control_value_alloc as ::core::ffi::c_int,
                                );
                                if err < 0 as ::core::ffi::c_int {
                                    rc = -(1 as ::core::ffi::c_int);
                                    php_error_docref(
                                        ::core::ptr::null::<::core::ffi::c_char>(),
                                        E_WARNING,
                                        b"Failed to encode control value (%d)\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        err,
                                    );
                                }
                            }
                            current_block = 10091327613172628239;
                        }
                    }
                }
            }
        } else if zend_string_equals_cstr(
            control_oid,
            b"1.2.840.113556.1.4.473\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) {
            let mut sortkey: *mut zval = ::core::ptr::null_mut::<zval>();
            let mut tmp_3: *mut zval = ::core::ptr::null_mut::<zval>();
            let mut num_keys: uint32_t = zend_hash_num_elements((*val).value.arr);
            sort_keys = _safe_emalloc(
                num_keys.wrapping_add(1 as uint32_t) as size_t,
                ::core::mem::size_of::<*mut LDAPSortKey>() as size_t,
                0 as size_t,
            ) as *mut *mut LDAPSortKey;
            memset(
                sort_keys as *mut ::core::ffi::c_void,
                0 as ::core::ffi::c_int,
                (num_keys.wrapping_add(1 as uint32_t) as size_t)
                    .wrapping_mul(::core::mem::size_of::<*mut LDAPSortKey>() as size_t),
            );
            tmpstrings1 = _safe_emalloc(
                num_keys as size_t,
                ::core::mem::size_of::<*mut zend_string>() as size_t,
                0 as size_t,
            ) as *mut *mut zend_string;
            tmpstrings2 = _safe_emalloc(
                num_keys as size_t,
                ::core::mem::size_of::<*mut zend_string>() as size_t,
                0 as size_t,
            ) as *mut *mut zend_string;
            num_tmpstrings1 = 0 as size_t;
            num_tmpstrings2 = 0 as size_t;
            let mut i_0: uint32_t = 0 as uint32_t;
            loop {
                if !(i_0 < num_keys) {
                    current_block = 17808209642927821499;
                    break;
                }
                sortkey = zend_hash_index_find((*val).value.arr, i_0 as zend_ulong)
                    as *mut zval;
                if php_zend_type_core::ptr_is_absent(sortkey.is_null()) {
                    rc = -(1 as ::core::ffi::c_int);
                    php_error_docref(
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        E_WARNING,
                        b"Failed to encode sort keys list\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    current_block = 11108253384268600595;
                    break;
                } else {
                    tmp_3 = zend_hash_str_find(
                        (*sortkey).value.arr,
                        b"attr\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    ) as *mut zval;
                    if php_zend_type_core::ptr_is_absent(tmp_3.is_null()) {
                        rc = -(1 as ::core::ffi::c_int);
                        zend_value_error(
                            b"%s(): Sort key list must have an \"attr\" key\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            get_active_function_name(),
                        );
                        current_block = 11108253384268600595;
                        break;
                    } else {
                        let ref mut fresh5 = *sort_keys.offset(i_0 as isize);
                        *fresh5 = (if false {
                            if ::core::mem::size_of::<LDAPSortKey>() as usize
                                <= 8 as usize
                            {
                                _emalloc_8()
                            } else if ::core::mem::size_of::<LDAPSortKey>() as usize
                                <= 16 as usize
                            {
                                _emalloc_16()
                            } else if ::core::mem::size_of::<LDAPSortKey>() as usize
                                <= 24 as usize
                            {
                                _emalloc_24()
                            } else if ::core::mem::size_of::<LDAPSortKey>() as usize
                                <= 32 as usize
                            {
                                _emalloc_32()
                            } else if ::core::mem::size_of::<LDAPSortKey>() as usize
                                <= 40 as usize
                            {
                                _emalloc_40()
                            } else if ::core::mem::size_of::<LDAPSortKey>() as usize
                                <= 48 as usize
                            {
                                _emalloc_48()
                            } else if ::core::mem::size_of::<LDAPSortKey>() as usize
                                <= 56 as usize
                            {
                                _emalloc_56()
                            } else if ::core::mem::size_of::<LDAPSortKey>() as usize
                                <= 64 as usize
                            {
                                _emalloc_64()
                            } else if ::core::mem::size_of::<LDAPSortKey>() as usize
                                <= 80 as usize
                            {
                                _emalloc_80()
                            } else if ::core::mem::size_of::<LDAPSortKey>() as usize
                                <= 96 as usize
                            {
                                _emalloc_96()
                            } else if ::core::mem::size_of::<LDAPSortKey>() as usize
                                <= 112 as usize
                            {
                                _emalloc_112()
                            } else if ::core::mem::size_of::<LDAPSortKey>() as usize
                                <= 128 as usize
                            {
                                _emalloc_128()
                            } else if ::core::mem::size_of::<LDAPSortKey>() as usize
                                <= 160 as usize
                            {
                                _emalloc_160()
                            } else if ::core::mem::size_of::<LDAPSortKey>() as usize
                                <= 192 as usize
                            {
                                _emalloc_192()
                            } else if ::core::mem::size_of::<LDAPSortKey>() as usize
                                <= 224 as usize
                            {
                                _emalloc_224()
                            } else if ::core::mem::size_of::<LDAPSortKey>() as usize
                                <= 256 as usize
                            {
                                _emalloc_256()
                            } else if ::core::mem::size_of::<LDAPSortKey>() as usize
                                <= 320 as usize
                            {
                                _emalloc_320()
                            } else if ::core::mem::size_of::<LDAPSortKey>() as usize
                                <= 384 as usize
                            {
                                _emalloc_384()
                            } else if ::core::mem::size_of::<LDAPSortKey>() as usize
                                <= 448 as usize
                            {
                                _emalloc_448()
                            } else if ::core::mem::size_of::<LDAPSortKey>() as usize
                                <= 512 as usize
                            {
                                _emalloc_512()
                            } else if ::core::mem::size_of::<LDAPSortKey>() as usize
                                <= 640 as usize
                            {
                                _emalloc_640()
                            } else if ::core::mem::size_of::<LDAPSortKey>() as usize
                                <= 768 as usize
                            {
                                _emalloc_768()
                            } else if ::core::mem::size_of::<LDAPSortKey>() as usize
                                <= 896 as usize
                            {
                                _emalloc_896()
                            } else if ::core::mem::size_of::<LDAPSortKey>() as usize
                                <= 1024 as usize
                            {
                                _emalloc_1024()
                            } else if ::core::mem::size_of::<LDAPSortKey>() as usize
                                <= 1280 as usize
                            {
                                _emalloc_1280()
                            } else if ::core::mem::size_of::<LDAPSortKey>() as usize
                                <= 1536 as usize
                            {
                                _emalloc_1536()
                            } else if ::core::mem::size_of::<LDAPSortKey>() as usize
                                <= 1792 as usize
                            {
                                _emalloc_1792()
                            } else if ::core::mem::size_of::<LDAPSortKey>() as usize
                                <= 2048 as usize
                            {
                                _emalloc_2048()
                            } else if ::core::mem::size_of::<LDAPSortKey>() as usize
                                <= 2560 as usize
                            {
                                _emalloc_2560()
                            } else if ::core::mem::size_of::<LDAPSortKey>() as usize
                                <= 3072 as usize
                            {
                                _emalloc_3072()
                            } else if ::core::mem::size_of::<LDAPSortKey>() as usize
                                <= ZEND_MM_MAX_LARGE_SIZE
                            {
                                _emalloc_large(
                                    ::core::mem::size_of::<LDAPSortKey>() as size_t,
                                )
                            } else {
                                _emalloc_huge(
                                    ::core::mem::size_of::<LDAPSortKey>() as size_t,
                                )
                            }
                        } else {
                            _emalloc(::core::mem::size_of::<LDAPSortKey>() as size_t)
                        }) as *mut LDAPSortKey;
                        let ref mut fresh6 = *tmpstrings1
                            .offset(num_tmpstrings1 as isize);
                        *fresh6 = zval_get_string(tmp_3 as *mut zval);
                        if php_zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
                            rc = -(1 as ::core::ffi::c_int);
                            current_block = 11108253384268600595;
                            break;
                        } else {
                            let ref mut fresh7 = (**sort_keys.offset(i_0 as isize))
                                .attributeType;
                            *fresh7 = &raw mut (**tmpstrings1
                                .offset(num_tmpstrings1 as isize))
                                .val as *mut ::core::ffi::c_char;
                            num_tmpstrings1 = num_tmpstrings1.wrapping_add(1);
                            tmp_3 = zend_hash_str_find(
                                (*sortkey).value.arr,
                                b"oid\0" as *const u8 as *const ::core::ffi::c_char,
                                (::core::mem::size_of::<[::core::ffi::c_char; 4]>()
                                    as size_t)
                                    .wrapping_sub(1 as size_t),
                            ) as *mut zval;
                            if php_zend_type_core::ptr_is_present(tmp_3.is_null()) {
                                let ref mut fresh8 = *tmpstrings2
                                    .offset(num_tmpstrings2 as isize);
                                *fresh8 = zval_get_string(tmp_3 as *mut zval);
                                if php_zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
                                    rc = -(1 as ::core::ffi::c_int);
                                    current_block = 11108253384268600595;
                                    break;
                                } else {
                                    let ref mut fresh9 = (**sort_keys.offset(i_0 as isize))
                                        .orderingRule;
                                    *fresh9 = &raw mut (**tmpstrings2
                                        .offset(num_tmpstrings2 as isize))
                                        .val as *mut ::core::ffi::c_char;
                                    num_tmpstrings2 = num_tmpstrings2.wrapping_add(1);
                                }
                            } else {
                                let ref mut fresh10 = (**sort_keys.offset(i_0 as isize))
                                    .orderingRule;
                                *fresh10 = ::core::ptr::null_mut::<::core::ffi::c_char>();
                            }
                            tmp_3 = zend_hash_str_find(
                                (*sortkey).value.arr,
                                b"reverse\0" as *const u8 as *const ::core::ffi::c_char,
                                (::core::mem::size_of::<[::core::ffi::c_char; 8]>()
                                    as size_t)
                                    .wrapping_sub(1 as size_t),
                            ) as *mut zval;
                            if php_zend_type_core::ptr_is_present(tmp_3.is_null()) {
                                (**sort_keys.offset(i_0 as isize)).reverseOrder = zend_is_true(
                                    tmp_3,
                                ) as ::core::ffi::c_int;
                            } else {
                                (**sort_keys.offset(i_0 as isize)).reverseOrder = 0
                                    as ::core::ffi::c_int;
                            }
                            i_0 = i_0.wrapping_add(1);
                        }
                    }
                }
            }
            match current_block {
                11108253384268600595 => {}
                _ => {
                    let ref mut fresh11 = *sort_keys.offset(num_keys as isize);
                    *fresh11 = ::core::ptr::null_mut::<LDAPSortKey>();
                    control_value_alloc = true;
                    rc = ldap_create_sort_control_value(
                        ld,
                        sort_keys,
                        &raw mut control_value,
                    );
                    if rc != LDAP_SUCCESS {
                        php_error_docref(
                            ::core::ptr::null::<::core::ffi::c_char>(),
                            E_WARNING,
                            b"Failed to create sort control value: %s (%d)\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            ldap_err2string(rc),
                            rc,
                        );
                    }
                    current_block = 10091327613172628239;
                }
            }
        } else if zend_string_equals_cstr(
            control_oid,
            b"2.16.840.1.113730.3.4.9\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) {
            let mut tmp_4: *mut zval = ::core::ptr::null_mut::<zval>();
            let mut vlvInfo: LDAPVLVInfo = ldapvlvinfo {
                ldvlv_version: 0,
                ldvlv_before_count: 0,
                ldvlv_after_count: 0,
                ldvlv_offset: 0,
                ldvlv_count: 0,
                ldvlv_attrvalue: ::core::ptr::null_mut::<berval>(),
                ldvlv_context: ::core::ptr::null_mut::<berval>(),
                ldvlv_extradata: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            };
            let mut attrValue: berval = berval {
                bv_len: 0,
                bv_val: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            };
            let mut context: berval = berval {
                bv_len: 0,
                bv_val: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            };
            tmp_4 = zend_hash_str_find(
                (*val).value.arr,
                b"before\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) as *mut zval;
            if php_zend_type_core::ptr_is_present(tmp_4.is_null()) {
                vlvInfo.ldvlv_before_count = zval_get_long(tmp_4) as ber_int_t;
                tmp_4 = zend_hash_str_find(
                    (*val).value.arr,
                    b"after\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                        .wrapping_sub(1 as size_t),
                ) as *mut zval;
                if php_zend_type_core::ptr_is_present(tmp_4.is_null()) {
                    vlvInfo.ldvlv_after_count = zval_get_long(tmp_4) as ber_int_t;
                    tmp_4 = zend_hash_str_find(
                        (*val).value.arr,
                        b"attrvalue\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    ) as *mut zval;
                    if php_zend_type_core::ptr_is_present(tmp_4.is_null()) {
                        tmpstring = zval_get_string(tmp_4 as *mut zval);
                        if php_zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
                            rc = -(1 as ::core::ffi::c_int);
                            current_block = 11108253384268600595;
                        } else {
                            attrValue.bv_val = &raw mut (*tmpstring).val
                                as *mut ::core::ffi::c_char;
                            attrValue.bv_len = (*tmpstring).len as ber_len_t;
                            vlvInfo.ldvlv_attrvalue = &raw mut attrValue;
                            current_block = 4299703460566765016;
                        }
                    } else {
                        tmp_4 = zend_hash_str_find(
                            (*val).value.arr,
                            b"offset\0" as *const u8 as *const ::core::ffi::c_char,
                            (::core::mem::size_of::<[::core::ffi::c_char; 7]>()
                                as size_t)
                                .wrapping_sub(1 as size_t),
                        ) as *mut zval;
                        if php_zend_type_core::ptr_is_present(tmp_4.is_null()) {
                            vlvInfo.ldvlv_attrvalue = ::core::ptr::null_mut::<berval>();
                            vlvInfo.ldvlv_offset = zval_get_long(tmp_4) as ber_int_t;
                            tmp_4 = zend_hash_find(
                                (*val).value.arr,
                                *zend_known_strings
                                    .offset(ZEND_STR_COUNT as ::core::ffi::c_int as isize),
                            ) as *mut zval;
                            if php_zend_type_core::ptr_is_present(tmp_4.is_null()) {
                                vlvInfo.ldvlv_count = zval_get_long(tmp_4) as ber_int_t;
                                current_block = 4299703460566765016;
                            } else {
                                rc = -(1 as ::core::ffi::c_int);
                                zend_value_error(
                                    b"%s(): Array value for VLV control must have a \"count\" key\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    get_active_function_name(),
                                );
                                current_block = 11108253384268600595;
                            }
                        } else {
                            rc = -(1 as ::core::ffi::c_int);
                            zend_value_error(
                                b"%s(): Array value for VLV control must have either an \"attrvalue\" or an \"offset\" key\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                get_active_function_name(),
                            );
                            current_block = 11108253384268600595;
                        }
                    }
                    match current_block {
                        11108253384268600595 => {}
                        _ => {
                            let mut context_str: *mut zend_string = ::core::ptr::null_mut::<
                                zend_string,
                            >();
                            tmp_4 = zend_hash_str_find(
                                (*val).value.arr,
                                b"context\0" as *const u8 as *const ::core::ffi::c_char,
                                (::core::mem::size_of::<[::core::ffi::c_char; 8]>()
                                    as size_t)
                                    .wrapping_sub(1 as size_t),
                            ) as *mut zval;
                            if php_zend_type_core::ptr_is_present(tmp_4.is_null()) {
                                context_str = zval_get_string(tmp_4 as *mut zval);
                                if php_zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
                                    rc = -(1 as ::core::ffi::c_int);
                                    current_block = 11108253384268600595;
                                } else {
                                    context.bv_val = &raw mut (*context_str).val
                                        as *mut ::core::ffi::c_char;
                                    context.bv_len = (*context_str).len as ber_len_t;
                                    vlvInfo.ldvlv_context = &raw mut context;
                                    current_block = 9270770154621591809;
                                }
                            } else {
                                vlvInfo.ldvlv_context = ::core::ptr::null_mut::<berval>();
                                current_block = 9270770154621591809;
                            }
                            match current_block {
                                11108253384268600595 => {}
                                _ => {
                                    control_value_alloc = true;
                                    rc = ldap_create_vlv_control_value(
                                        ld,
                                        &raw mut vlvInfo,
                                        &raw mut control_value,
                                    );
                                    if rc != LDAP_SUCCESS {
                                        php_error_docref(
                                            ::core::ptr::null::<::core::ffi::c_char>(),
                                            E_WARNING,
                                            b"Failed to create VLV control value: %s (%d)\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                            ldap_err2string(rc),
                                            rc,
                                        );
                                    }
                                    if php_zend_type_core::ptr_is_present(context_str.is_null()) {
                                        zend_string_release_ex(
                                            context_str as *mut zend_string,
                                            false_0 != 0,
                                        );
                                    }
                                    current_block = 10091327613172628239;
                                }
                            }
                        }
                    }
                } else {
                    rc = -(1 as ::core::ffi::c_int);
                    zend_value_error(
                        b"%s(): Array value for VLV control must have an \"after\" key\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        get_active_function_name(),
                    );
                    current_block = 11108253384268600595;
                }
            } else {
                rc = -(1 as ::core::ffi::c_int);
                zend_value_error(
                    b"%s(): Array value for VLV control must have a \"before\" key\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    get_active_function_name(),
                );
                current_block = 11108253384268600595;
            }
        } else {
            zend_type_error(
                b"%s(): Control OID %s cannot be of type array\0" as *const u8
                    as *const ::core::ffi::c_char,
                get_active_function_name(),
                &raw mut (*control_oid).val as *mut ::core::ffi::c_char,
            );
            rc = -(1 as ::core::ffi::c_int);
            current_block = 10091327613172628239;
        }
    } else {
        current_block = 10091327613172628239;
    }
    match current_block {
        10091327613172628239 => {
            if rc == LDAP_SUCCESS {
                rc = ldap_control_create(
                    &raw mut (*control_oid).val as *mut ::core::ffi::c_char,
                    control_iscritical as ::core::ffi::c_int,
                    &raw mut control_value,
                    1 as ::core::ffi::c_int,
                    ctrl,
                );
            }
        }
        _ => {}
    }
    zend_string_release(control_oid as *mut zend_string);
    if php_zend_type_core::ptr_is_present(tmpstring.is_null()) {
        zend_string_release(tmpstring as *mut zend_string);
    }
    if php_zend_type_core::ptr_is_present(tmpstrings1.is_null()) {
        let mut i_1: size_t = 0 as size_t;
        while i_1 < num_tmpstrings1 {
            zend_string_release(*tmpstrings1.offset(i_1 as isize) as *mut zend_string);
            i_1 = i_1.wrapping_add(1);
        }
        _efree(tmpstrings1 as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present(tmpstrings2.is_null()) {
        let mut i_2: size_t = 0 as size_t;
        while i_2 < num_tmpstrings2 {
            zend_string_release(*tmpstrings2.offset(i_2 as isize) as *mut zend_string);
            i_2 = i_2.wrapping_add(1);
        }
        _efree(tmpstrings2 as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present(control_value.bv_val.is_null())
        && php_zend_type_core::value_is_nonzero(control_value_alloc as ::core::ffi::c_int)
    {
        ber_memfree(control_value.bv_val as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present(ber.is_null()) {
        ber_free(ber, 1 as ::core::ffi::c_int);
    }
    if php_zend_type_core::ptr_is_present(ldap_attrs.is_null()) {
        _efree(ldap_attrs as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present(sort_keys.is_null()) {
        let mut sortp: *mut *mut LDAPSortKey = sort_keys;
        while php_zend_type_core::ptr_is_present((*sortp).is_null()) {
            _efree(*sortp as *mut ::core::ffi::c_void);
            sortp = sortp.offset(1);
        }
        _efree(sort_keys as *mut ::core::ffi::c_void);
        sort_keys = ::core::ptr::null_mut::<*mut LDAPSortKey>();
    }
    if rc == LDAP_SUCCESS {
        return LDAP_SUCCESS;
    }
    *ctrl = ::core::ptr::null_mut::<LDAPControl>();
    return -(1 as ::core::ffi::c_int);
}
unsafe extern "C" fn _php_ldap_controls_to_array(
    mut ld: *mut LDAP,
    mut ctrls: *mut *mut LDAPControl,
    mut array: *mut zval,
    mut request: bool,
) {
    let mut tmp1: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut ctrlp: *mut *mut LDAPControl = ::core::ptr::null_mut::<*mut LDAPControl>();
    array = zend_try_array_init(array);
    if php_zend_type_core::ptr_is_absent(array.is_null()) {
        return;
    }
    if php_zend_type_core::ptr_is_absent(ctrls.is_null()) {
        return;
    }
    ctrlp = ctrls;
    while php_zend_type_core::ptr_is_present((*ctrlp).is_null()) {
        _php_ldap_control_to_array(ld, *ctrlp, &raw mut tmp1, request);
        add_assoc_zval(array, (**ctrlp).ldctl_oid, &raw mut tmp1);
        ctrlp = ctrlp.offset(1);
    }
    ldap_controls_free(ctrls);
}
unsafe extern "C" fn php_ldap_controls_from_array(
    mut ld: *mut LDAP,
    mut controls: *const HashTable,
    mut arg_num: uint32_t,
) -> *mut *mut LDAPControl {
    let mut ctrlp: *mut *mut LDAPControl = ::core::ptr::null_mut::<*mut LDAPControl>();
    let mut ctrls: *mut *mut LDAPControl = ::core::ptr::null_mut::<*mut LDAPControl>();
    let mut ctrlarray: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut has_error: bool = false_0 != 0;
    let mut num_controls: uint32_t = zend_hash_num_elements(controls);
    ctrls = _safe_emalloc(
        (1 as uint32_t).wrapping_add(num_controls) as size_t,
        ::core::mem::size_of::<*mut LDAPControl>() as size_t,
        0 as size_t,
    ) as *mut *mut LDAPControl;
    *ctrls = ::core::ptr::null_mut::<LDAPControl>();
    ctrlp = ctrls;
    let mut __ht: *const HashTable = controls;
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
        if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int)))
        {
            ctrlarray = _z;
            if zval_get_type(ctrlarray) as ::core::ffi::c_int != IS_ARRAY {
                zend_argument_type_error(
                    arg_num,
                    b"must contain only arrays, where each array is a control\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
                has_error = true_0 != 0;
                break;
            } else if php_ldap_control_from_array(ld, ctrlp, (*ctrlarray).value.arr)
                == LDAP_SUCCESS
            {
                ctrlp = ctrlp.offset(1);
                *ctrlp = ::core::ptr::null_mut::<LDAPControl>();
            } else {
                has_error = true_0 != 0;
                break;
            }
        }
        _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize) as *mut zval;
        _count = _count.wrapping_sub(1);
    }
    if has_error {
        ctrlp = ctrls;
        while php_zend_type_core::ptr_is_present((*ctrlp).is_null()) {
            ldap_control_free(*ctrlp);
            ctrlp = ctrlp.offset(1);
        }
        _efree(ctrls as *mut ::core::ffi::c_void);
        ctrls = ::core::ptr::null_mut::<*mut LDAPControl>();
    }
    return ctrls;
}
unsafe extern "C" fn _php_ldap_controls_free(mut ctrls: *mut *mut *mut LDAPControl) {
    if php_zend_type_core::ptr_is_present((*ctrls).is_null()) {
        let mut ctrlp: *mut *mut LDAPControl = *ctrls;
        while php_zend_type_core::ptr_is_present((*ctrlp).is_null()) {
            ldap_control_free(*ctrlp);
            ctrlp = ctrlp.offset(1);
        }
        _efree(*ctrls as *mut ::core::ffi::c_void);
        *ctrls = ::core::ptr::null_mut::<*mut LDAPControl>();
    }
}
pub static mut ini_entries: [zend_ini_entry_def; 2] = [_zend_ini_entry_def {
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
}; 2];
pub unsafe extern "C" fn zm_globals_ctor_ldap(mut ldap_globals_0: *mut zend_ldap_globals) {
    (*ldap_globals_0).num_links = 0 as zend_long;
}
pub unsafe extern "C" fn zm_activate_ldap(
    mut type_0: ::core::ffi::c_int,
    mut module_number: ::core::ffi::c_int,
) -> zend_result {
    ldap_globals.tls_newctx = true_0 != 0;
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn zm_startup_ldap(
    mut type_0: ::core::ffi::c_int,
    mut module_number: ::core::ffi::c_int,
) -> zend_result {
    // Round 551: real startup (php-fpm/phpdbg) restores the
    // GINIT + REGISTER_INI_ENTRIES stripped for the harness
    // (harness INI_INIT registers this table Once instead);
    // without it the ini surface was 174 vs oracle 292.
    extern "C" {
        static PHP_C2RUST_REAL_STARTUP: bool;
    }
    if PHP_C2RUST_REAL_STARTUP {
        zm_globals_ctor_ldap(&raw mut ldap_globals);
        zend_register_ini_entries_ex(
            &raw const ini_entries as *const zend_ini_entry_def,
            module_number,
            type_0,
        );
    }
    // Round 528: REGISTER_INI_ENTRIES stripped from the
    // per-request MINIT; the ldap ini table (1 entry) registers
    // Once in the harness INI_INIT, like the other extensions.
    ldap_link_ce = register_class_LDAP_Connection();
    (*ldap_link_ce).c2rust_unnamed_0.create_object = Some(
        ldap_link_create_object
            as unsafe extern "C" fn(*mut zend_class_entry) -> *mut zend_object,
    ) as Option<unsafe extern "C" fn(*mut zend_class_entry) -> *mut zend_object>;
    (*ldap_link_ce).default_object_handlers = &raw mut ldap_link_object_handlers;
    memcpy(
        &raw mut ldap_link_object_handlers as *mut ::core::ffi::c_void,
        &raw const std_object_handlers as *const ::core::ffi::c_void,
        ::core::mem::size_of::<zend_object_handlers>() as size_t,
    );
    ldap_link_object_handlers.offset = 48 as ::core::ffi::c_ulong as ::core::ffi::c_int;
    ldap_link_object_handlers.free_obj = Some(
        ldap_link_free_obj as unsafe extern "C" fn(*mut zend_object) -> (),
    ) as zend_object_free_obj_t;
    ldap_link_object_handlers.get_constructor = Some(
        ldap_link_get_constructor
            as unsafe extern "C" fn(*mut zend_object) -> *mut zend_function,
    ) as zend_object_get_constructor_t;
    ldap_link_object_handlers.clone_obj = None;
    ldap_link_object_handlers.compare = Some(
        zend_objects_not_comparable
            as unsafe extern "C" fn(*mut zval, *mut zval) -> ::core::ffi::c_int,
    ) as zend_object_compare_t;
    ldap_result_ce = register_class_LDAP_Result();
    (*ldap_result_ce).c2rust_unnamed_0.create_object = Some(
        ldap_result_create_object
            as unsafe extern "C" fn(*mut zend_class_entry) -> *mut zend_object,
    ) as Option<unsafe extern "C" fn(*mut zend_class_entry) -> *mut zend_object>;
    (*ldap_result_ce).default_object_handlers = &raw mut ldap_result_object_handlers;
    memcpy(
        &raw mut ldap_result_object_handlers as *mut ::core::ffi::c_void,
        &raw const std_object_handlers as *const ::core::ffi::c_void,
        ::core::mem::size_of::<zend_object_handlers>() as size_t,
    );
    ldap_result_object_handlers.offset = 8 as ::core::ffi::c_ulong as ::core::ffi::c_int;
    ldap_result_object_handlers.free_obj = Some(
        ldap_result_free_obj as unsafe extern "C" fn(*mut zend_object) -> (),
    ) as zend_object_free_obj_t;
    ldap_result_object_handlers.get_constructor = Some(
        ldap_result_get_constructor
            as unsafe extern "C" fn(*mut zend_object) -> *mut zend_function,
    ) as zend_object_get_constructor_t;
    ldap_result_object_handlers.clone_obj = None;
    ldap_result_object_handlers.compare = Some(
        zend_objects_not_comparable
            as unsafe extern "C" fn(*mut zval, *mut zval) -> ::core::ffi::c_int,
    ) as zend_object_compare_t;
    ldap_result_entry_ce = register_class_LDAP_ResultEntry();
    (*ldap_result_entry_ce).c2rust_unnamed_0.create_object = Some(
        ldap_result_entry_create_object
            as unsafe extern "C" fn(*mut zend_class_entry) -> *mut zend_object,
    ) as Option<unsafe extern "C" fn(*mut zend_class_entry) -> *mut zend_object>;
    (*ldap_result_entry_ce).default_object_handlers = &raw mut ldap_result_entry_object_handlers;
    memcpy(
        &raw mut ldap_result_entry_object_handlers as *mut ::core::ffi::c_void,
        &raw const std_object_handlers as *const ::core::ffi::c_void,
        ::core::mem::size_of::<zend_object_handlers>() as size_t,
    );
    ldap_result_entry_object_handlers.offset = 32 as ::core::ffi::c_ulong
        as ::core::ffi::c_int;
    ldap_result_entry_object_handlers.free_obj = Some(
        ldap_result_entry_free_obj as unsafe extern "C" fn(*mut zend_object) -> (),
    ) as zend_object_free_obj_t;
    ldap_result_entry_object_handlers.get_constructor = Some(
        ldap_result_entry_get_constructor
            as unsafe extern "C" fn(*mut zend_object) -> *mut zend_function,
    ) as zend_object_get_constructor_t;
    ldap_result_entry_object_handlers.clone_obj = None;
    ldap_result_entry_object_handlers.compare = Some(
        zend_objects_not_comparable
            as unsafe extern "C" fn(*mut zval, *mut zval) -> ::core::ffi::c_int,
    ) as zend_object_compare_t;
    register_ldap_symbols(module_number);
    ldap_module_entry.type_0 = type_0 as ::core::ffi::c_uchar;
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn zm_shutdown_ldap(
    mut type_0: ::core::ffi::c_int,
    mut module_number: ::core::ffi::c_int,
) -> zend_result {
    zend_unregister_ini_entries_ex(module_number, type_0);
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn zm_info_ldap(mut zend_module: *mut zend_module_entry) {
    let mut tmp: [::core::ffi::c_char; 32] = [0; 32];
    php_info_print_table_start();
    php_info_print_table_row(
        2 as ::core::ffi::c_int,
        b"LDAP Support\0" as *const u8 as *const ::core::ffi::c_char,
        b"enabled\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if ldap_globals.max_links == -(1 as ::core::ffi::c_int) as zend_long {
        ap_php_snprintf(
            &raw mut tmp as *mut ::core::ffi::c_char,
            31 as size_t,
            b"%ld/unlimited\0" as *const u8 as *const ::core::ffi::c_char,
            ldap_globals.num_links,
        );
    } else {
        ap_php_snprintf(
            &raw mut tmp as *mut ::core::ffi::c_char,
            31 as size_t,
            b"%ld/%ld\0" as *const u8 as *const ::core::ffi::c_char,
            ldap_globals.num_links,
            ldap_globals.max_links,
        );
    }
    php_info_print_table_row(
        2 as ::core::ffi::c_int,
        b"Total Links\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut tmp as *mut ::core::ffi::c_char,
    );
    ap_php_snprintf(
        &raw mut tmp as *mut ::core::ffi::c_char,
        31 as size_t,
        b"%d\0" as *const u8 as *const ::core::ffi::c_char,
        LDAP_API_VERSION,
    );
    php_info_print_table_row(
        2 as ::core::ffi::c_int,
        b"API Version\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut tmp as *mut ::core::ffi::c_char,
    );
    php_info_print_table_row(
        2 as ::core::ffi::c_int,
        b"Vendor Name\0" as *const u8 as *const ::core::ffi::c_char,
        LDAP_VENDOR_NAME.as_ptr(),
    );
    ap_php_snprintf(
        &raw mut tmp as *mut ::core::ffi::c_char,
        31 as size_t,
        b"%d\0" as *const u8 as *const ::core::ffi::c_char,
        LDAP_VENDOR_VERSION,
    );
    php_info_print_table_row(
        2 as ::core::ffi::c_int,
        b"Vendor Version\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut tmp as *mut ::core::ffi::c_char,
    );
    php_info_print_table_row(
        2 as ::core::ffi::c_int,
        b"SASL Support\0" as *const u8 as *const ::core::ffi::c_char,
        b"Enabled\0" as *const u8 as *const ::core::ffi::c_char,
    );
    php_info_print_table_end();
    display_ini_entries(zend_module);
}
#[no_mangle]
pub unsafe extern "C" fn zif_ldap_connect(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut host: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut hostlen: size_t = 0 as size_t;
    let mut port: zend_long = LDAP_PORT as zend_long;
    let mut ld: *mut ldap_linkdata = ::core::ptr::null_mut::<ldap_linkdata>();
    let mut ldap: *mut LDAP = ::core::ptr::null_mut::<LDAP>();
    if (*execute_data).This.u2.num_args > 2 as uint32_t {
        zend_error(
            E_DEPRECATED,
            b"Calling ldap_connect() with Oracle-specific arguments is deprecated\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
    } else if (*execute_data).This.u2.num_args == 2 as uint32_t {
        zend_error(
            E_DEPRECATED,
            b"Usage of ldap_connect with two arguments is deprecated\0" as *const u8
                as *const ::core::ffi::c_char,
        );
    }
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"|s!l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut host,
        &raw mut hostlen,
        &raw mut port,
    ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int
    {
        return;
    }
    if ldap_globals.max_links != -(1 as ::core::ffi::c_int) as zend_long
        && ldap_globals.num_links >= ldap_globals.max_links
    {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Too many open links (%ld)\0" as *const u8 as *const ::core::ffi::c_char,
            ldap_globals.num_links,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    let mut rc: ::core::ffi::c_int = LDAP_SUCCESS;
    let mut url: *mut ::core::ffi::c_char = host;
    if php_zend_type_core::ptr_is_present(url.is_null()) && ldap_is_ldap_url(url) == 0 {
        let mut urllen: size_t = hostlen
            .wrapping_add(::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t);
        if php_zend_type_core::value_is_nonpositive(port) || port > 65535 as zend_long {
            zend_argument_value_error(
                2 as uint32_t,
                b"must be between 1 and 65535\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return;
        }
        url = (if false {
            if urllen <= 8 as size_t {
                _emalloc_8()
            } else if urllen <= 16 as size_t {
                _emalloc_16()
            } else if urllen <= 24 as size_t {
                _emalloc_24()
            } else if urllen <= 32 as size_t {
                _emalloc_32()
            } else if urllen <= 40 as size_t {
                _emalloc_40()
            } else if urllen <= 48 as size_t {
                _emalloc_48()
            } else if urllen <= 56 as size_t {
                _emalloc_56()
            } else if urllen <= 64 as size_t {
                _emalloc_64()
            } else if urllen <= 80 as size_t {
                _emalloc_80()
            } else if urllen <= 96 as size_t {
                _emalloc_96()
            } else if urllen <= 112 as size_t {
                _emalloc_112()
            } else if urllen <= 128 as size_t {
                _emalloc_128()
            } else if urllen <= 160 as size_t {
                _emalloc_160()
            } else if urllen <= 192 as size_t {
                _emalloc_192()
            } else if urllen <= 224 as size_t {
                _emalloc_224()
            } else if urllen <= 256 as size_t {
                _emalloc_256()
            } else if urllen <= 320 as size_t {
                _emalloc_320()
            } else if urllen <= 384 as size_t {
                _emalloc_384()
            } else if urllen <= 448 as size_t {
                _emalloc_448()
            } else if urllen <= 512 as size_t {
                _emalloc_512()
            } else if urllen <= 640 as size_t {
                _emalloc_640()
            } else if urllen <= 768 as size_t {
                _emalloc_768()
            } else if urllen <= 896 as size_t {
                _emalloc_896()
            } else if urllen <= 1024 as size_t {
                _emalloc_1024()
            } else if urllen <= 1280 as size_t {
                _emalloc_1280()
            } else if urllen <= 1536 as size_t {
                _emalloc_1536()
            } else if urllen <= 1792 as size_t {
                _emalloc_1792()
            } else if urllen <= 2048 as size_t {
                _emalloc_2048()
            } else if urllen <= 2560 as size_t {
                _emalloc_2560()
            } else if urllen <= 3072 as size_t {
                _emalloc_3072()
            } else if urllen <= ZEND_MM_MAX_LARGE_SIZE {
                _emalloc_large(urllen)
            } else {
                _emalloc_huge(urllen)
            }
        } else {
            _emalloc(urllen)
        }) as *mut ::core::ffi::c_char;
        ap_php_snprintf(
            url,
            urllen,
            b"ldap://%s:%ld\0" as *const u8 as *const ::core::ffi::c_char,
            host,
            port,
        );
    }
    if php_zend_type_core::value_is_nonzero(ldap_globals.tls_newctx as ::core::ffi::c_int) && php_zend_type_core::ptr_is_present(url.is_null())
        && strncmp(
            url,
            b"ldaps:\0" as *const u8 as *const ::core::ffi::c_char,
            6 as size_t,
        ) == 0
    {
        let mut val: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        if ldap_set_option(
            ::core::ptr::null_mut::<LDAP>(),
            LDAP_OPT_X_TLS_NEWCTX,
            &raw mut val as *const ::core::ffi::c_void,
        ) != LDAP_OPT_SUCCESS
        {
            if url != host {
                _efree(url as *mut ::core::ffi::c_void);
            }
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Could not create new security context\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        }
        ldap_globals.tls_newctx = false_0 != 0;
    }
    object_init_ex(return_value, ldap_link_ce);
    ld = ldap_link_from_obj((*return_value).value.obj as *mut zend_object);
    rc = ldap_initialize(&raw mut ldap, url);
    if url != host {
        _efree(url as *mut ::core::ffi::c_void);
    }
    if rc != LDAP_SUCCESS {
        zval_ptr_dtor(return_value as *mut zval);
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Could not create session handle: %s\0" as *const u8
                as *const ::core::ffi::c_char,
            ldap_err2string(rc),
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if php_zend_type_core::ptr_is_absent(ldap.is_null()) {
        zval_ptr_dtor(return_value as *mut zval);
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    } else {
        ldap_globals.num_links += 1;
        (*ld).link = ldap;
    };
}
unsafe extern "C" fn _get_lderrno(mut ldap: *mut LDAP) -> ::core::ffi::c_int {
    let mut lderr: ::core::ffi::c_int = 0;
    ldap_get_option(
        ldap,
        LDAP_OPT_ERROR_NUMBER,
        &raw mut lderr as *mut ::core::ffi::c_void,
    );
    return lderr;
}
#[no_mangle]
pub unsafe extern "C" fn zif_ldap_bind(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut link: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut ldap_bind_dn: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut ldap_bind_pw: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut ldap_bind_dnlen: size_t = 0;
    let mut ldap_bind_pwlen: size_t = 0;
    let mut ld: *mut ldap_linkdata = ::core::ptr::null_mut::<ldap_linkdata>();
    let mut rc: ::core::ffi::c_int = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"O|p!p!\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut link,
        ldap_link_ce,
        &raw mut ldap_bind_dn,
        &raw mut ldap_bind_dnlen,
        &raw mut ldap_bind_pw,
        &raw mut ldap_bind_pwlen,
    ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int
    {
        return;
    }
    ld = ldap_link_from_obj((*link).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*ld).link.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"LDAP connection has already been closed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    let mut cred: berval = berval {
        bv_len: 0,
        bv_val: ::core::ptr::null_mut::<::core::ffi::c_char>(),
    };
    cred.bv_val = ldap_bind_pw;
    cred.bv_len = (if php_zend_type_core::ptr_is_present(ldap_bind_pw.is_null()) { ldap_bind_pwlen } else { 0 as size_t })
        as ber_len_t;
    rc = ldap_sasl_bind_s(
        (*ld).link,
        ldap_bind_dn,
        LDAP_SASL_SIMPLE,
        &raw mut cred,
        ::core::ptr::null_mut::<*mut LDAPControl>(),
        ::core::ptr::null_mut::<*mut LDAPControl>(),
        ::core::ptr::null_mut::<*mut berval>(),
    );
    if rc != LDAP_SUCCESS {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Unable to bind to server: %s\0" as *const u8 as *const ::core::ffi::c_char,
            ldap_err2string(rc),
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    } else {
        (*return_value).u1.type_info = IS_TRUE as uint32_t;
        return;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zif_ldap_bind_ext(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut current_block: u64;
    let mut link: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut ldap_bind_dn: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut ldap_bind_pw: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut ldap_bind_dnlen: size_t = 0;
    let mut ldap_bind_pwlen: size_t = 0;
    let mut server_controls_ht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut ld: *mut ldap_linkdata = ::core::ptr::null_mut::<ldap_linkdata>();
    let mut lserverctrls: *mut *mut LDAPControl = ::core::ptr::null_mut::<
        *mut LDAPControl,
    >();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"O|p!p!h!\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut link,
        ldap_link_ce,
        &raw mut ldap_bind_dn,
        &raw mut ldap_bind_dnlen,
        &raw mut ldap_bind_pw,
        &raw mut ldap_bind_pwlen,
        &raw mut server_controls_ht,
    ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int
    {
        return;
    }
    ld = ldap_link_from_obj((*link).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*ld).link.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"LDAP connection has already been closed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::ptr_is_present(server_controls_ht.is_null()) {
        lserverctrls = php_ldap_controls_from_array(
            (*ld).link,
            server_controls_ht,
            4 as uint32_t,
        );
        if php_zend_type_core::ptr_is_absent(lserverctrls.is_null()) {
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            current_block = 490552406600676398;
        } else {
            current_block = 11584701595673473500;
        }
    } else {
        current_block = 11584701595673473500;
    }
    match current_block {
        11584701595673473500 => {
            let mut cred: berval = berval {
                bv_len: 0,
                bv_val: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            };
            let mut msgid: ::core::ffi::c_int = 0;
            let mut rc: ::core::ffi::c_int = 0;
            cred.bv_val = ldap_bind_pw;
            cred.bv_len = (if php_zend_type_core::ptr_is_present(ldap_bind_pw.is_null()) {
                ldap_bind_pwlen
            } else {
                0 as size_t
            }) as ber_len_t;
            rc = ldap_sasl_bind(
                (*ld).link,
                ldap_bind_dn,
                LDAP_SASL_SIMPLE,
                &raw mut cred,
                lserverctrls,
                ::core::ptr::null_mut::<*mut LDAPControl>(),
                &raw mut msgid,
            );
            if rc != LDAP_SUCCESS {
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_WARNING,
                    b"Unable to bind to server: %s (%d)\0" as *const u8
                        as *const ::core::ffi::c_char,
                    ldap_err2string(rc),
                    rc,
                );
                (*return_value).u1.type_info = IS_FALSE as uint32_t;
            } else {
                let mut ldap_res: *mut LDAPMessage = ::core::ptr::null_mut::<
                    LDAPMessage,
                >();
                rc = ldap_result(
                    (*ld).link,
                    msgid,
                    1 as ::core::ffi::c_int,
                    ::core::ptr::null_mut::<timeval>(),
                    &raw mut ldap_res,
                );
                if rc == -(1 as ::core::ffi::c_int) {
                    php_error_docref(
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        E_WARNING,
                        b"Bind operation failed\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    (*return_value).u1.type_info = IS_FALSE as uint32_t;
                } else {
                    object_init_ex(return_value, ldap_result_ce);
                    let mut result: *mut ldap_resultdata = ldap_result_from_obj(
                        (*return_value).value.obj as *mut zend_object,
                    );
                    (*result).result = ldap_res;
                }
            }
        }
        _ => {}
    }
    if php_zend_type_core::ptr_is_present(lserverctrls.is_null()) {
        _php_ldap_controls_free(&raw mut lserverctrls);
    }
}
unsafe extern "C" fn _php_sasl_setdefs(
    mut ld: *mut LDAP,
    mut sasl_mech: *mut ::core::ffi::c_char,
    mut sasl_realm: *mut ::core::ffi::c_char,
    mut sasl_authc_id: *mut ::core::ffi::c_char,
    mut passwd: *mut ::core::ffi::c_char,
    mut sasl_authz_id: *mut ::core::ffi::c_char,
) -> *mut php_ldap_bictx {
    let mut ctx: *mut php_ldap_bictx = ::core::ptr::null_mut::<php_ldap_bictx>();
    ctx = ber_memalloc(::core::mem::size_of::<php_ldap_bictx>() as ber_len_t)
        as *mut php_ldap_bictx;
    (*ctx).mech = if php_zend_type_core::ptr_is_present(sasl_mech.is_null()) {
        ber_strdup(sasl_mech)
    } else {
        ::core::ptr::null_mut::<::core::ffi::c_char>()
    };
    (*ctx).realm = if php_zend_type_core::ptr_is_present(sasl_realm.is_null()) {
        ber_strdup(sasl_realm)
    } else {
        ::core::ptr::null_mut::<::core::ffi::c_char>()
    };
    (*ctx).authcid = if php_zend_type_core::ptr_is_present(sasl_authc_id.is_null()) {
        ber_strdup(sasl_authc_id)
    } else {
        ::core::ptr::null_mut::<::core::ffi::c_char>()
    };
    (*ctx).passwd = if php_zend_type_core::ptr_is_present(passwd.is_null()) {
        ber_strdup(passwd)
    } else {
        ::core::ptr::null_mut::<::core::ffi::c_char>()
    };
    (*ctx).authzid = if php_zend_type_core::ptr_is_present(sasl_authz_id.is_null()) {
        ber_strdup(sasl_authz_id)
    } else {
        ::core::ptr::null_mut::<::core::ffi::c_char>()
    };
    if php_zend_type_core::ptr_is_absent((*ctx).mech.is_null()) {
        ldap_get_option(
            ld,
            LDAP_OPT_X_SASL_MECH,
            &raw mut (*ctx).mech as *mut ::core::ffi::c_void,
        );
    }
    if php_zend_type_core::ptr_is_absent((*ctx).realm.is_null()) {
        ldap_get_option(
            ld,
            LDAP_OPT_X_SASL_REALM,
            &raw mut (*ctx).realm as *mut ::core::ffi::c_void,
        );
    }
    if php_zend_type_core::ptr_is_absent((*ctx).authcid.is_null()) {
        ldap_get_option(
            ld,
            LDAP_OPT_X_SASL_AUTHCID,
            &raw mut (*ctx).authcid as *mut ::core::ffi::c_void,
        );
    }
    if php_zend_type_core::ptr_is_absent((*ctx).authzid.is_null()) {
        ldap_get_option(
            ld,
            LDAP_OPT_X_SASL_AUTHZID,
            &raw mut (*ctx).authzid as *mut ::core::ffi::c_void,
        );
    }
    return ctx;
}
unsafe extern "C" fn _php_sasl_freedefs(mut ctx: *mut php_ldap_bictx) {
    if php_zend_type_core::ptr_is_present((*ctx).mech.is_null()) {
        ber_memfree((*ctx).mech as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present((*ctx).realm.is_null()) {
        ber_memfree((*ctx).realm as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present((*ctx).authcid.is_null()) {
        ber_memfree((*ctx).authcid as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present((*ctx).passwd.is_null()) {
        ber_memfree((*ctx).passwd as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present((*ctx).authzid.is_null()) {
        ber_memfree((*ctx).authzid as *mut ::core::ffi::c_void);
    }
    ber_memfree(ctx as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn _php_sasl_interact(
    mut ld: *mut LDAP,
    mut flags: ::core::ffi::c_uint,
    mut defaults: *mut ::core::ffi::c_void,
    mut in_0: *mut ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut interact: *mut sasl_interact_t = in_0 as *mut sasl_interact_t;
    let mut p: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut ctx: *mut php_ldap_bictx = defaults as *mut php_ldap_bictx;
    while (*interact).id != SASL_CB_LIST_END as ::core::ffi::c_ulong {
        p = ::core::ptr::null::<::core::ffi::c_char>();
        match (*interact).id {
            16392 => {
                p = (*ctx).realm;
            }
            16386 => {
                p = (*ctx).authcid;
            }
            16385 => {
                p = (*ctx).authzid;
            }
            16388 => {
                p = (*ctx).passwd;
            }
            _ => {}
        }
        if php_zend_type_core::ptr_is_present(p.is_null()) {
            (*interact).result = p as *const ::core::ffi::c_void;
            (*interact).len = strlen((*interact).result as *const ::core::ffi::c_char)
                as ::core::ffi::c_uint;
        }
        interact = interact.offset(1);
    }
    return LDAP_SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn zif_ldap_sasl_bind(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut link: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut ld: *mut ldap_linkdata = ::core::ptr::null_mut::<ldap_linkdata>();
    let mut binddn: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut passwd: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut sasl_mech: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut sasl_realm: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut sasl_authz_id: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut sasl_authc_id: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut props: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut rc: size_t = 0;
    let mut dn_len: size_t = 0;
    let mut passwd_len: size_t = 0;
    let mut mech_len: size_t = 0;
    let mut realm_len: size_t = 0;
    let mut authc_id_len: size_t = 0;
    let mut authz_id_len: size_t = 0;
    let mut props_len: size_t = 0;
    let mut ctx: *mut php_ldap_bictx = ::core::ptr::null_mut::<php_ldap_bictx>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"O|p!p!p!p!p!p!p!\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut link,
        ldap_link_ce,
        &raw mut binddn,
        &raw mut dn_len,
        &raw mut passwd,
        &raw mut passwd_len,
        &raw mut sasl_mech,
        &raw mut mech_len,
        &raw mut sasl_realm,
        &raw mut realm_len,
        &raw mut sasl_authc_id,
        &raw mut authc_id_len,
        &raw mut sasl_authz_id,
        &raw mut authz_id_len,
        &raw mut props,
        &raw mut props_len,
    ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int
    {
        return;
    }
    ld = ldap_link_from_obj((*link).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*ld).link.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"LDAP connection has already been closed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    ctx = _php_sasl_setdefs(
        (*ld).link,
        sasl_mech,
        sasl_realm,
        sasl_authc_id,
        passwd,
        sasl_authz_id,
    );
    if php_zend_type_core::ptr_is_present(props.is_null()) {
        ldap_set_option(
            (*ld).link,
            LDAP_OPT_X_SASL_SECPROPS,
            props as *const ::core::ffi::c_void,
        );
    }
    rc = ldap_sasl_interactive_bind_s(
        (*ld).link,
        binddn,
        (*ctx).mech,
        ::core::ptr::null_mut::<*mut LDAPControl>(),
        ::core::ptr::null_mut::<*mut LDAPControl>(),
        LDAP_SASL_QUIET,
        Some(
            _php_sasl_interact
                as unsafe extern "C" fn(
                    *mut LDAP,
                    ::core::ffi::c_uint,
                    *mut ::core::ffi::c_void,
                    *mut ::core::ffi::c_void,
                ) -> ::core::ffi::c_int,
        ),
        ctx as *mut ::core::ffi::c_void,
    ) as size_t;
    if rc != LDAP_SUCCESS as size_t {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Unable to bind to server: %s\0" as *const u8 as *const ::core::ffi::c_char,
            ldap_err2string(rc as ::core::ffi::c_int),
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
    } else {
        (*return_value).u1.type_info = IS_TRUE as uint32_t;
    }
    _php_sasl_freedefs(ctx);
}
#[no_mangle]
pub unsafe extern "C" fn zif_ldap_unbind(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut link: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut ld: *mut ldap_linkdata = ::core::ptr::null_mut::<ldap_linkdata>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"O\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut link,
        ldap_link_ce,
    ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int
    {
        return;
    }
    ld = ldap_link_from_obj((*link).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*ld).link.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"LDAP connection has already been closed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    ldap_link_free(ld);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
unsafe extern "C" fn php_set_opts(
    mut ldap: *mut LDAP,
    mut sizelimit: ::core::ffi::c_int,
    mut timelimit: ::core::ffi::c_int,
    mut deref: ::core::ffi::c_int,
    mut old_sizelimit: *mut ::core::ffi::c_int,
    mut old_timelimit: *mut ::core::ffi::c_int,
    mut old_deref: *mut ::core::ffi::c_int,
) {
    if sizelimit > -(1 as ::core::ffi::c_int) {
        ldap_get_option(
            ldap,
            LDAP_OPT_SIZELIMIT,
            old_sizelimit as *mut ::core::ffi::c_void,
        );
        ldap_set_option(
            ldap,
            LDAP_OPT_SIZELIMIT,
            &raw mut sizelimit as *const ::core::ffi::c_void,
        );
    }
    if timelimit > -(1 as ::core::ffi::c_int) {
        ldap_get_option(
            ldap,
            LDAP_OPT_TIMELIMIT,
            old_timelimit as *mut ::core::ffi::c_void,
        );
        ldap_set_option(
            ldap,
            LDAP_OPT_TIMELIMIT,
            &raw mut timelimit as *const ::core::ffi::c_void,
        );
    }
    if deref > -(1 as ::core::ffi::c_int) {
        ldap_get_option(ldap, LDAP_OPT_DEREF, old_deref as *mut ::core::ffi::c_void);
        ldap_set_option(
            ldap,
            LDAP_OPT_DEREF,
            &raw mut deref as *const ::core::ffi::c_void,
        );
    }
}
unsafe extern "C" fn php_ldap_do_search(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut scope: ::core::ffi::c_int,
) {
    let mut current_block: u64;
    let mut link: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut attrs: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut base_dn_ht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut base_dn_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut filter_ht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut filter_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut attrsonly: zend_long = 0;
    let mut sizelimit: zend_long = 0;
    let mut timelimit: zend_long = 0;
    let mut deref: zend_long = 0;
    let mut server_controls_ht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut ldap_attrs: *mut *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        *mut ::core::ffi::c_char,
    >();
    let mut ld: *mut ldap_linkdata = ::core::ptr::null_mut::<ldap_linkdata>();
    let mut result: *mut ldap_resultdata = ::core::ptr::null_mut::<ldap_resultdata>();
    let mut ldap_res: *mut LDAPMessage = ::core::ptr::null_mut::<LDAPMessage>();
    let mut lserverctrls: *mut *mut LDAPControl = ::core::ptr::null_mut::<
        *mut LDAPControl,
    >();
    let mut ldap_attrsonly: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut ldap_sizelimit: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
    let mut ldap_timelimit: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
    let mut ldap_deref: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
    let mut old_ldap_sizelimit: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
    let mut old_ldap_timelimit: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
    let mut old_ldap_deref: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
    let mut has_errors: bool = false_0 != 0;
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 3 as uint32_t;
    let mut _max_num_args: uint32_t = 9 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = false;
    let mut _optional: bool = false;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_275: u64;
    if (_num_args < _min_num_args)
        || (_num_args > _max_num_args)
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
            if (_i > _num_args) {
                current_block_275 = 4839309778395429725;
            } else {
                current_block_275 = 9828876828309294594;
            }
        } else {
            current_block_275 = 9828876828309294594;
        }
        match current_block_275 {
            4839309778395429725 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                zend_parse_arg_zval_deref(
                    _arg,
                    &raw mut link,
                    false,
                );
                _i = _i.wrapping_add(1);
                if _optional {
                    if (_i > _num_args)
                    {
                        current_block_275 = 4839309778395429725;
                    } else {
                        current_block_275 = 11777552016271000781;
                    }
                } else {
                    current_block_275 = 11777552016271000781;
                }
                match current_block_275 {
                    4839309778395429725 => {}
                    _ => {
                        _real_arg = _real_arg.offset(1);
                        _arg = _real_arg;
                        if !zend_parse_arg_array_ht_or_str(
                            _arg,
                            &raw mut base_dn_ht,
                            &raw mut base_dn_str,
                            false,
                            _i,
                        )
                        {
                            _expected_type = (if false {
                                Z_EXPECTED_ARRAY_OR_STRING_OR_NULL as ::core::ffi::c_int
                            } else {
                                Z_EXPECTED_ARRAY_OR_STRING as ::core::ffi::c_int
                            }) as zend_expected_type;
                            _error_code = ZPP_ERROR_WRONG_ARG;
                        } else {
                            _i = _i.wrapping_add(1);
                            if _optional {
                                if (_i > _num_args) as ::core::ffi::c_int
                                    as ::core::ffi::c_long != 0
                                {
                                    current_block_275 = 4839309778395429725;
                                } else {
                                    current_block_275 = 8464383504555462953;
                                }
                            } else {
                                current_block_275 = 8464383504555462953;
                            }
                            match current_block_275 {
                                4839309778395429725 => {}
                                _ => {
                                    _real_arg = _real_arg.offset(1);
                                    _arg = _real_arg;
                                    if !zend_parse_arg_array_ht_or_str(
                                        _arg,
                                        &raw mut filter_ht,
                                        &raw mut filter_str,
                                        false,
                                        _i,
                                    )
                                    {
                                        _expected_type = (if false {
                                            Z_EXPECTED_ARRAY_OR_STRING_OR_NULL as ::core::ffi::c_int
                                        } else {
                                            Z_EXPECTED_ARRAY_OR_STRING as ::core::ffi::c_int
                                        }) as zend_expected_type;
                                        _error_code = ZPP_ERROR_WRONG_ARG;
                                    } else {
                                        _optional = true;
                                        _i = _i.wrapping_add(1);
                                        if _optional {
                                            if (_i > _num_args) as ::core::ffi::c_int
                                                as ::core::ffi::c_long != 0
                                            {
                                                current_block_275 = 4839309778395429725;
                                            } else {
                                                current_block_275 = 10863493864285401582;
                                            }
                                        } else {
                                            current_block_275 = 10863493864285401582;
                                        }
                                        match current_block_275 {
                                            4839309778395429725 => {}
                                            _ => {
                                                _real_arg = _real_arg.offset(1);
                                                _arg = _real_arg;
                                                if (zval_get_type(_arg) as ::core::ffi::c_int
                                                    == 10 as ::core::ffi::c_int) as ::core::ffi::c_int
                                                    as ::core::ffi::c_long != 0
                                                {
                                                    _arg = &raw mut (*(*_arg).value.ref_0).val as *mut zval;
                                                }
                                                let mut _zv_2: *mut zval = _arg;
                                                if zval_get_type(_zv_2) as ::core::ffi::c_int == IS_ARRAY {
                                                    let mut __zv_2: *mut zval = _zv_2;
                                                    let mut _arr_2: *mut zend_array = (*__zv_2).value.arr
                                                        as *mut zend_array;
                                                    if (zend_gc_refcount(&raw mut (*_arr_2).gc) > 1 as uint32_t)
                                                    {
                                                        let mut __arr_2: *mut zend_array = zend_array_dup(_arr_2)
                                                            as *mut zend_array;
                                                        let mut __z_2: *mut zval = __zv_2;
                                                        (*__z_2).value.arr = __arr_2 as *mut zend_array;
                                                        (*__z_2).u1.type_info = IS_ARRAY_EX as uint32_t;
                                                        zend_gc_try_delref(&raw mut (*_arr_2).gc);
                                                    }
                                                }
                                                if !zend_parse_arg_array(
                                                    _arg,
                                                    &raw mut attrs,
                                                    false,
                                                    false,
                                                )
                                                {
                                                    _expected_type = (if false {
                                                        Z_EXPECTED_ARRAY_OR_NULL as ::core::ffi::c_int
                                                    } else {
                                                        Z_EXPECTED_ARRAY as ::core::ffi::c_int
                                                    }) as zend_expected_type;
                                                    _error_code = ZPP_ERROR_WRONG_ARG;
                                                } else {
                                                    _i = _i.wrapping_add(1);
                                                    if _optional {
                                                        if (_i > _num_args) as ::core::ffi::c_int
                                                            as ::core::ffi::c_long != 0
                                                        {
                                                            current_block_275 = 4839309778395429725;
                                                        } else {
                                                            current_block_275 = 92352228884877657;
                                                        }
                                                    } else {
                                                        current_block_275 = 92352228884877657;
                                                    }
                                                    match current_block_275 {
                                                        4839309778395429725 => {}
                                                        _ => {
                                                            _real_arg = _real_arg.offset(1);
                                                            _arg = _real_arg;
                                                            if !zend_parse_arg_long(
                                                                _arg,
                                                                &raw mut attrsonly,
                                                                &raw mut _dummy,
                                                                false,
                                                                _i,
                                                            )
                                                            {
                                                                _expected_type = (if false {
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
                                                                        current_block_275 = 4839309778395429725;
                                                                    } else {
                                                                        current_block_275 = 9240481512215375588;
                                                                    }
                                                                } else {
                                                                    current_block_275 = 9240481512215375588;
                                                                }
                                                                match current_block_275 {
                                                                    4839309778395429725 => {}
                                                                    _ => {
                                                                        _real_arg = _real_arg.offset(1);
                                                                        _arg = _real_arg;
                                                                        if !zend_parse_arg_long(
                                                                            _arg,
                                                                            &raw mut sizelimit,
                                                                            &raw mut _dummy,
                                                                            false,
                                                                            _i,
                                                                        )
                                                                        {
                                                                            _expected_type = (if false {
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
                                                                                    current_block_275 = 4839309778395429725;
                                                                                } else {
                                                                                    current_block_275 = 2744454245025356400;
                                                                                }
                                                                            } else {
                                                                                current_block_275 = 2744454245025356400;
                                                                            }
                                                                            match current_block_275 {
                                                                                4839309778395429725 => {}
                                                                                _ => {
                                                                                    _real_arg = _real_arg.offset(1);
                                                                                    _arg = _real_arg;
                                                                                    if !zend_parse_arg_long(
                                                                                        _arg,
                                                                                        &raw mut timelimit,
                                                                                        &raw mut _dummy,
                                                                                        false,
                                                                                        _i,
                                                                                    )
                                                                                    {
                                                                                        _expected_type = (if false {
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
                                                                                                current_block_275 = 4839309778395429725;
                                                                                            } else {
                                                                                                current_block_275 = 4746208608892471902;
                                                                                            }
                                                                                        } else {
                                                                                            current_block_275 = 4746208608892471902;
                                                                                        }
                                                                                        match current_block_275 {
                                                                                            4839309778395429725 => {}
                                                                                            _ => {
                                                                                                _real_arg = _real_arg.offset(1);
                                                                                                _arg = _real_arg;
                                                                                                if !zend_parse_arg_long(
                                                                                                    _arg,
                                                                                                    &raw mut deref,
                                                                                                    &raw mut _dummy,
                                                                                                    false,
                                                                                                    _i,
                                                                                                )
                                                                                                {
                                                                                                    _expected_type = (if false {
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
                                                                                                            current_block_275 = 4839309778395429725;
                                                                                                        } else {
                                                                                                            current_block_275 = 11591941514213818729;
                                                                                                        }
                                                                                                    } else {
                                                                                                        current_block_275 = 11591941514213818729;
                                                                                                    }
                                                                                                    match current_block_275 {
                                                                                                        4839309778395429725 => {}
                                                                                                        _ => {
                                                                                                            _real_arg = _real_arg.offset(1);
                                                                                                            _arg = _real_arg;
                                                                                                            if (zval_get_type(_arg) as ::core::ffi::c_int
                                                                                                                == 10 as ::core::ffi::c_int) as ::core::ffi::c_int
                                                                                                                as ::core::ffi::c_long != 0
                                                                                                            {
                                                                                                                _arg = &raw mut (*(*_arg).value.ref_0).val as *mut zval;
                                                                                                            }
                                                                                                            let mut _zv_7: *mut zval = _arg;
                                                                                                            if zval_get_type(_zv_7) as ::core::ffi::c_int == IS_ARRAY {
                                                                                                                let mut __zv_7: *mut zval = _zv_7;
                                                                                                                let mut _arr_7: *mut zend_array = (*__zv_7).value.arr
                                                                                                                    as *mut zend_array;
                                                                                                                if (zend_gc_refcount(&raw mut (*_arr_7).gc) > 1 as uint32_t)
                                                                                                                {
                                                                                                                    let mut __arr_7: *mut zend_array = zend_array_dup(_arr_7)
                                                                                                                        as *mut zend_array;
                                                                                                                    let mut __z_7: *mut zval = __zv_7;
                                                                                                                    (*__z_7).value.arr = __arr_7 as *mut zend_array;
                                                                                                                    (*__z_7).u1.type_info = IS_ARRAY_EX as uint32_t;
                                                                                                                    zend_gc_try_delref(&raw mut (*_arr_7).gc);
                                                                                                                }
                                                                                                            }
                                                                                                            if !zend_parse_arg_array_ht(
                                                                                                                _arg,
                                                                                                                &raw mut server_controls_ht,
                                                                                                                true,
                                                                                                                false,
                                                                                                                true,
                                                                                                            )
                                                                                                            {
                                                                                                                _expected_type = (if true {
                                                                                                                    Z_EXPECTED_ARRAY_OR_NULL as ::core::ffi::c_int
                                                                                                                } else {
                                                                                                                    Z_EXPECTED_ARRAY as ::core::ffi::c_int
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
    let mut current_block_292: u64;
    match (*execute_data).This.u2.num_args {
        9 | 8 => {
            ldap_deref = deref as ::core::ffi::c_int;
            current_block_292 = 4073804949501456113;
        }
        7 => {
            current_block_292 = 4073804949501456113;
        }
        6 => {
            current_block_292 = 11399754821173634929;
        }
        5 => {
            current_block_292 = 10513971578219079714;
        }
        _ => {
            current_block_292 = 9185670076744569201;
        }
    }
    match current_block_292 {
        4073804949501456113 => {
            ldap_timelimit = timelimit as ::core::ffi::c_int;
            current_block_292 = 11399754821173634929;
        }
        _ => {}
    }
    match current_block_292 {
        11399754821173634929 => {
            ldap_sizelimit = sizelimit as ::core::ffi::c_int;
            current_block_292 = 10513971578219079714;
        }
        _ => {}
    }
    match current_block_292 {
        10513971578219079714 => {
            ldap_attrsonly = attrsonly as ::core::ffi::c_int;
        }
        _ => {}
    }
    if php_zend_type_core::ptr_is_present(attrs.is_null()) {
        let mut attributes: *const HashTable = (*attrs).value.arr;
        let mut num_attribs: uint32_t = zend_hash_num_elements(attributes);
        if php_zend_type_core::value_is_zero(num_attribs) {
            current_block = 7379268940081231745;
        } else {
            if !php_ldap_is_numerically_indexed_array(attributes as *const zend_array) {
                zend_argument_value_error(
                    4 as uint32_t,
                    b"must be an array with numeric keys\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                return;
            }
            ldap_attrs = _safe_emalloc(
                num_attribs.wrapping_add(1 as uint32_t) as size_t,
                ::core::mem::size_of::<*mut ::core::ffi::c_char>() as size_t,
                0 as size_t,
            ) as *mut *mut ::core::ffi::c_char;
            let mut attribute_index: zend_ulong = 0 as zend_ulong;
            let mut attribute_zv: *mut zval = ::core::ptr::null_mut::<zval>();
            let mut __ht: *const HashTable = attributes;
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
                if !(php_zend_type_core::value_is_positive(_count)) {
                    current_block = 3790734079518302164;
                    break;
                }
                if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int)))
                {
                    attribute_zv = _z;
                    if (zval_get_type(attribute_zv) as ::core::ffi::c_int
                        == 10 as ::core::ffi::c_int) as ::core::ffi::c_int
                        as ::core::ffi::c_long != 0
                    {
                        attribute_zv = &raw mut (*(*attribute_zv).value.ref_0).val
                            as *mut zval;
                    }
                    if zval_get_type(attribute_zv) as ::core::ffi::c_int != IS_STRING {
                        zend_argument_type_error(
                            4 as uint32_t,
                            b"must be a list of strings, %s given\0" as *const u8
                                as *const ::core::ffi::c_char,
                            zend_zval_value_name(attribute_zv),
                        );
                        has_errors = true_0 != 0;
                        current_block = 15673384613601124361;
                        break;
                    } else {
                        let mut attribute: *mut zend_string = (*attribute_zv).value.str_0
                            as *mut zend_string;
                        if zend_str_has_nul_byte(attribute) {
                            zend_argument_value_error(
                                4 as uint32_t,
                                b"must not contain strings with any null bytes\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                            );
                            has_errors = true_0 != 0;
                            current_block = 15673384613601124361;
                            break;
                        } else {
                            let fresh38 = attribute_index;
                            attribute_index = attribute_index.wrapping_add(1);
                            let ref mut fresh39 = *ldap_attrs.offset(fresh38 as isize);
                            *fresh39 = &raw mut (*attribute).val
                                as *mut ::core::ffi::c_char;
                        }
                    }
                }
                _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize)
                    as *mut zval;
                _count = _count.wrapping_sub(1);
            }
            match current_block {
                15673384613601124361 => {}
                _ => {
                    let ref mut fresh40 = *ldap_attrs.offset(num_attribs as isize);
                    *fresh40 = ::core::ptr::null_mut::<::core::ffi::c_char>();
                    current_block = 7379268940081231745;
                }
            }
        }
    } else {
        current_block = 7379268940081231745;
    }
    match current_block {
        7379268940081231745 => {
            if zval_get_type(link) as ::core::ffi::c_int == IS_ARRAY {
                let mut ldap_base_dn: *const zend_string = ::core::ptr::null::<
                    zend_string,
                >();
                let mut ldap_filter: *const zend_string = ::core::ptr::null::<
                    zend_string,
                >();
                let mut num_links: uint32_t = zend_hash_num_elements((*link).value.arr);
                if php_zend_type_core::value_is_zero(num_links) {
                    zend_argument_must_not_be_empty_error(1 as uint32_t);
                    has_errors = true_0 != 0;
                } else if !zend_array_is_list((*link).value.arr) {
                    zend_argument_value_error(
                        1 as uint32_t,
                        b"must be a list\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    has_errors = true_0 != 0;
                } else {
                    let mut num_base_dns: uint32_t = 0 as uint32_t;
                    if php_zend_type_core::ptr_is_present(base_dn_ht.is_null()) {
                        if !zend_array_is_list(base_dn_ht) {
                            zend_argument_value_error(
                                2 as uint32_t,
                                b"must be a list\0" as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            has_errors = true_0 != 0;
                            current_block = 15673384613601124361;
                        } else {
                            num_base_dns = zend_hash_num_elements(base_dn_ht);
                            if num_base_dns != num_links {
                                zend_argument_value_error(
                                    2 as uint32_t,
                                    b"must be the same size as argument #1\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                );
                                has_errors = true_0 != 0;
                                current_block = 15673384613601124361;
                            } else {
                                current_block = 16828795121071517359;
                            }
                        }
                    } else if zend_str_has_nul_byte(base_dn_str) {
                        zend_argument_value_error(
                            2 as uint32_t,
                            b"must not contain null bytes\0" as *const u8
                                as *const ::core::ffi::c_char,
                        );
                        has_errors = true_0 != 0;
                        current_block = 15673384613601124361;
                    } else {
                        ldap_base_dn = base_dn_str;
                        current_block = 16828795121071517359;
                    }
                    match current_block {
                        15673384613601124361 => {}
                        _ => {
                            let mut num_filters: uint32_t = 0 as uint32_t;
                            if php_zend_type_core::ptr_is_present(filter_ht.is_null()) {
                                if !zend_array_is_list(filter_ht) {
                                    zend_argument_value_error(
                                        3 as uint32_t,
                                        b"must be a list\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                    );
                                    has_errors = true_0 != 0;
                                    current_block = 15673384613601124361;
                                } else {
                                    num_filters = zend_hash_num_elements(filter_ht);
                                    if num_filters != num_links {
                                        zend_argument_value_error(
                                            3 as uint32_t,
                                            b"must be the same size as argument #1\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                        );
                                        has_errors = true_0 != 0;
                                        current_block = 15673384613601124361;
                                    } else {
                                        current_block = 5803629565330900719;
                                    }
                                }
                            } else if zend_str_has_nul_byte(filter_str) {
                                zend_argument_value_error(
                                    3 as uint32_t,
                                    b"must not contain null bytes\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                );
                                has_errors = true_0 != 0;
                                current_block = 15673384613601124361;
                            } else {
                                ldap_filter = filter_str;
                                current_block = 5803629565330900719;
                            }
                            match current_block {
                                15673384613601124361 => {}
                                _ => {
                                    let mut rcs: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<
                                        ::core::ffi::c_int,
                                    >();
                                    let mut lds: *mut *mut ldap_linkdata = ::core::ptr::null_mut::<
                                        *mut ldap_linkdata,
                                    >();
                                    lds = _safe_emalloc(
                                        num_links as size_t,
                                        ::core::mem::size_of::<ldap_linkdata>() as size_t,
                                        0 as size_t,
                                    ) as *mut *mut ldap_linkdata;
                                    rcs = _safe_emalloc(
                                        num_links as size_t,
                                        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                                        0 as size_t,
                                    ) as *mut ::core::ffi::c_int;
                                    let mut ldap_link_index: zend_ulong = 0 as zend_ulong;
                                    let mut link_zv: *mut zval = ::core::ptr::null_mut::<
                                        zval,
                                    >();
                                    let mut __ht_0: *const HashTable = (*link).value.arr;
                                    let mut __h: zend_ulong = 0;
                                    let mut __key: *mut zend_string = ::core::ptr::null_mut::<
                                        zend_string,
                                    >();
                                    let mut _idx: uint32_t = 0 as uint32_t;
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
                                    let mut __z_8: *mut zval = ((*__ht_0)
                                        .c2rust_unnamed
                                        .arPacked as *mut ::core::ffi::c_char)
                                        .offset((_idx as size_t).wrapping_mul(_size_0) as isize)
                                        as *mut zval;
                                    let mut _count_0: uint32_t = (*__ht_0)
                                        .nNumUsed
                                        .wrapping_sub(_idx);
                                    loop {
                                        if !(php_zend_type_core::value_is_positive(_count_0)) {
                                            current_block = 9597311902561453971;
                                            break;
                                        }
                                        let mut _z_0: *mut zval = __z_8;
                                        if php_zend_type_core::flags_any_set((*__ht_0).u.flags, HASH_FLAG_PACKED as uint32_t)
                                        {
                                            __z_8 = __z_8.offset(1);
                                            __h = _idx as zend_ulong;
                                            _idx = _idx.wrapping_add(1);
                                        } else {
                                            let mut _p: *mut Bucket = __z_8 as *mut Bucket;
                                            __z_8 = &raw mut (*_p
                                                .offset(1 as ::core::ffi::c_int as isize))
                                                .val as *mut zval;
                                            __h = (*_p).h;
                                            __key = (*_p).key as *mut zend_string;
                                            if false
                                                && zval_get_type(_z_0) as ::core::ffi::c_int == IS_INDIRECT
                                            {
                                                _z_0 = (*_z_0).value.zv as *mut zval;
                                            }
                                        }
                                        if !((zval_get_type(_z_0) as ::core::ffi::c_int
                                            == 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                                            as ::core::ffi::c_long != 0)
                                        {
                                            ldap_link_index = __h;
                                            link_zv = _z_0;
                                            if (zval_get_type(link_zv) as ::core::ffi::c_int
                                                == 10 as ::core::ffi::c_int) as ::core::ffi::c_int
                                                as ::core::ffi::c_long != 0
                                            {
                                                link_zv = &raw mut (*(*link_zv).value.ref_0).val
                                                    as *mut zval;
                                            }
                                            if zval_get_type(link_zv) as ::core::ffi::c_int != IS_OBJECT
                                                || !instanceof_function(
                                                    (*(*link_zv).value.obj).ce,
                                                    ldap_link_ce,
                                                )
                                            {
                                                zend_argument_value_error(
                                                    1 as uint32_t,
                                                    b"must be a list of LDAP\\Connection\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                );
                                                has_errors = true_0 != 0;
                                                current_block = 13148458575537179776;
                                                break;
                                            } else {
                                                let mut current_ld: *mut ldap_linkdata = ldap_link_from_obj(
                                                    (*link_zv).value.obj as *mut zend_object,
                                                );
                                                if php_zend_type_core::ptr_is_absent((*current_ld).link.is_null()) {
                                                    zend_throw_error(
                                                        ::core::ptr::null_mut::<zend_class_entry>(),
                                                        b"LDAP connection has already been closed\0" as *const u8
                                                            as *const ::core::ffi::c_char,
                                                    );
                                                    has_errors = true_0 != 0;
                                                    current_block = 13148458575537179776;
                                                    break;
                                                } else {
                                                    if php_zend_type_core::value_is_nonzero(num_base_dns) {
                                                        let mut base_dn_zv: *mut zval = zend_hash_index_find(
                                                            base_dn_ht,
                                                            ldap_link_index,
                                                        ) as *mut zval;
                                                        if (zval_get_type(base_dn_zv) as ::core::ffi::c_int
                                                            == 10 as ::core::ffi::c_int) as ::core::ffi::c_int
                                                            as ::core::ffi::c_long != 0
                                                        {
                                                            base_dn_zv = &raw mut (*(*base_dn_zv).value.ref_0).val
                                                                as *mut zval;
                                                        }
                                                        if zval_get_type(base_dn_zv) as ::core::ffi::c_int
                                                            != IS_STRING
                                                        {
                                                            zend_argument_type_error(
                                                                2 as uint32_t,
                                                                b"must be a list of strings, %s given\0" as *const u8
                                                                    as *const ::core::ffi::c_char,
                                                                zend_zval_value_name(base_dn_zv),
                                                            );
                                                            has_errors = true_0 != 0;
                                                            current_block = 13148458575537179776;
                                                            break;
                                                        } else {
                                                            ldap_base_dn = (*base_dn_zv).value.str_0;
                                                            if zend_str_has_nul_byte(ldap_base_dn) {
                                                                zend_argument_value_error(
                                                                    2 as uint32_t,
                                                                    b"must not contain null bytes\0" as *const u8
                                                                        as *const ::core::ffi::c_char,
                                                                );
                                                                has_errors = true_0 != 0;
                                                                current_block = 13148458575537179776;
                                                                break;
                                                            }
                                                        }
                                                    }
                                                    if php_zend_type_core::value_is_nonzero(num_filters) {
                                                        let mut filter_zv: *mut zval = zend_hash_index_find(
                                                            filter_ht,
                                                            ldap_link_index,
                                                        ) as *mut zval;
                                                        if (zval_get_type(filter_zv) as ::core::ffi::c_int
                                                            == 10 as ::core::ffi::c_int) as ::core::ffi::c_int
                                                            as ::core::ffi::c_long != 0
                                                        {
                                                            filter_zv = &raw mut (*(*filter_zv).value.ref_0).val
                                                                as *mut zval;
                                                        }
                                                        if zval_get_type(filter_zv) as ::core::ffi::c_int
                                                            != IS_STRING
                                                        {
                                                            zend_argument_type_error(
                                                                3 as uint32_t,
                                                                b"must be a list of strings, %s given\0" as *const u8
                                                                    as *const ::core::ffi::c_char,
                                                                zend_zval_value_name(filter_zv),
                                                            );
                                                            has_errors = true_0 != 0;
                                                            current_block = 13148458575537179776;
                                                            break;
                                                        } else {
                                                            ldap_filter = (*filter_zv).value.str_0;
                                                            if zend_str_has_nul_byte(ldap_filter) {
                                                                zend_argument_value_error(
                                                                    3 as uint32_t,
                                                                    b"must not contain null bytes\0" as *const u8
                                                                        as *const ::core::ffi::c_char,
                                                                );
                                                                has_errors = true_0 != 0;
                                                                current_block = 13148458575537179776;
                                                                break;
                                                            }
                                                        }
                                                    }
                                                    if php_zend_type_core::ptr_is_present(server_controls_ht.is_null()) {
                                                        _php_ldap_controls_free(&raw mut lserverctrls);
                                                        lserverctrls = php_ldap_controls_from_array(
                                                            (*current_ld).link,
                                                            server_controls_ht,
                                                            9 as uint32_t,
                                                        );
                                                        if php_zend_type_core::ptr_is_absent(lserverctrls.is_null()) {
                                                            *rcs.offset(ldap_link_index as isize) = -(1
                                                                as ::core::ffi::c_int);
                                                            current_block = 7743659914307280874;
                                                        } else {
                                                            current_block = 4347941113920033524;
                                                        }
                                                    } else {
                                                        current_block = 4347941113920033524;
                                                    }
                                                    match current_block {
                                                        7743659914307280874 => {}
                                                        _ => {
                                                            php_set_opts(
                                                                (*current_ld).link,
                                                                ldap_sizelimit,
                                                                ldap_timelimit,
                                                                ldap_deref,
                                                                &raw mut old_ldap_sizelimit,
                                                                &raw mut old_ldap_timelimit,
                                                                &raw mut old_ldap_deref,
                                                            );
                                                            ldap_search_ext(
                                                                (*current_ld).link,
                                                                &raw const (*ldap_base_dn).val
                                                                    as *const ::core::ffi::c_char,
                                                                scope,
                                                                &raw const (*ldap_filter).val as *const ::core::ffi::c_char,
                                                                ldap_attrs,
                                                                ldap_attrsonly,
                                                                lserverctrls,
                                                                ::core::ptr::null_mut::<*mut LDAPControl>(),
                                                                ::core::ptr::null_mut::<timeval>(),
                                                                ldap_sizelimit,
                                                                rcs.offset(ldap_link_index as isize)
                                                                    as *mut ::core::ffi::c_int,
                                                            );
                                                            let ref mut fresh41 = *lds.offset(ldap_link_index as isize);
                                                            *fresh41 = current_ld;
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                        _count_0 = _count_0.wrapping_sub(1);
                                    }
                                    match current_block {
                                        9597311902561453971 => {
                                            let mut __arr_8: *mut zend_array = if false {
                                                if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                                                    _zend_new_array_0() as *mut zend_array
                                                } else {
                                                    _zend_new_array(0 as uint32_t) as *mut zend_array
                                                }
                                            } else {
                                                _zend_new_array(0 as uint32_t) as *mut zend_array
                                            };
                                            let mut __z_9: *mut zval = return_value;
                                            (*__z_9).value.arr = __arr_8 as *mut zend_array;
                                            (*__z_9).u1.type_info = IS_ARRAY_EX as uint32_t;
                                            let mut i: uint32_t = 0 as uint32_t;
                                            while i < num_links {
                                                if *rcs.offset(i as isize) != -(1 as ::core::ffi::c_int) {
                                                    *rcs.offset(i as isize) = ldap_result(
                                                        (**lds.offset(i as isize)).link,
                                                        LDAP_RES_ANY,
                                                        1 as ::core::ffi::c_int,
                                                        ::core::ptr::null_mut::<timeval>(),
                                                        &raw mut ldap_res,
                                                    );
                                                }
                                                if *rcs.offset(i as isize) != -(1 as ::core::ffi::c_int) {
                                                    let mut object: zval = _zval_struct {
                                                        value: _zend_value { lval: 0 },
                                                        u1: C2RustUnnamed_0 { type_info: 0 },
                                                        u2: C2RustUnnamed { next: 0 },
                                                    };
                                                    object_init_ex(&raw mut object, ldap_result_ce);
                                                    result = ldap_result_from_obj(
                                                        object.value.obj as *mut zend_object,
                                                    );
                                                    (*result).result = ldap_res;
                                                    add_next_index_zval(return_value, &raw mut object);
                                                } else {
                                                    add_next_index_bool(
                                                        return_value,
                                                        false,
                                                    );
                                                }
                                                i = i.wrapping_add(1);
                                            }
                                        }
                                        _ => {}
                                    }
                                    _efree(lds as *mut ::core::ffi::c_void);
                                    _efree(rcs as *mut ::core::ffi::c_void);
                                }
                            }
                        }
                    }
                }
            } else if zval_get_type(link) as ::core::ffi::c_int == IS_OBJECT
                && instanceof_function((*(*link).value.obj).ce, ldap_link_ce)
                    as ::core::ffi::c_int != 0
            {
                ld = ldap_link_from_obj((*link).value.obj as *mut zend_object);
                if php_zend_type_core::ptr_is_absent((*ld).link.is_null()) {
                    zend_throw_error(
                        ::core::ptr::null_mut::<zend_class_entry>(),
                        b"LDAP connection has already been closed\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    has_errors = true_0 != 0;
                } else if php_zend_type_core::ptr_is_absent(base_dn_str.is_null()) {
                    zend_argument_type_error(
                        2 as uint32_t,
                        b"must be of type string when argument #1 ($ldap) is an LDAP\\Connection instance\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    has_errors = true_0 != 0;
                } else if php_zend_type_core::ptr_is_absent(filter_str.is_null()) {
                    zend_argument_type_error(
                        3 as uint32_t,
                        b"must be of type string when argument #1 ($ldap) is an LDAP\\Connection instance\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    has_errors = true_0 != 0;
                } else {
                    if php_zend_type_core::ptr_is_present(server_controls_ht.is_null()) {
                        lserverctrls = php_ldap_controls_from_array(
                            (*ld).link,
                            server_controls_ht,
                            9 as uint32_t,
                        );
                        if php_zend_type_core::ptr_is_absent(lserverctrls.is_null()) {
                            has_errors = true_0 != 0;
                            current_block = 15673384613601124361;
                        } else {
                            current_block = 11088932215020851221;
                        }
                    } else {
                        current_block = 11088932215020851221;
                    }
                    match current_block {
                        15673384613601124361 => {}
                        _ => {
                            php_set_opts(
                                (*ld).link,
                                ldap_sizelimit,
                                ldap_timelimit,
                                ldap_deref,
                                &raw mut old_ldap_sizelimit,
                                &raw mut old_ldap_timelimit,
                                &raw mut old_ldap_deref,
                            );
                            let mut ldap_errno: ::core::ffi::c_int = ldap_search_ext_s(
                                (*ld).link,
                                &raw mut (*base_dn_str).val as *mut ::core::ffi::c_char,
                                scope,
                                &raw mut (*filter_str).val as *mut ::core::ffi::c_char,
                                ldap_attrs,
                                ldap_attrsonly,
                                lserverctrls,
                                ::core::ptr::null_mut::<*mut LDAPControl>(),
                                ::core::ptr::null_mut::<timeval>(),
                                ldap_sizelimit,
                                &raw mut ldap_res,
                            );
                            if ldap_errno != LDAP_SUCCESS
                                && ldap_errno != LDAP_SIZELIMIT_EXCEEDED
                                && ldap_errno != LDAP_ADMINLIMIT_EXCEEDED
                                && ldap_errno != LDAP_REFERRAL
                            {
                                if php_zend_type_core::ptr_is_present(ldap_res.is_null()) {
                                    ldap_msgfree(ldap_res);
                                }
                                php_error_docref(
                                    ::core::ptr::null::<::core::ffi::c_char>(),
                                    E_WARNING,
                                    b"Search: %s\0" as *const u8 as *const ::core::ffi::c_char,
                                    ldap_err2string(ldap_errno),
                                );
                                has_errors = true_0 != 0;
                            } else {
                                if ldap_errno == LDAP_SIZELIMIT_EXCEEDED {
                                    php_error_docref(
                                        ::core::ptr::null::<::core::ffi::c_char>(),
                                        E_WARNING,
                                        b"Partial search results returned: Sizelimit exceeded\0"
                                            as *const u8 as *const ::core::ffi::c_char,
                                    );
                                } else if ldap_errno == LDAP_ADMINLIMIT_EXCEEDED {
                                    php_error_docref(
                                        ::core::ptr::null::<::core::ffi::c_char>(),
                                        E_WARNING,
                                        b"Partial search results returned: Adminlimit exceeded\0"
                                            as *const u8 as *const ::core::ffi::c_char,
                                    );
                                }
                                object_init_ex(return_value, ldap_result_ce);
                                result = ldap_result_from_obj(
                                    (*return_value).value.obj as *mut zend_object,
                                );
                                (*result).result = ldap_res;
                            }
                        }
                    }
                }
            } else {
                zend_argument_type_error(
                    1 as uint32_t,
                    b"must be of type LDAP\\Connection|array, %s given\0" as *const u8
                        as *const ::core::ffi::c_char,
                    zend_zval_value_name(link),
                );
            }
        }
        _ => {}
    }
    if php_zend_type_core::ptr_is_present(ld.is_null()) {
        php_set_opts(
            (*ld).link,
            old_ldap_sizelimit,
            old_ldap_timelimit,
            old_ldap_deref,
            &raw mut ldap_sizelimit,
            &raw mut ldap_timelimit,
            &raw mut ldap_deref,
        );
    }
    if php_zend_type_core::ptr_is_present(ldap_attrs.is_null()) {
        _efree(ldap_attrs as *mut ::core::ffi::c_void);
    }
    if has_errors {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
    }
    if php_zend_type_core::ptr_is_present(lserverctrls.is_null()) {
        _php_ldap_controls_free(&raw mut lserverctrls);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zif_ldap_read(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    php_ldap_do_search(execute_data, return_value, LDAP_SCOPE_BASE);
}
#[no_mangle]
pub unsafe extern "C" fn zif_ldap_list(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    php_ldap_do_search(execute_data, return_value, LDAP_SCOPE_ONELEVEL);
}
#[no_mangle]
pub unsafe extern "C" fn zif_ldap_search(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    php_ldap_do_search(execute_data, return_value, LDAP_SCOPE_SUBTREE);
}
#[no_mangle]
pub unsafe extern "C" fn zif_ldap_free_result(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut result: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut ldap_result_0: *mut ldap_resultdata = ::core::ptr::null_mut::<
        ldap_resultdata,
    >();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"O\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut result,
        ldap_result_ce,
    ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int
    {
        return;
    }
    ldap_result_0 = ldap_result_from_obj((*result).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*ldap_result_0).result.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"LDAP result has already been closed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    ldap_result_free(ldap_result_0);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_ldap_count_entries(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut link: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut result: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut ld: *mut ldap_linkdata = ::core::ptr::null_mut::<ldap_linkdata>();
    let mut ldap_result_0: *mut ldap_resultdata = ::core::ptr::null_mut::<
        ldap_resultdata,
    >();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"OO\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut link,
        ldap_link_ce,
        &raw mut result,
        ldap_result_ce,
    ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int
    {
        return;
    }
    ld = ldap_link_from_obj((*link).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*ld).link.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"LDAP connection has already been closed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    ldap_result_0 = ldap_result_from_obj((*result).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*ldap_result_0).result.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"LDAP result has already been closed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = ldap_count_entries((*ld).link, (*ldap_result_0).result)
        as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_ldap_first_entry(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut link: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut result: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut ld: *mut ldap_linkdata = ::core::ptr::null_mut::<ldap_linkdata>();
    let mut ldap_result_0: *mut ldap_resultdata = ::core::ptr::null_mut::<
        ldap_resultdata,
    >();
    let mut entry: *mut LDAPMessage = ::core::ptr::null_mut::<LDAPMessage>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"OO\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut link,
        ldap_link_ce,
        &raw mut result,
        ldap_result_ce,
    ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int
    {
        return;
    }
    ld = ldap_link_from_obj((*link).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*ld).link.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"LDAP connection has already been closed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    ldap_result_0 = ldap_result_from_obj((*result).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*ldap_result_0).result.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"LDAP result has already been closed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    entry = ldap_first_entry((*ld).link, (*ldap_result_0).result);
    if php_zend_type_core::ptr_is_absent(entry.is_null()) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
    } else {
        object_init_ex(return_value, ldap_result_entry_ce);
        let mut resultentry: *mut ldap_result_entry = ldap_result_entry_from_obj(
            (*return_value).value.obj as *mut zend_object,
        );
        let mut _z1: *mut zval = &raw mut (*resultentry).res;
        let mut _z2: *const zval = result;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
        if php_zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
            zend_gc_addref(&raw mut (*_gc).gc);
        }
        (*resultentry).data = entry;
        (*resultentry).ber = ::core::ptr::null_mut::<BerElement>();
    };
}
#[no_mangle]
pub unsafe extern "C" fn zif_ldap_next_entry(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut link: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut result_entry: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut ld: *mut ldap_linkdata = ::core::ptr::null_mut::<ldap_linkdata>();
    let mut resultentry: *mut ldap_result_entry = ::core::ptr::null_mut::<
        ldap_result_entry,
    >();
    let mut entry_next: *mut LDAPMessage = ::core::ptr::null_mut::<LDAPMessage>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"OO\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut link,
        ldap_link_ce,
        &raw mut result_entry,
        ldap_result_entry_ce,
    ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int
    {
        return;
    }
    ld = ldap_link_from_obj((*link).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*ld).link.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"LDAP connection has already been closed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    resultentry = ldap_result_entry_from_obj(
        (*result_entry).value.obj as *mut zend_object,
    );
    entry_next = ldap_next_entry((*ld).link, (*resultentry).data);
    if php_zend_type_core::ptr_is_absent(entry_next.is_null()) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
    } else {
        object_init_ex(return_value, ldap_result_entry_ce);
        let mut resultentry_next: *mut ldap_result_entry = ldap_result_entry_from_obj(
            (*return_value).value.obj as *mut zend_object,
        );
        let mut _z1: *mut zval = &raw mut (*resultentry_next).res;
        let mut _z2: *const zval = &raw mut (*resultentry).res;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
        if php_zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
            zend_gc_addref(&raw mut (*_gc).gc);
        }
        (*resultentry_next).data = entry_next;
        (*resultentry_next).ber = ::core::ptr::null_mut::<BerElement>();
    };
}
#[no_mangle]
pub unsafe extern "C" fn zif_ldap_get_entries(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut link: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut result: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut ldap_result_0: *mut ldap_resultdata = ::core::ptr::null_mut::<
        ldap_resultdata,
    >();
    let mut ldap_result_entry: *mut LDAPMessage = ::core::ptr::null_mut::<LDAPMessage>();
    let mut ld: *mut ldap_linkdata = ::core::ptr::null_mut::<ldap_linkdata>();
    let mut ldap: *mut LDAP = ::core::ptr::null_mut::<LDAP>();
    let mut num_entries: ::core::ffi::c_int = 0;
    let mut ber: *mut BerElement = ::core::ptr::null_mut::<BerElement>();
    let mut dn: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"OO\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut link,
        ldap_link_ce,
        &raw mut result,
        ldap_result_ce,
    ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int
    {
        return;
    }
    ld = ldap_link_from_obj((*link).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*ld).link.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"LDAP connection has already been closed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    ldap_result_0 = ldap_result_from_obj((*result).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*ldap_result_0).result.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"LDAP result has already been closed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    ldap = (*ld).link;
    num_entries = ldap_count_entries(ldap, (*ldap_result_0).result);
    let mut __arr: *mut zend_array = if false {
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
    add_assoc_long(
        return_value,
        b"count\0" as *const u8 as *const ::core::ffi::c_char,
        num_entries as zend_long,
    );
    if num_entries == 0 as ::core::ffi::c_int {
        return;
    }
    ldap_result_entry = ldap_first_entry(ldap, (*ldap_result_0).result);
    if php_zend_type_core::ptr_is_absent(ldap_result_entry.is_null()) {
        zend_array_destroy((*return_value).value.arr as *mut HashTable);
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    num_entries = 0 as ::core::ffi::c_int;
    while php_zend_type_core::ptr_is_present(ldap_result_entry.is_null()) {
        let mut tmp1: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        let mut __arr_0: *mut zend_array = if false {
            if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                _zend_new_array_0() as *mut zend_array
            } else {
                _zend_new_array(0 as uint32_t) as *mut zend_array
            }
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        };
        let mut __z_0: *mut zval = &raw mut tmp1;
        (*__z_0).value.arr = __arr_0 as *mut zend_array;
        (*__z_0).u1.type_info = IS_ARRAY_EX as uint32_t;
        let mut num_attrib: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        let mut attribute: *mut ::core::ffi::c_char = ldap_first_attribute(
            ldap,
            ldap_result_entry,
            &raw mut ber,
        );
        while php_zend_type_core::ptr_is_present(attribute.is_null()) {
            let mut ldap_value: *mut *mut berval = ldap_get_values_len(
                ldap,
                ldap_result_entry,
                attribute,
            );
            let mut num_values: ::core::ffi::c_int = ldap_count_values_len(ldap_value);
            let mut tmp2: zval = _zval_struct {
                value: _zend_value { lval: 0 },
                u1: C2RustUnnamed_0 { type_info: 0 },
                u2: C2RustUnnamed { next: 0 },
            };
            let mut __arr_1: *mut zend_array = if false {
                if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                    _zend_new_array_0() as *mut zend_array
                } else {
                    _zend_new_array(0 as uint32_t) as *mut zend_array
                }
            } else {
                _zend_new_array(0 as uint32_t) as *mut zend_array
            };
            let mut __z_1: *mut zval = &raw mut tmp2;
            (*__z_1).value.arr = __arr_1 as *mut zend_array;
            (*__z_1).u1.type_info = IS_ARRAY_EX as uint32_t;
            add_assoc_long(
                &raw mut tmp2,
                b"count\0" as *const u8 as *const ::core::ffi::c_char,
                num_values as zend_long,
            );
            let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
            while i < num_values {
                add_index_stringl(
                    &raw mut tmp2,
                    i as zend_ulong,
                    (**ldap_value.offset(i as isize)).bv_val,
                    (**ldap_value.offset(i as isize)).bv_len as size_t,
                );
                i += 1;
            }
            ldap_value_free_len(ldap_value);
            let mut attr_len: size_t = strlen(attribute);
            zend_str_tolower(attribute, attr_len);
            zend_hash_str_update(
                tmp1.value.arr as *mut HashTable,
                attribute,
                attr_len,
                &raw mut tmp2,
            );
            add_index_string(&raw mut tmp1, num_attrib as zend_ulong, attribute);
            num_attrib += 1;
            ldap_memfree(attribute as *mut ::core::ffi::c_void);
            attribute = ldap_next_attribute(ldap, ldap_result_entry, ber);
        }
        if php_zend_type_core::ptr_is_present(ber.is_null()) {
            ber_free(ber, 0 as ::core::ffi::c_int);
        }
        add_assoc_long(
            &raw mut tmp1,
            b"count\0" as *const u8 as *const ::core::ffi::c_char,
            num_attrib as zend_long,
        );
        dn = ldap_get_dn(ldap, ldap_result_entry);
        if php_zend_type_core::ptr_is_present(dn.is_null()) {
            add_assoc_string(
                &raw mut tmp1,
                b"dn\0" as *const u8 as *const ::core::ffi::c_char,
                dn,
            );
        } else {
            add_assoc_null(
                &raw mut tmp1,
                b"dn\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
        ldap_memfree(dn as *mut ::core::ffi::c_void);
        zend_hash_index_update(
            (*return_value).value.arr as *mut HashTable,
            num_entries as zend_ulong,
            &raw mut tmp1,
        );
        num_entries += 1;
        ldap_result_entry = ldap_next_entry(ldap, ldap_result_entry);
    }
    add_assoc_long(
        return_value,
        b"count\0" as *const u8 as *const ::core::ffi::c_char,
        num_entries as zend_long,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zif_ldap_first_attribute(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut link: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut result_entry: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut ld: *mut ldap_linkdata = ::core::ptr::null_mut::<ldap_linkdata>();
    let mut resultentry: *mut ldap_result_entry = ::core::ptr::null_mut::<
        ldap_result_entry,
    >();
    let mut attribute: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"OO\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut link,
        ldap_link_ce,
        &raw mut result_entry,
        ldap_result_entry_ce,
    ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int
    {
        return;
    }
    ld = ldap_link_from_obj((*link).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*ld).link.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"LDAP connection has already been closed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    resultentry = ldap_result_entry_from_obj(
        (*result_entry).value.obj as *mut zend_object,
    );
    attribute = ldap_first_attribute(
        (*ld).link,
        (*resultentry).data,
        &raw mut (*resultentry).ber,
    );
    if php_zend_type_core::ptr_is_absent(attribute.is_null()) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    } else {
        let mut _s: *const ::core::ffi::c_char = attribute;
        let mut __z: *mut zval = return_value;
        let mut __s: *mut zend_string = zend_string_init(
            _s,
            strlen(_s),
            false,
        ) as *mut zend_string;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = IS_STRING_EX as uint32_t;
        ldap_memfree(attribute as *mut ::core::ffi::c_void);
    };
}
#[no_mangle]
pub unsafe extern "C" fn zif_ldap_next_attribute(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut link: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut result_entry: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut ld: *mut ldap_linkdata = ::core::ptr::null_mut::<ldap_linkdata>();
    let mut resultentry: *mut ldap_result_entry = ::core::ptr::null_mut::<
        ldap_result_entry,
    >();
    let mut attribute: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"OO\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut link,
        ldap_link_ce,
        &raw mut result_entry,
        ldap_result_entry_ce,
    ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int
    {
        return;
    }
    ld = ldap_link_from_obj((*link).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*ld).link.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"LDAP connection has already been closed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    resultentry = ldap_result_entry_from_obj(
        (*result_entry).value.obj as *mut zend_object,
    );
    if php_zend_type_core::ptr_is_absent((*resultentry).ber.is_null()) {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Called before calling ldap_first_attribute() or no attributes found in result entry\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    attribute = ldap_next_attribute((*ld).link, (*resultentry).data, (*resultentry).ber);
    if php_zend_type_core::ptr_is_absent(attribute.is_null()) {
        if php_zend_type_core::ptr_is_present((*resultentry).ber.is_null()) {
            ber_free((*resultentry).ber, 0 as ::core::ffi::c_int);
            (*resultentry).ber = ::core::ptr::null_mut::<BerElement>();
        }
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    } else {
        let mut _s: *const ::core::ffi::c_char = attribute;
        let mut __z: *mut zval = return_value;
        let mut __s: *mut zend_string = zend_string_init(
            _s,
            strlen(_s),
            false,
        ) as *mut zend_string;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = IS_STRING_EX as uint32_t;
        ldap_memfree(attribute as *mut ::core::ffi::c_void);
    };
}
#[no_mangle]
pub unsafe extern "C" fn zif_ldap_get_attributes(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut link: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut result_entry: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut ld: *mut ldap_linkdata = ::core::ptr::null_mut::<ldap_linkdata>();
    let mut resultentry: *mut ldap_result_entry = ::core::ptr::null_mut::<
        ldap_result_entry,
    >();
    let mut attribute: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut num_attrib: ::core::ffi::c_int = 0;
    let mut ber: *mut BerElement = ::core::ptr::null_mut::<BerElement>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"OO\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut link,
        ldap_link_ce,
        &raw mut result_entry,
        ldap_result_entry_ce,
    ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int
    {
        return;
    }
    ld = ldap_link_from_obj((*link).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*ld).link.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"LDAP connection has already been closed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    resultentry = ldap_result_entry_from_obj(
        (*result_entry).value.obj as *mut zend_object,
    );
    let mut __arr: *mut zend_array = if false {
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
    num_attrib = 0 as ::core::ffi::c_int;
    attribute = ldap_first_attribute((*ld).link, (*resultentry).data, &raw mut ber);
    while php_zend_type_core::ptr_is_present(attribute.is_null()) {
        let mut ldap_value: *mut *mut berval = ldap_get_values_len(
            (*ld).link,
            (*resultentry).data,
            attribute,
        );
        let mut num_values: ::core::ffi::c_int = ldap_count_values_len(ldap_value);
        let mut tmp: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        let mut __arr_0: *mut zend_array = if false {
            if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                _zend_new_array_0() as *mut zend_array
            } else {
                _zend_new_array(0 as uint32_t) as *mut zend_array
            }
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        };
        let mut __z_0: *mut zval = &raw mut tmp;
        (*__z_0).value.arr = __arr_0 as *mut zend_array;
        (*__z_0).u1.type_info = IS_ARRAY_EX as uint32_t;
        add_assoc_long(
            &raw mut tmp,
            b"count\0" as *const u8 as *const ::core::ffi::c_char,
            num_values as zend_long,
        );
        let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        while i < num_values {
            add_index_stringl(
                &raw mut tmp,
                i as zend_ulong,
                (**ldap_value.offset(i as isize)).bv_val,
                (**ldap_value.offset(i as isize)).bv_len as size_t,
            );
            i += 1;
        }
        ldap_value_free_len(ldap_value);
        zend_hash_str_update(
            (*return_value).value.arr as *mut HashTable,
            attribute,
            strlen(attribute),
            &raw mut tmp,
        );
        add_index_string(return_value, num_attrib as zend_ulong, attribute);
        num_attrib += 1;
        ldap_memfree(attribute as *mut ::core::ffi::c_void);
        attribute = ldap_next_attribute((*ld).link, (*resultentry).data, ber);
    }
    if php_zend_type_core::ptr_is_present(ber.is_null()) {
        ber_free(ber, 0 as ::core::ffi::c_int);
    }
    add_assoc_long(
        return_value,
        b"count\0" as *const u8 as *const ::core::ffi::c_char,
        num_attrib as zend_long,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zif_ldap_get_values_len(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut link: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut result_entry: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut ld: *mut ldap_linkdata = ::core::ptr::null_mut::<ldap_linkdata>();
    let mut resultentry: *mut ldap_result_entry = ::core::ptr::null_mut::<
        ldap_result_entry,
    >();
    let mut attr: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut ldap_value_len: *mut *mut berval = ::core::ptr::null_mut::<*mut berval>();
    let mut num_values: ::core::ffi::c_int = 0;
    let mut attr_len: size_t = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"OOp\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut link,
        ldap_link_ce,
        &raw mut result_entry,
        ldap_result_entry_ce,
        &raw mut attr,
        &raw mut attr_len,
    ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int
    {
        return;
    }
    ld = ldap_link_from_obj((*link).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*ld).link.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"LDAP connection has already been closed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    resultentry = ldap_result_entry_from_obj(
        (*result_entry).value.obj as *mut zend_object,
    );
    ldap_value_len = ldap_get_values_len((*ld).link, (*resultentry).data, attr);
    if php_zend_type_core::ptr_is_absent(ldap_value_len.is_null()) {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Cannot get the value(s) of attribute %s\0" as *const u8
                as *const ::core::ffi::c_char,
            ldap_err2string(_get_lderrno((*ld).link)),
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    num_values = ldap_count_values_len(ldap_value_len);
    let mut __arr: *mut zend_array = if false {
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
    let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    while i < num_values {
        add_next_index_stringl(
            return_value,
            (**ldap_value_len.offset(i as isize)).bv_val,
            (**ldap_value_len.offset(i as isize)).bv_len as size_t,
        );
        i += 1;
    }
    add_assoc_long(
        return_value,
        b"count\0" as *const u8 as *const ::core::ffi::c_char,
        num_values as zend_long,
    );
    ldap_value_free_len(ldap_value_len);
}
#[no_mangle]
pub unsafe extern "C" fn zif_ldap_get_dn(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut link: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut result_entry: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut ld: *mut ldap_linkdata = ::core::ptr::null_mut::<ldap_linkdata>();
    let mut resultentry: *mut ldap_result_entry = ::core::ptr::null_mut::<
        ldap_result_entry,
    >();
    let mut text: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"OO\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut link,
        ldap_link_ce,
        &raw mut result_entry,
        ldap_result_entry_ce,
    ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int
    {
        return;
    }
    ld = ldap_link_from_obj((*link).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*ld).link.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"LDAP connection has already been closed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    resultentry = ldap_result_entry_from_obj(
        (*result_entry).value.obj as *mut zend_object,
    );
    text = ldap_get_dn((*ld).link, (*resultentry).data);
    if php_zend_type_core::ptr_is_present(text.is_null()) {
        let mut _s: *const ::core::ffi::c_char = text;
        let mut __z: *mut zval = return_value;
        let mut __s: *mut zend_string = zend_string_init(
            _s,
            strlen(_s),
            false,
        ) as *mut zend_string;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = IS_STRING_EX as uint32_t;
        ldap_memfree(text as *mut ::core::ffi::c_void);
    } else {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zif_ldap_explode_dn(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut with_attrib: zend_long = 0;
    let mut dn: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut ldap_value: *mut *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        *mut ::core::ffi::c_char,
    >();
    let mut dn_len: size_t = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut count: ::core::ffi::c_int = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"pl\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut dn,
        &raw mut dn_len,
        &raw mut with_attrib,
    ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int
    {
        return;
    }
    ldap_value = ldap_explode_dn(dn, with_attrib as ::core::ffi::c_int);
    if php_zend_type_core::ptr_is_absent(ldap_value.is_null()) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    let mut __arr: *mut zend_array = if false {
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
    i = 0 as ::core::ffi::c_int;
    while !(*ldap_value.offset(i as isize)).is_null() {
        i += 1;
    }
    count = i;
    add_assoc_long(
        return_value,
        b"count\0" as *const u8 as *const ::core::ffi::c_char,
        count as zend_long,
    );
    i = 0 as ::core::ffi::c_int;
    while i < count {
        add_index_string(return_value, i as zend_ulong, *ldap_value.offset(i as isize));
        i += 1;
    }
    ldap_memvfree(ldap_value as *mut *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn zif_ldap_dn2ufn(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut dn: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut ufn: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut dn_len: size_t = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"p\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut dn,
        &raw mut dn_len,
    ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int
    {
        return;
    }
    ufn = ldap_dn2ufn(dn);
    if php_zend_type_core::ptr_is_present(ufn.is_null()) {
        let mut _s: *const ::core::ffi::c_char = ufn;
        let mut __z: *mut zval = return_value;
        let mut __s: *mut zend_string = zend_string_init(
            _s,
            strlen(_s),
            false,
        ) as *mut zend_string;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = IS_STRING_EX as uint32_t;
        ldap_memfree(ufn as *mut ::core::ffi::c_void);
    } else {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    };
}
pub const PHP_LD_FULL_ADD: ::core::ffi::c_int = 0xff as ::core::ffi::c_int;
unsafe extern "C" fn php_ldap_do_modify(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut oper: ::core::ffi::c_int,
    mut ext: bool,
) {
    let mut ldap_status_code: ::core::ffi::c_int = 0;
    let mut msgid: ::core::ffi::c_int = 0;
    let mut current_block: u64;
    let mut link: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut ld: *mut ldap_linkdata = ::core::ptr::null_mut::<ldap_linkdata>();
    let mut dn: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut attributes_ht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut server_controls_ht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut ldap_mods: *mut *mut LDAPMod = ::core::ptr::null_mut::<*mut LDAPMod>();
    let mut lserverctrls: *mut *mut LDAPControl = ::core::ptr::null_mut::<
        *mut LDAPControl,
    >();
    let mut result: *mut ldap_resultdata = ::core::ptr::null_mut::<ldap_resultdata>();
    let mut ldap_res: *mut LDAPMessage = ::core::ptr::null_mut::<LDAPMessage>();
    let mut dn_len: size_t = 0;
    let mut is_full_add: bool = false_0 != 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"Oph/|h!\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut link,
        ldap_link_ce,
        &raw mut dn,
        &raw mut dn_len,
        &raw mut attributes_ht,
        &raw mut server_controls_ht,
    ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int
    {
        return;
    }
    ld = ldap_link_from_obj((*link).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*ld).link.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"LDAP connection has already been closed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    let mut num_attribs: uint32_t = zend_hash_num_elements(attributes_ht);
    if php_zend_type_core::value_is_zero(num_attribs) {
        zend_argument_must_not_be_empty_error(3 as uint32_t);
        return;
    }
    ldap_mods = _safe_emalloc(
        num_attribs.wrapping_add(1 as uint32_t) as size_t,
        ::core::mem::size_of::<*mut LDAPMod>() as size_t,
        0 as size_t,
    ) as *mut *mut LDAPMod;
    memset(
        ldap_mods as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        (::core::mem::size_of::<*mut LDAPMod>() as size_t)
            .wrapping_mul(num_attribs.wrapping_add(1 as uint32_t) as size_t),
    );
    if oper == PHP_LD_FULL_ADD {
        oper = LDAP_MOD_ADD;
        is_full_add = true_0 != 0;
    }
    let mut attribute: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut attribute_values: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut attribute_index: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    let mut __ht: *const HashTable = attributes_ht;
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
    's_159: loop {
        if !(php_zend_type_core::value_is_positive(_count)) {
            current_block = 8225018548522317130;
            break;
        }
        let mut _z: *mut zval = __z;
        if php_zend_type_core::flags_any_set((*__ht).u.flags, HASH_FLAG_PACKED as uint32_t) {
            __z = __z.offset(1);
            __h = _idx as zend_ulong;
            _idx = _idx.wrapping_add(1);
        } else {
            let mut _p: *mut Bucket = __z as *mut Bucket;
            __z = &raw mut (*_p.offset(1 as ::core::ffi::c_int as isize)).val
                as *mut zval;
            __h = (*_p).h;
            __key = (*_p).key as *mut zend_string;
            if false
                && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT
            {
                _z = (*_z).value.zv as *mut zval;
            }
        }
        if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int)))
        {
            attribute = __key;
            attribute_values = _z;
            if php_zend_type_core::ptr_is_absent(attribute.is_null()) {
                zend_argument_value_error(
                    3 as uint32_t,
                    b"must be an associative array of attribute => values\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                (*return_value).u1.type_info = IS_FALSE as uint32_t;
                current_block = 3241500553931835316;
                break;
            } else if php_zend_type_core::value_is_zero((*attribute).len) {
                zend_argument_value_error(
                    3 as uint32_t,
                    b"key must not be empty\0" as *const u8 as *const ::core::ffi::c_char,
                );
                (*return_value).u1.type_info = IS_FALSE as uint32_t;
                current_block = 3241500553931835316;
                break;
            } else if zend_str_has_nul_byte(attribute) {
                zend_argument_value_error(
                    3 as uint32_t,
                    b"key must not contain any null bytes\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                (*return_value).u1.type_info = IS_FALSE as uint32_t;
                current_block = 3241500553931835316;
                break;
            } else {
                let ref mut fresh17 = *ldap_mods.offset(attribute_index as isize);
                *fresh17 = (if false {
                    if ::core::mem::size_of::<LDAPMod>() as usize <= 8 as usize {
                        _emalloc_8()
                    } else if ::core::mem::size_of::<LDAPMod>() as usize <= 16 as usize {
                        _emalloc_16()
                    } else if ::core::mem::size_of::<LDAPMod>() as usize <= 24 as usize {
                        _emalloc_24()
                    } else if ::core::mem::size_of::<LDAPMod>() as usize <= 32 as usize {
                        _emalloc_32()
                    } else if ::core::mem::size_of::<LDAPMod>() as usize <= 40 as usize {
                        _emalloc_40()
                    } else if ::core::mem::size_of::<LDAPMod>() as usize <= 48 as usize {
                        _emalloc_48()
                    } else if ::core::mem::size_of::<LDAPMod>() as usize <= 56 as usize {
                        _emalloc_56()
                    } else if ::core::mem::size_of::<LDAPMod>() as usize <= 64 as usize {
                        _emalloc_64()
                    } else if ::core::mem::size_of::<LDAPMod>() as usize <= 80 as usize {
                        _emalloc_80()
                    } else if ::core::mem::size_of::<LDAPMod>() as usize <= 96 as usize {
                        _emalloc_96()
                    } else if ::core::mem::size_of::<LDAPMod>() as usize <= 112 as usize
                    {
                        _emalloc_112()
                    } else if ::core::mem::size_of::<LDAPMod>() as usize <= 128 as usize
                    {
                        _emalloc_128()
                    } else if ::core::mem::size_of::<LDAPMod>() as usize <= 160 as usize
                    {
                        _emalloc_160()
                    } else if ::core::mem::size_of::<LDAPMod>() as usize <= 192 as usize
                    {
                        _emalloc_192()
                    } else if ::core::mem::size_of::<LDAPMod>() as usize <= 224 as usize
                    {
                        _emalloc_224()
                    } else if ::core::mem::size_of::<LDAPMod>() as usize <= 256 as usize
                    {
                        _emalloc_256()
                    } else if ::core::mem::size_of::<LDAPMod>() as usize <= 320 as usize
                    {
                        _emalloc_320()
                    } else if ::core::mem::size_of::<LDAPMod>() as usize <= 384 as usize
                    {
                        _emalloc_384()
                    } else if ::core::mem::size_of::<LDAPMod>() as usize <= 448 as usize
                    {
                        _emalloc_448()
                    } else if ::core::mem::size_of::<LDAPMod>() as usize <= 512 as usize
                    {
                        _emalloc_512()
                    } else if ::core::mem::size_of::<LDAPMod>() as usize <= 640 as usize
                    {
                        _emalloc_640()
                    } else if ::core::mem::size_of::<LDAPMod>() as usize <= 768 as usize
                    {
                        _emalloc_768()
                    } else if ::core::mem::size_of::<LDAPMod>() as usize <= 896 as usize
                    {
                        _emalloc_896()
                    } else if ::core::mem::size_of::<LDAPMod>() as usize <= 1024 as usize
                    {
                        _emalloc_1024()
                    } else if ::core::mem::size_of::<LDAPMod>() as usize <= 1280 as usize
                    {
                        _emalloc_1280()
                    } else if ::core::mem::size_of::<LDAPMod>() as usize <= 1536 as usize
                    {
                        _emalloc_1536()
                    } else if ::core::mem::size_of::<LDAPMod>() as usize <= 1792 as usize
                    {
                        _emalloc_1792()
                    } else if ::core::mem::size_of::<LDAPMod>() as usize <= 2048 as usize
                    {
                        _emalloc_2048()
                    } else if ::core::mem::size_of::<LDAPMod>() as usize <= 2560 as usize
                    {
                        _emalloc_2560()
                    } else if ::core::mem::size_of::<LDAPMod>() as usize <= 3072 as usize
                    {
                        _emalloc_3072()
                    } else if ::core::mem::size_of::<LDAPMod>() as usize
                        <= ZEND_MM_MAX_LARGE_SIZE
                    {
                        _emalloc_large(::core::mem::size_of::<LDAPMod>() as size_t)
                    } else {
                        _emalloc_huge(::core::mem::size_of::<LDAPMod>() as size_t)
                    }
                } else {
                    _emalloc(::core::mem::size_of::<LDAPMod>() as size_t)
                }) as *mut LDAPMod;
                (**ldap_mods.offset(attribute_index as isize)).mod_op = oper
                    | LDAP_MOD_BVALUES;
                let ref mut fresh18 = (**ldap_mods.offset(attribute_index as isize))
                    .mod_type;
                *fresh18 = &raw mut (*attribute).val as *mut ::core::ffi::c_char;
                let ref mut fresh19 = (**ldap_mods.offset(attribute_index as isize))
                    .mod_vals
                    .modv_bvals;
                *fresh19 = ::core::ptr::null_mut::<*mut berval>();
                if (zval_get_type(attribute_values) as ::core::ffi::c_int
                    == 10 as ::core::ffi::c_int) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
                {
                    attribute_values = &raw mut (*(*attribute_values).value.ref_0).val
                        as *mut zval;
                }
                if zval_get_type(attribute_values) as ::core::ffi::c_int != IS_ARRAY {
                    let mut value: *mut zend_string = php_ldap_try_get_ldap_value_from_zval(
                        attribute_values,
                    );
                    if php_zend_type_core::ptr_is_absent(value.is_null())
                    {
                        (*return_value).u1.type_info = IS_FALSE as uint32_t;
                        current_block = 3241500553931835316;
                        break;
                    } else {
                        let ref mut fresh20 = (**ldap_mods
                            .offset(attribute_index as isize))
                            .mod_vals
                            .modv_bvals;
                        *fresh20 = _safe_emalloc(
                            2 as size_t,
                            ::core::mem::size_of::<*mut berval>() as size_t,
                            0 as size_t,
                        ) as *mut *mut berval;
                        let ref mut fresh21 = *(**ldap_mods
                            .offset(attribute_index as isize))
                            .mod_vals
                            .modv_bvals
                            .offset(0 as ::core::ffi::c_int as isize);
                        *fresh21 = (if false {
                            if ::core::mem::size_of::<berval>() as usize <= 8 as usize {
                                _emalloc_8()
                            } else if ::core::mem::size_of::<berval>() as usize
                                <= 16 as usize
                            {
                                _emalloc_16()
                            } else if ::core::mem::size_of::<berval>() as usize
                                <= 24 as usize
                            {
                                _emalloc_24()
                            } else if ::core::mem::size_of::<berval>() as usize
                                <= 32 as usize
                            {
                                _emalloc_32()
                            } else if ::core::mem::size_of::<berval>() as usize
                                <= 40 as usize
                            {
                                _emalloc_40()
                            } else if ::core::mem::size_of::<berval>() as usize
                                <= 48 as usize
                            {
                                _emalloc_48()
                            } else if ::core::mem::size_of::<berval>() as usize
                                <= 56 as usize
                            {
                                _emalloc_56()
                            } else if ::core::mem::size_of::<berval>() as usize
                                <= 64 as usize
                            {
                                _emalloc_64()
                            } else if ::core::mem::size_of::<berval>() as usize
                                <= 80 as usize
                            {
                                _emalloc_80()
                            } else if ::core::mem::size_of::<berval>() as usize
                                <= 96 as usize
                            {
                                _emalloc_96()
                            } else if ::core::mem::size_of::<berval>() as usize
                                <= 112 as usize
                            {
                                _emalloc_112()
                            } else if ::core::mem::size_of::<berval>() as usize
                                <= 128 as usize
                            {
                                _emalloc_128()
                            } else if ::core::mem::size_of::<berval>() as usize
                                <= 160 as usize
                            {
                                _emalloc_160()
                            } else if ::core::mem::size_of::<berval>() as usize
                                <= 192 as usize
                            {
                                _emalloc_192()
                            } else if ::core::mem::size_of::<berval>() as usize
                                <= 224 as usize
                            {
                                _emalloc_224()
                            } else if ::core::mem::size_of::<berval>() as usize
                                <= 256 as usize
                            {
                                _emalloc_256()
                            } else if ::core::mem::size_of::<berval>() as usize
                                <= 320 as usize
                            {
                                _emalloc_320()
                            } else if ::core::mem::size_of::<berval>() as usize
                                <= 384 as usize
                            {
                                _emalloc_384()
                            } else if ::core::mem::size_of::<berval>() as usize
                                <= 448 as usize
                            {
                                _emalloc_448()
                            } else if ::core::mem::size_of::<berval>() as usize
                                <= 512 as usize
                            {
                                _emalloc_512()
                            } else if ::core::mem::size_of::<berval>() as usize
                                <= 640 as usize
                            {
                                _emalloc_640()
                            } else if ::core::mem::size_of::<berval>() as usize
                                <= 768 as usize
                            {
                                _emalloc_768()
                            } else if ::core::mem::size_of::<berval>() as usize
                                <= 896 as usize
                            {
                                _emalloc_896()
                            } else if ::core::mem::size_of::<berval>() as usize
                                <= 1024 as usize
                            {
                                _emalloc_1024()
                            } else if ::core::mem::size_of::<berval>() as usize
                                <= 1280 as usize
                            {
                                _emalloc_1280()
                            } else if ::core::mem::size_of::<berval>() as usize
                                <= 1536 as usize
                            {
                                _emalloc_1536()
                            } else if ::core::mem::size_of::<berval>() as usize
                                <= 1792 as usize
                            {
                                _emalloc_1792()
                            } else if ::core::mem::size_of::<berval>() as usize
                                <= 2048 as usize
                            {
                                _emalloc_2048()
                            } else if ::core::mem::size_of::<berval>() as usize
                                <= 2560 as usize
                            {
                                _emalloc_2560()
                            } else if ::core::mem::size_of::<berval>() as usize
                                <= 3072 as usize
                            {
                                _emalloc_3072()
                            } else if ::core::mem::size_of::<berval>() as usize
                                <= ZEND_MM_MAX_LARGE_SIZE
                            {
                                _emalloc_large(::core::mem::size_of::<berval>() as size_t)
                            } else {
                                _emalloc_huge(::core::mem::size_of::<berval>() as size_t)
                            }
                        } else {
                            _emalloc(::core::mem::size_of::<berval>() as size_t)
                        }) as *mut berval;
                        let ref mut fresh22 = (**(**ldap_mods
                            .offset(attribute_index as isize))
                            .mod_vals
                            .modv_bvals
                            .offset(0 as ::core::ffi::c_int as isize))
                            .bv_val;
                        *fresh22 = &raw mut (*value).val as *mut ::core::ffi::c_char;
                        (**(**ldap_mods.offset(attribute_index as isize))
                            .mod_vals
                            .modv_bvals
                            .offset(0 as ::core::ffi::c_int as isize))
                            .bv_len = (*value).len as ber_len_t;
                        let ref mut fresh23 = *(**ldap_mods
                            .offset(attribute_index as isize))
                            .mod_vals
                            .modv_bvals
                            .offset(1 as ::core::ffi::c_int as isize);
                        *fresh23 = ::core::ptr::null_mut::<berval>();
                    }
                    current_block = 18104233774012731761;
                } else {
                    let mut __zv: *mut zval = attribute_values;
                    let mut _arr: *mut zend_array = (*__zv).value.arr as *mut zend_array;
                    if (zend_gc_refcount(&raw mut (*_arr).gc) > 1 as uint32_t)
                    {
                        let mut __arr: *mut zend_array = zend_array_dup(_arr)
                            as *mut zend_array;
                        let mut __z_0: *mut zval = __zv;
                        (*__z_0).value.arr = __arr as *mut zend_array;
                        (*__z_0).u1.type_info = IS_ARRAY_EX as uint32_t;
                        zend_gc_try_delref(&raw mut (*_arr).gc);
                    }
                    let mut num_values: uint32_t = zend_hash_num_elements(
                        (*attribute_values).value.arr,
                    );
                    if php_zend_type_core::value_is_zero(num_values) {
                        if (oper == 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                            as ::core::ffi::c_long != 0
                        {
                            zend_argument_value_error(
                                3 as uint32_t,
                                b"attribute \"%s\" must be a non-empty list of attribute values\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                &raw mut (*attribute).val as *mut ::core::ffi::c_char,
                            );
                            (*return_value).u1.type_info = IS_FALSE as uint32_t;
                            current_block = 3241500553931835316;
                            break;
                        } else {
                            attribute_index = attribute_index.wrapping_add(1);
                        }
                        current_block = 2891135413264362348;
                    } else {
                        if !php_ldap_is_numerically_indexed_array(
                            (*attribute_values).value.arr,
                        ) {
                            zend_argument_value_error(
                                3 as uint32_t,
                                b"attribute \"%s\" must be an array of attribute values with numeric keys\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                &raw mut (*attribute).val as *mut ::core::ffi::c_char,
                            );
                            (*return_value).u1.type_info = IS_FALSE as uint32_t;
                            current_block = 3241500553931835316;
                            break;
                        } else {
                            let ref mut fresh24 = (**ldap_mods
                                .offset(attribute_index as isize))
                                .mod_vals
                                .modv_bvals;
                            *fresh24 = _safe_emalloc(
                                num_values.wrapping_add(1 as uint32_t) as size_t,
                                ::core::mem::size_of::<*mut berval>() as size_t,
                                0 as size_t,
                            ) as *mut *mut berval;
                            memset(
                                (**ldap_mods.offset(attribute_index as isize))
                                    .mod_vals
                                    .modv_bvals as *mut ::core::ffi::c_void,
                                0 as ::core::ffi::c_int,
                                (::core::mem::size_of::<*mut berval>() as size_t)
                                    .wrapping_mul(
                                        num_values.wrapping_add(1 as uint32_t) as size_t,
                                    ),
                            );
                            let mut attribute_value_index: zend_ulong = 0 as zend_ulong;
                            let mut attribute_value: *mut zval = ::core::ptr::null_mut::<
                                zval,
                            >();
                            let mut __ht_0: *const HashTable = (*attribute_values)
                                .value
                                .arr;
                            let mut _count_0: uint32_t = (*__ht_0).nNumUsed;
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
                            let mut _z_0: *mut zval = (*__ht_0).c2rust_unnamed.arPacked
                                as *mut zval;
                            while php_zend_type_core::value_is_positive(_count_0) {
                                if !((zval_get_type(_z_0) as ::core::ffi::c_int
                                    == 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                                    as ::core::ffi::c_long != 0)
                                {
                                    attribute_value = _z_0;
                                    let mut value_0: *mut zend_string = php_ldap_try_get_ldap_value_from_zval(
                                        attribute_value,
                                    );
                                    if php_zend_type_core::ptr_is_absent(value_0.is_null()) as ::core::ffi::c_int
                                        as ::core::ffi::c_long != 0
                                    {
                                        (*return_value).u1.type_info = IS_FALSE as uint32_t;
                                        current_block = 3241500553931835316;
                                        break 's_159;
                                    } else {
                                        let ref mut fresh25 = *(**ldap_mods
                                            .offset(attribute_index as isize))
                                            .mod_vals
                                            .modv_bvals
                                            .offset(attribute_value_index as isize);
                                        *fresh25 = (if false {
                                            if ::core::mem::size_of::<berval>() as usize <= 8 as usize {
                                                _emalloc_8()
                                            } else if ::core::mem::size_of::<berval>() as usize
                                                <= 16 as usize
                                            {
                                                _emalloc_16()
                                            } else if ::core::mem::size_of::<berval>() as usize
                                                <= 24 as usize
                                            {
                                                _emalloc_24()
                                            } else if ::core::mem::size_of::<berval>() as usize
                                                <= 32 as usize
                                            {
                                                _emalloc_32()
                                            } else if ::core::mem::size_of::<berval>() as usize
                                                <= 40 as usize
                                            {
                                                _emalloc_40()
                                            } else if ::core::mem::size_of::<berval>() as usize
                                                <= 48 as usize
                                            {
                                                _emalloc_48()
                                            } else if ::core::mem::size_of::<berval>() as usize
                                                <= 56 as usize
                                            {
                                                _emalloc_56()
                                            } else if ::core::mem::size_of::<berval>() as usize
                                                <= 64 as usize
                                            {
                                                _emalloc_64()
                                            } else if ::core::mem::size_of::<berval>() as usize
                                                <= 80 as usize
                                            {
                                                _emalloc_80()
                                            } else if ::core::mem::size_of::<berval>() as usize
                                                <= 96 as usize
                                            {
                                                _emalloc_96()
                                            } else if ::core::mem::size_of::<berval>() as usize
                                                <= 112 as usize
                                            {
                                                _emalloc_112()
                                            } else if ::core::mem::size_of::<berval>() as usize
                                                <= 128 as usize
                                            {
                                                _emalloc_128()
                                            } else if ::core::mem::size_of::<berval>() as usize
                                                <= 160 as usize
                                            {
                                                _emalloc_160()
                                            } else if ::core::mem::size_of::<berval>() as usize
                                                <= 192 as usize
                                            {
                                                _emalloc_192()
                                            } else if ::core::mem::size_of::<berval>() as usize
                                                <= 224 as usize
                                            {
                                                _emalloc_224()
                                            } else if ::core::mem::size_of::<berval>() as usize
                                                <= 256 as usize
                                            {
                                                _emalloc_256()
                                            } else if ::core::mem::size_of::<berval>() as usize
                                                <= 320 as usize
                                            {
                                                _emalloc_320()
                                            } else if ::core::mem::size_of::<berval>() as usize
                                                <= 384 as usize
                                            {
                                                _emalloc_384()
                                            } else if ::core::mem::size_of::<berval>() as usize
                                                <= 448 as usize
                                            {
                                                _emalloc_448()
                                            } else if ::core::mem::size_of::<berval>() as usize
                                                <= 512 as usize
                                            {
                                                _emalloc_512()
                                            } else if ::core::mem::size_of::<berval>() as usize
                                                <= 640 as usize
                                            {
                                                _emalloc_640()
                                            } else if ::core::mem::size_of::<berval>() as usize
                                                <= 768 as usize
                                            {
                                                _emalloc_768()
                                            } else if ::core::mem::size_of::<berval>() as usize
                                                <= 896 as usize
                                            {
                                                _emalloc_896()
                                            } else if ::core::mem::size_of::<berval>() as usize
                                                <= 1024 as usize
                                            {
                                                _emalloc_1024()
                                            } else if ::core::mem::size_of::<berval>() as usize
                                                <= 1280 as usize
                                            {
                                                _emalloc_1280()
                                            } else if ::core::mem::size_of::<berval>() as usize
                                                <= 1536 as usize
                                            {
                                                _emalloc_1536()
                                            } else if ::core::mem::size_of::<berval>() as usize
                                                <= 1792 as usize
                                            {
                                                _emalloc_1792()
                                            } else if ::core::mem::size_of::<berval>() as usize
                                                <= 2048 as usize
                                            {
                                                _emalloc_2048()
                                            } else if ::core::mem::size_of::<berval>() as usize
                                                <= 2560 as usize
                                            {
                                                _emalloc_2560()
                                            } else if ::core::mem::size_of::<berval>() as usize
                                                <= 3072 as usize
                                            {
                                                _emalloc_3072()
                                            } else if ::core::mem::size_of::<berval>() as usize
                                                <= ZEND_MM_MAX_LARGE_SIZE
                                            {
                                                _emalloc_large(::core::mem::size_of::<berval>() as size_t)
                                            } else {
                                                _emalloc_huge(::core::mem::size_of::<berval>() as size_t)
                                            }
                                        } else {
                                            _emalloc(::core::mem::size_of::<berval>() as size_t)
                                        }) as *mut berval;
                                        let ref mut fresh26 = (**(**ldap_mods
                                            .offset(attribute_index as isize))
                                            .mod_vals
                                            .modv_bvals
                                            .offset(attribute_value_index as isize))
                                            .bv_val;
                                        *fresh26 = &raw mut (*value_0).val
                                            as *mut ::core::ffi::c_char;
                                        (**(**ldap_mods.offset(attribute_index as isize))
                                            .mod_vals
                                            .modv_bvals
                                            .offset(attribute_value_index as isize))
                                            .bv_len = (*value_0).len as ber_len_t;
                                        attribute_value_index = attribute_value_index
                                            .wrapping_add(1);
                                    }
                                }
                                _z_0 = (_z_0 as *mut ::core::ffi::c_char)
                                    .offset(_size_0 as isize) as *mut zval;
                                _count_0 = _count_0.wrapping_sub(1);
                            }
                            let ref mut fresh27 = *(**ldap_mods
                                .offset(attribute_index as isize))
                                .mod_vals
                                .modv_bvals
                                .offset(num_values as isize);
                            *fresh27 = ::core::ptr::null_mut::<berval>();
                        }
                        current_block = 18104233774012731761;
                    }
                }
                match current_block {
                    2891135413264362348 => {}
                    _ => {
                        attribute_index = attribute_index.wrapping_add(1);
                    }
                }
            }
        }
        _count = _count.wrapping_sub(1);
    }
    match current_block {
        8225018548522317130 => {
            let ref mut fresh28 = *ldap_mods.offset(num_attribs as isize);
            *fresh28 = ::core::ptr::null_mut::<LDAPMod>();
            if php_zend_type_core::ptr_is_present(server_controls_ht.is_null()) {
                lserverctrls = php_ldap_controls_from_array(
                    (*ld).link,
                    server_controls_ht,
                    4 as uint32_t,
                );
                if php_zend_type_core::ptr_is_absent(lserverctrls.is_null()) {
                    (*return_value).u1.type_info = IS_FALSE as uint32_t;
                    current_block = 3241500553931835316;
                } else {
                    current_block = 7728257318064351663;
                }
            } else {
                current_block = 7728257318064351663;
            }
            match current_block {
                3241500553931835316 => {}
                _ => {
                    ldap_status_code = LDAP_SUCCESS;
                    msgid = 0;
                    if is_full_add {
                        if ext {
                            ldap_status_code = ldap_add_ext(
                                (*ld).link,
                                dn,
                                ldap_mods,
                                lserverctrls,
                                ::core::ptr::null_mut::<*mut LDAPControl>(),
                                &raw mut msgid,
                            );
                        } else {
                            ldap_status_code = ldap_add_ext_s(
                                (*ld).link,
                                dn,
                                ldap_mods,
                                lserverctrls,
                                ::core::ptr::null_mut::<*mut LDAPControl>(),
                            );
                        }
                        if ldap_status_code != LDAP_SUCCESS {
                            php_error_docref(
                                ::core::ptr::null::<::core::ffi::c_char>(),
                                E_WARNING,
                                b"Add: %s\0" as *const u8 as *const ::core::ffi::c_char,
                                ldap_err2string(ldap_status_code),
                            );
                            (*return_value).u1.type_info = IS_FALSE as uint32_t;
                        } else if ext {
                            ldap_status_code = ldap_result(
                                (*ld).link,
                                msgid,
                                1 as ::core::ffi::c_int,
                                ::core::ptr::null_mut::<timeval>(),
                                &raw mut ldap_res,
                            );
                            if ldap_status_code == -(1 as ::core::ffi::c_int) {
                                php_error_docref(
                                    ::core::ptr::null::<::core::ffi::c_char>(),
                                    E_WARNING,
                                    b"Add operation failed\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                );
                                (*return_value).u1.type_info = IS_FALSE as uint32_t;
                            } else {
                                object_init_ex(return_value, ldap_result_ce);
                                result = ldap_result_from_obj(
                                    (*return_value).value.obj as *mut zend_object,
                                );
                                (*result).result = ldap_res;
                            }
                        } else {
                            (*return_value).u1.type_info = IS_TRUE as uint32_t;
                        }
                    } else {
                        if ext {
                            ldap_status_code = ldap_modify_ext(
                                (*ld).link,
                                dn,
                                ldap_mods,
                                lserverctrls,
                                ::core::ptr::null_mut::<*mut LDAPControl>(),
                                &raw mut msgid,
                            );
                        } else {
                            ldap_status_code = ldap_modify_ext_s(
                                (*ld).link,
                                dn,
                                ldap_mods,
                                lserverctrls,
                                ::core::ptr::null_mut::<*mut LDAPControl>(),
                            );
                        }
                        if ldap_status_code != LDAP_SUCCESS {
                            php_error_docref(
                                ::core::ptr::null::<::core::ffi::c_char>(),
                                E_WARNING,
                                b"Modify: %s\0" as *const u8 as *const ::core::ffi::c_char,
                                ldap_err2string(ldap_status_code),
                            );
                            (*return_value).u1.type_info = IS_FALSE as uint32_t;
                        } else if ext {
                            ldap_status_code = ldap_result(
                                (*ld).link,
                                msgid,
                                1 as ::core::ffi::c_int,
                                ::core::ptr::null_mut::<timeval>(),
                                &raw mut ldap_res,
                            );
                            if ldap_status_code == -(1 as ::core::ffi::c_int) {
                                php_error_docref(
                                    ::core::ptr::null::<::core::ffi::c_char>(),
                                    E_WARNING,
                                    b"Modify operation failed\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                );
                                (*return_value).u1.type_info = IS_FALSE as uint32_t;
                            } else {
                                object_init_ex(return_value, ldap_result_ce);
                                result = ldap_result_from_obj(
                                    (*return_value).value.obj as *mut zend_object,
                                );
                                (*result).result = ldap_res;
                            }
                        } else {
                            (*return_value).u1.type_info = IS_TRUE as uint32_t;
                        }
                    }
                }
            }
        }
        _ => {}
    }
    let mut ptr: *mut *mut LDAPMod = ldap_mods;
    while php_zend_type_core::ptr_is_present((*ptr).is_null()) {
        let mut mod_0: *mut LDAPMod = *ptr;
        if php_zend_type_core::ptr_is_present((*mod_0).mod_vals.modv_bvals.is_null()) {
            let mut bval_ptr: *mut *mut berval = (*mod_0).mod_vals.modv_bvals;
            while php_zend_type_core::ptr_is_present((*bval_ptr).is_null()) {
                let mut bval: *mut berval = *bval_ptr;
                php_ldap_zend_string_release_from_char_pointer((*bval).bv_val);
                _efree(bval as *mut ::core::ffi::c_void);
                bval_ptr = bval_ptr.offset(1);
            }
            _efree((*mod_0).mod_vals.modv_bvals as *mut ::core::ffi::c_void);
        }
        _efree(mod_0 as *mut ::core::ffi::c_void);
        ptr = ptr.offset(1);
    }
    _efree(ldap_mods as *mut ::core::ffi::c_void);
    if php_zend_type_core::ptr_is_present(lserverctrls.is_null()) {
        _php_ldap_controls_free(&raw mut lserverctrls);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zif_ldap_add(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    php_ldap_do_modify(execute_data, return_value, PHP_LD_FULL_ADD, false_0 != 0);
}
#[no_mangle]
pub unsafe extern "C" fn zif_ldap_add_ext(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    php_ldap_do_modify(execute_data, return_value, PHP_LD_FULL_ADD, true_0 != 0);
}
#[no_mangle]
pub unsafe extern "C" fn zif_ldap_mod_replace(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    php_ldap_do_modify(execute_data, return_value, LDAP_MOD_REPLACE, false_0 != 0);
}
#[no_mangle]
pub unsafe extern "C" fn zif_ldap_mod_replace_ext(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    php_ldap_do_modify(execute_data, return_value, LDAP_MOD_REPLACE, true_0 != 0);
}
#[no_mangle]
pub unsafe extern "C" fn zif_ldap_mod_add(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    php_ldap_do_modify(execute_data, return_value, LDAP_MOD_ADD, false_0 != 0);
}
#[no_mangle]
pub unsafe extern "C" fn zif_ldap_mod_add_ext(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    php_ldap_do_modify(execute_data, return_value, LDAP_MOD_ADD, true_0 != 0);
}
#[no_mangle]
pub unsafe extern "C" fn zif_ldap_mod_del(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    php_ldap_do_modify(execute_data, return_value, LDAP_MOD_DELETE, false_0 != 0);
}
#[no_mangle]
pub unsafe extern "C" fn zif_ldap_mod_del_ext(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    php_ldap_do_modify(execute_data, return_value, LDAP_MOD_DELETE, true_0 != 0);
}
unsafe extern "C" fn php_ldap_do_delete(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut ext: bool,
) {
    let mut current_block: u64;
    let mut link: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut server_controls_ht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut ld: *mut ldap_linkdata = ::core::ptr::null_mut::<ldap_linkdata>();
    let mut lserverctrls: *mut *mut LDAPControl = ::core::ptr::null_mut::<
        *mut LDAPControl,
    >();
    let mut dn: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut rc: ::core::ffi::c_int = 0;
    let mut msgid: ::core::ffi::c_int = 0;
    let mut dn_len: size_t = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"Op|h!\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut link,
        ldap_link_ce,
        &raw mut dn,
        &raw mut dn_len,
        &raw mut server_controls_ht,
    ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int
    {
        return;
    }
    ld = ldap_link_from_obj((*link).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*ld).link.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"LDAP connection has already been closed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::ptr_is_present(server_controls_ht.is_null()) {
        lserverctrls = php_ldap_controls_from_array(
            (*ld).link,
            server_controls_ht,
            3 as uint32_t,
        );
        if php_zend_type_core::ptr_is_absent(lserverctrls.is_null()) {
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            current_block = 776057836270815106;
        } else {
            current_block = 12147880666119273379;
        }
    } else {
        current_block = 12147880666119273379;
    }
    match current_block {
        12147880666119273379 => {
            if ext {
                rc = ldap_delete_ext(
                    (*ld).link,
                    dn,
                    lserverctrls,
                    ::core::ptr::null_mut::<*mut LDAPControl>(),
                    &raw mut msgid,
                );
            } else {
                rc = ldap_delete_ext_s(
                    (*ld).link,
                    dn,
                    lserverctrls,
                    ::core::ptr::null_mut::<*mut LDAPControl>(),
                );
            }
            if rc != LDAP_SUCCESS {
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_WARNING,
                    b"Delete: %s\0" as *const u8 as *const ::core::ffi::c_char,
                    ldap_err2string(rc),
                );
                (*return_value).u1.type_info = IS_FALSE as uint32_t;
            } else if ext {
                let mut ldap_res: *mut LDAPMessage = ::core::ptr::null_mut::<
                    LDAPMessage,
                >();
                rc = ldap_result(
                    (*ld).link,
                    msgid,
                    1 as ::core::ffi::c_int,
                    ::core::ptr::null_mut::<timeval>(),
                    &raw mut ldap_res,
                );
                if rc == -(1 as ::core::ffi::c_int) {
                    php_error_docref(
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        E_WARNING,
                        b"Delete operation failed\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    (*return_value).u1.type_info = IS_FALSE as uint32_t;
                } else {
                    object_init_ex(return_value, ldap_result_ce);
                    let mut result: *mut ldap_resultdata = ldap_result_from_obj(
                        (*return_value).value.obj as *mut zend_object,
                    );
                    (*result).result = ldap_res;
                }
            } else {
                (*return_value).u1.type_info = IS_TRUE as uint32_t;
            }
        }
        _ => {}
    }
    if php_zend_type_core::ptr_is_present(lserverctrls.is_null()) {
        _php_ldap_controls_free(&raw mut lserverctrls);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zif_ldap_delete(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    php_ldap_do_delete(execute_data, return_value, false_0 != 0);
}
#[no_mangle]
pub unsafe extern "C" fn zif_ldap_delete_ext(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    php_ldap_do_delete(execute_data, return_value, true_0 != 0);
}
#[no_mangle]
pub unsafe extern "C" fn zif_ldap_modify_batch(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut ldap_status: ::core::ffi::c_int = 0;
    let mut current_block: u64;
    let mut link: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut dn: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut dn_len: size_t = 0;
    let mut modifications: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut server_controls_ht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut lserverctrls: *mut *mut LDAPControl = ::core::ptr::null_mut::<
        *mut LDAPControl,
    >();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"Oph/|h!\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut link,
        ldap_link_ce,
        &raw mut dn,
        &raw mut dn_len,
        &raw mut modifications,
        &raw mut server_controls_ht,
    ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int
    {
        return;
    }
    let mut ld: *mut ldap_linkdata = ldap_link_from_obj(
        (*link).value.obj as *mut zend_object,
    );
    if php_zend_type_core::ptr_is_absent((*ld).link.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"LDAP connection has already been closed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if zend_hash_num_elements(modifications) == 0 as uint32_t {
        zend_argument_must_not_be_empty_error(3 as uint32_t);
        return;
    }
    if !php_ldap_is_numerically_indexed_array(modifications) {
        zend_argument_value_error(
            3 as uint32_t,
            b"must be an array with numeric keys\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    let mut modification_zv: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut __ht: *const HashTable = modifications;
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
        if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int)))
        {
            modification_zv = _z;
            if (zval_get_type(modification_zv) as ::core::ffi::c_int
                == 10 as ::core::ffi::c_int)
            {
                modification_zv = &raw mut (*(*modification_zv).value.ref_0).val
                    as *mut zval;
            }
            if zval_get_type(modification_zv) as ::core::ffi::c_int != IS_ARRAY {
                zend_argument_type_error(
                    3 as uint32_t,
                    b"must only contain arrays\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                return;
            }
            let mut __zv: *mut zval = modification_zv;
            let mut _arr: *mut zend_array = (*__zv).value.arr as *mut zend_array;
            if (zend_gc_refcount(&raw mut (*_arr).gc) > 1 as uint32_t)
            {
                let mut __arr: *mut zend_array = zend_array_dup(_arr) as *mut zend_array;
                let mut __z: *mut zval = __zv;
                (*__z).value.arr = __arr as *mut zend_array;
                (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
                zend_gc_try_delref(&raw mut (*_arr).gc);
            }
            let mut modification: *const HashTable = (*modification_zv).value.arr;
            let mut modification_size: uint32_t = zend_hash_num_elements(modification);
            if modification_size != 2 as uint32_t && modification_size != 3 as uint32_t {
                zend_argument_value_error(
                    3 as uint32_t,
                    b"a modification entry must only contain the keys \"attrib\", \"modtype\", and \"values\"\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
                return;
            }
            let mut attrib: *const zval = zend_hash_str_find(
                modification,
                LDAP_MODIFY_BATCH_ATTRIB.as_ptr(),
                strlen(LDAP_MODIFY_BATCH_ATTRIB.as_ptr()),
            );
            if php_zend_type_core::ptr_is_absent(attrib.is_null()) {
                zend_argument_value_error(
                    3 as uint32_t,
                    b"a modification entry must contain the \"attrib\" option\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
                return;
            }
            if (zval_get_type(attrib) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
            {
                attrib = &raw mut (*(*attrib).value.ref_0).val;
            }
            if (zval_get_type(attrib) as ::core::ffi::c_int != 6 as ::core::ffi::c_int)
            {
                zend_argument_type_error(
                    3 as uint32_t,
                    b"the value for option \"attrib\" must be of type string, %s given\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    zend_zval_value_name(attrib),
                );
                return;
            }
            if zend_str_has_nul_byte((*attrib).value.str_0) {
                zend_argument_value_error(
                    3 as uint32_t,
                    b"the value for option \"attrib\" must not contain null bytes\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
                return;
            }
            let mut modtype_zv: *const zval = zend_hash_str_find(
                modification,
                LDAP_MODIFY_BATCH_MODTYPE.as_ptr(),
                strlen(LDAP_MODIFY_BATCH_MODTYPE.as_ptr()),
            );
            if php_zend_type_core::ptr_is_absent(modtype_zv.is_null()) {
                zend_argument_value_error(
                    3 as uint32_t,
                    b"a modification entry must contain the \"modtype\" option\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
                return;
            }
            if (zval_get_type(modtype_zv) as ::core::ffi::c_int
                == 10 as ::core::ffi::c_int)
            {
                modtype_zv = &raw mut (*(*modtype_zv).value.ref_0).val;
            }
            if (zval_get_type(modtype_zv) as ::core::ffi::c_int
                != 4 as ::core::ffi::c_int)
            {
                zend_argument_type_error(
                    3 as uint32_t,
                    b"the value for option \"modtype\" must be of type int, %s given\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    zend_zval_value_name(modtype_zv),
                );
                return;
            }
            let mut modtype: zend_long = (*modtype_zv).value.lval;
            if modtype != LDAP_MODIFY_BATCH_ADD as zend_long
                && modtype != LDAP_MODIFY_BATCH_REMOVE as zend_long
                && modtype != LDAP_MODIFY_BATCH_REPLACE as zend_long
                && modtype != LDAP_MODIFY_BATCH_REMOVE_ALL as zend_long
            {
                zend_argument_value_error(
                    3 as uint32_t,
                    b"the value for option \"modtype\" must be LDAP_MODIFY_BATCH_ADD, LDAP_MODIFY_BATCH_REMOVE, LDAP_MODIFY_BATCH_REPLACE, or LDAP_MODIFY_BATCH_REMOVE_ALL\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
                return;
            }
            if modtype == LDAP_MODIFY_BATCH_REMOVE_ALL as zend_long
                && modification_size == 3 as uint32_t
            {
                zend_argument_value_error(
                    3 as uint32_t,
                    b"a modification entry must not contain the \"values\" option when option \"modtype\" is LDAP_MODIFY_BATCH_REMOVE_ALL\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
                return;
            }
            let mut modification_values_zv: *mut zval = zend_hash_str_find(
                modification,
                LDAP_MODIFY_BATCH_VALUES.as_ptr(),
                strlen(LDAP_MODIFY_BATCH_VALUES.as_ptr()),
            ) as *mut zval;
            if php_zend_type_core::ptr_is_absent(modification_values_zv.is_null()) {
                if modtype != LDAP_MODIFY_BATCH_REMOVE_ALL as zend_long {
                    zend_argument_value_error(
                        3 as uint32_t,
                        b"a modification entry must contain the \"values\" option when the \"modtype\" option is not LDAP_MODIFY_BATCH_REMOVE_ALL\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    return;
                }
            } else {
                if (zval_get_type(modification_values_zv) as ::core::ffi::c_int
                    == 10 as ::core::ffi::c_int) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
                {
                    modification_values_zv = &raw mut (*(*modification_values_zv)
                        .value
                        .ref_0)
                        .val as *mut zval;
                }
                if zval_get_type(modification_values_zv) as ::core::ffi::c_int
                    != IS_ARRAY
                {
                    zend_argument_type_error(
                        3 as uint32_t,
                        b"the value for option \"values\" must be of type array, %s given\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        zend_zval_value_name(modification_values_zv),
                    );
                    return;
                }
                let mut __zv_0: *mut zval = modification_values_zv;
                let mut _arr_0: *mut zend_array = (*__zv_0).value.arr as *mut zend_array;
                if (zend_gc_refcount(&raw mut (*_arr_0).gc) > 1 as uint32_t)
                {
                    let mut __arr_0: *mut zend_array = zend_array_dup(_arr_0)
                        as *mut zend_array;
                    let mut __z_0: *mut zval = __zv_0;
                    (*__z_0).value.arr = __arr_0 as *mut zend_array;
                    (*__z_0).u1.type_info = IS_ARRAY_EX as uint32_t;
                    zend_gc_try_delref(&raw mut (*_arr_0).gc);
                }
                let mut modification_values: *const HashTable = (*modification_values_zv)
                    .value
                    .arr;
                let mut num_modvals: uint32_t = zend_hash_num_elements(
                    modification_values,
                );
                if php_zend_type_core::value_is_zero(num_modvals) {
                    zend_argument_value_error(
                        3 as uint32_t,
                        b"the value for option \"values\" must not be empty\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    return;
                }
                if !php_ldap_is_numerically_indexed_array(
                    modification_values as *const zend_array,
                ) {
                    zend_argument_value_error(
                        3 as uint32_t,
                        b"the value for option \"values\" must be an array with numeric keys\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    return;
                }
            }
        }
        _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize) as *mut zval;
        _count = _count.wrapping_sub(1);
    }
    if php_zend_type_core::ptr_is_present(server_controls_ht.is_null()) {
        lserverctrls = php_ldap_controls_from_array(
            (*ld).link,
            server_controls_ht,
            4 as uint32_t,
        );
        if php_zend_type_core::ptr_is_absent(lserverctrls.is_null()) {
            _php_ldap_controls_free(&raw mut lserverctrls);
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        }
    }
    let mut num_mods: uint32_t = zend_hash_num_elements(modifications);
    let mut ldap_mods: *mut *mut LDAPMod = _safe_emalloc(
        num_mods.wrapping_add(1 as uint32_t) as size_t,
        ::core::mem::size_of::<*mut LDAPMod>() as size_t,
        0 as size_t,
    ) as *mut *mut LDAPMod;
    let mut modification_index: zend_ulong = 0 as zend_ulong;
    let mut __ht_0: *const HashTable = modifications;
    let mut _count_0: uint32_t = (*__ht_0).nNumUsed;
    let mut _size_0: size_t = (::core::mem::size_of::<zval>() as size_t)
        .wrapping_add(
            ((!(*__ht_0).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t)
                .wrapping_mul(
                    (::core::mem::size_of::<Bucket>() as size_t)
                        .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                        .wrapping_div(HASH_FLAG_PACKED as size_t),
                ),
        );
    let mut _z_0: *mut zval = (*__ht_0).c2rust_unnamed.arPacked as *mut zval;
    's_791: loop {
        if !(php_zend_type_core::value_is_positive(_count_0)) {
            current_block = 8412687842335742373;
            break;
        }
        if !((php_zend_type_core::value_is_zero(zval_get_type(_z_0) as ::core::ffi::c_int)))
        {
            modification_zv = _z_0;
            let ref mut fresh29 = *ldap_mods.offset(modification_index as isize);
            *fresh29 = _safe_emalloc(
                1 as size_t,
                ::core::mem::size_of::<LDAPMod>() as size_t,
                0 as size_t,
            ) as *mut LDAPMod;
            let mut attrib_zv: *mut zval = zend_hash_str_find_deref(
                (*modification_zv).value.arr,
                LDAP_MODIFY_BATCH_ATTRIB.as_ptr(),
                strlen(LDAP_MODIFY_BATCH_ATTRIB.as_ptr()),
            ) as *mut zval;
            let mut modtype_zv_0: *mut zval = zend_hash_str_find_deref(
                (*modification_zv).value.arr,
                LDAP_MODIFY_BATCH_MODTYPE.as_ptr(),
                strlen(LDAP_MODIFY_BATCH_MODTYPE.as_ptr()),
            ) as *mut zval;
            let mut modification_values_0: *mut zval = zend_hash_str_find_deref(
                (*modification_zv).value.arr,
                LDAP_MODIFY_BATCH_VALUES.as_ptr(),
                strlen(LDAP_MODIFY_BATCH_VALUES.as_ptr()),
            ) as *mut zval;
            let mut ldap_operation: ::core::ffi::c_int = 0;
            match (*modtype_zv_0).value.lval {
                1 => {
                    ldap_operation = LDAP_MOD_ADD;
                }
                2 | 18 => {
                    ldap_operation = LDAP_MOD_DELETE;
                }
                3 => {
                    ldap_operation = LDAP_MOD_REPLACE;
                }
                _ => {
                    unreachable!();
                }
            }
            (**ldap_mods.offset(modification_index as isize)).mod_op = ldap_operation
                | LDAP_MOD_BVALUES;
            let ref mut fresh30 = (**ldap_mods.offset(modification_index as isize))
                .mod_type;
            *fresh30 = _estrndup(
                &raw mut (*(*attrib_zv).value.str_0).val as *mut ::core::ffi::c_char,
                (*(*attrib_zv).value.str_0).len,
            );
            if (*modtype_zv_0).value.lval == LDAP_MODIFY_BATCH_REMOVE_ALL as zend_long {
                let ref mut fresh31 = (**ldap_mods.offset(modification_index as isize))
                    .mod_vals
                    .modv_bvals;
                *fresh31 = ::core::ptr::null_mut::<*mut berval>();
            } else {
                let mut num_modification_values: uint32_t = zend_hash_num_elements(
                    (*modification_values_0).value.arr,
                );
                let ref mut fresh32 = (**ldap_mods.offset(modification_index as isize))
                    .mod_vals
                    .modv_bvals;
                *fresh32 = _safe_emalloc(
                    num_modification_values.wrapping_add(1 as uint32_t) as size_t,
                    ::core::mem::size_of::<*mut berval>() as size_t,
                    0 as size_t,
                ) as *mut *mut berval;
                let mut value_index: zend_ulong = 0 as zend_ulong;
                let mut modification_value_zv: *mut zval = ::core::ptr::null_mut::<
                    zval,
                >();
                let mut __ht_1: *const HashTable = (*modification_values_0).value.arr;
                let mut _count_1: uint32_t = (*__ht_1).nNumUsed;
                let mut _size_1: size_t = (::core::mem::size_of::<zval>() as size_t)
                    .wrapping_add(
                        ((!(*__ht_1).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t)
                            .wrapping_mul(
                                (::core::mem::size_of::<Bucket>() as size_t)
                                    .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                                    .wrapping_div(HASH_FLAG_PACKED as size_t),
                            ),
                    );
                let mut _z_1: *mut zval = (*__ht_1).c2rust_unnamed.arPacked as *mut zval;
                while php_zend_type_core::value_is_positive(_count_1) {
                    if !((zval_get_type(_z_1) as ::core::ffi::c_int
                        == 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                        as ::core::ffi::c_long != 0)
                    {
                        modification_value_zv = _z_1;
                        let mut modval: *mut zend_string = zval_get_string(
                            modification_value_zv as *mut zval,
                        );
                        if php_zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
                            (*return_value).u1.type_info = IS_FALSE as uint32_t;
                            let ref mut fresh33 = *(**ldap_mods
                                .offset(modification_index as isize))
                                .mod_vals
                                .modv_bvals
                                .offset(value_index as isize);
                            *fresh33 = ::core::ptr::null_mut::<berval>();
                            num_mods = modification_index.wrapping_add(1 as zend_ulong)
                                as uint32_t;
                            current_block = 9289952902818297679;
                            break 's_791;
                        } else {
                            let ref mut fresh34 = *(**ldap_mods
                                .offset(modification_index as isize))
                                .mod_vals
                                .modv_bvals
                                .offset(value_index as isize);
                            *fresh34 = _safe_emalloc(
                                1 as size_t,
                                ::core::mem::size_of::<berval>() as size_t,
                                0 as size_t,
                            ) as *mut berval;
                            (**(**ldap_mods.offset(modification_index as isize))
                                .mod_vals
                                .modv_bvals
                                .offset(value_index as isize))
                                .bv_len = (*modval).len as ber_len_t;
                            let ref mut fresh35 = (**(**ldap_mods
                                .offset(modification_index as isize))
                                .mod_vals
                                .modv_bvals
                                .offset(value_index as isize))
                                .bv_val;
                            *fresh35 = _estrndup(
                                &raw mut (*modval).val as *mut ::core::ffi::c_char,
                                (*modval).len,
                            );
                            zend_string_release(modval as *mut zend_string);
                            value_index = value_index.wrapping_add(1);
                        }
                    }
                    _z_1 = (_z_1 as *mut ::core::ffi::c_char).offset(_size_1 as isize)
                        as *mut zval;
                    _count_1 = _count_1.wrapping_sub(1);
                }
                let ref mut fresh36 = *(**ldap_mods.offset(modification_index as isize))
                    .mod_vals
                    .modv_bvals
                    .offset(num_modification_values as isize);
                *fresh36 = ::core::ptr::null_mut::<berval>();
            }
            modification_index = modification_index.wrapping_add(1);
        }
        _z_0 = (_z_0 as *mut ::core::ffi::c_char).offset(_size_0 as isize) as *mut zval;
        _count_0 = _count_0.wrapping_sub(1);
    }
    match current_block {
        8412687842335742373 => {
            let ref mut fresh37 = *ldap_mods.offset(num_mods as isize);
            *fresh37 = ::core::ptr::null_mut::<LDAPMod>();
            ldap_status = ldap_modify_ext_s(
                (*ld).link,
                dn,
                ldap_mods,
                lserverctrls,
                ::core::ptr::null_mut::<*mut LDAPControl>(),
            );
            if ldap_status != LDAP_SUCCESS {
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_WARNING,
                    b"Batch Modify: %s\0" as *const u8 as *const ::core::ffi::c_char,
                    ldap_err2string(ldap_status),
                );
                (*return_value).u1.type_info = IS_FALSE as uint32_t;
            } else {
                (*return_value).u1.type_info = IS_TRUE as uint32_t;
            }
        }
        _ => {}
    }
    let mut i: uint32_t = 0 as uint32_t;
    while i < num_mods {
        _efree((**ldap_mods.offset(i as isize)).mod_type as *mut ::core::ffi::c_void);
        if !(**ldap_mods.offset(i as isize)).mod_vals.modv_bvals.is_null() {
            let mut j: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
            while !(*(**ldap_mods.offset(i as isize))
                .mod_vals
                .modv_bvals
                .offset(j as isize))
                .is_null()
            {
                _efree(
                    (**(**ldap_mods.offset(i as isize))
                        .mod_vals
                        .modv_bvals
                        .offset(j as isize))
                        .bv_val as *mut ::core::ffi::c_void,
                );
                _efree(
                    *(**ldap_mods.offset(i as isize))
                        .mod_vals
                        .modv_bvals
                        .offset(j as isize) as *mut ::core::ffi::c_void,
                );
                j += 1;
            }
            _efree(
                (**ldap_mods.offset(i as isize)).mod_vals.modv_bvals
                    as *mut ::core::ffi::c_void,
            );
        }
        _efree(*ldap_mods.offset(i as isize) as *mut ::core::ffi::c_void);
        i = i.wrapping_add(1);
    }
    _efree(ldap_mods as *mut ::core::ffi::c_void);
    if php_zend_type_core::ptr_is_present(lserverctrls.is_null()) {
        _php_ldap_controls_free(&raw mut lserverctrls);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zif_ldap_errno(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut link: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut ld: *mut ldap_linkdata = ::core::ptr::null_mut::<ldap_linkdata>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"O\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut link,
        ldap_link_ce,
    ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int
    {
        return;
    }
    ld = ldap_link_from_obj((*link).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*ld).link.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"LDAP connection has already been closed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = _get_lderrno((*ld).link) as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_ldap_err2str(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut perrno: zend_long = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut perrno,
    ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int
    {
        return;
    }
    let mut _s: *const ::core::ffi::c_char = ldap_err2string(
        perrno as ::core::ffi::c_int,
    );
    let mut __z: *mut zval = return_value;
    let mut __s: *mut zend_string = zend_string_init(
        _s,
        strlen(_s),
        false,
    ) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_ldap_error(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut link: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut ld: *mut ldap_linkdata = ::core::ptr::null_mut::<ldap_linkdata>();
    let mut ld_errno: ::core::ffi::c_int = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"O\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut link,
        ldap_link_ce,
    ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int
    {
        return;
    }
    ld = ldap_link_from_obj((*link).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*ld).link.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"LDAP connection has already been closed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    ld_errno = _get_lderrno((*ld).link);
    let mut _s: *const ::core::ffi::c_char = ldap_err2string(ld_errno);
    let mut __z: *mut zval = return_value;
    let mut __s: *mut zend_string = zend_string_init(
        _s,
        strlen(_s),
        false,
    ) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_ldap_compare(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut current_block: u64;
    let mut link: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut dn: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut attr: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut dn_len: size_t = 0;
    let mut attr_len: size_t = 0;
    let mut server_controls_ht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut ld: *mut ldap_linkdata = ::core::ptr::null_mut::<ldap_linkdata>();
    let mut lserverctrls: *mut *mut LDAPControl = ::core::ptr::null_mut::<
        *mut LDAPControl,
    >();
    let mut ldap_errno: ::core::ffi::c_int = 0;
    let mut lvalue: berval = berval {
        bv_len: 0,
        bv_val: ::core::ptr::null_mut::<::core::ffi::c_char>(),
    };
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"Opps|h!\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut link,
        ldap_link_ce,
        &raw mut dn,
        &raw mut dn_len,
        &raw mut attr,
        &raw mut attr_len,
        &raw mut lvalue.bv_val,
        &raw mut lvalue.bv_len,
        &raw mut server_controls_ht,
    ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int
    {
        return;
    }
    ld = ldap_link_from_obj((*link).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*ld).link.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"LDAP connection has already been closed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::ptr_is_present(server_controls_ht.is_null()) {
        lserverctrls = php_ldap_controls_from_array(
            (*ld).link,
            server_controls_ht,
            5 as uint32_t,
        );
        if php_zend_type_core::ptr_is_absent(lserverctrls.is_null()) {
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            current_block = 16436787438772480735;
        } else {
            current_block = 5601891728916014340;
        }
    } else {
        current_block = 5601891728916014340;
    }
    match current_block {
        5601891728916014340 => {
            ldap_errno = ldap_compare_ext_s(
                (*ld).link,
                dn,
                attr,
                &raw mut lvalue,
                lserverctrls,
                ::core::ptr::null_mut::<*mut LDAPControl>(),
            );
            match ldap_errno {
                LDAP_COMPARE_TRUE => {
                    (*return_value).u1.type_info = IS_TRUE as uint32_t;
                }
                LDAP_COMPARE_FALSE => {
                    (*return_value).u1.type_info = IS_FALSE as uint32_t;
                }
                _ => {
                    php_error_docref(
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        E_WARNING,
                        b"Compare: %s\0" as *const u8 as *const ::core::ffi::c_char,
                        ldap_err2string(ldap_errno),
                    );
                    let mut __z: *mut zval = return_value;
                    (*__z).value.lval = -(1 as ::core::ffi::c_int) as zend_long;
                    (*__z).u1.type_info = IS_LONG as uint32_t;
                }
            }
        }
        _ => {}
    }
    if php_zend_type_core::ptr_is_present(lserverctrls.is_null()) {
        _php_ldap_controls_free(&raw mut lserverctrls);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zif_ldap_get_option(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut link: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut retval: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut ld: *mut ldap_linkdata = ::core::ptr::null_mut::<ldap_linkdata>();
    let mut option: zend_long = 0;
    let mut ldap: *mut LDAP = ::core::ptr::null_mut::<LDAP>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"O!lz\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut link,
        ldap_link_ce,
        &raw mut option,
        &raw mut retval,
    ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int
    {
        return;
    }
    if php_zend_type_core::ptr_is_absent(link.is_null()) {
        ldap = ::core::ptr::null_mut::<LDAP>();
    } else {
        ld = ldap_link_from_obj((*link).value.obj as *mut zend_object);
        if php_zend_type_core::ptr_is_absent((*ld).link.is_null()) {
            zend_throw_error(
                ::core::ptr::null_mut::<zend_class_entry>(),
                b"LDAP connection has already been closed\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return;
        }
        ldap = (*ld).link;
    }
    match option {
        2 | 3 | 4 | 17 | 49 | 8 | 9 | 24843 | 24582 | 24587 | 24583 | 24603 | 25344
        | 25345 | 25346 => {
            let mut val: ::core::ffi::c_int = 0;
            if ldap_get_option(
                ldap,
                option as ::core::ffi::c_int,
                &raw mut val as *mut ::core::ffi::c_void,
            ) != 0
            {
                (*return_value).u1.type_info = IS_FALSE as uint32_t;
                return;
            }
            let mut current_block_38: u64;
            let mut _zv: *mut zval = retval;
            if true
                || (zval_get_type(_zv) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
            {
                let mut ref_0: *mut zend_reference = (*_zv).value.ref_0;
                if php_zend_type_core::ptr_is_present((*ref_0).sources.ptr.is_null()) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
                {
                    zend_try_assign_typed_ref_long(ref_0, val as zend_long);
                    current_block_38 = 11048769245176032998;
                } else {
                    _zv = &raw mut (*ref_0).val as *mut zval;
                    current_block_38 = 2891135413264362348;
                }
            } else {
                current_block_38 = 2891135413264362348;
            }
            match current_block_38 {
                2891135413264362348 => {
                    zval_ptr_safe_dtor(_zv as *mut zval);
                    let mut __z: *mut zval = _zv;
                    (*__z).value.lval = val as zend_long;
                    (*__z).u1.type_info = IS_LONG as uint32_t;
                }
                _ => {}
            }
        }
        20485 => {
            let mut timeout: *mut timeval = ::core::ptr::null_mut::<timeval>();
            if ldap_get_option(
                ldap,
                LDAP_OPT_NETWORK_TIMEOUT,
                &raw mut timeout as *mut ::core::ffi::c_void,
            ) != 0
            {
                if php_zend_type_core::ptr_is_present(timeout.is_null()) {
                    ldap_memfree(timeout as *mut ::core::ffi::c_void);
                }
                (*return_value).u1.type_info = IS_FALSE as uint32_t;
                return;
            }
            if php_zend_type_core::ptr_is_absent(timeout.is_null()) {
                (*return_value).u1.type_info = IS_FALSE as uint32_t;
                return;
            }
            let mut current_block_69: u64;
            let mut _zv_0: *mut zval = retval;
            if true
                || (zval_get_type(_zv_0) as ::core::ffi::c_int
                    == 10 as ::core::ffi::c_int) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
            {
                let mut ref_1: *mut zend_reference = (*_zv_0).value.ref_0;
                if php_zend_type_core::ptr_is_present((*ref_1).sources.ptr.is_null()) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
                {
                    zend_try_assign_typed_ref_long(
                        ref_1,
                        (*timeout).tv_sec as zend_long,
                    );
                    current_block_69 = 13910774313357589740;
                } else {
                    _zv_0 = &raw mut (*ref_1).val as *mut zval;
                    current_block_69 = 5028470053297453708;
                }
            } else {
                current_block_69 = 5028470053297453708;
            }
            match current_block_69 {
                5028470053297453708 => {
                    zval_ptr_safe_dtor(_zv_0 as *mut zval);
                    let mut __z_0: *mut zval = _zv_0;
                    (*__z_0).value.lval = (*timeout).tv_sec as zend_long;
                    (*__z_0).u1.type_info = IS_LONG as uint32_t;
                }
                _ => {}
            }
            ldap_memfree(timeout as *mut ::core::ffi::c_void);
        }
        20482 => {
            let mut timeout_0: *mut timeval = ::core::ptr::null_mut::<timeval>();
            if ldap_get_option(
                ldap,
                LDAP_OPT_TIMEOUT,
                &raw mut timeout_0 as *mut ::core::ffi::c_void,
            ) != 0
            {
                if php_zend_type_core::ptr_is_present(timeout_0.is_null()) {
                    ldap_memfree(timeout_0 as *mut ::core::ffi::c_void);
                }
                (*return_value).u1.type_info = IS_FALSE as uint32_t;
                return;
            }
            if php_zend_type_core::ptr_is_absent(timeout_0.is_null()) {
                (*return_value).u1.type_info = IS_FALSE as uint32_t;
                return;
            }
            let mut current_block_101: u64;
            let mut _zv_1: *mut zval = retval;
            if true
                || (zval_get_type(_zv_1) as ::core::ffi::c_int
                    == 10 as ::core::ffi::c_int) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
            {
                let mut ref_2: *mut zend_reference = (*_zv_1).value.ref_0;
                if php_zend_type_core::ptr_is_present((*ref_2).sources.ptr.is_null()) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
                {
                    zend_try_assign_typed_ref_long(
                        ref_2,
                        (*timeout_0).tv_sec as zend_long,
                    );
                    current_block_101 = 14116432890150942211;
                } else {
                    _zv_1 = &raw mut (*ref_2).val as *mut zval;
                    current_block_101 = 6040267449472925966;
                }
            } else {
                current_block_101 = 6040267449472925966;
            }
            match current_block_101 {
                6040267449472925966 => {
                    zval_ptr_safe_dtor(_zv_1 as *mut zval);
                    let mut __z_1: *mut zval = _zv_1;
                    (*__z_1).value.lval = (*timeout_0).tv_sec as zend_long;
                    (*__z_1).u1.type_info = IS_LONG as uint32_t;
                }
                _ => {}
            }
            ldap_memfree(timeout_0 as *mut ::core::ffi::c_void);
        }
        50 | 48 | 24832 | 24833 | 24834 | 24835 | 24844 | 24579 | 24578 | 24580 | 24584
        | 24581 | 24585 | 24593 | 24592 | 24590 | 51 => {
            let mut val_0: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                ::core::ffi::c_char,
            >();
            if ldap_get_option(
                ldap,
                option as ::core::ffi::c_int,
                &raw mut val_0 as *mut ::core::ffi::c_void,
            ) != 0 || php_zend_type_core::ptr_is_absent(val_0.is_null()) || *val_0 as ::core::ffi::c_int == '\0' as i32
            {
                if php_zend_type_core::ptr_is_present(val_0.is_null()) {
                    ldap_memfree(val_0 as *mut ::core::ffi::c_void);
                }
                (*return_value).u1.type_info = IS_FALSE as uint32_t;
                return;
            }
            let mut current_block_129: u64;
            let mut _zv_2: *mut zval = retval;
            if true
                || (zval_get_type(_zv_2) as ::core::ffi::c_int
                    == 10 as ::core::ffi::c_int) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
            {
                let mut ref_3: *mut zend_reference = (*_zv_2).value.ref_0;
                if php_zend_type_core::ptr_is_present((*ref_3).sources.ptr.is_null()) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
                {
                    zend_try_assign_typed_ref_string(ref_3, val_0);
                    current_block_129 = 17294538769010429813;
                } else {
                    _zv_2 = &raw mut (*ref_3).val as *mut zval;
                    current_block_129 = 15456862084301247793;
                }
            } else {
                current_block_129 = 15456862084301247793;
            }
            match current_block_129 {
                15456862084301247793 => {
                    zval_ptr_safe_dtor(_zv_2 as *mut zval);
                    let mut _s: *const ::core::ffi::c_char = val_0;
                    let mut __z_2: *mut zval = _zv_2;
                    let mut __s: *mut zend_string = zend_string_init(
                        _s,
                        strlen(_s),
                        false,
                    ) as *mut zend_string;
                    (*__z_2).value.str_0 = __s as *mut zend_string;
                    (*__z_2).u1.type_info = IS_STRING_EX as uint32_t;
                }
                _ => {}
            }
            ldap_memfree(val_0 as *mut ::core::ffi::c_void);
        }
        18 | 19 => {
            let mut ctrls: *mut *mut LDAPControl = ::core::ptr::null_mut::<
                *mut LDAPControl,
            >();
            if ldap_get_option(
                ldap,
                option as ::core::ffi::c_int,
                &raw mut ctrls as *mut ::core::ffi::c_void,
            ) != 0 || php_zend_type_core::ptr_is_absent(ctrls.is_null())
            {
                if php_zend_type_core::ptr_is_present(ctrls.is_null()) {
                    ldap_memfree(ctrls as *mut ::core::ffi::c_void);
                }
                (*return_value).u1.type_info = IS_FALSE as uint32_t;
                return;
            }
            _php_ldap_controls_to_array(ldap, ctrls, retval, true_0 != 0);
        }
        _ => {
            zend_argument_value_error(
                2 as uint32_t,
                b"must be a valid LDAP option\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return;
        }
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_ldap_set_option(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut link: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut newval: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut ld: *mut ldap_linkdata = ::core::ptr::null_mut::<ldap_linkdata>();
    let mut ldap: *mut LDAP = ::core::ptr::null_mut::<LDAP>();
    let mut option: zend_long = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"O!lz\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut link,
        ldap_link_ce,
        &raw mut option,
        &raw mut newval,
    ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int
    {
        return;
    }
    if php_zend_type_core::ptr_is_absent(link.is_null()) {
        ldap = ::core::ptr::null_mut::<LDAP>();
    } else {
        ld = ldap_link_from_obj((*link).value.obj as *mut zend_object);
        if php_zend_type_core::ptr_is_absent((*ld).link.is_null()) {
            zend_throw_error(
                ::core::ptr::null_mut::<zend_class_entry>(),
                b"LDAP connection has already been closed\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return;
        }
        ldap = (*ld).link;
    }
    let mut current_block_150: u64;
    match option {
        24582 | 24587 | 24583 | 24603 => {
            ldap_globals.tls_newctx = true_0 != 0;
            current_block_150 = 15432635317807870058;
        }
        2 | 3 | 4 | 17 | 49 | 20481 | 25344 | 25345 | 25346 => {
            current_block_150 = 15432635317807870058;
        }
        20485 => {
            let mut timeout: timeval = timeval { tv_sec: 0, tv_usec: 0 };
            let mut failed_0: bool = false_0 != 0;
            let mut lval_0: zend_long = zval_try_get_long(newval, &raw mut failed_0);
            if failed_0 {
                zend_argument_type_error(
                    3 as uint32_t,
                    b"must be of type int for the LDAP_OPT_NETWORK_TIMEOUT option, %s given\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    zend_zval_value_name(newval),
                );
                return;
            }
            timeout.tv_sec = lval_0 as __time_t;
            timeout.tv_usec = 0 as __suseconds_t;
            if ldap_set_option(
                ldap,
                LDAP_OPT_NETWORK_TIMEOUT,
                &raw mut timeout as *mut ::core::ffi::c_void,
            ) != 0
            {
                (*return_value).u1.type_info = IS_FALSE as uint32_t;
                return;
            }
            current_block_150 = 9437385368411212698;
        }
        20482 => {
            let mut timeout_0: timeval = timeval { tv_sec: 0, tv_usec: 0 };
            let mut failed_1: bool = false_0 != 0;
            let mut lval_1: zend_long = zval_try_get_long(newval, &raw mut failed_1);
            if failed_1 {
                zend_argument_type_error(
                    3 as uint32_t,
                    b"must be of type int for the LDAP_OPT_TIMEOUT option, %s given\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    zend_zval_value_name(newval),
                );
                return;
            }
            timeout_0.tv_sec = lval_1 as __time_t;
            timeout_0.tv_usec = 0 as __suseconds_t;
            if ldap_set_option(
                ldap,
                LDAP_OPT_TIMEOUT,
                &raw mut timeout_0 as *mut ::core::ffi::c_void,
            ) != 0
            {
                (*return_value).u1.type_info = IS_FALSE as uint32_t;
                return;
            }
            current_block_150 = 9437385368411212698;
        }
        24579 | 24578 | 24580 | 24584 | 24581 | 24585 | 24592 | 24590 => {
            ldap_globals.tls_newctx = true_0 != 0;
            current_block_150 = 705155378155443635;
        }
        50 | 48 | 24832 | 24833 | 24834 | 24835 | 51 => {
            current_block_150 = 705155378155443635;
        }
        8 | 9 | 24843 => {
            let mut val_1: *mut ::core::ffi::c_void = if zend_is_true(newval)
                as ::core::ffi::c_int != 0
            {
                &raw mut ber_pvt_opt_on as *mut ::core::ffi::c_void
            } else {
                LDAP_OPT_OFF
            };
            if ldap_set_option(ldap, option as ::core::ffi::c_int, val_1) != 0 {
                (*return_value).u1.type_info = IS_FALSE as uint32_t;
                return;
            }
            current_block_150 = 9437385368411212698;
        }
        18 | 19 => {
            let mut ctrls: *mut *mut LDAPControl = ::core::ptr::null_mut::<
                *mut LDAPControl,
            >();
            if zval_get_type(newval) as ::core::ffi::c_int != IS_ARRAY {
                zend_argument_type_error(
                    3 as uint32_t,
                    b"must be of type array for the %s option, %s given\0" as *const u8
                        as *const ::core::ffi::c_char,
                    if option == LDAP_OPT_SERVER_CONTROLS as zend_long {
                        b"LDAP_OPT_SERVER_CONTROLS\0" as *const u8
                            as *const ::core::ffi::c_char
                    } else {
                        b"LDAP_OPT_CLIENT_CONTROLS\0" as *const u8
                            as *const ::core::ffi::c_char
                    },
                    zend_zval_value_name(newval),
                );
                return;
            }
            ctrls = php_ldap_controls_from_array(
                ldap,
                (*newval).value.arr,
                3 as uint32_t,
            );
            if php_zend_type_core::ptr_is_absent(ctrls.is_null()) {
                (*return_value).u1.type_info = IS_FALSE as uint32_t;
                return;
            } else {
                let mut rc: ::core::ffi::c_int = ldap_set_option(
                    ldap,
                    option as ::core::ffi::c_int,
                    ctrls as *const ::core::ffi::c_void,
                );
                _php_ldap_controls_free(&raw mut ctrls);
                if rc != LDAP_SUCCESS {
                    (*return_value).u1.type_info = IS_FALSE as uint32_t;
                    return;
                }
            }
            current_block_150 = 9437385368411212698;
        }
        _ => {
            zend_argument_value_error(
                2 as uint32_t,
                b"must be a valid LDAP option\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return;
        }
    }
    match current_block_150 {
        15432635317807870058 => {
            let mut failed: bool = false_0 != 0;
            let mut lval: zend_long = zval_try_get_long(newval, &raw mut failed);
            if failed {
                zend_argument_type_error(
                    3 as uint32_t,
                    b"must be of type int for the given option, %s given\0" as *const u8
                        as *const ::core::ffi::c_char,
                    zend_zval_value_name(newval),
                );
                return;
            }
            if ((lval > 2147483647 as ::core::ffi::c_int as zend_long)
                || (lval
                    < (-(2147483647 as ::core::ffi::c_int) - 1 as ::core::ffi::c_int)
                        as zend_long))
            {
                zend_argument_value_error(
                    3 as uint32_t,
                    b"is too large\0" as *const u8 as *const ::core::ffi::c_char,
                );
                return;
            }
            let mut val: ::core::ffi::c_int = lval as ::core::ffi::c_int;
            if ldap_set_option(
                ldap,
                option as ::core::ffi::c_int,
                &raw mut val as *const ::core::ffi::c_void,
            ) != 0
            {
                (*return_value).u1.type_info = IS_FALSE as uint32_t;
                return;
            }
        }
        705155378155443635 => {
            let mut val_0: *mut zend_string = zval_try_get_string(newval as *mut zval);
            if php_zend_type_core::ptr_is_absent(val_0.is_null()) {
                return;
            }
            if ldap_set_option(
                ldap,
                option as ::core::ffi::c_int,
                &raw mut (*val_0).val as *mut ::core::ffi::c_char
                    as *const ::core::ffi::c_void,
            ) != 0
            {
                zend_string_release(val_0 as *mut zend_string);
                (*return_value).u1.type_info = IS_FALSE as uint32_t;
                return;
            }
            zend_string_release(val_0 as *mut zend_string);
        }
        _ => {}
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_ldap_parse_result(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut link: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut result: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut errcode: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut matcheddn: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut errmsg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut referrals: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut serverctrls: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut ld: *mut ldap_linkdata = ::core::ptr::null_mut::<ldap_linkdata>();
    let mut ldap_result_0: *mut ldap_resultdata = ::core::ptr::null_mut::<
        ldap_resultdata,
    >();
    let mut lserverctrls: *mut *mut LDAPControl = ::core::ptr::null_mut::<
        *mut LDAPControl,
    >();
    let mut lreferrals: *mut *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        *mut ::core::ffi::c_char,
    >();
    let mut lmatcheddn: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut lerrmsg: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut rc: ::core::ffi::c_int = 0;
    let mut lerrcode: ::core::ffi::c_int = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"OOz|zzzz\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut link,
        ldap_link_ce,
        &raw mut result,
        ldap_result_ce,
        &raw mut errcode,
        &raw mut matcheddn,
        &raw mut errmsg,
        &raw mut referrals,
        &raw mut serverctrls,
    ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int
    {
        return;
    }
    ld = ldap_link_from_obj((*link).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*ld).link.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"LDAP connection has already been closed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    ldap_result_0 = ldap_result_from_obj((*result).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*ldap_result_0).result.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"LDAP result has already been closed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    rc = ldap_parse_result(
        (*ld).link,
        (*ldap_result_0).result,
        &raw mut lerrcode,
        if php_zend_type_core::ptr_is_present(matcheddn.is_null()) {
            &raw mut lmatcheddn
        } else {
            ::core::ptr::null_mut::<*mut ::core::ffi::c_char>()
        },
        if php_zend_type_core::ptr_is_present(errmsg.is_null()) {
            &raw mut lerrmsg
        } else {
            ::core::ptr::null_mut::<*mut ::core::ffi::c_char>()
        },
        if php_zend_type_core::ptr_is_present(referrals.is_null()) {
            &raw mut lreferrals
        } else {
            ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_char>()
        },
        if php_zend_type_core::ptr_is_present(serverctrls.is_null()) {
            &raw mut lserverctrls
        } else {
            ::core::ptr::null_mut::<*mut *mut LDAPControl>()
        },
        0 as ::core::ffi::c_int,
    );
    if rc != LDAP_SUCCESS {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Unable to parse result: %s\0" as *const u8 as *const ::core::ffi::c_char,
            ldap_err2string(rc),
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    let mut current_block_46: u64;
    let mut _zv: *mut zval = errcode;
    if true
        || (zval_get_type(_zv) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
    {
        let mut ref_0: *mut zend_reference = (*_zv).value.ref_0;
        if php_zend_type_core::ptr_is_present((*ref_0).sources.ptr.is_null())
        {
            zend_try_assign_typed_ref_long(ref_0, lerrcode as zend_long);
            current_block_46 = 17784502470059252271;
        } else {
            _zv = &raw mut (*ref_0).val as *mut zval;
            current_block_46 = 6450636197030046351;
        }
    } else {
        current_block_46 = 6450636197030046351;
    }
    match current_block_46 {
        6450636197030046351 => {
            zval_ptr_safe_dtor(_zv as *mut zval);
            let mut __z: *mut zval = _zv;
            (*__z).value.lval = lerrcode as zend_long;
            (*__z).u1.type_info = IS_LONG as uint32_t;
        }
        _ => {}
    }
    if php_zend_type_core::ptr_is_present(serverctrls.is_null()) {
        _php_ldap_controls_to_array((*ld).link, lserverctrls, serverctrls, false_0 != 0);
    }
    if php_zend_type_core::ptr_is_present(referrals.is_null()) {
        referrals = zend_try_array_init(referrals);
        if php_zend_type_core::ptr_is_absent(referrals.is_null()) {
            return;
        }
        if php_zend_type_core::ptr_is_present(lreferrals.is_null()) {
            let mut refp: *mut *mut ::core::ffi::c_char = lreferrals;
            while php_zend_type_core::ptr_is_present((*refp).is_null()) {
                add_next_index_string(referrals, *refp);
                refp = refp.offset(1);
            }
            ldap_memvfree(lreferrals as *mut *mut ::core::ffi::c_void);
        }
    }
    if php_zend_type_core::ptr_is_present(errmsg.is_null()) {
        if php_zend_type_core::ptr_is_absent(lerrmsg.is_null()) {
            let mut current_block_79: u64;
            let mut _zv_0: *mut zval = errmsg;
            if true
                || (zval_get_type(_zv_0) as ::core::ffi::c_int
                    == 10 as ::core::ffi::c_int) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
            {
                let mut ref_1: *mut zend_reference = (*_zv_0).value.ref_0;
                if php_zend_type_core::ptr_is_present((*ref_1).sources.ptr.is_null()) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
                {
                    zend_try_assign_typed_ref_empty_string(ref_1);
                    current_block_79 = 4746626699541760585;
                } else {
                    _zv_0 = &raw mut (*ref_1).val as *mut zval;
                    current_block_79 = 12758904613967585247;
                }
            } else {
                current_block_79 = 12758904613967585247;
            }
            match current_block_79 {
                12758904613967585247 => {
                    zval_ptr_safe_dtor(_zv_0 as *mut zval);
                    let mut __z_0: *mut zval = _zv_0;
                    let mut __s: *mut zend_string = zend_empty_string
                        as *mut zend_string;
                    (*__z_0).value.str_0 = __s as *mut zend_string;
                    (*__z_0).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
                }
                _ => {}
            }
        } else {
            let mut current_block_95: u64;
            let mut _zv_1: *mut zval = errmsg;
            if true
                || (zval_get_type(_zv_1) as ::core::ffi::c_int
                    == 10 as ::core::ffi::c_int) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
            {
                let mut ref_2: *mut zend_reference = (*_zv_1).value.ref_0;
                if php_zend_type_core::ptr_is_present((*ref_2).sources.ptr.is_null()) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
                {
                    zend_try_assign_typed_ref_string(ref_2, lerrmsg);
                    current_block_95 = 7301440000599063274;
                } else {
                    _zv_1 = &raw mut (*ref_2).val as *mut zval;
                    current_block_95 = 18325745679564279244;
                }
            } else {
                current_block_95 = 18325745679564279244;
            }
            match current_block_95 {
                18325745679564279244 => {
                    zval_ptr_safe_dtor(_zv_1 as *mut zval);
                    let mut _s: *const ::core::ffi::c_char = lerrmsg;
                    let mut __z_1: *mut zval = _zv_1;
                    let mut __s_0: *mut zend_string = zend_string_init(
                        _s,
                        strlen(_s),
                        false,
                    ) as *mut zend_string;
                    (*__z_1).value.str_0 = __s_0 as *mut zend_string;
                    (*__z_1).u1.type_info = IS_STRING_EX as uint32_t;
                }
                _ => {}
            }
            ldap_memfree(lerrmsg as *mut ::core::ffi::c_void);
        }
    }
    if php_zend_type_core::ptr_is_present(matcheddn.is_null()) {
        if php_zend_type_core::ptr_is_absent(lmatcheddn.is_null()) {
            let mut current_block_113: u64;
            let mut _zv_2: *mut zval = matcheddn;
            if true
                || (zval_get_type(_zv_2) as ::core::ffi::c_int
                    == 10 as ::core::ffi::c_int) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
            {
                let mut ref_3: *mut zend_reference = (*_zv_2).value.ref_0;
                if php_zend_type_core::ptr_is_present((*ref_3).sources.ptr.is_null()) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
                {
                    zend_try_assign_typed_ref_empty_string(ref_3);
                    current_block_113 = 16972322153429435017;
                } else {
                    _zv_2 = &raw mut (*ref_3).val as *mut zval;
                    current_block_113 = 4804377075063615140;
                }
            } else {
                current_block_113 = 4804377075063615140;
            }
            match current_block_113 {
                4804377075063615140 => {
                    zval_ptr_safe_dtor(_zv_2 as *mut zval);
                    let mut __z_2: *mut zval = _zv_2;
                    let mut __s_1: *mut zend_string = zend_empty_string
                        as *mut zend_string;
                    (*__z_2).value.str_0 = __s_1 as *mut zend_string;
                    (*__z_2).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
                }
                _ => {}
            }
        } else {
            let mut current_block_129: u64;
            let mut _zv_3: *mut zval = matcheddn;
            if true
                || (zval_get_type(_zv_3) as ::core::ffi::c_int
                    == 10 as ::core::ffi::c_int) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
            {
                let mut ref_4: *mut zend_reference = (*_zv_3).value.ref_0;
                if php_zend_type_core::ptr_is_present((*ref_4).sources.ptr.is_null()) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
                {
                    zend_try_assign_typed_ref_string(ref_4, lmatcheddn);
                    current_block_129 = 10945915984064580713;
                } else {
                    _zv_3 = &raw mut (*ref_4).val as *mut zval;
                    current_block_129 = 15417752026496523887;
                }
            } else {
                current_block_129 = 15417752026496523887;
            }
            match current_block_129 {
                15417752026496523887 => {
                    zval_ptr_safe_dtor(_zv_3 as *mut zval);
                    let mut _s_0: *const ::core::ffi::c_char = lmatcheddn;
                    let mut __z_3: *mut zval = _zv_3;
                    let mut __s_2: *mut zend_string = zend_string_init(
                        _s_0,
                        strlen(_s_0),
                        false,
                    ) as *mut zend_string;
                    (*__z_3).value.str_0 = __s_2 as *mut zend_string;
                    (*__z_3).u1.type_info = IS_STRING_EX as uint32_t;
                }
                _ => {}
            }
            ldap_memfree(lmatcheddn as *mut ::core::ffi::c_void);
        }
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_ldap_parse_exop(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut link: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut result: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut retdata: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut retoid: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut ld: *mut ldap_linkdata = ::core::ptr::null_mut::<ldap_linkdata>();
    let mut ldap_result_0: *mut ldap_resultdata = ::core::ptr::null_mut::<
        ldap_resultdata,
    >();
    let mut lretoid: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut lretdata: *mut berval = ::core::ptr::null_mut::<berval>();
    let mut rc: ::core::ffi::c_int = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"OO|zz\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut link,
        ldap_link_ce,
        &raw mut result,
        ldap_result_ce,
        &raw mut retdata,
        &raw mut retoid,
    ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int
    {
        return;
    }
    ld = ldap_link_from_obj((*link).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*ld).link.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"LDAP connection has already been closed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    ldap_result_0 = ldap_result_from_obj((*result).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*ldap_result_0).result.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"LDAP result has already been closed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    rc = ldap_parse_extended_result(
        (*ld).link,
        (*ldap_result_0).result,
        if php_zend_type_core::ptr_is_present(retoid.is_null()) {
            &raw mut lretoid
        } else {
            ::core::ptr::null_mut::<*mut ::core::ffi::c_char>()
        },
        if php_zend_type_core::ptr_is_present(retdata.is_null()) {
            &raw mut lretdata
        } else {
            ::core::ptr::null_mut::<*mut berval>()
        },
        0 as ::core::ffi::c_int,
    );
    if rc != LDAP_SUCCESS {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Unable to parse extended operation result: %s\0" as *const u8
                as *const ::core::ffi::c_char,
            ldap_err2string(rc),
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if php_zend_type_core::ptr_is_present(retoid.is_null()) {
        if php_zend_type_core::ptr_is_absent(lretoid.is_null()) {
            let mut current_block_48: u64;
            let mut _zv: *mut zval = retoid;
            if true
                || (zval_get_type(_zv) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
            {
                let mut ref_0: *mut zend_reference = (*_zv).value.ref_0;
                if php_zend_type_core::ptr_is_present((*ref_0).sources.ptr.is_null()) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
                {
                    zend_try_assign_typed_ref_empty_string(ref_0);
                    current_block_48 = 15004371738079956865;
                } else {
                    _zv = &raw mut (*ref_0).val as *mut zval;
                    current_block_48 = 15597372965620363352;
                }
            } else {
                current_block_48 = 15597372965620363352;
            }
            match current_block_48 {
                15597372965620363352 => {
                    zval_ptr_safe_dtor(_zv as *mut zval);
                    let mut __z: *mut zval = _zv;
                    let mut __s: *mut zend_string = zend_empty_string
                        as *mut zend_string;
                    (*__z).value.str_0 = __s as *mut zend_string;
                    (*__z).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
                }
                _ => {}
            }
        } else {
            let mut current_block_64: u64;
            let mut _zv_0: *mut zval = retoid;
            if true
                || (zval_get_type(_zv_0) as ::core::ffi::c_int
                    == 10 as ::core::ffi::c_int) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
            {
                let mut ref_1: *mut zend_reference = (*_zv_0).value.ref_0;
                if php_zend_type_core::ptr_is_present((*ref_1).sources.ptr.is_null()) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
                {
                    zend_try_assign_typed_ref_string(ref_1, lretoid);
                    current_block_64 = 5597585068398118923;
                } else {
                    _zv_0 = &raw mut (*ref_1).val as *mut zval;
                    current_block_64 = 7018308795614528254;
                }
            } else {
                current_block_64 = 7018308795614528254;
            }
            match current_block_64 {
                7018308795614528254 => {
                    zval_ptr_safe_dtor(_zv_0 as *mut zval);
                    let mut _s: *const ::core::ffi::c_char = lretoid;
                    let mut __z_0: *mut zval = _zv_0;
                    let mut __s_0: *mut zend_string = zend_string_init(
                        _s,
                        strlen(_s),
                        false,
                    ) as *mut zend_string;
                    (*__z_0).value.str_0 = __s_0 as *mut zend_string;
                    (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
                }
                _ => {}
            }
            ldap_memfree(lretoid as *mut ::core::ffi::c_void);
        }
    }
    if php_zend_type_core::ptr_is_present(retdata.is_null()) {
        if php_zend_type_core::ptr_is_absent(lretdata.is_null()) {
            let mut current_block_82: u64;
            let mut _zv_1: *mut zval = retdata;
            if true
                || (zval_get_type(_zv_1) as ::core::ffi::c_int
                    == 10 as ::core::ffi::c_int) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
            {
                let mut ref_2: *mut zend_reference = (*_zv_1).value.ref_0;
                if php_zend_type_core::ptr_is_present((*ref_2).sources.ptr.is_null()) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
                {
                    zend_try_assign_typed_ref_empty_string(ref_2);
                    current_block_82 = 9879896046554623444;
                } else {
                    _zv_1 = &raw mut (*ref_2).val as *mut zval;
                    current_block_82 = 10809827304263610514;
                }
            } else {
                current_block_82 = 10809827304263610514;
            }
            match current_block_82 {
                10809827304263610514 => {
                    zval_ptr_safe_dtor(_zv_1 as *mut zval);
                    let mut __z_1: *mut zval = _zv_1;
                    let mut __s_1: *mut zend_string = zend_empty_string
                        as *mut zend_string;
                    (*__z_1).value.str_0 = __s_1 as *mut zend_string;
                    (*__z_1).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
                }
                _ => {}
            }
        } else {
            let mut current_block_96: u64;
            let mut _zv_2: *mut zval = retdata;
            if true
                || (zval_get_type(_zv_2) as ::core::ffi::c_int
                    == 10 as ::core::ffi::c_int) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
            {
                let mut ref_3: *mut zend_reference = (*_zv_2).value.ref_0;
                if php_zend_type_core::ptr_is_present((*ref_3).sources.ptr.is_null()) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
                {
                    zend_try_assign_typed_ref_stringl(
                        ref_3,
                        (*lretdata).bv_val,
                        (*lretdata).bv_len as size_t,
                    );
                    current_block_96 = 796174441944384681;
                } else {
                    _zv_2 = &raw mut (*ref_3).val as *mut zval;
                    current_block_96 = 8723848109087415604;
                }
            } else {
                current_block_96 = 8723848109087415604;
            }
            match current_block_96 {
                8723848109087415604 => {
                    zval_ptr_safe_dtor(_zv_2 as *mut zval);
                    let mut __z_2: *mut zval = _zv_2;
                    let mut __s_2: *mut zend_string = zend_string_init(
                        (*lretdata).bv_val,
                        (*lretdata).bv_len as size_t,
                        false,
                    ) as *mut zend_string;
                    (*__z_2).value.str_0 = __s_2 as *mut zend_string;
                    (*__z_2).u1.type_info = IS_STRING_EX as uint32_t;
                }
                _ => {}
            }
            ldap_memfree((*lretdata).bv_val as *mut ::core::ffi::c_void);
            ldap_memfree(lretdata as *mut ::core::ffi::c_void);
        }
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_ldap_count_references(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut link: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut result: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut ld: *mut ldap_linkdata = ::core::ptr::null_mut::<ldap_linkdata>();
    let mut ldap_result_0: *mut ldap_resultdata = ::core::ptr::null_mut::<
        ldap_resultdata,
    >();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"OO\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut link,
        ldap_link_ce,
        &raw mut result,
        ldap_result_ce,
    ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int
    {
        return;
    }
    ld = ldap_link_from_obj((*link).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*ld).link.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"LDAP connection has already been closed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    ldap_result_0 = ldap_result_from_obj((*result).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*ldap_result_0).result.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"LDAP result has already been closed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = ldap_count_references((*ld).link, (*ldap_result_0).result)
        as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_ldap_first_reference(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut link: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut result: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut ld: *mut ldap_linkdata = ::core::ptr::null_mut::<ldap_linkdata>();
    let mut ldap_result_0: *mut ldap_resultdata = ::core::ptr::null_mut::<
        ldap_resultdata,
    >();
    let mut entry: *mut LDAPMessage = ::core::ptr::null_mut::<LDAPMessage>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"OO\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut link,
        ldap_link_ce,
        &raw mut result,
        ldap_result_ce,
    ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int
    {
        return;
    }
    ld = ldap_link_from_obj((*link).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*ld).link.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"LDAP connection has already been closed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    ldap_result_0 = ldap_result_from_obj((*result).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*ldap_result_0).result.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"LDAP result has already been closed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    entry = ldap_first_reference((*ld).link, (*ldap_result_0).result);
    if php_zend_type_core::ptr_is_absent(entry.is_null()) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
    } else {
        object_init_ex(return_value, ldap_result_entry_ce);
        let mut resultentry: *mut ldap_result_entry = ldap_result_entry_from_obj(
            (*return_value).value.obj as *mut zend_object,
        );
        let mut _z1: *mut zval = &raw mut (*resultentry).res;
        let mut _z2: *const zval = result;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
        if php_zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
            zend_gc_addref(&raw mut (*_gc).gc);
        }
        (*resultentry).data = entry;
        (*resultentry).ber = ::core::ptr::null_mut::<BerElement>();
    };
}
#[no_mangle]
pub unsafe extern "C" fn zif_ldap_next_reference(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut link: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut result_entry: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut ld: *mut ldap_linkdata = ::core::ptr::null_mut::<ldap_linkdata>();
    let mut resultentry: *mut ldap_result_entry = ::core::ptr::null_mut::<
        ldap_result_entry,
    >();
    let mut entry_next: *mut LDAPMessage = ::core::ptr::null_mut::<LDAPMessage>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"OO\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut link,
        ldap_link_ce,
        &raw mut result_entry,
        ldap_result_entry_ce,
    ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int
    {
        return;
    }
    ld = ldap_link_from_obj((*link).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*ld).link.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"LDAP connection has already been closed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    resultentry = ldap_result_entry_from_obj(
        (*result_entry).value.obj as *mut zend_object,
    );
    entry_next = ldap_next_reference((*ld).link, (*resultentry).data);
    if php_zend_type_core::ptr_is_absent(entry_next.is_null()) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
    } else {
        object_init_ex(return_value, ldap_result_entry_ce);
        let mut resultentry_next: *mut ldap_result_entry = ldap_result_entry_from_obj(
            (*return_value).value.obj as *mut zend_object,
        );
        let mut _z1: *mut zval = &raw mut (*resultentry_next).res;
        let mut _z2: *const zval = &raw mut (*resultentry).res;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
        if php_zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
            zend_gc_addref(&raw mut (*_gc).gc);
        }
        (*resultentry_next).data = entry_next;
        (*resultentry_next).ber = ::core::ptr::null_mut::<BerElement>();
    };
}
#[no_mangle]
pub unsafe extern "C" fn zif_ldap_parse_reference(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut link: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut result_entry: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut referrals: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut ld: *mut ldap_linkdata = ::core::ptr::null_mut::<ldap_linkdata>();
    let mut resultentry: *mut ldap_result_entry = ::core::ptr::null_mut::<
        ldap_result_entry,
    >();
    let mut lreferrals: *mut *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        *mut ::core::ffi::c_char,
    >();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"OOz\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut link,
        ldap_link_ce,
        &raw mut result_entry,
        ldap_result_entry_ce,
        &raw mut referrals,
    ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int
    {
        return;
    }
    ld = ldap_link_from_obj((*link).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*ld).link.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"LDAP connection has already been closed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    resultentry = ldap_result_entry_from_obj(
        (*result_entry).value.obj as *mut zend_object,
    );
    if ldap_parse_reference(
        (*ld).link,
        (*resultentry).data,
        &raw mut lreferrals,
        ::core::ptr::null_mut::<*mut *mut LDAPControl>(),
        0 as ::core::ffi::c_int,
    ) != LDAP_SUCCESS
    {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    referrals = zend_try_array_init(referrals);
    if php_zend_type_core::ptr_is_absent(referrals.is_null()) {
        return;
    }
    if php_zend_type_core::ptr_is_present(lreferrals.is_null()) {
        let mut refp: *mut *mut ::core::ffi::c_char = lreferrals;
        while php_zend_type_core::ptr_is_present((*refp).is_null()) {
            add_next_index_string(referrals, *refp);
            refp = refp.offset(1);
        }
        ldap_memvfree(lreferrals as *mut *mut ::core::ffi::c_void);
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
unsafe extern "C" fn php_ldap_do_rename(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut ext: bool,
) {
    let mut current_block: u64;
    let mut link: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut ld: *mut ldap_linkdata = ::core::ptr::null_mut::<ldap_linkdata>();
    let mut lserverctrls: *mut *mut LDAPControl = ::core::ptr::null_mut::<
        *mut LDAPControl,
    >();
    let mut ldap_res: *mut LDAPMessage = ::core::ptr::null_mut::<LDAPMessage>();
    let mut rc: ::core::ffi::c_int = 0;
    let mut msgid: ::core::ffi::c_int = 0;
    let mut dn: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut newrdn: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut newparent: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut dn_len: size_t = 0;
    let mut newrdn_len: size_t = 0;
    let mut newparent_len: size_t = 0;
    let mut deleteoldrdn: bool = false;
    let mut server_controls_ht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"Opppb|h!\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut link,
        ldap_link_ce,
        &raw mut dn,
        &raw mut dn_len,
        &raw mut newrdn,
        &raw mut newrdn_len,
        &raw mut newparent,
        &raw mut newparent_len,
        &raw mut deleteoldrdn,
        &raw mut server_controls_ht,
    ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int
    {
        return;
    }
    ld = ldap_link_from_obj((*link).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*ld).link.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"LDAP connection has already been closed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::value_is_zero(newparent_len) {
        newparent = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    if php_zend_type_core::ptr_is_present(server_controls_ht.is_null()) {
        lserverctrls = php_ldap_controls_from_array(
            (*ld).link,
            server_controls_ht,
            6 as uint32_t,
        );
        if php_zend_type_core::ptr_is_absent(lserverctrls.is_null()) {
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            current_block = 7388471381388654774;
        } else {
            current_block = 11194104282611034094;
        }
    } else {
        current_block = 11194104282611034094;
    }
    match current_block {
        11194104282611034094 => {
            if ext {
                rc = ldap_rename(
                    (*ld).link,
                    dn,
                    newrdn,
                    newparent,
                    deleteoldrdn as ::core::ffi::c_int,
                    lserverctrls,
                    ::core::ptr::null_mut::<*mut LDAPControl>(),
                    &raw mut msgid,
                );
            } else {
                rc = ldap_rename_s(
                    (*ld).link,
                    dn,
                    newrdn,
                    newparent,
                    deleteoldrdn as ::core::ffi::c_int,
                    lserverctrls,
                    ::core::ptr::null_mut::<*mut LDAPControl>(),
                );
            }
            if rc != LDAP_SUCCESS {
                (*return_value).u1.type_info = IS_FALSE as uint32_t;
            } else if ext {
                rc = ldap_result(
                    (*ld).link,
                    msgid,
                    1 as ::core::ffi::c_int,
                    ::core::ptr::null_mut::<timeval>(),
                    &raw mut ldap_res,
                );
                if rc == -(1 as ::core::ffi::c_int) {
                    php_error_docref(
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        E_WARNING,
                        b"Rename operation failed\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    (*return_value).u1.type_info = IS_FALSE as uint32_t;
                } else {
                    object_init_ex(return_value, ldap_result_ce);
                    let mut result: *mut ldap_resultdata = ldap_result_from_obj(
                        (*return_value).value.obj as *mut zend_object,
                    );
                    (*result).result = ldap_res;
                }
            } else {
                (*return_value).u1.type_info = IS_TRUE as uint32_t;
            }
        }
        _ => {}
    }
    if php_zend_type_core::ptr_is_present(lserverctrls.is_null()) {
        _php_ldap_controls_free(&raw mut lserverctrls);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zif_ldap_rename(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    php_ldap_do_rename(execute_data, return_value, false_0 != 0);
}
#[no_mangle]
pub unsafe extern "C" fn zif_ldap_rename_ext(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    php_ldap_do_rename(execute_data, return_value, true_0 != 0);
}
unsafe extern "C" fn _php_ldap_tls_newctx(mut ld: *mut LDAP) -> ::core::ffi::c_int {
    let mut val: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut i: ::core::ffi::c_int = 0;
    let mut str_opts: [::core::ffi::c_int; 10] = [
        LDAP_OPT_X_TLS_CACERTDIR,
        LDAP_OPT_X_TLS_CACERTFILE,
        LDAP_OPT_X_TLS_CERTFILE,
        LDAP_OPT_X_TLS_CIPHER_SUITE,
        LDAP_OPT_X_TLS_KEYFILE,
        LDAP_OPT_X_TLS_RANDOM_FILE,
        LDAP_OPT_X_TLS_CRLFILE,
        LDAP_OPT_X_TLS_DHFILE,
        LDAP_OPT_X_TLS_ECNAME,
        0 as ::core::ffi::c_int,
    ];
    i = 0 as ::core::ffi::c_int;
    while str_opts[i as usize] != 0 {
        let mut path: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        ldap_get_option(
            ld,
            str_opts[i as usize],
            &raw mut path as *mut ::core::ffi::c_void,
        );
        if php_zend_type_core::ptr_is_present(path.is_null()) {
            ldap_memfree(path as *mut ::core::ffi::c_void);
        } else {
            ldap_get_option(
                ::core::ptr::null_mut::<LDAP>(),
                str_opts[i as usize],
                &raw mut path as *mut ::core::ffi::c_void,
            );
            if php_zend_type_core::ptr_is_present(path.is_null()) {
                ldap_set_option(
                    ld,
                    str_opts[i as usize],
                    path as *const ::core::ffi::c_void,
                );
                ldap_memfree(path as *mut ::core::ffi::c_void);
            }
        }
        i += 1;
    }
    let mut int_opts: [::core::ffi::c_int; 3] = [
        LDAP_OPT_X_TLS_PROTOCOL_MIN,
        LDAP_OPT_X_TLS_PROTOCOL_MAX,
        0 as ::core::ffi::c_int,
    ];
    i = 0 as ::core::ffi::c_int;
    while int_opts[i as usize] != 0 {
        let mut value: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        ldap_get_option(
            ld,
            int_opts[i as usize],
            &raw mut value as *mut ::core::ffi::c_void,
        );
        if value <= 0 as ::core::ffi::c_int {
            ldap_get_option(
                ::core::ptr::null_mut::<LDAP>(),
                int_opts[i as usize],
                &raw mut value as *mut ::core::ffi::c_void,
            );
            if value > 0 as ::core::ffi::c_int {
                ldap_set_option(
                    ld,
                    int_opts[i as usize],
                    &raw mut value as *const ::core::ffi::c_void,
                );
            }
        }
        i += 1;
    }
    return ldap_set_option(
        ld,
        LDAP_OPT_X_TLS_NEWCTX,
        &raw mut val as *const ::core::ffi::c_void,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zif_ldap_start_tls(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut link: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut ld: *mut ldap_linkdata = ::core::ptr::null_mut::<ldap_linkdata>();
    let mut rc: ::core::ffi::c_int = 0;
    let mut protocol: ::core::ffi::c_int = LDAP_VERSION3;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"O\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut link,
        ldap_link_ce,
    ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int
    {
        return;
    }
    ld = ldap_link_from_obj((*link).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*ld).link.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"LDAP connection has already been closed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    rc = ldap_set_option(
        (*ld).link,
        LDAP_OPT_PROTOCOL_VERSION,
        &raw mut protocol as *const ::core::ffi::c_void,
    );
    if rc != LDAP_SUCCESS
        || php_zend_type_core::value_is_nonzero(ldap_globals.tls_newctx as ::core::ffi::c_int)
            && {
                rc = _php_ldap_tls_newctx((*ld).link);
                rc != LDAP_OPT_SUCCESS
            }
        || {
            rc = ldap_start_tls_s(
                (*ld).link,
                ::core::ptr::null_mut::<*mut LDAPControl>(),
                ::core::ptr::null_mut::<*mut LDAPControl>(),
            );
            rc != LDAP_SUCCESS
        }
    {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Unable to start TLS: %s\0" as *const u8 as *const ::core::ffi::c_char,
            ldap_err2string(rc),
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    ldap_globals.tls_newctx = false_0 != 0;
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
unsafe extern "C" fn _ldap_rebind_proc(
    mut ldap: *mut LDAP,
    mut url: *const ::core::ffi::c_char,
    mut req: ber_tag_t,
    mut msgid: ber_int_t,
    mut params: *mut ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut ld: *mut ldap_linkdata = ::core::ptr::null_mut::<ldap_linkdata>();
    let mut retval: ::core::ffi::c_int = 0;
    let mut cb_args: [zval; 2] = [_zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    }; 2];
    let mut cb_retval: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut cb_link: *mut zval = params as *mut zval;
    ld = ldap_link_from_obj((*cb_link).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*ld).link.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"LDAP connection has already been closed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return LDAP_OTHER;
    }
    if php_zend_type_core::ptr_is_absent((*ld).rebind_proc_fcc.function_handler.is_null()) {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"No callback set\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return LDAP_OTHER;
    }
    let mut _z1: *mut zval = (&raw mut cb_args as *mut zval)
        .offset(0 as ::core::ffi::c_int as isize) as *mut zval;
    let mut _z2: *const zval = cb_link;
    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
    let mut _t: uint32_t = (*_z2).u1.type_info;
    (*_z1).value.counted = _gc;
    (*_z1).u1.type_info = _t;
    let mut _s: *const ::core::ffi::c_char = url;
    let mut __z: *mut zval = (&raw mut cb_args as *mut zval)
        .offset(1 as ::core::ffi::c_int as isize) as *mut zval;
    let mut __s: *mut zend_string = zend_string_init(
        _s,
        strlen(_s),
        false,
    ) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    zend_call_known_fcc(
        &raw mut (*ld).rebind_proc_fcc,
        &raw mut cb_retval,
        2 as uint32_t,
        &raw mut cb_args as *mut zval,
        ::core::ptr::null_mut::<HashTable>(),
    );
    if !(zval_get_type(&raw mut cb_retval) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int)
    {
        retval = zval_get_long(&raw mut cb_retval) as ::core::ffi::c_int;
        zval_ptr_dtor(&raw mut cb_retval);
    } else {
        retval = LDAP_OTHER;
    }
    zval_ptr_dtor(
        (&raw mut cb_args as *mut zval).offset(1 as ::core::ffi::c_int as isize)
            as *mut zval,
    );
    return retval;
}
#[no_mangle]
pub unsafe extern "C" fn zif_ldap_set_rebind_proc(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut link: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut dummy_fci: zend_fcall_info = _zend_fcall_info {
        size: 0,
        function_name: _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        },
        retval: ::core::ptr::null_mut::<zval>(),
        params: ::core::ptr::null_mut::<zval>(),
        object: ::core::ptr::null_mut::<zend_object>(),
        param_count: 0,
        named_params: ::core::ptr::null_mut::<HashTable>(),
    };
    let mut fcc: zend_fcall_info_cache = empty_fcall_info_cache;
    let mut ld: *mut ldap_linkdata = ::core::ptr::null_mut::<ldap_linkdata>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"OF!\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut link,
        ldap_link_ce,
        &raw mut dummy_fci,
        &raw mut fcc,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    ld = ldap_link_from_obj((*link).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*ld).link.is_null()) {
        zend_release_fcall_info_cache(&raw mut fcc);
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"LDAP connection has already been closed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::ptr_is_present((*ld).rebind_proc_fcc.function_handler.is_null()) {
        zend_fcc_dtor(&raw mut (*ld).rebind_proc_fcc);
    }
    if php_zend_type_core::ptr_is_present(fcc.function_handler.is_null()) {
        ldap_set_rebind_proc(
            (*ld).link,
            Some(
                _ldap_rebind_proc
                    as unsafe extern "C" fn(
                        *mut LDAP,
                        *const ::core::ffi::c_char,
                        ber_tag_t,
                        ber_int_t,
                        *mut ::core::ffi::c_void,
                    ) -> ::core::ffi::c_int,
            ),
            link as *mut ::core::ffi::c_void,
        );
        zend_fcc_dup(&raw mut (*ld).rebind_proc_fcc, &raw mut fcc);
    } else {
        ldap_set_rebind_proc((*ld).link, None, NULL_0);
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
unsafe extern "C" fn php_ldap_do_escape(
    mut map: *const bool,
    mut value: *const ::core::ffi::c_char,
    mut valuelen: size_t,
    mut flags: zend_long,
) -> *mut zend_string {
    let mut hex: [::core::ffi::c_char; 17] = ::core::mem::transmute::<
        [u8; 17],
        [::core::ffi::c_char; 17],
    >(*b"0123456789abcdef\0");
    let mut i: size_t = 0;
    let mut p: size_t = 0 as size_t;
    let mut len: size_t = 0 as size_t;
    let mut ret: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    i = 0 as size_t;
    while i < valuelen {
        let mut addend: size_t = (if *map
            .offset(*value.offset(i as isize) as ::core::ffi::c_uchar as isize)
            as ::core::ffi::c_int != 0
        {
            3 as ::core::ffi::c_int
        } else {
            1 as ::core::ffi::c_int
        }) as size_t;
        if len > ZSTR_MAX_LEN.wrapping_sub(addend) {
            return ::core::ptr::null_mut::<zend_string>();
        }
        len = len.wrapping_add(addend);
        i = i.wrapping_add(1);
    }
    if php_zend_type_core::flags_any_set(flags, PHP_LDAP_ESCAPE_DN as zend_long)
        && *value.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == ' ' as i32
    {
        if len > ZSTR_MAX_LEN.wrapping_sub(2 as size_t) {
            return ::core::ptr::null_mut::<zend_string>();
        }
        len = len.wrapping_add(2 as size_t);
    }
    if php_zend_type_core::flags_any_set(flags, PHP_LDAP_ESCAPE_DN as zend_long)
        && (valuelen > 1 as size_t
            && *value.offset(valuelen.wrapping_sub(1 as size_t) as isize)
                as ::core::ffi::c_int == ' ' as i32)
    {
        if len > ZSTR_MAX_LEN.wrapping_sub(2 as size_t) {
            return ::core::ptr::null_mut::<zend_string>();
        }
        len = len.wrapping_add(2 as size_t);
    }
    ret = zend_string_alloc(len, false) as *mut zend_string;
    i = 0 as size_t;
    while i < valuelen {
        let mut v: ::core::ffi::c_uchar = *value.offset(i as isize)
            as ::core::ffi::c_uchar;
        if php_zend_type_core::value_is_nonzero(*map.offset(v as isize) as ::core::ffi::c_int)
            || php_zend_type_core::flags_any_set(flags, PHP_LDAP_ESCAPE_DN as zend_long)
                && (php_zend_type_core::value_is_zero(i) || i.wrapping_add(1 as size_t) == valuelen)
                && v as ::core::ffi::c_int == ' ' as i32
        {
            let fresh12 = p;
            p = p.wrapping_add(1);
            *(&raw mut (*ret).val as *mut ::core::ffi::c_char)
                .offset(fresh12 as isize) = '\\' as i32 as ::core::ffi::c_char;
            let fresh13 = p;
            p = p.wrapping_add(1);
            *(&raw mut (*ret).val as *mut ::core::ffi::c_char)
                .offset(fresh13 as isize) = hex[(v as ::core::ffi::c_int
                >> 4 as ::core::ffi::c_int) as usize];
            let fresh14 = p;
            p = p.wrapping_add(1);
            *(&raw mut (*ret).val as *mut ::core::ffi::c_char)
                .offset(fresh14 as isize) = hex[(v as ::core::ffi::c_int
                & 0xf as ::core::ffi::c_int) as usize];
        } else {
            let fresh15 = p;
            p = p.wrapping_add(1);
            *(&raw mut (*ret).val as *mut ::core::ffi::c_char)
                .offset(fresh15 as isize) = v as ::core::ffi::c_char;
        }
        i = i.wrapping_add(1);
    }
    *(&raw mut (*ret).val as *mut ::core::ffi::c_char).offset(p as isize) = '\0' as i32
        as ::core::ffi::c_char;
    (*ret).len = p;
    return ret;
}
unsafe extern "C" fn php_ldap_escape_map_set_chars(
    mut map: *mut bool,
    mut chars: *const ::core::ffi::c_char,
    charslen: size_t,
    mut escape: bool,
) {
    let mut i: size_t = 0 as size_t;
    while i < charslen {
        let fresh16 = i;
        i = i.wrapping_add(1);
        *map.offset(*chars.offset(fresh16 as isize) as ::core::ffi::c_uchar as isize) = escape;
    }
}
#[no_mangle]
pub unsafe extern "C" fn zif_ldap_escape(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut value: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut ignores: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut valuelen: size_t = 0 as size_t;
    let mut ignoreslen: size_t = 0 as size_t;
    let mut flags: zend_long = 0 as zend_long;
    let mut map: [bool; 256] = [
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
    ];
    let mut havecharlist: bool = false;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"s|sl\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut value,
        &raw mut valuelen,
        &raw mut ignores,
        &raw mut ignoreslen,
        &raw mut flags,
    ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int
    {
        return;
    }
    if php_zend_type_core::value_is_zero(valuelen) {
        let mut __z: *mut zval = return_value;
        let mut __s: *mut zend_string = zend_empty_string as *mut zend_string;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
        return;
    }
    if php_zend_type_core::flags_any_set(flags, PHP_LDAP_ESCAPE_FILTER as zend_long) {
        havecharlist = true;
        php_ldap_escape_map_set_chars(
            &raw mut map as *mut bool,
            b"\\*()\0\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                .wrapping_sub(1 as size_t),
            true_0 != 0,
        );
    }
    if php_zend_type_core::flags_any_set(flags, PHP_LDAP_ESCAPE_DN as zend_long) {
        havecharlist = true;
        php_ldap_escape_map_set_chars(
            &raw mut map as *mut bool,
            b"\\,=+<>;\"#\r\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
                .wrapping_sub(1 as size_t),
            true_0 != 0,
        );
    }
    if !havecharlist {
        let mut i: uint16_t = 0 as uint16_t;
        while (i as ::core::ffi::c_int) < 256 as ::core::ffi::c_int {
            map[i as usize] = true;
            i = i.wrapping_add(1);
        }
    }
    if php_zend_type_core::value_is_nonzero(ignoreslen) {
        php_ldap_escape_map_set_chars(
            &raw mut map as *mut bool,
            ignores,
            ignoreslen,
            false_0 != 0,
        );
    }
    let mut result: *mut zend_string = php_ldap_do_escape(
        &raw mut map as *mut bool,
        value,
        valuelen,
        flags,
    );
    if php_zend_type_core::ptr_is_absent(result.is_null()) {
        zend_argument_value_error(
            1 as uint32_t,
            b"is too long\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    let mut __z_0: *mut zval = return_value;
    let mut __s_0: *mut zend_string = result;
    (*__z_0).value.str_0 = __s_0 as *mut zend_string;
    (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
}
unsafe extern "C" fn php_ldap_exop(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut force_sync: bool,
) {
    let mut current_block: u64;
    let mut link: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut retdata: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut retoid: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut lretoid: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut reqoid: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut reqdata: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut server_controls_ht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut lreqdata: berval = berval {
        bv_len: 0,
        bv_val: ::core::ptr::null_mut::<::core::ffi::c_char>(),
    };
    let mut lretdata: *mut berval = ::core::ptr::null_mut::<berval>();
    let mut ld: *mut ldap_linkdata = ::core::ptr::null_mut::<ldap_linkdata>();
    let mut result: *mut ldap_resultdata = ::core::ptr::null_mut::<ldap_resultdata>();
    let mut ldap_res: *mut LDAPMessage = ::core::ptr::null_mut::<LDAPMessage>();
    let mut lserverctrls: *mut *mut LDAPControl = ::core::ptr::null_mut::<
        *mut LDAPControl,
    >();
    let mut rc: ::core::ffi::c_int = 0;
    let mut msgid: ::core::ffi::c_int = 0;
    if force_sync as ::core::ffi::c_int == false_0
        && (*execute_data).This.u2.num_args > 4 as uint32_t
    {
        zend_error(
            E_DEPRECATED,
            b"Calling ldap_exop() with more than 4 arguments is deprecated, use ldap_exop_sync() instead\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        if php_zend_type_core::ptr_is_present(executor_globals.exception.is_null()) as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
        {
            return;
        }
    }
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"OP|S!h!zz\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut link,
        ldap_link_ce,
        &raw mut reqoid,
        &raw mut reqdata,
        &raw mut server_controls_ht,
        &raw mut retdata,
        &raw mut retoid,
    ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int
    {
        return;
    }
    if php_zend_type_core::value_is_zero((*reqoid).len) {
        zend_argument_must_not_be_empty_error(2 as uint32_t);
        return;
    }
    ld = ldap_link_from_obj((*link).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*ld).link.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"LDAP connection has already been closed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::ptr_is_present(reqdata.is_null()) {
        lreqdata.bv_val = &raw mut (*reqdata).val as *mut ::core::ffi::c_char;
        lreqdata.bv_len = (*reqdata).len as ber_len_t;
    } else {
        lreqdata.bv_len = 0 as ber_len_t;
    }
    if php_zend_type_core::ptr_is_present(server_controls_ht.is_null()) {
        lserverctrls = php_ldap_controls_from_array(
            (*ld).link,
            server_controls_ht,
            4 as uint32_t,
        );
        if php_zend_type_core::ptr_is_absent(lserverctrls.is_null()) {
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            current_block = 14953014298761687642;
        } else {
            current_block = 13131896068329595644;
        }
    } else {
        current_block = 13131896068329595644;
    }
    match current_block {
        13131896068329595644 => {
            if force_sync as ::core::ffi::c_int != 0 || php_zend_type_core::ptr_is_present(retdata.is_null()) {
                rc = ldap_extended_operation_s(
                    (*ld).link,
                    &raw mut (*reqoid).val as *mut ::core::ffi::c_char,
                    if php_zend_type_core::value_is_positive(lreqdata.bv_len) {
                        &raw mut lreqdata
                    } else {
                        ::core::ptr::null_mut::<berval>()
                    },
                    lserverctrls,
                    ::core::ptr::null_mut::<*mut LDAPControl>(),
                    if php_zend_type_core::ptr_is_present(retoid.is_null()) {
                        &raw mut lretoid
                    } else {
                        ::core::ptr::null_mut::<*mut ::core::ffi::c_char>()
                    },
                    &raw mut lretdata,
                );
                if rc != LDAP_SUCCESS {
                    php_error_docref(
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        E_WARNING,
                        b"Extended operation %s failed: %s (%d)\0" as *const u8
                            as *const ::core::ffi::c_char,
                        &raw mut (*reqoid).val as *mut ::core::ffi::c_char,
                        ldap_err2string(rc),
                        rc,
                    );
                    (*return_value).u1.type_info = IS_FALSE as uint32_t;
                } else {
                    if php_zend_type_core::ptr_is_present(retoid.is_null()) {
                        if php_zend_type_core::ptr_is_present(lretoid.is_null()) {
                            let mut current_block_62: u64;
                            let mut _zv: *mut zval = retoid;
                            if true
                                || (zval_get_type(_zv) as ::core::ffi::c_int
                                    == 10 as ::core::ffi::c_int) as ::core::ffi::c_int
                                    as ::core::ffi::c_long != 0
                            {
                                let mut ref_0: *mut zend_reference = (*_zv).value.ref_0;
                                if php_zend_type_core::ptr_is_present((*ref_0).sources.ptr.is_null()) as ::core::ffi::c_int
                                    as ::core::ffi::c_long != 0
                                {
                                    zend_try_assign_typed_ref_string(ref_0, lretoid);
                                    current_block_62 = 15594603006322722090;
                                } else {
                                    _zv = &raw mut (*ref_0).val as *mut zval;
                                    current_block_62 = 8151474771948790331;
                                }
                            } else {
                                current_block_62 = 8151474771948790331;
                            }
                            match current_block_62 {
                                8151474771948790331 => {
                                    zval_ptr_safe_dtor(_zv as *mut zval);
                                    let mut _s: *const ::core::ffi::c_char = lretoid;
                                    let mut __z: *mut zval = _zv;
                                    let mut __s: *mut zend_string = zend_string_init(
                                        _s,
                                        strlen(_s),
                                        false,
                                    ) as *mut zend_string;
                                    (*__z).value.str_0 = __s as *mut zend_string;
                                    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
                                }
                                _ => {}
                            }
                            ldap_memfree(lretoid as *mut ::core::ffi::c_void);
                        } else {
                            let mut current_block_77: u64;
                            let mut _zv_0: *mut zval = retoid;
                            if true
                                || (zval_get_type(_zv_0) as ::core::ffi::c_int
                                    == 10 as ::core::ffi::c_int) as ::core::ffi::c_int
                                    as ::core::ffi::c_long != 0
                            {
                                let mut ref_1: *mut zend_reference = (*_zv_0).value.ref_0;
                                if php_zend_type_core::ptr_is_present((*ref_1).sources.ptr.is_null()) as ::core::ffi::c_int
                                    as ::core::ffi::c_long != 0
                                {
                                    zend_try_assign_typed_ref_empty_string(ref_1);
                                    current_block_77 = 17485376261910781866;
                                } else {
                                    _zv_0 = &raw mut (*ref_1).val as *mut zval;
                                    current_block_77 = 7158658067966855297;
                                }
                            } else {
                                current_block_77 = 7158658067966855297;
                            }
                            match current_block_77 {
                                7158658067966855297 => {
                                    zval_ptr_safe_dtor(_zv_0 as *mut zval);
                                    let mut __z_0: *mut zval = _zv_0;
                                    let mut __s_0: *mut zend_string = zend_empty_string
                                        as *mut zend_string;
                                    (*__z_0).value.str_0 = __s_0 as *mut zend_string;
                                    (*__z_0).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
                                }
                                _ => {}
                            }
                        }
                    }
                    if php_zend_type_core::ptr_is_present(lretdata.is_null()) {
                        if php_zend_type_core::ptr_is_present(retdata.is_null()) {
                            let mut current_block_94: u64;
                            let mut _zv_1: *mut zval = retdata;
                            if true
                                || (zval_get_type(_zv_1) as ::core::ffi::c_int
                                    == 10 as ::core::ffi::c_int) as ::core::ffi::c_int
                                    as ::core::ffi::c_long != 0
                            {
                                let mut ref_2: *mut zend_reference = (*_zv_1).value.ref_0;
                                if php_zend_type_core::ptr_is_present((*ref_2).sources.ptr.is_null()) as ::core::ffi::c_int
                                    as ::core::ffi::c_long != 0
                                {
                                    zend_try_assign_typed_ref_stringl(
                                        ref_2,
                                        (*lretdata).bv_val,
                                        (*lretdata).bv_len as size_t,
                                    );
                                    current_block_94 = 1417769144978639029;
                                } else {
                                    _zv_1 = &raw mut (*ref_2).val as *mut zval;
                                    current_block_94 = 2616667235040759262;
                                }
                            } else {
                                current_block_94 = 2616667235040759262;
                            }
                            match current_block_94 {
                                2616667235040759262 => {
                                    zval_ptr_safe_dtor(_zv_1 as *mut zval);
                                    let mut __z_1: *mut zval = _zv_1;
                                    let mut __s_1: *mut zend_string = zend_string_init(
                                        (*lretdata).bv_val,
                                        (*lretdata).bv_len as size_t,
                                        false,
                                    ) as *mut zend_string;
                                    (*__z_1).value.str_0 = __s_1 as *mut zend_string;
                                    (*__z_1).u1.type_info = IS_STRING_EX as uint32_t;
                                }
                                _ => {}
                            }
                        }
                        ldap_memfree((*lretdata).bv_val as *mut ::core::ffi::c_void);
                        ldap_memfree(lretdata as *mut ::core::ffi::c_void);
                    } else if php_zend_type_core::ptr_is_present(retdata.is_null()) {
                        let mut current_block_112: u64;
                        let mut _zv_2: *mut zval = retdata;
                        if true
                            || (zval_get_type(_zv_2) as ::core::ffi::c_int
                                == 10 as ::core::ffi::c_int) as ::core::ffi::c_int
                                as ::core::ffi::c_long != 0
                        {
                            let mut ref_3: *mut zend_reference = (*_zv_2).value.ref_0;
                            if php_zend_type_core::ptr_is_present((*ref_3).sources.ptr.is_null()) as ::core::ffi::c_int
                                as ::core::ffi::c_long != 0
                            {
                                zend_try_assign_typed_ref_empty_string(ref_3);
                                current_block_112 = 12963528325254160332;
                            } else {
                                _zv_2 = &raw mut (*ref_3).val as *mut zval;
                                current_block_112 = 10109057886293123569;
                            }
                        } else {
                            current_block_112 = 10109057886293123569;
                        }
                        match current_block_112 {
                            10109057886293123569 => {
                                zval_ptr_safe_dtor(_zv_2 as *mut zval);
                                let mut __z_2: *mut zval = _zv_2;
                                let mut __s_2: *mut zend_string = zend_empty_string
                                    as *mut zend_string;
                                (*__z_2).value.str_0 = __s_2 as *mut zend_string;
                                (*__z_2).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
                            }
                            _ => {}
                        }
                    }
                    (*return_value).u1.type_info = IS_TRUE as uint32_t;
                }
            } else {
                rc = ldap_extended_operation(
                    (*ld).link,
                    &raw mut (*reqoid).val as *mut ::core::ffi::c_char,
                    if php_zend_type_core::value_is_positive(lreqdata.bv_len) {
                        &raw mut lreqdata
                    } else {
                        ::core::ptr::null_mut::<berval>()
                    },
                    lserverctrls,
                    ::core::ptr::null_mut::<*mut LDAPControl>(),
                    &raw mut msgid,
                );
                if rc != LDAP_SUCCESS {
                    php_error_docref(
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        E_WARNING,
                        b"Extended operation %s failed: %s (%d)\0" as *const u8
                            as *const ::core::ffi::c_char,
                        &raw mut (*reqoid).val as *mut ::core::ffi::c_char,
                        ldap_err2string(rc),
                        rc,
                    );
                    (*return_value).u1.type_info = IS_FALSE as uint32_t;
                } else {
                    rc = ldap_result(
                        (*ld).link,
                        msgid,
                        1 as ::core::ffi::c_int,
                        ::core::ptr::null_mut::<timeval>(),
                        &raw mut ldap_res,
                    );
                    if rc == -(1 as ::core::ffi::c_int) {
                        php_error_docref(
                            ::core::ptr::null::<::core::ffi::c_char>(),
                            E_WARNING,
                            b"Extended operation %s failed\0" as *const u8
                                as *const ::core::ffi::c_char,
                            &raw mut (*reqoid).val as *mut ::core::ffi::c_char,
                        );
                        (*return_value).u1.type_info = IS_FALSE as uint32_t;
                    } else {
                        object_init_ex(return_value, ldap_result_ce);
                        result = ldap_result_from_obj(
                            (*return_value).value.obj as *mut zend_object,
                        );
                        (*result).result = ldap_res;
                    }
                }
            }
        }
        _ => {}
    }
    if php_zend_type_core::ptr_is_present(lserverctrls.is_null()) {
        _php_ldap_controls_free(&raw mut lserverctrls);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zif_ldap_exop(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    php_ldap_exop(execute_data, return_value, false_0 != 0);
}
#[no_mangle]
pub unsafe extern "C" fn zif_ldap_exop_sync(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    php_ldap_exop(execute_data, return_value, true_0 != 0);
}
#[no_mangle]
pub unsafe extern "C" fn zif_ldap_exop_passwd(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut link: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut serverctrls: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut luser: berval = berval {
        bv_len: 0 as ber_len_t,
        bv_val: ::core::ptr::null_mut::<::core::ffi::c_char>(),
    };
    let mut loldpw: berval = berval {
        bv_len: 0 as ber_len_t,
        bv_val: ::core::ptr::null_mut::<::core::ffi::c_char>(),
    };
    let mut lnewpw: berval = berval {
        bv_len: 0 as ber_len_t,
        bv_val: ::core::ptr::null_mut::<::core::ffi::c_char>(),
    };
    let mut lgenpasswd: berval = berval {
        bv_len: 0 as ber_len_t,
        bv_val: ::core::ptr::null_mut::<::core::ffi::c_char>(),
    };
    let mut ctrl: *mut LDAPControl = ::core::ptr::null_mut::<LDAPControl>();
    let mut lserverctrls: *mut *mut LDAPControl = ::core::ptr::null_mut::<
        *mut LDAPControl,
    >();
    let mut requestctrls: [*mut LDAPControl; 2] = [
        ::core::ptr::null_mut::<LDAPControl>(),
        ::core::ptr::null_mut::<LDAPControl>(),
    ];
    let mut ldap_res: *mut LDAPMessage = ::core::ptr::null_mut::<LDAPMessage>();
    let mut ld: *mut ldap_linkdata = ::core::ptr::null_mut::<ldap_linkdata>();
    let mut rc: ::core::ffi::c_int = 0;
    let mut msgid: ::core::ffi::c_int = 0;
    let mut err: ::core::ffi::c_int = 0;
    let mut errmsg: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"O|sssz/\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut link,
        ldap_link_ce,
        &raw mut luser.bv_val,
        &raw mut luser.bv_len,
        &raw mut loldpw.bv_val,
        &raw mut loldpw.bv_len,
        &raw mut lnewpw.bv_val,
        &raw mut lnewpw.bv_len,
        &raw mut serverctrls,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    ld = ldap_link_from_obj((*link).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*ld).link.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"LDAP connection has already been closed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::ptr_is_present(serverctrls.is_null()) {
        if ldap_create_passwordpolicy_control((*ld).link, &raw mut ctrl) == LDAP_SUCCESS
        {
            requestctrls[0 as ::core::ffi::c_int as usize] = ctrl;
        }
    }
    rc = ldap_passwd(
        (*ld).link,
        &raw mut luser,
        if php_zend_type_core::value_is_positive(loldpw.bv_len) {
            &raw mut loldpw
        } else {
            ::core::ptr::null_mut::<berval>()
        },
        if php_zend_type_core::value_is_positive(lnewpw.bv_len) {
            &raw mut lnewpw
        } else {
            ::core::ptr::null_mut::<berval>()
        },
        &raw mut requestctrls as *mut *mut LDAPControl,
        ::core::ptr::null_mut::<*mut LDAPControl>(),
        &raw mut msgid,
    );
    if !requestctrls[0 as ::core::ffi::c_int as usize].is_null() {
        ldap_control_free(requestctrls[0 as ::core::ffi::c_int as usize]);
    }
    if rc != LDAP_SUCCESS {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Passwd modify extended operation failed: %s (%d)\0" as *const u8
                as *const ::core::ffi::c_char,
            ldap_err2string(rc),
            rc,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
    } else {
        rc = ldap_result(
            (*ld).link,
            msgid,
            1 as ::core::ffi::c_int,
            ::core::ptr::null_mut::<timeval>(),
            &raw mut ldap_res,
        );
        if rc < 0 as ::core::ffi::c_int || php_zend_type_core::ptr_is_absent(ldap_res.is_null()) {
            rc = _get_lderrno((*ld).link);
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Passwd modify extended operation failed: %s (%d)\0" as *const u8
                    as *const ::core::ffi::c_char,
                ldap_err2string(rc),
                rc,
            );
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
        } else {
            rc = ldap_parse_passwd((*ld).link, ldap_res, &raw mut lgenpasswd);
            if rc != LDAP_SUCCESS {
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_WARNING,
                    b"Passwd modify extended operation failed: %s (%d)\0" as *const u8
                        as *const ::core::ffi::c_char,
                    ldap_err2string(rc),
                    rc,
                );
                (*return_value).u1.type_info = IS_FALSE as uint32_t;
            } else {
                rc = ldap_parse_result(
                    (*ld).link,
                    ldap_res,
                    &raw mut err,
                    ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
                    &raw mut errmsg,
                    ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_char>(),
                    if php_zend_type_core::ptr_is_present(serverctrls.is_null()) {
                        &raw mut lserverctrls
                    } else {
                        ::core::ptr::null_mut::<*mut *mut LDAPControl>()
                    },
                    0 as ::core::ffi::c_int,
                );
                if rc != LDAP_SUCCESS {
                    php_error_docref(
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        E_WARNING,
                        b"Passwd modify extended operation failed: %s (%d)\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        ldap_err2string(rc),
                        rc,
                    );
                    (*return_value).u1.type_info = IS_FALSE as uint32_t;
                } else {
                    if php_zend_type_core::ptr_is_present(serverctrls.is_null()) {
                        _php_ldap_controls_to_array(
                            (*ld).link,
                            lserverctrls,
                            serverctrls,
                            false_0 != 0,
                        );
                    }
                    if php_zend_type_core::value_is_zero(lnewpw.bv_len) {
                        if php_zend_type_core::value_is_zero(lgenpasswd.bv_len) {
                            let mut __z: *mut zval = return_value;
                            let mut __s: *mut zend_string = zend_empty_string
                                as *mut zend_string;
                            (*__z).value.str_0 = __s as *mut zend_string;
                            (*__z).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
                        } else {
                            let mut __z_0: *mut zval = return_value;
                            let mut __s_0: *mut zend_string = zend_string_init(
                                lgenpasswd.bv_val,
                                lgenpasswd.bv_len as size_t,
                                false,
                            ) as *mut zend_string;
                            (*__z_0).value.str_0 = __s_0 as *mut zend_string;
                            (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
                        }
                    } else if err == LDAP_SUCCESS {
                        (*return_value).u1.type_info = IS_TRUE as uint32_t;
                    } else {
                        php_error_docref(
                            ::core::ptr::null::<::core::ffi::c_char>(),
                            E_WARNING,
                            b"Passwd modify extended operation failed: %s (%d)\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            if php_zend_type_core::ptr_is_present(errmsg.is_null()) {
                                errmsg
                            } else {
                                ldap_err2string(err)
                            },
                            err,
                        );
                        (*return_value).u1.type_info = IS_FALSE as uint32_t;
                    }
                }
            }
        }
    }
    if php_zend_type_core::ptr_is_present(lgenpasswd.bv_val.is_null()) {
        ldap_memfree(lgenpasswd.bv_val as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present(ldap_res.is_null()) {
        ldap_msgfree(ldap_res);
    }
    if php_zend_type_core::ptr_is_present(errmsg.is_null()) {
        ldap_memfree(errmsg as *mut ::core::ffi::c_void);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zif_ldap_exop_whoami(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut link: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut lauthzid: *mut berval = ::core::ptr::null_mut::<berval>();
    let mut ld: *mut ldap_linkdata = ::core::ptr::null_mut::<ldap_linkdata>();
    let mut rc: ::core::ffi::c_int = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"O\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut link,
        ldap_link_ce,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    ld = ldap_link_from_obj((*link).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*ld).link.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"LDAP connection has already been closed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    rc = ldap_whoami_s(
        (*ld).link,
        &raw mut lauthzid,
        ::core::ptr::null_mut::<*mut LDAPControl>(),
        ::core::ptr::null_mut::<*mut LDAPControl>(),
    );
    if rc != LDAP_SUCCESS {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Whoami extended operation failed: %s (%d)\0" as *const u8
                as *const ::core::ffi::c_char,
            ldap_err2string(rc),
            rc,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if php_zend_type_core::ptr_is_absent(lauthzid.is_null()) {
        let mut __z: *mut zval = return_value;
        let mut __s: *mut zend_string = zend_empty_string as *mut zend_string;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
    } else {
        let mut __z_0: *mut zval = return_value;
        let mut __s_0: *mut zend_string = zend_string_init(
            (*lauthzid).bv_val,
            (*lauthzid).bv_len as size_t,
            false,
        ) as *mut zend_string;
        (*__z_0).value.str_0 = __s_0 as *mut zend_string;
        (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
        ldap_memfree((*lauthzid).bv_val as *mut ::core::ffi::c_void);
        ldap_memfree(lauthzid as *mut ::core::ffi::c_void);
    };
}
#[no_mangle]
pub unsafe extern "C" fn zif_ldap_exop_refresh(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut link: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut ttl: zend_long = 0;
    let mut ldn: berval = berval {
        bv_len: 0,
        bv_val: ::core::ptr::null_mut::<::core::ffi::c_char>(),
    };
    let mut lttl: ber_int_t = 0;
    let mut newttl: ber_int_t = 0;
    let mut ld: *mut ldap_linkdata = ::core::ptr::null_mut::<ldap_linkdata>();
    let mut rc: ::core::ffi::c_int = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"Osl\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut link,
        ldap_link_ce,
        &raw mut ldn.bv_val,
        &raw mut ldn.bv_len,
        &raw mut ttl,
    ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int
    {
        return;
    }
    ld = ldap_link_from_obj((*link).value.obj as *mut zend_object);
    if php_zend_type_core::ptr_is_absent((*ld).link.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"LDAP connection has already been closed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    lttl = ttl as ber_int_t;
    rc = ldap_refresh_s(
        (*ld).link,
        &raw mut ldn,
        lttl,
        &raw mut newttl,
        ::core::ptr::null_mut::<*mut LDAPControl>(),
        ::core::ptr::null_mut::<*mut LDAPControl>(),
    );
    if rc != LDAP_SUCCESS {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Refresh extended operation failed: %s (%d)\0" as *const u8
                as *const ::core::ffi::c_char,
            ldap_err2string(rc),
            rc,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = newttl as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub static mut ldap_module_entry: zend_module_entry = unsafe {
    _zend_module_entry {
        size: ::core::mem::size_of::<zend_module_entry>() as ::core::ffi::c_ushort,
        zend_api: ZEND_MODULE_API_NO as ::core::ffi::c_uint,
        zend_debug: ZEND_DEBUG as ::core::ffi::c_uchar,
        zts: USING_ZTS as ::core::ffi::c_uchar,
        ini_entry: ::core::ptr::null::<_zend_ini_entry>(),
        deps: ::core::ptr::null::<_zend_module_dep>(),
        name: b"ldap\0" as *const u8 as *const ::core::ffi::c_char,
        functions: &raw const ext_functions as *const _zend_function_entry,
        module_startup_func: Some(
            zm_startup_ldap
                as unsafe extern "C" fn(
                    ::core::ffi::c_int,
                    ::core::ffi::c_int,
                ) -> zend_result,
        ),
        module_shutdown_func: Some(
            zm_shutdown_ldap
                as unsafe extern "C" fn(
                    ::core::ffi::c_int,
                    ::core::ffi::c_int,
                ) -> zend_result,
        ),
        request_startup_func: Some(
            zm_activate_ldap
                as unsafe extern "C" fn(
                    ::core::ffi::c_int,
                    ::core::ffi::c_int,
                ) -> zend_result,
        ),
        request_shutdown_func: None,
        info_func: Some(
            zm_info_ldap as unsafe extern "C" fn(*mut zend_module_entry) -> (),
        ),
        version: PHP_LDAP_VERSION.as_ptr(),
        globals_size: ::core::mem::size_of::<zend_ldap_globals>() as size_t,
        globals_ptr: &raw const ldap_globals as *mut zend_ldap_globals
            as *mut ::core::ffi::c_void,
        globals_ctor: ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut zend_ldap_globals) -> ()>,
            Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
        >(
            Some(
                zm_globals_ctor_ldap
                    as unsafe extern "C" fn(*mut zend_ldap_globals) -> (),
            ),
        ),
        globals_dtor: None,
        post_deactivate_func: None,
        module_started: 0 as ::core::ffi::c_int,
        type_0: 0 as ::core::ffi::c_uchar,
        handle: NULL_0,
        module_number: 0 as ::core::ffi::c_int,
        build_id: b"API20250925,NTS\0" as *const u8 as *const ::core::ffi::c_char,
    }
};
pub const PHP_LDAP_VERSION: [::core::ffi::c_char; 11] = PHP_VERSION;
pub const LDAP_MODIFY_BATCH_ADD: ::core::ffi::c_int = 0x1 as ::core::ffi::c_int;
pub const LDAP_MODIFY_BATCH_REMOVE: ::core::ffi::c_int = 0x2 as ::core::ffi::c_int;
pub const LDAP_MODIFY_BATCH_REMOVE_ALL: ::core::ffi::c_int = 0x12 as ::core::ffi::c_int;
pub const LDAP_MODIFY_BATCH_REPLACE: ::core::ffi::c_int = 0x3 as ::core::ffi::c_int;
pub const LDAP_MODIFY_BATCH_ATTRIB: [::core::ffi::c_char; 7] = unsafe {
    ::core::mem::transmute::<[u8; 7], [::core::ffi::c_char; 7]>(*b"attrib\0")
};
pub const LDAP_MODIFY_BATCH_MODTYPE: [::core::ffi::c_char; 8] = unsafe {
    ::core::mem::transmute::<[u8; 8], [::core::ffi::c_char; 8]>(*b"modtype\0")
};
pub const LDAP_MODIFY_BATCH_VALUES: [::core::ffi::c_char; 7] = unsafe {
    ::core::mem::transmute::<[u8; 7], [::core::ffi::c_char; 7]>(*b"values\0")
};
pub const SASL_CB_LIST_END: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const SASL_CB_USER: ::core::ffi::c_ulong = 16385 as ::core::ffi::c_ulong;
pub const SASL_CB_AUTHNAME: ::core::ffi::c_ulong = 16386 as ::core::ffi::c_ulong;
pub const SASL_CB_PASS: ::core::ffi::c_ulong = 16388 as ::core::ffi::c_ulong;
pub const SASL_CB_GETREALM: ::core::ffi::c_ulong = 16392 as ::core::ffi::c_ulong;
static mut arginfo_ldap_connect: [zend_internal_arg_info; 3] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
static mut arginfo_ldap_unbind: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_ldap_bind: [zend_internal_arg_info; 4] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 4];
static mut arginfo_ldap_bind_ext: [zend_internal_arg_info; 5] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 5];
static mut arginfo_ldap_sasl_bind: [zend_internal_arg_info; 9] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 9];
static mut arginfo_ldap_read: [zend_internal_arg_info; 10] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 10];
static mut arginfo_ldap_free_result: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_ldap_count_entries: [zend_internal_arg_info; 3] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
static mut arginfo_ldap_first_entry: [zend_internal_arg_info; 3] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
static mut arginfo_ldap_next_entry: [zend_internal_arg_info; 3] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
static mut arginfo_ldap_get_entries: [zend_internal_arg_info; 3] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
static mut arginfo_ldap_first_attribute: [zend_internal_arg_info; 3] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
static mut arginfo_ldap_get_attributes: [zend_internal_arg_info; 3] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
static mut arginfo_ldap_get_values_len: [zend_internal_arg_info; 4] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 4];
static mut arginfo_ldap_explode_dn: [zend_internal_arg_info; 3] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
static mut arginfo_ldap_dn2ufn: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_ldap_add: [zend_internal_arg_info; 5] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 5];
static mut arginfo_ldap_add_ext: [zend_internal_arg_info; 5] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 5];
static mut arginfo_ldap_delete: [zend_internal_arg_info; 4] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 4];
static mut arginfo_ldap_delete_ext: [zend_internal_arg_info; 4] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 4];
static mut arginfo_ldap_modify_batch: [zend_internal_arg_info; 5] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 5];
static mut arginfo_ldap_errno: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_ldap_error: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_ldap_err2str: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_ldap_compare: [zend_internal_arg_info; 6] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 6];
static mut arginfo_ldap_rename: [zend_internal_arg_info; 7] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 7];
static mut arginfo_ldap_rename_ext: [zend_internal_arg_info; 7] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 7];
static mut arginfo_ldap_get_option: [zend_internal_arg_info; 4] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 4];
static mut arginfo_ldap_set_option: [zend_internal_arg_info; 4] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 4];
static mut arginfo_ldap_count_references: [zend_internal_arg_info; 3] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
static mut arginfo_ldap_first_reference: [zend_internal_arg_info; 3] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
static mut arginfo_ldap_next_reference: [zend_internal_arg_info; 3] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
static mut arginfo_ldap_parse_reference: [zend_internal_arg_info; 4] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 4];
static mut arginfo_ldap_parse_result: [zend_internal_arg_info; 8] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 8];
static mut arginfo_ldap_set_rebind_proc: [zend_internal_arg_info; 3] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
static mut arginfo_ldap_start_tls: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_ldap_escape: [zend_internal_arg_info; 4] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 4];
static mut arginfo_ldap_exop: [zend_internal_arg_info; 7] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 7];
static mut arginfo_ldap_exop_sync: [zend_internal_arg_info; 7] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 7];
static mut arginfo_ldap_exop_passwd: [zend_internal_arg_info; 6] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 6];
static mut arginfo_ldap_exop_whoami: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_ldap_exop_refresh: [zend_internal_arg_info; 4] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 4];
static mut arginfo_ldap_parse_exop: [zend_internal_arg_info; 5] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 5];
pub static mut ext_functions: [zend_function_entry; 57] = [_zend_function_entry {
    fname: ::core::ptr::null::<::core::ffi::c_char>(),
    handler: None,
    arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
    num_args: 0,
    flags: 0,
    frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
    doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
}; 57];
unsafe extern "C" fn register_ldap_symbols(mut module_number: ::core::ffi::c_int) {
    zend_register_long_constant(
        b"LDAP_DEREF_NEVER\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
            .wrapping_sub(1 as size_t),
        0 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"LDAP_DEREF_SEARCHING\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as size_t)
            .wrapping_sub(1 as size_t),
        0x1 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"LDAP_DEREF_FINDING\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
            .wrapping_sub(1 as size_t),
        0x2 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"LDAP_DEREF_ALWAYS\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
            .wrapping_sub(1 as size_t),
        0x3 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"LDAP_MODIFY_BATCH_ADD\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as size_t)
            .wrapping_sub(1 as size_t),
        0x1 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"LDAP_MODIFY_BATCH_REMOVE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as size_t)
            .wrapping_sub(1 as size_t),
        0x2 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"LDAP_MODIFY_BATCH_REMOVE_ALL\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 29]>() as size_t)
            .wrapping_sub(1 as size_t),
        0x12 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"LDAP_MODIFY_BATCH_REPLACE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 26]>() as size_t)
            .wrapping_sub(1 as size_t),
        0x3 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_string_constant(
        b"LDAP_MODIFY_BATCH_ATTRIB\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as size_t)
            .wrapping_sub(1 as size_t),
        b"attrib\0" as *const u8 as *const ::core::ffi::c_char,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_string_constant(
        b"LDAP_MODIFY_BATCH_MODTYPE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 26]>() as size_t)
            .wrapping_sub(1 as size_t),
        b"modtype\0" as *const u8 as *const ::core::ffi::c_char,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_string_constant(
        b"LDAP_MODIFY_BATCH_VALUES\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as size_t)
            .wrapping_sub(1 as size_t),
        b"values\0" as *const u8 as *const ::core::ffi::c_char,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"LDAP_OPT_DEREF\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        0x2 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"LDAP_OPT_SIZELIMIT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
            .wrapping_sub(1 as size_t),
        0x3 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"LDAP_OPT_TIMELIMIT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
            .wrapping_sub(1 as size_t),
        0x4 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"LDAP_OPT_NETWORK_TIMEOUT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as size_t)
            .wrapping_sub(1 as size_t),
        0x5005 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"LDAP_OPT_TIMEOUT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
            .wrapping_sub(1 as size_t),
        0x5002 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"LDAP_OPT_PROTOCOL_VERSION\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 26]>() as size_t)
            .wrapping_sub(1 as size_t),
        0x11 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"LDAP_OPT_ERROR_NUMBER\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as size_t)
            .wrapping_sub(1 as size_t),
        0x31 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"LDAP_OPT_REFERRALS\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
            .wrapping_sub(1 as size_t),
        0x8 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"LDAP_OPT_RESTART\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
            .wrapping_sub(1 as size_t),
        0x9 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"LDAP_OPT_HOST_NAME\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
            .wrapping_sub(1 as size_t),
        0x30 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"LDAP_OPT_ERROR_STRING\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as size_t)
            .wrapping_sub(1 as size_t),
        0x32 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"LDAP_OPT_MATCHED_DN\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t)
            .wrapping_sub(1 as size_t),
        0x33 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"LDAP_OPT_SERVER_CONTROLS\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as size_t)
            .wrapping_sub(1 as size_t),
        0x12 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"LDAP_OPT_CLIENT_CONTROLS\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as size_t)
            .wrapping_sub(1 as size_t),
        0x13 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"LDAP_OPT_DEBUG_LEVEL\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as size_t)
            .wrapping_sub(1 as size_t),
        0x5001 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"LDAP_OPT_DIAGNOSTIC_MESSAGE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 28]>() as size_t)
            .wrapping_sub(1 as size_t),
        0x32 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"LDAP_OPT_X_SASL_MECH\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as size_t)
            .wrapping_sub(1 as size_t),
        0x6100 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"LDAP_OPT_X_SASL_REALM\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as size_t)
            .wrapping_sub(1 as size_t),
        0x6101 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"LDAP_OPT_X_SASL_AUTHCID\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as size_t)
            .wrapping_sub(1 as size_t),
        0x6102 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"LDAP_OPT_X_SASL_AUTHZID\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as size_t)
            .wrapping_sub(1 as size_t),
        0x6103 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"LDAP_OPT_X_SASL_NOCANON\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as size_t)
            .wrapping_sub(1 as size_t),
        0x610b as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"LDAP_OPT_X_SASL_USERNAME\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as size_t)
            .wrapping_sub(1 as size_t),
        0x610c as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"LDAP_OPT_X_TLS_REQUIRE_CERT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 28]>() as size_t)
            .wrapping_sub(1 as size_t),
        0x6006 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"LDAP_OPT_X_TLS_NEVER\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as size_t)
            .wrapping_sub(1 as size_t),
        0 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"LDAP_OPT_X_TLS_HARD\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t)
            .wrapping_sub(1 as size_t),
        1 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"LDAP_OPT_X_TLS_DEMAND\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as size_t)
            .wrapping_sub(1 as size_t),
        2 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"LDAP_OPT_X_TLS_ALLOW\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as size_t)
            .wrapping_sub(1 as size_t),
        3 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"LDAP_OPT_X_TLS_TRY\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
            .wrapping_sub(1 as size_t),
        4 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"LDAP_OPT_X_TLS_CACERTDIR\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as size_t)
            .wrapping_sub(1 as size_t),
        0x6003 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"LDAP_OPT_X_TLS_CACERTFILE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 26]>() as size_t)
            .wrapping_sub(1 as size_t),
        0x6002 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"LDAP_OPT_X_TLS_CERTFILE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as size_t)
            .wrapping_sub(1 as size_t),
        0x6004 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"LDAP_OPT_X_TLS_CIPHER_SUITE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 28]>() as size_t)
            .wrapping_sub(1 as size_t),
        0x6008 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"LDAP_OPT_X_TLS_KEYFILE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as size_t)
            .wrapping_sub(1 as size_t),
        0x6005 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"LDAP_OPT_X_TLS_RANDOM_FILE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 27]>() as size_t)
            .wrapping_sub(1 as size_t),
        0x6009 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"LDAP_OPT_X_TLS_CRLCHECK\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as size_t)
            .wrapping_sub(1 as size_t),
        0x600b as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"LDAP_OPT_X_TLS_CRL_NONE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as size_t)
            .wrapping_sub(1 as size_t),
        0 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"LDAP_OPT_X_TLS_CRL_PEER\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as size_t)
            .wrapping_sub(1 as size_t),
        1 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"LDAP_OPT_X_TLS_CRL_ALL\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as size_t)
            .wrapping_sub(1 as size_t),
        2 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"LDAP_OPT_X_TLS_DHFILE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as size_t)
            .wrapping_sub(1 as size_t),
        0x600e as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"LDAP_OPT_X_TLS_CRLFILE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as size_t)
            .wrapping_sub(1 as size_t),
        0x6010 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"LDAP_OPT_X_TLS_PROTOCOL_MIN\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 28]>() as size_t)
            .wrapping_sub(1 as size_t),
        0x6007 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"LDAP_OPT_X_TLS_PROTOCOL_SSL2\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 29]>() as size_t)
            .wrapping_sub(1 as size_t),
        ((2 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int) as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"LDAP_OPT_X_TLS_PROTOCOL_SSL3\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 29]>() as size_t)
            .wrapping_sub(1 as size_t),
        ((3 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int) as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"LDAP_OPT_X_TLS_PROTOCOL_TLS1_0\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 31]>() as size_t)
            .wrapping_sub(1 as size_t),
        (((3 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
            + 1 as ::core::ffi::c_int) as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"LDAP_OPT_X_TLS_PROTOCOL_TLS1_1\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 31]>() as size_t)
            .wrapping_sub(1 as size_t),
        (((3 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
            + 2 as ::core::ffi::c_int) as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"LDAP_OPT_X_TLS_PROTOCOL_TLS1_2\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 31]>() as size_t)
            .wrapping_sub(1 as size_t),
        (((3 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
            + 3 as ::core::ffi::c_int) as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"LDAP_OPT_X_TLS_PROTOCOL_TLS1_3\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 31]>() as size_t)
            .wrapping_sub(1 as size_t),
        (((3 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
            + 4 as ::core::ffi::c_int) as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"LDAP_OPT_X_TLS_PROTOCOL_MAX\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 28]>() as size_t)
            .wrapping_sub(1 as size_t),
        0x601b as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"LDAP_OPT_X_TLS_PACKAGE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as size_t)
            .wrapping_sub(1 as size_t),
        0x6011 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"LDAP_OPT_X_KEEPALIVE_IDLE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 26]>() as size_t)
            .wrapping_sub(1 as size_t),
        0x6300 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"LDAP_OPT_X_KEEPALIVE_PROBES\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 28]>() as size_t)
            .wrapping_sub(1 as size_t),
        0x6301 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"LDAP_OPT_X_KEEPALIVE_INTERVAL\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 30]>() as size_t)
            .wrapping_sub(1 as size_t),
        0x6302 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"LDAP_ESCAPE_FILTER\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
            .wrapping_sub(1 as size_t),
        0x1 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"LDAP_ESCAPE_DN\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        0x2 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_string_constant(
        b"LDAP_EXOP_START_TLS\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t)
            .wrapping_sub(1 as size_t),
        b"1.3.6.1.4.1.1466.20037\0" as *const u8 as *const ::core::ffi::c_char,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_string_constant(
        b"LDAP_EXOP_MODIFY_PASSWD\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as size_t)
            .wrapping_sub(1 as size_t),
        b"1.3.6.1.4.1.4203.1.11.1\0" as *const u8 as *const ::core::ffi::c_char,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_string_constant(
        b"LDAP_EXOP_REFRESH\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
            .wrapping_sub(1 as size_t),
        b"1.3.6.1.4.1.1466.101.119.1\0" as *const u8 as *const ::core::ffi::c_char,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_string_constant(
        b"LDAP_EXOP_WHO_AM_I\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
            .wrapping_sub(1 as size_t),
        b"1.3.6.1.4.1.4203.1.11.3\0" as *const u8 as *const ::core::ffi::c_char,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_string_constant(
        b"LDAP_EXOP_TURN\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        b"1.3.6.1.1.19\0" as *const u8 as *const ::core::ffi::c_char,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_string_constant(
        b"LDAP_CONTROL_MANAGEDSAIT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as size_t)
            .wrapping_sub(1 as size_t),
        b"2.16.840.1.113730.3.4.2\0" as *const u8 as *const ::core::ffi::c_char,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_string_constant(
        b"LDAP_CONTROL_PROXY_AUTHZ\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as size_t)
            .wrapping_sub(1 as size_t),
        b"2.16.840.1.113730.3.4.18\0" as *const u8 as *const ::core::ffi::c_char,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_string_constant(
        b"LDAP_CONTROL_SUBENTRIES\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as size_t)
            .wrapping_sub(1 as size_t),
        b"1.3.6.1.4.1.4203.1.10.1\0" as *const u8 as *const ::core::ffi::c_char,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_string_constant(
        b"LDAP_CONTROL_VALUESRETURNFILTER\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 32]>() as size_t)
            .wrapping_sub(1 as size_t),
        b"1.2.826.0.1.3344810.2.3\0" as *const u8 as *const ::core::ffi::c_char,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_string_constant(
        b"LDAP_CONTROL_ASSERT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t)
            .wrapping_sub(1 as size_t),
        b"1.3.6.1.1.12\0" as *const u8 as *const ::core::ffi::c_char,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_string_constant(
        b"LDAP_CONTROL_PRE_READ\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as size_t)
            .wrapping_sub(1 as size_t),
        b"1.3.6.1.1.13.1\0" as *const u8 as *const ::core::ffi::c_char,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_string_constant(
        b"LDAP_CONTROL_POST_READ\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as size_t)
            .wrapping_sub(1 as size_t),
        b"1.3.6.1.1.13.2\0" as *const u8 as *const ::core::ffi::c_char,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_string_constant(
        b"LDAP_CONTROL_SORTREQUEST\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as size_t)
            .wrapping_sub(1 as size_t),
        b"1.2.840.113556.1.4.473\0" as *const u8 as *const ::core::ffi::c_char,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_string_constant(
        b"LDAP_CONTROL_SORTRESPONSE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 26]>() as size_t)
            .wrapping_sub(1 as size_t),
        b"1.2.840.113556.1.4.474\0" as *const u8 as *const ::core::ffi::c_char,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_string_constant(
        b"LDAP_CONTROL_PAGEDRESULTS\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 26]>() as size_t)
            .wrapping_sub(1 as size_t),
        b"1.2.840.113556.1.4.319\0" as *const u8 as *const ::core::ffi::c_char,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_string_constant(
        b"LDAP_CONTROL_AUTHZID_REQUEST\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 29]>() as size_t)
            .wrapping_sub(1 as size_t),
        b"2.16.840.1.113730.3.4.16\0" as *const u8 as *const ::core::ffi::c_char,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_string_constant(
        b"LDAP_CONTROL_AUTHZID_RESPONSE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 30]>() as size_t)
            .wrapping_sub(1 as size_t),
        b"2.16.840.1.113730.3.4.15\0" as *const u8 as *const ::core::ffi::c_char,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_string_constant(
        b"LDAP_CONTROL_SYNC\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
            .wrapping_sub(1 as size_t),
        b"1.3.6.1.4.1.4203.1.9.1.1\0" as *const u8 as *const ::core::ffi::c_char,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_string_constant(
        b"LDAP_CONTROL_SYNC_STATE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as size_t)
            .wrapping_sub(1 as size_t),
        b"1.3.6.1.4.1.4203.1.9.1.2\0" as *const u8 as *const ::core::ffi::c_char,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_string_constant(
        b"LDAP_CONTROL_SYNC_DONE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as size_t)
            .wrapping_sub(1 as size_t),
        b"1.3.6.1.4.1.4203.1.9.1.3\0" as *const u8 as *const ::core::ffi::c_char,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_string_constant(
        b"LDAP_CONTROL_DONTUSECOPY\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as size_t)
            .wrapping_sub(1 as size_t),
        b"1.3.6.1.1.22\0" as *const u8 as *const ::core::ffi::c_char,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_string_constant(
        b"LDAP_CONTROL_PASSWORDPOLICYREQUEST\0" as *const u8
            as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 35]>() as size_t)
            .wrapping_sub(1 as size_t),
        b"1.3.6.1.4.1.42.2.27.8.5.1\0" as *const u8 as *const ::core::ffi::c_char,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_string_constant(
        b"LDAP_CONTROL_PASSWORDPOLICYRESPONSE\0" as *const u8
            as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 36]>() as size_t)
            .wrapping_sub(1 as size_t),
        b"1.3.6.1.4.1.42.2.27.8.5.1\0" as *const u8 as *const ::core::ffi::c_char,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_string_constant(
        b"LDAP_CONTROL_X_INCREMENTAL_VALUES\0" as *const u8
            as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 34]>() as size_t)
            .wrapping_sub(1 as size_t),
        b"1.2.840.113556.1.4.802\0" as *const u8 as *const ::core::ffi::c_char,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_string_constant(
        b"LDAP_CONTROL_X_DOMAIN_SCOPE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 28]>() as size_t)
            .wrapping_sub(1 as size_t),
        b"1.2.840.113556.1.4.1339\0" as *const u8 as *const ::core::ffi::c_char,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_string_constant(
        b"LDAP_CONTROL_X_PERMISSIVE_MODIFY\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 33]>() as size_t)
            .wrapping_sub(1 as size_t),
        b"1.2.840.113556.1.4.1413\0" as *const u8 as *const ::core::ffi::c_char,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_string_constant(
        b"LDAP_CONTROL_X_SEARCH_OPTIONS\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 30]>() as size_t)
            .wrapping_sub(1 as size_t),
        b"1.2.840.113556.1.4.1340\0" as *const u8 as *const ::core::ffi::c_char,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_string_constant(
        b"LDAP_CONTROL_X_TREE_DELETE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 27]>() as size_t)
            .wrapping_sub(1 as size_t),
        b"1.2.840.113556.1.4.805\0" as *const u8 as *const ::core::ffi::c_char,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_string_constant(
        b"LDAP_CONTROL_X_EXTENDED_DN\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 27]>() as size_t)
            .wrapping_sub(1 as size_t),
        b"1.2.840.113556.1.4.529\0" as *const u8 as *const ::core::ffi::c_char,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_string_constant(
        b"LDAP_CONTROL_VLVREQUEST\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as size_t)
            .wrapping_sub(1 as size_t),
        b"2.16.840.1.113730.3.4.9\0" as *const u8 as *const ::core::ffi::c_char,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_string_constant(
        b"LDAP_CONTROL_VLVRESPONSE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as size_t)
            .wrapping_sub(1 as size_t),
        b"2.16.840.1.113730.3.4.10\0" as *const u8 as *const ::core::ffi::c_char,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_add_parameter_attribute(
        zend_hash_str_find_ptr(
            compiler_globals.function_table,
            b"ldap_bind\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as *mut zend_function,
        2 as uint32_t,
        *zend_known_strings
            .offset(ZEND_STR_SENSITIVEPARAMETER as ::core::ffi::c_int as isize)
            as *mut zend_string,
        0 as uint32_t,
    );
    zend_add_parameter_attribute(
        zend_hash_str_find_ptr(
            compiler_globals.function_table,
            b"ldap_bind_ext\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as *mut zend_function,
        2 as uint32_t,
        *zend_known_strings
            .offset(ZEND_STR_SENSITIVEPARAMETER as ::core::ffi::c_int as isize)
            as *mut zend_string,
        0 as uint32_t,
    );
    zend_add_parameter_attribute(
        zend_hash_str_find_ptr(
            compiler_globals.function_table,
            b"ldap_sasl_bind\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as *mut zend_function,
        2 as uint32_t,
        *zend_known_strings
            .offset(ZEND_STR_SENSITIVEPARAMETER as ::core::ffi::c_int as isize)
            as *mut zend_string,
        0 as uint32_t,
    );
    zend_add_parameter_attribute(
        zend_hash_str_find_ptr(
            compiler_globals.function_table,
            b"ldap_exop_passwd\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as *mut zend_function,
        2 as uint32_t,
        *zend_known_strings
            .offset(ZEND_STR_SENSITIVEPARAMETER as ::core::ffi::c_int as isize)
            as *mut zend_string,
        0 as uint32_t,
    );
    zend_add_parameter_attribute(
        zend_hash_str_find_ptr(
            compiler_globals.function_table,
            b"ldap_exop_passwd\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as *mut zend_function,
        3 as uint32_t,
        *zend_known_strings
            .offset(ZEND_STR_SENSITIVEPARAMETER as ::core::ffi::c_int as isize)
            as *mut zend_string,
        0 as uint32_t,
    );
}
unsafe extern "C" fn register_class_LDAP_Connection() -> *mut zend_class_entry {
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
        b"LDAP\\Connection\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"LDAP\\Connection\0" as *const u8 as *const ::core::ffi::c_char),
        true,
    ) as *mut zend_string;
    ce.default_object_handlers = &raw const std_object_handlers;
    ce.info.internal.builtin_functions = ::core::ptr::null::<_zend_function_entry>();
    class_entry = zend_register_internal_class_with_flags(
        &raw mut ce,
        ::core::ptr::null_mut::<zend_class_entry>(),
        (ZEND_ACC_FINAL | ZEND_ACC_NO_DYNAMIC_PROPERTIES | ZEND_ACC_NOT_SERIALIZABLE)
            as uint32_t,
    );
    return class_entry;
}
unsafe extern "C" fn register_class_LDAP_Result() -> *mut zend_class_entry {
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
        b"LDAP\\Result\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"LDAP\\Result\0" as *const u8 as *const ::core::ffi::c_char),
        true,
    ) as *mut zend_string;
    ce.default_object_handlers = &raw const std_object_handlers;
    ce.info.internal.builtin_functions = ::core::ptr::null::<_zend_function_entry>();
    class_entry = zend_register_internal_class_with_flags(
        &raw mut ce,
        ::core::ptr::null_mut::<zend_class_entry>(),
        (ZEND_ACC_FINAL | ZEND_ACC_NO_DYNAMIC_PROPERTIES | ZEND_ACC_NOT_SERIALIZABLE)
            as uint32_t,
    );
    return class_entry;
}
unsafe extern "C" fn register_class_LDAP_ResultEntry() -> *mut zend_class_entry {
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
        b"LDAP\\ResultEntry\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"LDAP\\ResultEntry\0" as *const u8 as *const ::core::ffi::c_char),
        true,
    ) as *mut zend_string;
    ce.default_object_handlers = &raw const std_object_handlers;
    ce.info.internal.builtin_functions = ::core::ptr::null::<_zend_function_entry>();
    class_entry = zend_register_internal_class_with_flags(
        &raw mut ce,
        ::core::ptr::null_mut::<zend_class_entry>(),
        (ZEND_ACC_FINAL | ZEND_ACC_NO_DYNAMIC_PROPERTIES | ZEND_ACC_NOT_SERIALIZABLE)
            as uint32_t,
    );
    return class_entry;
}
pub const ZEND_DEBUG: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZEND_MM_ALIGNMENT: size_t = 8 as ::core::ffi::c_int as size_t;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_long;
pub const E_DEPRECATED: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 13 as ::core::ffi::c_long;
pub const LDAP_VENDOR_VERSION: ::core::ffi::c_int = 20610 as ::core::ffi::c_int;
pub const PHP_VERSION: [::core::ffi::c_char; 11] = unsafe {
    ::core::mem::transmute::<[u8; 11], [::core::ffi::c_char; 11]>(*b"8.5.15-dev\0")
};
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
            name: b"ldap.max_links\0" as *const u8 as *const ::core::ffi::c_char,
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
            mh_arg2: &raw mut ldap_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"-1\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: Some(
                display_link_numbers
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        ::core::ffi::c_int,
                    ) -> (),
            ),
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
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
    ext_functions = [
        _zend_function_entry {
            fname: b"ldap_connect\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_ldap_connect
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_ldap_connect as *const _zend_internal_arg_info,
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
            fname: b"ldap_unbind\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_ldap_unbind
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_ldap_unbind as *const _zend_internal_arg_info,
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
            fname: b"ldap_close\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_ldap_unbind
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_ldap_unbind as *const _zend_internal_arg_info,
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
            fname: b"ldap_bind\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_ldap_bind
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_ldap_bind as *const _zend_internal_arg_info,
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
            fname: b"ldap_bind_ext\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_ldap_bind_ext
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_ldap_bind_ext as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 5]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"ldap_sasl_bind\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_ldap_sasl_bind
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_ldap_sasl_bind
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 9]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"ldap_read\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_ldap_read
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_ldap_read as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 10]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"ldap_list\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_ldap_list
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_ldap_read as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 10]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"ldap_search\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_ldap_search
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_ldap_read as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 10]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"ldap_free_result\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_ldap_free_result
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_ldap_free_result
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
            fname: b"ldap_count_entries\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_ldap_count_entries
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_ldap_count_entries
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
            fname: b"ldap_first_entry\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_ldap_first_entry
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_ldap_first_entry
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
            fname: b"ldap_next_entry\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_ldap_next_entry
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_ldap_next_entry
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
            fname: b"ldap_get_entries\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_ldap_get_entries
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_ldap_get_entries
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
            fname: b"ldap_first_attribute\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_ldap_first_attribute
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_ldap_first_attribute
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
            fname: b"ldap_next_attribute\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_ldap_next_attribute
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_ldap_first_attribute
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
            fname: b"ldap_get_attributes\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_ldap_get_attributes
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_ldap_get_attributes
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
            fname: b"ldap_get_values_len\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_ldap_get_values_len
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_ldap_get_values_len
                as *const _zend_internal_arg_info,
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
            fname: b"ldap_get_values\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_ldap_get_values_len
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_ldap_get_values_len
                as *const _zend_internal_arg_info,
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
            fname: b"ldap_get_dn\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_ldap_get_dn
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_ldap_first_attribute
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
            fname: b"ldap_explode_dn\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_ldap_explode_dn
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_ldap_explode_dn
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
            fname: b"ldap_dn2ufn\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_ldap_dn2ufn
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_ldap_dn2ufn as *const _zend_internal_arg_info,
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
            fname: b"ldap_add\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_ldap_add
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_ldap_add as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 5]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"ldap_add_ext\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_ldap_add_ext
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_ldap_add_ext as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 5]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"ldap_delete\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_ldap_delete
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_ldap_delete as *const _zend_internal_arg_info,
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
            fname: b"ldap_delete_ext\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_ldap_delete_ext
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_ldap_delete_ext
                as *const _zend_internal_arg_info,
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
            fname: b"ldap_modify_batch\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_ldap_modify_batch
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_ldap_modify_batch
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 5]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"ldap_mod_add\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_ldap_mod_add
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_ldap_add as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 5]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"ldap_mod_add_ext\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_ldap_mod_add_ext
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_ldap_add_ext as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 5]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"ldap_mod_replace\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_ldap_mod_replace
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_ldap_add as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 5]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"ldap_modify\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_ldap_mod_replace
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_ldap_add as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 5]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"ldap_mod_replace_ext\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_ldap_mod_replace_ext
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_ldap_add_ext as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 5]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"ldap_mod_del\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_ldap_mod_del
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_ldap_add as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 5]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"ldap_mod_del_ext\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_ldap_mod_del_ext
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_ldap_add_ext as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 5]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"ldap_errno\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_ldap_errno
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_ldap_errno as *const _zend_internal_arg_info,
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
            fname: b"ldap_error\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_ldap_error
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_ldap_error as *const _zend_internal_arg_info,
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
            fname: b"ldap_err2str\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_ldap_err2str
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_ldap_err2str as *const _zend_internal_arg_info,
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
            fname: b"ldap_compare\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_ldap_compare
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_ldap_compare as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 6]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"ldap_rename\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_ldap_rename
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_ldap_rename as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 7]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"ldap_rename_ext\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_ldap_rename_ext
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_ldap_rename_ext
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 7]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"ldap_get_option\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_ldap_get_option
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_ldap_get_option
                as *const _zend_internal_arg_info,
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
            fname: b"ldap_set_option\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_ldap_set_option
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_ldap_set_option
                as *const _zend_internal_arg_info,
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
            fname: b"ldap_count_references\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_ldap_count_references
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_ldap_count_references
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
            fname: b"ldap_first_reference\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_ldap_first_reference
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_ldap_first_reference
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
            fname: b"ldap_next_reference\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_ldap_next_reference
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_ldap_next_reference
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
            fname: b"ldap_parse_reference\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_ldap_parse_reference
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_ldap_parse_reference
                as *const _zend_internal_arg_info,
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
            fname: b"ldap_parse_result\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_ldap_parse_result
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_ldap_parse_result
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 8]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"ldap_set_rebind_proc\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_ldap_set_rebind_proc
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_ldap_set_rebind_proc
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
            fname: b"ldap_start_tls\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_ldap_start_tls
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_ldap_start_tls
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
            fname: b"ldap_escape\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_ldap_escape
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_ldap_escape as *const _zend_internal_arg_info,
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
            fname: b"ldap_exop\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_ldap_exop
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_ldap_exop as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 7]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"ldap_exop_sync\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_ldap_exop_sync
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_ldap_exop_sync
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 7]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"ldap_exop_passwd\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_ldap_exop_passwd
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_ldap_exop_passwd
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 6]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"ldap_exop_whoami\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_ldap_exop_whoami
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_ldap_exop_whoami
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
            fname: b"ldap_exop_refresh\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_ldap_exop_refresh
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_ldap_exop_refresh
                as *const _zend_internal_arg_info,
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
            fname: b"ldap_parse_exop\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_ldap_parse_exop
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_ldap_parse_exop
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 5]>() as usize)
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
    arginfo_ldap_parse_exop = [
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
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"ldap\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"LDAP\\Connection\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | (if false {
                        _ZEND_TYPE_NULLABLE_BIT as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"result\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"LDAP\\Result\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | (if false {
                        _ZEND_TYPE_NULLABLE_BIT as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"response_data\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                    | (if false {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })
                    | (if false {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: b"null\0" as *const u8 as *const ::core::ffi::c_char,
        },
        _zend_internal_arg_info {
            name: b"response_oid\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                    | (if false {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })
                    | (if false {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: b"null\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_ldap_exop_refresh = [
        _zend_internal_arg_info {
            name: 3 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"ldap\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"LDAP\\Connection\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | (if false {
                        _ZEND_TYPE_NULLABLE_BIT as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"dn\0" as *const u8 as *const ::core::ffi::c_char,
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
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"ttl\0" as *const u8 as *const ::core::ffi::c_char,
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
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_ldap_exop_whoami = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"ldap\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"LDAP\\Connection\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | (if false {
                        _ZEND_TYPE_NULLABLE_BIT as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_ldap_exop_passwd = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"ldap\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"LDAP\\Connection\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | (if false {
                        _ZEND_TYPE_NULLABLE_BIT as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"user\0" as *const u8 as *const ::core::ffi::c_char,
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
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: b"\"\"\0" as *const u8 as *const ::core::ffi::c_char,
        },
        _zend_internal_arg_info {
            name: b"old_password\0" as *const u8 as *const ::core::ffi::c_char,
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
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: b"\"\"\0" as *const u8 as *const ::core::ffi::c_char,
        },
        _zend_internal_arg_info {
            name: b"new_password\0" as *const u8 as *const ::core::ffi::c_char,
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
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: b"\"\"\0" as *const u8 as *const ::core::ffi::c_char,
        },
        _zend_internal_arg_info {
            name: b"controls\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                    | (if false {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })
                    | (if false {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: b"null\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_ldap_exop_sync = [
        _zend_internal_arg_info {
            name: 2 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"LDAP\\Result\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                        | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                            | (if false {
                                (1 as ::core::ffi::c_int)
                                    << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                            } else {
                                0 as ::core::ffi::c_int
                            })
                            | (if false {
                                (1 as ::core::ffi::c_int)
                                    << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                            } else {
                                0 as ::core::ffi::c_int
                            }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"ldap\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"LDAP\\Connection\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | (if false {
                        _ZEND_TYPE_NULLABLE_BIT as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"request_oid\0" as *const u8 as *const ::core::ffi::c_char,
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
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"request_data\0" as *const u8 as *const ::core::ffi::c_char,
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
                    | (if true {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: b"null\0" as *const u8 as *const ::core::ffi::c_char,
        },
        _zend_internal_arg_info {
            name: b"controls\0" as *const u8 as *const ::core::ffi::c_char,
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
                    | (if true {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: b"null\0" as *const u8 as *const ::core::ffi::c_char,
        },
        _zend_internal_arg_info {
            name: b"response_data\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                    | (if false {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })
                    | (if false {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: b"null\0" as *const u8 as *const ::core::ffi::c_char,
        },
        _zend_internal_arg_info {
            name: b"response_oid\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                    | (if false {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })
                    | (if false {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: b"null\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_ldap_exop = [
        _zend_internal_arg_info {
            name: 2 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"LDAP\\Result\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                        | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                            | (if false {
                                (1 as ::core::ffi::c_int)
                                    << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                            } else {
                                0 as ::core::ffi::c_int
                            })
                            | (if false {
                                (1 as ::core::ffi::c_int)
                                    << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                            } else {
                                0 as ::core::ffi::c_int
                            }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"ldap\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"LDAP\\Connection\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | (if false {
                        _ZEND_TYPE_NULLABLE_BIT as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"request_oid\0" as *const u8 as *const ::core::ffi::c_char,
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
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"request_data\0" as *const u8 as *const ::core::ffi::c_char,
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
                    | (if true {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: b"null\0" as *const u8 as *const ::core::ffi::c_char,
        },
        _zend_internal_arg_info {
            name: b"controls\0" as *const u8 as *const ::core::ffi::c_char,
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
                    | (if true {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: b"null\0" as *const u8 as *const ::core::ffi::c_char,
        },
        _zend_internal_arg_info {
            name: b"response_data\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                    | (if false {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })
                    | (if false {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"response_oid\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                    | (if false {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })
                    | (if false {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: b"null\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_ldap_escape = [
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
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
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
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"ignore\0" as *const u8 as *const ::core::ffi::c_char,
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
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: b"\"\"\0" as *const u8 as *const ::core::ffi::c_char,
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
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: b"0\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_ldap_start_tls = [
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
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"ldap\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"LDAP\\Connection\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | (if false {
                        _ZEND_TYPE_NULLABLE_BIT as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_ldap_set_rebind_proc = [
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
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"ldap\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"LDAP\\Connection\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | (if false {
                        _ZEND_TYPE_NULLABLE_BIT as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"callback\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 12 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 12 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 12 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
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
                            (1 as ::core::ffi::c_int) << 12 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if true {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_ldap_parse_result = [
        _zend_internal_arg_info {
            name: 3 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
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
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"ldap\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"LDAP\\Connection\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | (if false {
                        _ZEND_TYPE_NULLABLE_BIT as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"result\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"LDAP\\Result\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | (if false {
                        _ZEND_TYPE_NULLABLE_BIT as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"error_code\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                    | (if false {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })
                    | (if false {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"matched_dn\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                    | (if false {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })
                    | (if false {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: b"null\0" as *const u8 as *const ::core::ffi::c_char,
        },
        _zend_internal_arg_info {
            name: b"error_message\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                    | (if false {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })
                    | (if false {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: b"null\0" as *const u8 as *const ::core::ffi::c_char,
        },
        _zend_internal_arg_info {
            name: b"referrals\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                    | (if false {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })
                    | (if false {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: b"null\0" as *const u8 as *const ::core::ffi::c_char,
        },
        _zend_internal_arg_info {
            name: b"controls\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                    | (if false {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })
                    | (if false {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: b"null\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_ldap_parse_reference = [
        _zend_internal_arg_info {
            name: 3 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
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
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"ldap\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"LDAP\\Connection\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | (if false {
                        _ZEND_TYPE_NULLABLE_BIT as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"entry\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"LDAP\\ResultEntry\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | (if false {
                        _ZEND_TYPE_NULLABLE_BIT as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"referrals\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                    | (if false {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })
                    | (if false {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_ldap_next_reference = [
        _zend_internal_arg_info {
            name: 2 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"LDAP\\ResultEntry\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                            | (if false {
                                (1 as ::core::ffi::c_int)
                                    << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                            } else {
                                0 as ::core::ffi::c_int
                            })
                            | (if false {
                                (1 as ::core::ffi::c_int)
                                    << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                            } else {
                                0 as ::core::ffi::c_int
                            }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"ldap\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"LDAP\\Connection\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | (if false {
                        _ZEND_TYPE_NULLABLE_BIT as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"entry\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"LDAP\\ResultEntry\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | (if false {
                        _ZEND_TYPE_NULLABLE_BIT as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_ldap_first_reference = [
        _zend_internal_arg_info {
            name: 2 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"LDAP\\ResultEntry\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                            | (if false {
                                (1 as ::core::ffi::c_int)
                                    << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                            } else {
                                0 as ::core::ffi::c_int
                            })
                            | (if false {
                                (1 as ::core::ffi::c_int)
                                    << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                            } else {
                                0 as ::core::ffi::c_int
                            }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"ldap\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"LDAP\\Connection\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | (if false {
                        _ZEND_TYPE_NULLABLE_BIT as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"result\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"LDAP\\Result\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | (if false {
                        _ZEND_TYPE_NULLABLE_BIT as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_ldap_count_references = [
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
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"ldap\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"LDAP\\Connection\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | (if false {
                        _ZEND_TYPE_NULLABLE_BIT as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"result\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"LDAP\\Result\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | (if false {
                        _ZEND_TYPE_NULLABLE_BIT as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_ldap_set_option = [
        _zend_internal_arg_info {
            name: 3 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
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
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"ldap\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"LDAP\\Connection\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | (if true {
                        _ZEND_TYPE_NULLABLE_BIT as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"option\0" as *const u8 as *const ::core::ffi::c_char,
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
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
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
                    | (if false {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })
                    | (if false {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_ldap_get_option = [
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
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"ldap\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"LDAP\\Connection\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | (if true {
                        _ZEND_TYPE_NULLABLE_BIT as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"option\0" as *const u8 as *const ::core::ffi::c_char,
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
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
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
                type_mask: ((1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                    | (if false {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })
                    | (if false {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: b"null\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_ldap_rename_ext = [
        _zend_internal_arg_info {
            name: 5 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"LDAP\\Result\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                            | (if false {
                                (1 as ::core::ffi::c_int)
                                    << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                            } else {
                                0 as ::core::ffi::c_int
                            })
                            | (if false {
                                (1 as ::core::ffi::c_int)
                                    << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                            } else {
                                0 as ::core::ffi::c_int
                            }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"ldap\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"LDAP\\Connection\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | (if false {
                        _ZEND_TYPE_NULLABLE_BIT as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"dn\0" as *const u8 as *const ::core::ffi::c_char,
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
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"new_rdn\0" as *const u8 as *const ::core::ffi::c_char,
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
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"new_parent\0" as *const u8 as *const ::core::ffi::c_char,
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
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"delete_old_rdn\0" as *const u8 as *const ::core::ffi::c_char,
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
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"controls\0" as *const u8 as *const ::core::ffi::c_char,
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
                    | (if true {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: b"null\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_ldap_rename = [
        _zend_internal_arg_info {
            name: 5 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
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
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"ldap\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"LDAP\\Connection\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | (if false {
                        _ZEND_TYPE_NULLABLE_BIT as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"dn\0" as *const u8 as *const ::core::ffi::c_char,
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
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"new_rdn\0" as *const u8 as *const ::core::ffi::c_char,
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
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"new_parent\0" as *const u8 as *const ::core::ffi::c_char,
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
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"delete_old_rdn\0" as *const u8 as *const ::core::ffi::c_char,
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
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"controls\0" as *const u8 as *const ::core::ffi::c_char,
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
                    | (if true {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: b"null\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_ldap_compare = [
        _zend_internal_arg_info {
            name: 4 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"ldap\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"LDAP\\Connection\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | (if false {
                        _ZEND_TYPE_NULLABLE_BIT as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"dn\0" as *const u8 as *const ::core::ffi::c_char,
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
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"attribute\0" as *const u8 as *const ::core::ffi::c_char,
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
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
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
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"controls\0" as *const u8 as *const ::core::ffi::c_char,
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
                    | (if true {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: b"null\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_ldap_err2str = [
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
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"errno\0" as *const u8 as *const ::core::ffi::c_char,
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
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_ldap_error = [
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
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"ldap\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"LDAP\\Connection\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | (if false {
                        _ZEND_TYPE_NULLABLE_BIT as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_ldap_errno = [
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
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"ldap\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"LDAP\\Connection\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | (if false {
                        _ZEND_TYPE_NULLABLE_BIT as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_ldap_add_ext = [
        _zend_internal_arg_info {
            name: 3 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"LDAP\\Result\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                            | (if false {
                                (1 as ::core::ffi::c_int)
                                    << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                            } else {
                                0 as ::core::ffi::c_int
                            })
                            | (if false {
                                (1 as ::core::ffi::c_int)
                                    << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                            } else {
                                0 as ::core::ffi::c_int
                            }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"ldap\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"LDAP\\Connection\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | (if false {
                        _ZEND_TYPE_NULLABLE_BIT as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"dn\0" as *const u8 as *const ::core::ffi::c_char,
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
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"entry\0" as *const u8 as *const ::core::ffi::c_char,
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
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"controls\0" as *const u8 as *const ::core::ffi::c_char,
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
                    | (if true {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: b"null\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_ldap_add = [
        _zend_internal_arg_info {
            name: 3 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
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
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"ldap\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"LDAP\\Connection\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | (if false {
                        _ZEND_TYPE_NULLABLE_BIT as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"dn\0" as *const u8 as *const ::core::ffi::c_char,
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
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"entry\0" as *const u8 as *const ::core::ffi::c_char,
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
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"controls\0" as *const u8 as *const ::core::ffi::c_char,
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
                    | (if true {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: b"null\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_ldap_modify_batch = [
        _zend_internal_arg_info {
            name: 3 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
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
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"ldap\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"LDAP\\Connection\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | (if false {
                        _ZEND_TYPE_NULLABLE_BIT as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"dn\0" as *const u8 as *const ::core::ffi::c_char,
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
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"modifications_info\0" as *const u8 as *const ::core::ffi::c_char,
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
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"controls\0" as *const u8 as *const ::core::ffi::c_char,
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
                    | (if true {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: b"null\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_ldap_delete_ext = [
        _zend_internal_arg_info {
            name: 2 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"LDAP\\Result\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                            | (if false {
                                (1 as ::core::ffi::c_int)
                                    << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                            } else {
                                0 as ::core::ffi::c_int
                            })
                            | (if false {
                                (1 as ::core::ffi::c_int)
                                    << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                            } else {
                                0 as ::core::ffi::c_int
                            }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"ldap\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"LDAP\\Connection\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | (if false {
                        _ZEND_TYPE_NULLABLE_BIT as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"dn\0" as *const u8 as *const ::core::ffi::c_char,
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
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"controls\0" as *const u8 as *const ::core::ffi::c_char,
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
                    | (if true {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: b"null\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_ldap_delete = [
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
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"ldap\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"LDAP\\Connection\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | (if false {
                        _ZEND_TYPE_NULLABLE_BIT as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"dn\0" as *const u8 as *const ::core::ffi::c_char,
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
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"controls\0" as *const u8 as *const ::core::ffi::c_char,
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
                    | (if true {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: b"null\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_ldap_dn2ufn = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"dn\0" as *const u8 as *const ::core::ffi::c_char,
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
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_ldap_explode_dn = [
        _zend_internal_arg_info {
            name: 2 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"dn\0" as *const u8 as *const ::core::ffi::c_char,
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
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"with_attrib\0" as *const u8 as *const ::core::ffi::c_char,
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
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_ldap_first_attribute = [
        _zend_internal_arg_info {
            name: 2 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"ldap\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"LDAP\\Connection\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | (if false {
                        _ZEND_TYPE_NULLABLE_BIT as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"entry\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"LDAP\\ResultEntry\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | (if false {
                        _ZEND_TYPE_NULLABLE_BIT as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_ldap_get_values_len = [
        _zend_internal_arg_info {
            name: 3 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"ldap\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"LDAP\\Connection\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | (if false {
                        _ZEND_TYPE_NULLABLE_BIT as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"entry\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"LDAP\\ResultEntry\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | (if false {
                        _ZEND_TYPE_NULLABLE_BIT as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"attribute\0" as *const u8 as *const ::core::ffi::c_char,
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
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_ldap_get_attributes = [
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
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"ldap\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"LDAP\\Connection\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | (if false {
                        _ZEND_TYPE_NULLABLE_BIT as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"entry\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"LDAP\\ResultEntry\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | (if false {
                        _ZEND_TYPE_NULLABLE_BIT as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_ldap_get_entries = [
        _zend_internal_arg_info {
            name: 2 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"ldap\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"LDAP\\Connection\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | (if false {
                        _ZEND_TYPE_NULLABLE_BIT as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"result\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"LDAP\\Result\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | (if false {
                        _ZEND_TYPE_NULLABLE_BIT as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_ldap_next_entry = [
        _zend_internal_arg_info {
            name: 2 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"LDAP\\ResultEntry\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                            | (if false {
                                (1 as ::core::ffi::c_int)
                                    << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                            } else {
                                0 as ::core::ffi::c_int
                            })
                            | (if false {
                                (1 as ::core::ffi::c_int)
                                    << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                            } else {
                                0 as ::core::ffi::c_int
                            }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"ldap\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"LDAP\\Connection\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | (if false {
                        _ZEND_TYPE_NULLABLE_BIT as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"entry\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"LDAP\\ResultEntry\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | (if false {
                        _ZEND_TYPE_NULLABLE_BIT as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_ldap_first_entry = [
        _zend_internal_arg_info {
            name: 2 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"LDAP\\ResultEntry\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                            | (if false {
                                (1 as ::core::ffi::c_int)
                                    << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                            } else {
                                0 as ::core::ffi::c_int
                            })
                            | (if false {
                                (1 as ::core::ffi::c_int)
                                    << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                            } else {
                                0 as ::core::ffi::c_int
                            }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"ldap\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"LDAP\\Connection\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | (if false {
                        _ZEND_TYPE_NULLABLE_BIT as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"result\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"LDAP\\Result\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | (if false {
                        _ZEND_TYPE_NULLABLE_BIT as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_ldap_count_entries = [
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
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"ldap\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"LDAP\\Connection\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | (if false {
                        _ZEND_TYPE_NULLABLE_BIT as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"result\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"LDAP\\Result\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | (if false {
                        _ZEND_TYPE_NULLABLE_BIT as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_ldap_free_result = [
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
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"result\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"LDAP\\Result\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | (if false {
                        _ZEND_TYPE_NULLABLE_BIT as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_ldap_read = [
        _zend_internal_arg_info {
            name: 3 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"LDAP\\Result\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                            | (if false {
                                (1 as ::core::ffi::c_int)
                                    << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                            } else {
                                0 as ::core::ffi::c_int
                            })
                            | (if false {
                                (1 as ::core::ffi::c_int)
                                    << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                            } else {
                                0 as ::core::ffi::c_int
                            }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"ldap\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                    | (if false {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })
                    | (if false {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"base\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"filter\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"attributes\0" as *const u8 as *const ::core::ffi::c_char,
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
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: b"[]\0" as *const u8 as *const ::core::ffi::c_char,
        },
        _zend_internal_arg_info {
            name: b"attributes_only\0" as *const u8 as *const ::core::ffi::c_char,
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
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: b"0\0" as *const u8 as *const ::core::ffi::c_char,
        },
        _zend_internal_arg_info {
            name: b"sizelimit\0" as *const u8 as *const ::core::ffi::c_char,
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
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: b"-1\0" as *const u8 as *const ::core::ffi::c_char,
        },
        _zend_internal_arg_info {
            name: b"timelimit\0" as *const u8 as *const ::core::ffi::c_char,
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
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: b"-1\0" as *const u8 as *const ::core::ffi::c_char,
        },
        _zend_internal_arg_info {
            name: b"deref\0" as *const u8 as *const ::core::ffi::c_char,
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
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: b"LDAP_DEREF_NEVER\0" as *const u8
                as *const ::core::ffi::c_char,
        },
        _zend_internal_arg_info {
            name: b"controls\0" as *const u8 as *const ::core::ffi::c_char,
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
                    | (if true {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: b"null\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_ldap_sasl_bind = [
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
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"ldap\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"LDAP\\Connection\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | (if false {
                        _ZEND_TYPE_NULLABLE_BIT as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"dn\0" as *const u8 as *const ::core::ffi::c_char,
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
                    | (if true {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: b"null\0" as *const u8 as *const ::core::ffi::c_char,
        },
        _zend_internal_arg_info {
            name: b"password\0" as *const u8 as *const ::core::ffi::c_char,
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
                    | (if true {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: b"null\0" as *const u8 as *const ::core::ffi::c_char,
        },
        _zend_internal_arg_info {
            name: b"mech\0" as *const u8 as *const ::core::ffi::c_char,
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
                    | (if true {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: b"null\0" as *const u8 as *const ::core::ffi::c_char,
        },
        _zend_internal_arg_info {
            name: b"realm\0" as *const u8 as *const ::core::ffi::c_char,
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
                    | (if true {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: b"null\0" as *const u8 as *const ::core::ffi::c_char,
        },
        _zend_internal_arg_info {
            name: b"authc_id\0" as *const u8 as *const ::core::ffi::c_char,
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
                    | (if true {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: b"null\0" as *const u8 as *const ::core::ffi::c_char,
        },
        _zend_internal_arg_info {
            name: b"authz_id\0" as *const u8 as *const ::core::ffi::c_char,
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
                    | (if true {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: b"null\0" as *const u8 as *const ::core::ffi::c_char,
        },
        _zend_internal_arg_info {
            name: b"props\0" as *const u8 as *const ::core::ffi::c_char,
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
                    | (if true {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: b"null\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_ldap_bind_ext = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"LDAP\\Result\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                            | (if false {
                                (1 as ::core::ffi::c_int)
                                    << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                            } else {
                                0 as ::core::ffi::c_int
                            })
                            | (if false {
                                (1 as ::core::ffi::c_int)
                                    << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                            } else {
                                0 as ::core::ffi::c_int
                            }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"ldap\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"LDAP\\Connection\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | (if false {
                        _ZEND_TYPE_NULLABLE_BIT as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"dn\0" as *const u8 as *const ::core::ffi::c_char,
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
                    | (if true {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: b"null\0" as *const u8 as *const ::core::ffi::c_char,
        },
        _zend_internal_arg_info {
            name: b"password\0" as *const u8 as *const ::core::ffi::c_char,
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
                    | (if true {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: b"null\0" as *const u8 as *const ::core::ffi::c_char,
        },
        _zend_internal_arg_info {
            name: b"controls\0" as *const u8 as *const ::core::ffi::c_char,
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
                    | (if true {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: b"null\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_ldap_bind = [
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
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"ldap\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"LDAP\\Connection\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | (if false {
                        _ZEND_TYPE_NULLABLE_BIT as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"dn\0" as *const u8 as *const ::core::ffi::c_char,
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
                    | (if true {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: b"null\0" as *const u8 as *const ::core::ffi::c_char,
        },
        _zend_internal_arg_info {
            name: b"password\0" as *const u8 as *const ::core::ffi::c_char,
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
                    | (if true {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: b"null\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_ldap_unbind = [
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
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"ldap\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"LDAP\\Connection\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | (if false {
                        _ZEND_TYPE_NULLABLE_BIT as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_ldap_connect = [
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: zend_type {
                ptr: b"LDAP\\Connection\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                            | (if false {
                                (1 as ::core::ffi::c_int)
                                    << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                            } else {
                                0 as ::core::ffi::c_int
                            })
                            | (if false {
                                (1 as ::core::ffi::c_int)
                                    << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                            } else {
                                0 as ::core::ffi::c_int
                            }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"uri\0" as *const u8 as *const ::core::ffi::c_char,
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
                    | (if true {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: b"null\0" as *const u8 as *const ::core::ffi::c_char,
        },
        _zend_internal_arg_info {
            name: b"port\0" as *const u8 as *const ::core::ffi::c_char,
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
                    | (if false {
                        0x2 as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: b"389\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
}
#[used]
#[cfg_attr(target_os = "linux", link_section = ".init_array")]
#[cfg_attr(target_os = "windows", link_section = ".CRT$XIB")]
#[cfg_attr(target_os = "macos", link_section = "__DATA,__mod_init_func")]
static INIT_ARRAY: [unsafe extern "C" fn(); 1] = [run_static_initializers];
