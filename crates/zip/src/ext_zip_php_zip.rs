pub type _IO_wide_data = php_zend_layout::IoWideData;
pub type _IO_codecvt = php_zend_layout::IoCodecvt;
pub type _IO_marker = php_zend_layout::IoMarker;
pub type _zend_unserialize_data = php_zend_layout::ZendUnserializeData;
pub type _zend_serialize_data = php_zend_layout::ZendSerializeData;
#[repr(C)]
pub struct _zend_strtod_bigint {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _zend_encoding {
    _private: [u8; 0],
}
pub type _zend_fiber = php_zend_layout::ZendFiber;
pub type _zend_fiber_context = php_zend_layout::ZendFiberContext;
#[repr(C)]
pub struct pcre2_real_match_context_8 {
    _private: [u8; 0],
}
#[repr(C)]
pub struct pcre2_real_code_8 {
    _private: [u8; 0],
}
#[repr(C)]
pub struct pcre2_real_match_data_8 {
    _private: [u8; 0],
}
#[repr(C)]
pub struct zip_file {
    _private: [u8; 0],
}
#[repr(C)]
pub struct zip {
    _private: [u8; 0],
}
#[repr(C)]
pub struct zip_source {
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
    fn strcpy(
        __dest: *mut ::core::ffi::c_char,
        __src: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn fclose(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn fopen(
        __filename: *const ::core::ffi::c_char,
        __modes: *const ::core::ffi::c_char,
    ) -> *mut FILE;
    static std_object_handlers: zend_object_handlers;
    fn zend_std_get_properties(object: *mut zend_object) -> *mut HashTable;
    fn zend_std_get_property_ptr_ptr(
        object: *mut zend_object,
        member: *mut zend_string,
        type_0: ::core::ffi::c_int,
        cache_slot: *mut *mut ::core::ffi::c_void,
    ) -> *mut zval;
    fn zend_std_read_property(
        object: *mut zend_object,
        member: *mut zend_string,
        type_0: ::core::ffi::c_int,
        cache_slot: *mut *mut ::core::ffi::c_void,
        rv: *mut zval,
    ) -> *mut zval;
    fn zend_std_write_property(
        object: *mut zend_object,
        member: *mut zend_string,
        value: *mut zval,
        cache_slot: *mut *mut ::core::ffi::c_void,
    ) -> *mut zval;
    fn zend_std_has_property(
        object: *mut zend_object,
        member: *mut zend_string,
        has_set_exists: ::core::ffi::c_int,
        cache_slot: *mut *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn zend_spprintf(
        message: *mut *mut ::core::ffi::c_char,
        max_len: size_t,
        format: *const ::core::ffi::c_char,
        ...
    ) -> size_t;
    fn zend_throw_error(
        exception_ce: *mut zend_class_entry,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn zend_type_error(format: *const ::core::ffi::c_char, ...);
    fn zend_value_error(format: *const ::core::ffi::c_char, ...);
    fn zend_dirname(path: *mut ::core::ffi::c_char, len: size_t) -> size_t;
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
    fn zend_class_implements(
        class_entry: *mut zend_class_entry,
        num_interfaces: ::core::ffi::c_int,
        ...
    );
    fn zend_release_fcall_info_cache(fcc: *mut zend_fcall_info_cache);
    fn zend_declare_typed_property(
        ce: *mut zend_class_entry,
        name: *mut zend_string,
        property: *mut zval,
        access_type: ::core::ffi::c_int,
        doc_comment: *mut zend_string,
        type_0: zend_type,
    ) -> *mut zend_property_info;
    fn zend_declare_typed_class_constant(
        ce: *mut zend_class_entry,
        name: *mut zend_string,
        value: *mut zval,
        access_type: ::core::ffi::c_int,
        doc_comment: *mut zend_string,
        type_0: zend_type,
    ) -> *mut zend_class_constant;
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
    fn add_assoc_string_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
        str: *const ::core::ffi::c_char,
    );
    fn add_next_index_string(
        arg: *mut zval,
        str: *const ::core::ffi::c_char,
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
    fn zend_wrong_parameters_none_error();
    fn zend_wrong_parameters_count_error(min_num_args: uint32_t, max_num_args: uint32_t);
    fn zend_wrong_parameter_error(
        error_code: ::core::ffi::c_int,
        num: uint32_t,
        name: *mut ::core::ffi::c_char,
        expected_type: zend_expected_type,
        arg: *mut zval,
    );
    fn zend_argument_value_error(
        arg_num: uint32_t,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn zend_argument_must_not_be_empty_error(arg_num: uint32_t);
    fn zend_parse_arg_str_slow(
        arg: *mut zval,
        dest: *mut *mut zend_string,
        arg_num: uint32_t,
    ) -> bool;
    fn zend_flf_parse_arg_str_slow(
        arg: *mut zval,
        dest: *mut *mut zend_string,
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
    fn _ecalloc(nmemb: size_t, size: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_erealloc(
        ptr: *mut ::core::ffi::c_void,
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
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
    static mut zend_known_strings: *mut *mut zend_string;
    static zend_empty_array: HashTable;
    fn _zend_hash_init(
        ht: *mut HashTable,
        nSize: uint32_t,
        pDestructor: dtor_func_t,
        persistent: bool,
    );
    fn zend_hash_destroy(ht: *mut HashTable);
    fn zend_hash_update(
        ht: *mut HashTable,
        key: *mut zend_string,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_add(
        ht: *mut HashTable,
        key: *mut zend_string,
        pData: *mut zval,
    ) -> *mut zval;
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
    fn stat(__file: *const ::core::ffi::c_char, __buf: *mut stat) -> ::core::ffi::c_int;
    fn zval_ptr_dtor(zval_ptr: *mut zval);
    fn zval_ptr_safe_dtor(zval_ptr: *mut zval);
    fn gc_possible_root(ref_0: *mut zend_refcounted);
    fn zval_get_long_func(op: *const zval, is_strict: bool) -> zend_long;
    fn zval_try_get_long(op: *const zval, failed: *mut bool) -> zend_long;
    fn zend_is_true(op: *const zval) -> bool;
    static mut compiler_globals: _zend_compiler_globals;
    static mut executor_globals: zend_executor_globals;
    fn zend_objects_store_del(object: *mut zend_object);
    fn zend_object_std_init(object: *mut zend_object, ce: *mut zend_class_entry);
    fn zend_object_std_dtor(object: *mut zend_object);
    fn zend_register_list_destructors_ex(
        ld: rsrc_dtor_func_t,
        pld: rsrc_dtor_func_t,
        type_name: *const ::core::ffi::c_char,
        module_number: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn zend_list_close(res: *mut zend_resource);
    fn zend_register_resource(
        rsrc_pointer: *mut ::core::ffi::c_void,
        rsrc_type: ::core::ffi::c_int,
    ) -> *mut zend_resource;
    fn zend_fetch_resource(
        res: *mut zend_resource,
        resource_type_name: *const ::core::ffi::c_char,
        resource_type: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_void;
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
    fn _php_stream_free(
        stream: *mut php_stream,
        close_options: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn _php_stream_write(
        stream: *mut php_stream,
        buf: *const ::core::ffi::c_char,
        count: size_t,
    ) -> ssize_t;
    fn _php_stream_stat_path(
        path: *const ::core::ffi::c_char,
        flags: ::core::ffi::c_int,
        ssb: *mut php_stream_statbuf,
        context: *mut php_stream_context,
    ) -> ::core::ffi::c_int;
    fn _php_stream_mkdir(
        path: *const ::core::ffi::c_char,
        mode: ::core::ffi::c_int,
        options: ::core::ffi::c_int,
        context: *mut php_stream_context,
    ) -> ::core::ffi::c_int;
    fn php_stream_dirent_alphasort(
        a: *mut *const zend_string,
        b: *mut *const zend_string,
    ) -> ::core::ffi::c_int;
    fn _php_stream_scandir(
        dirname: *const ::core::ffi::c_char,
        namelist: *mut *mut *mut zend_string,
        flags: ::core::ffi::c_int,
        context: *mut php_stream_context,
        compare: Option<
            unsafe extern "C" fn(
                *mut *const zend_string,
                *mut *const zend_string,
            ) -> ::core::ffi::c_int,
        >,
    ) -> ::core::ffi::c_int;
    fn php_register_url_stream_wrapper(
        protocol: *const ::core::ffi::c_char,
        wrapper: *const php_stream_wrapper,
    ) -> zend_result;
    fn php_unregister_url_stream_wrapper(
        protocol: *const ::core::ffi::c_char,
    ) -> zend_result;
    fn _php_stream_open_wrapper_ex(
        path: *const ::core::ffi::c_char,
        mode: *const ::core::ffi::c_char,
        options: ::core::ffi::c_int,
        opened_path: *mut *mut zend_string,
        context: *mut php_stream_context,
    ) -> *mut php_stream;
    fn expand_filepath(
        filepath: *const ::core::ffi::c_char,
        real_path: *mut ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn php_check_open_basedir(path: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn virtual_file_ex(
        state: *mut cwd_state,
        path: *const ::core::ffi::c_char,
        verify_path: verify_path_func,
        use_realpath: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn php_info_print_table_row(num_cols: ::core::ffi::c_int, ...);
    fn php_info_print_table_start();
    fn php_info_print_table_end();
    fn php_basename(
        s: *const ::core::ffi::c_char,
        len: size_t,
        suffix: *const ::core::ffi::c_char,
        sufflen: size_t,
    ) -> *mut zend_string;
    // Round 498: php_pcre.h renames php_pcre2_match to the
    // system pcre2_match_8 (as in ext_pcre.rs); c2rust emitted
    // the unrenamed extern, which does not link.
    #[link_name = "pcre2_match_8"]
    fn php_pcre2_match(
        _: *const pcre2_code_8,
        _: PCRE2_SPTR8,
        _: size_t,
        _: size_t,
        _: uint32_t,
        _: *mut pcre2_match_data_8,
        _: *mut pcre2_match_context_8,
    ) -> ::core::ffi::c_int;
    fn pcre_get_compiled_regex(
        regex: *mut zend_string,
        capture_count: *mut uint32_t,
    ) -> *mut pcre2_code_8;
    fn php_pcre_mctx() -> *mut pcre2_match_context_8;
    fn php_pcre_create_match_data(
        _: uint32_t,
        _: *mut pcre2_code_8,
    ) -> *mut pcre2_match_data_8;
    fn php_pcre_free_match_data(_: *mut pcre2_match_data_8);
    fn php_clear_stat_cache(
        clear_realpath_cache: bool,
        filename: *const ::core::ffi::c_char,
        filename_len: size_t,
    );
    fn zend_add_attribute(
        attributes: *mut *mut HashTable,
        name: *mut zend_string,
        argc: uint32_t,
        flags: uint32_t,
        offset: uint32_t,
        lineno: uint32_t,
    ) -> *mut zend_attribute;
    fn zip_close(_: *mut zip_t) -> ::core::ffi::c_int;
    fn zip_delete(_: *mut zip_t, _: zip_uint64_t) -> ::core::ffi::c_int;
    fn zip_dir_add(
        _: *mut zip_t,
        _: *const ::core::ffi::c_char,
        _: zip_flags_t,
    ) -> zip_int64_t;
    fn zip_discard(_: *mut zip_t);
    fn zip_get_error(_: *mut zip_t) -> *mut zip_error_t;
    fn zip_error_clear(_: *mut zip_t);
    fn zip_error_code_zip(_: *const zip_error_t) -> ::core::ffi::c_int;
    fn zip_error_code_system(_: *const zip_error_t) -> ::core::ffi::c_int;
    fn zip_error_fini(_: *mut zip_error_t);
    fn zip_error_init(_: *mut zip_error_t);
    fn zip_error_set(_: *mut zip_error_t, _: ::core::ffi::c_int, _: ::core::ffi::c_int);
    fn zip_error_strerror(_: *mut zip_error_t) -> *const ::core::ffi::c_char;
    fn zip_fclose(_: *mut zip_file_t) -> ::core::ffi::c_int;
    fn zip_file_add(
        _: *mut zip_t,
        _: *const ::core::ffi::c_char,
        _: *mut zip_source_t,
        _: zip_flags_t,
    ) -> zip_int64_t;
    fn zip_file_get_comment(
        _: *mut zip_t,
        _: zip_uint64_t,
        _: *mut zip_uint32_t,
        _: zip_flags_t,
    ) -> *const ::core::ffi::c_char;
    fn zip_file_get_error(_: *mut zip_file_t) -> *mut zip_error_t;
    fn zip_file_get_external_attributes(
        _: *mut zip_t,
        _: zip_uint64_t,
        _: zip_flags_t,
        _: *mut zip_uint8_t,
        _: *mut zip_uint32_t,
    ) -> ::core::ffi::c_int;
    fn zip_file_rename(
        _: *mut zip_t,
        _: zip_uint64_t,
        _: *const ::core::ffi::c_char,
        _: zip_flags_t,
    ) -> ::core::ffi::c_int;
    fn zip_file_replace(
        _: *mut zip_t,
        _: zip_uint64_t,
        _: *mut zip_source_t,
        _: zip_flags_t,
    ) -> ::core::ffi::c_int;
    fn zip_file_set_comment(
        _: *mut zip_t,
        _: zip_uint64_t,
        _: *const ::core::ffi::c_char,
        _: zip_uint16_t,
        _: zip_flags_t,
    ) -> ::core::ffi::c_int;
    fn zip_file_set_encryption(
        _: *mut zip_t,
        _: zip_uint64_t,
        _: zip_uint16_t,
        _: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn zip_file_set_external_attributes(
        _: *mut zip_t,
        _: zip_uint64_t,
        _: zip_flags_t,
        _: zip_uint8_t,
        _: zip_uint32_t,
    ) -> ::core::ffi::c_int;
    fn zip_file_set_mtime(
        _: *mut zip_t,
        _: zip_uint64_t,
        _: time_t,
        _: zip_flags_t,
    ) -> ::core::ffi::c_int;
    fn zip_fopen(
        _: *mut zip_t,
        _: *const ::core::ffi::c_char,
        _: zip_flags_t,
    ) -> *mut zip_file_t;
    fn zip_fopen_index(
        _: *mut zip_t,
        _: zip_uint64_t,
        _: zip_flags_t,
    ) -> *mut zip_file_t;
    fn zip_fread(
        _: *mut zip_file_t,
        _: *mut ::core::ffi::c_void,
        _: zip_uint64_t,
    ) -> zip_int64_t;
    fn zip_get_archive_comment(
        _: *mut zip_t,
        _: *mut ::core::ffi::c_int,
        _: zip_flags_t,
    ) -> *const ::core::ffi::c_char;
    fn zip_get_archive_flag(
        _: *mut zip_t,
        _: zip_flags_t,
        _: zip_flags_t,
    ) -> ::core::ffi::c_int;
    fn zip_get_name(
        _: *mut zip_t,
        _: zip_uint64_t,
        _: zip_flags_t,
    ) -> *const ::core::ffi::c_char;
    fn zip_get_num_entries(_: *mut zip_t, _: zip_flags_t) -> zip_int64_t;
    fn zip_libzip_version() -> *const ::core::ffi::c_char;
    fn zip_name_locate(
        _: *mut zip_t,
        _: *const ::core::ffi::c_char,
        _: zip_flags_t,
    ) -> zip_int64_t;
    fn zip_open(
        _: *const ::core::ffi::c_char,
        _: ::core::ffi::c_int,
        _: *mut ::core::ffi::c_int,
    ) -> *mut zip_t;
    fn zip_register_progress_callback_with_state(
        _: *mut zip_t,
        _: ::core::ffi::c_double,
        _: zip_progress_callback,
        _: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
        _: *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn zip_register_cancel_callback_with_state(
        _: *mut zip_t,
        _: zip_cancel_callback,
        _: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
        _: *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn zip_set_archive_comment(
        _: *mut zip_t,
        _: *const ::core::ffi::c_char,
        _: zip_uint16_t,
    ) -> ::core::ffi::c_int;
    fn zip_set_archive_flag(
        _: *mut zip_t,
        _: zip_flags_t,
        _: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn zip_set_default_password(
        _: *mut zip_t,
        _: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn zip_set_file_compression(
        _: *mut zip_t,
        _: zip_uint64_t,
        _: zip_int32_t,
        _: zip_uint32_t,
    ) -> ::core::ffi::c_int;
    fn zip_source_buffer(
        _: *mut zip_t,
        _: *const ::core::ffi::c_void,
        _: zip_uint64_t,
        _: ::core::ffi::c_int,
    ) -> *mut zip_source_t;
    fn zip_source_file(
        _: *mut zip_t,
        _: *const ::core::ffi::c_char,
        _: zip_uint64_t,
        _: zip_int64_t,
    ) -> *mut zip_source_t;
    fn zip_source_filep(
        _: *mut zip_t,
        _: *mut FILE,
        _: zip_uint64_t,
        _: zip_int64_t,
    ) -> *mut zip_source_t;
    fn zip_source_free(_: *mut zip_source_t);
    fn zip_stat(
        _: *mut zip_t,
        _: *const ::core::ffi::c_char,
        _: zip_flags_t,
        _: *mut zip_stat_t,
    ) -> ::core::ffi::c_int;
    fn zip_stat_index(
        _: *mut zip_t,
        _: zip_uint64_t,
        _: zip_flags_t,
        _: *mut zip_stat_t,
    ) -> ::core::ffi::c_int;
    fn zip_strerror(_: *mut zip_t) -> *const ::core::ffi::c_char;
    fn zip_unchange(_: *mut zip_t, _: zip_uint64_t) -> ::core::ffi::c_int;
    fn zip_unchange_all(_: *mut zip_t) -> ::core::ffi::c_int;
    fn zip_unchange_archive(_: *mut zip_t) -> ::core::ffi::c_int;
    fn zip_compression_method_supported(
        method: zip_int32_t,
        compress: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn zip_encryption_method_supported(
        method: zip_uint16_t,
        encode: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn php_stream_zip_open(
        obj: *mut ze_zip_object,
        sb: *mut zip_stat,
        mode: *const ::core::ffi::c_char,
        flags: zip_flags_t,
    ) -> *mut php_stream;
    static php_stream_zip_wrapper: php_stream_wrapper;
    static mut zend_ce_countable: *mut zend_class_entry;
    fn php_glob(
        _: *const ::core::ffi::c_char,
        _: ::core::ffi::c_int,
        _: Option<
            unsafe extern "C" fn(
                *const ::core::ffi::c_char,
                ::core::ffi::c_int,
            ) -> ::core::ffi::c_int,
        >,
        _: *mut php_glob_t,
    ) -> ::core::ffi::c_int;
    fn php_globfree(_: *mut php_glob_t);
}
pub type size_t = usize;
pub type __uint8_t = u8;
pub type __int16_t = i16;
pub type __uint16_t = u16;
pub type __int32_t = i32;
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
pub type __off64_t = ::core::ffi::c_long;
pub type __time_t = ::core::ffi::c_long;
pub type __blksize_t = ::core::ffi::c_long;
pub type __blkcnt_t = ::core::ffi::c_long;
pub type __syscall_slong_t = ::core::ffi::c_long;
pub type ssize_t = isize;
pub type time_t = __time_t;
pub type int16_t = __int16_t;
pub type int32_t = __int32_t;
pub type int64_t = __int64_t;
pub type __sigset_t = php_zend_layout::Sigset;
pub type timespec = php_zend_layout::Timespec;
pub type uint8_t = __uint8_t;
pub type uint16_t = __uint16_t;
pub type uint32_t = __uint32_t;
pub type uint64_t = __uint64_t;
pub type uintptr_t = usize;
pub type _IO_FILE = php_zend_layout::IoFile;
pub type _IO_lock_t = ();
pub type FILE = _IO_FILE;
pub type zend_long = int64_t;
pub type zend_ulong = uint64_t;
pub type zend_off_t = int64_t;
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
pub type stat = php_zend_layout::Stat;
pub type zend_stat_t = stat;
pub type zend_error_handling_t = ::core::ffi::c_uint;
pub const EH_THROW: zend_error_handling_t = 1;
pub const EH_NORMAL: zend_error_handling_t = 0;
pub type zend_property_hook_kind = ::core::ffi::c_uint;
pub const ZEND_PROPERTY_HOOK_SET: zend_property_hook_kind = 1;
pub const ZEND_PROPERTY_HOOK_GET: zend_property_hook_kind = 0;
pub type _zend_lazy_objects_store = php_zend_layout::ZendLazyObjectsStore<HashTable>;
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
pub type _zend_fcall_info_cache = php_zend_layout::ZendFcallInfoCache<zend_function, zend_class_entry, zend_object>;
pub type zend_fcall_info_cache = _zend_fcall_info_cache;
pub type zend_strtod_bigint = _zend_strtod_bigint;
pub type _zend_strtod_state = php_zend_layout::ZendStrtodState<zend_strtod_bigint>;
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
pub type __jmp_buf_tag = php_zend_layout::JmpBufTag;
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
pub type zend_module_dep = _zend_module_dep;
pub type rsrc_dtor_func_t = Option<unsafe extern "C" fn(*mut zend_resource) -> ()>;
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
pub type _php_stream = php_zend_layout::PhpStream<zval, zend_resource, zend_string, ssize_t>;
// Hand-written bitfield accessors (round 498): c2rust-bitfields derive dropped, layout mirrors C.
pub type php_stream_wrapper = _php_stream_wrapper;
pub type _php_stream_wrapper = php_zend_layout::PhpStreamWrapper<zval, zend_resource, zend_string, ssize_t>;
pub type php_stream_wrapper_ops = _php_stream_wrapper_ops;
pub type _php_stream_wrapper_ops = php_zend_layout::PhpStreamWrapperOps<zval, zend_resource, zend_string, ssize_t>;
pub type php_stream_context = _php_stream_context;
pub type _php_stream_context = php_zend_layout::PhpStreamContext<zval, zend_resource, ssize_t>;
pub type php_stream_notifier = _php_stream_notifier;
pub type _php_stream_notifier = php_zend_layout::PhpStreamNotifier<zval, zend_resource, ssize_t>;
pub type php_stream_notification_func = Option<
    unsafe extern "C" fn(
        *mut php_stream_context,
        ::core::ffi::c_int,
        ::core::ffi::c_int,
        *mut ::core::ffi::c_char,
        ::core::ffi::c_int,
        size_t,
        size_t,
        *mut ::core::ffi::c_void,
    ) -> (),
>;
pub type php_stream = _php_stream;
pub type php_stream_statbuf = _php_stream_statbuf;
pub type _php_stream_statbuf = php_zend_layout::PhpStreamStatbuf;
pub type php_stream_filter_chain = _php_stream_filter_chain;
pub type _php_stream_filter_chain = php_zend_layout::PhpStreamFilterChain<zval, zend_resource, zend_string, ssize_t>;
pub type php_stream_filter = _php_stream_filter;
pub type _php_stream_filter = php_zend_layout::PhpStreamFilter<zval, zend_resource, zend_string, ssize_t>;
pub type php_stream_bucket_brigade = _php_stream_bucket_brigade;
pub type _php_stream_bucket_brigade = php_zend_layout::PhpStreamBucketBrigade;
pub type php_stream_bucket = _php_stream_bucket;
pub type _php_stream_bucket = php_zend_layout::PhpStreamBucket;
pub type php_stream_filter_ops = _php_stream_filter_ops;
pub type _php_stream_filter_ops = php_zend_layout::PhpStreamFilterOps<zval, zend_resource, zend_string, ssize_t>;
pub type php_stream_filter_status_t = ::core::ffi::c_uint;
pub const PSFS_PASS_ON: php_stream_filter_status_t = 2;
pub const PSFS_FEED_ME: php_stream_filter_status_t = 1;
pub const PSFS_ERR_FATAL: php_stream_filter_status_t = 0;
pub type php_stream_ops = _php_stream_ops;
pub type _php_stream_ops = php_zend_layout::PhpStreamOps<zval, zend_resource, zend_string, ssize_t>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct utimbuf {
    pub actime: __time_t,
    pub modtime: __time_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct dirent {
    pub d_ino: __ino_t,
    pub d_off: __off_t,
    pub d_reclen: ::core::ffi::c_ushort,
    pub d_type: ::core::ffi::c_uchar,
    pub d_name: [::core::ffi::c_char; 256],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _cwd_state {
    pub cwd: *mut ::core::ffi::c_char,
    pub cwd_length: size_t,
}
pub type cwd_state = _cwd_state;
pub type verify_path_func = Option<
    unsafe extern "C" fn(*const cwd_state) -> ::core::ffi::c_int,
>;
pub type PCRE2_UCHAR8 = uint8_t;
pub type PCRE2_SPTR8 = *const PCRE2_UCHAR8;
pub type pcre2_match_context_8 = pcre2_real_match_context_8;
pub type pcre2_code_8 = pcre2_real_code_8;
pub type pcre2_match_data_8 = pcre2_real_match_data_8;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct zend_attribute_arg {
    pub name: *mut zend_string,
    pub value: zval,
}
pub type _zend_attribute = php_zend_layout::ZendAttribute<zend_string, zend_attribute_arg>;
pub type zend_attribute = _zend_attribute;
pub type zip_uint16_t = uint16_t;
pub type zip_int32_t = int32_t;
pub type zip_read_rsrc = _ze_zip_read_rsrc;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _ze_zip_read_rsrc {
    pub zf: *mut zip_file,
    pub sb: zip_stat,
    pub zip_rsrc_handle: zend_long,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct zip_stat {
    pub valid: zip_uint64_t,
    pub name: *const ::core::ffi::c_char,
    pub index: zip_uint64_t,
    pub size: zip_uint64_t,
    pub comp_size: zip_uint64_t,
    pub mtime: time_t,
    pub crc: zip_uint32_t,
    pub comp_method: zip_uint16_t,
    pub encryption_method: zip_uint16_t,
    pub flags: zip_uint32_t,
}
pub type zip_uint32_t = uint32_t;
pub type zip_uint64_t = uint64_t;
pub type zip_file_t = zip_file;
pub type zip_rsrc = _ze_zip_rsrc;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _ze_zip_rsrc {
    pub za: *mut zip,
    pub index_current: zip_uint64_t,
    pub num_files: zip_int64_t,
}
pub type zip_int64_t = int64_t;
pub type zip_t = zip;
pub type ze_zip_object = _ze_zip_object;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _ze_zip_object {
    pub archive: *mut php_zip_archive,
    pub prop_handler: *mut HashTable,
    pub filename: *mut ::core::ffi::c_char,
    pub filename_len: ::core::ffi::c_int,
    pub last_id: zip_int64_t,
    pub err_zip: ::core::ffi::c_int,
    pub err_sys: ::core::ffi::c_int,
    pub zo: zend_object,
}
pub type php_zip_archive = _php_zip_archive;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_zip_archive {
    pub za: *mut zip,
    pub refcount: uint32_t,
    pub buffers: *mut *mut ::core::ffi::c_char,
    pub buffers_cnt: ::core::ffi::c_int,
    pub close: bool,
    pub progress_callback: zend_fcall_info_cache,
    pub cancel_callback: zend_fcall_info_cache,
}
pub type zip_flags_t = zip_uint32_t;
pub type zip_read_int_t = Option<unsafe extern "C" fn(*mut ze_zip_object) -> zend_long>;
pub type zip_read_const_char_t = Option<
    unsafe extern "C" fn(
        *mut ze_zip_object,
        *mut ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char,
>;
pub type zip_prop_handler = _zip_prop_handler;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zip_prop_handler {
    pub read_int_func: zip_read_int_t,
    pub read_const_char_func: zip_read_const_char_t,
    pub type_0: ::core::ffi::c_int,
}
pub type zip_error_t = zip_error;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct zip_error {
    pub zip_err: ::core::ffi::c_int,
    pub sys_err: ::core::ffi::c_int,
    pub str_0: *mut ::core::ffi::c_char,
}
pub type zip_cancel_callback = Option<
    unsafe extern "C" fn(*mut zip_t, *mut ::core::ffi::c_void) -> ::core::ffi::c_int,
>;
pub type zip_progress_callback = Option<
    unsafe extern "C" fn(
        *mut zip_t,
        ::core::ffi::c_double,
        *mut ::core::ffi::c_void,
    ) -> (),
>;
pub type zip_uint8_t = uint8_t;
pub type zip_stat_t = zip_stat;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct zip_options {
    pub remove_all_path: zend_long,
    pub remove_path: *mut ::core::ffi::c_char,
    pub remove_path_len: size_t,
    pub add_path: *mut ::core::ffi::c_char,
    pub add_path_len: size_t,
    pub flags: zip_flags_t,
    pub comp_method: zip_int32_t,
    pub comp_flags: zip_uint32_t,
    pub enc_method: zip_int16_t,
    pub enc_password: *mut ::core::ffi::c_char,
}
pub type zip_int16_t = int16_t;
pub type zip_source_t = zip_source;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct php_glob_t {
    pub gl_pathc: size_t,
    pub gl_matchc: size_t,
    pub gl_offs: size_t,
    pub gl_flags: ::core::ffi::c_int,
    pub gl_pathv: *mut *mut ::core::ffi::c_char,
    pub gl_statv: *mut *mut zend_stat_t,
    pub gl_errfunc: Option<
        unsafe extern "C" fn(
            *const ::core::ffi::c_char,
            ::core::ffi::c_int,
        ) -> ::core::ffi::c_int,
    >,
    pub gl_closedir: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
    pub gl_readdir: Option<
        unsafe extern "C" fn(*mut ::core::ffi::c_void) -> *mut dirent,
    >,
    pub gl_opendir: Option<
        unsafe extern "C" fn(*const ::core::ffi::c_char) -> *mut ::core::ffi::c_void,
    >,
    pub gl_lstat: Option<
        unsafe extern "C" fn(
            *const ::core::ffi::c_char,
            *mut zend_stat_t,
        ) -> ::core::ffi::c_int,
    >,
    pub gl_stat: Option<
        unsafe extern "C" fn(
            *const ::core::ffi::c_char,
            *mut zend_stat_t,
        ) -> ::core::ffi::c_int,
    >,
}
pub const IS_UNDEF: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_FALSE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const IS_TRUE: ::core::ffi::c_int = 3;
pub const IS_LONG: ::core::ffi::c_int = 4;
pub const IS_DOUBLE: ::core::ffi::c_int = 5;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const IS_RESOURCE: ::core::ffi::c_int = 9;
pub const IS_INDIRECT: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
pub const IS_PTR: ::core::ffi::c_int = 13 as ::core::ffi::c_int;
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
pub const IS_RESOURCE_EX: ::core::ffi::c_int = IS_RESOURCE
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT;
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
pub const ZEND_ACC_PUBLIC: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_int;
pub const ZEND_ACC_DEPRECATED: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 11 as ::core::ffi::c_int;
pub const ZEND_ACC_USE_GUARDS: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 30 as ::core::ffi::c_int;
pub const ZEND_CALL_FRAME_SLOT: ::core::ffi::c_int = (::core::mem::size_of::<
    zend_execute_data,
>() as ::core::ffi::c_ulong)
    .wrapping_add(::core::mem::size_of::<zval>() as ::core::ffi::c_ulong)
    .wrapping_sub(1 as ::core::ffi::c_ulong)
    .wrapping_div(::core::mem::size_of::<zval>() as ::core::ffi::c_ulong)
    as ::core::ffi::c_int;
pub const ZEND_USER_FUNCTION: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const ZEND_USER_CLASS: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const ZEND_MODULE_API_NO: ::core::ffi::c_int = 20250925 as ::core::ffi::c_int;
pub const USING_ZTS: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const MODULE_DEP_REQUIRED: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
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
unsafe extern "C" fn add_assoc_string(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut str: *const ::core::ffi::c_char,
) {
    add_assoc_string_ex(arg, key, strlen(key), str);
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
pub const ZPP_ERROR_OK: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZPP_ERROR_FAILURE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZPP_ERROR_WRONG_ARG: ::core::ffi::c_int = 9 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_str_ex(
    mut arg: *mut zval,
    mut dest: *mut *mut zend_string,
    mut check_null: bool,
    mut arg_num: uint32_t,
    mut frameless: bool,
) -> bool {
    if (zval_get_type(arg) as ::core::ffi::c_int == 6 as ::core::ffi::c_int)
    {
        *dest = (*arg).value.str_0 as *mut zend_string;
    } else if php_zend_type_core::value_is_nonzero(check_null as ::core::ffi::c_int)
        && zval_get_type(arg) as ::core::ffi::c_int == IS_NULL
    {
        *dest = ::core::ptr::null_mut::<zend_string>();
    } else if frameless {
        return zend_flf_parse_arg_str_slow(arg, dest, arg_num)
    } else {
        return zend_parse_arg_str_slow(arg, dest, arg_num)
    }
    return true;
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
unsafe extern "C" fn zend_parse_arg_path_str(
    mut arg: *mut zval,
    mut dest: *mut *mut zend_string,
    mut check_null: bool,
    mut arg_num: uint32_t,
) -> bool {
    if !zend_parse_arg_str(arg, dest, check_null, arg_num)
        || php_zend_type_core::ptr_is_present((*dest).is_null())
            && zend_str_has_nul_byte(*dest)
    {
        return false;
    }
    return true;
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
        return false;
    }
    if php_zend_type_core::value_is_nonzero(check_null as ::core::ffi::c_int)
        && php_zend_type_core::ptr_is_absent(str.is_null())
    {
        *dest = ::core::ptr::null_mut::<::core::ffi::c_char>();
        *dest_len = 0 as size_t;
    } else {
        *dest = &raw mut (*str).val as *mut ::core::ffi::c_char;
        *dest_len = (*str).len;
    }
    return true;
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
unsafe extern "C" fn zend_string_efree(mut s: *mut zend_string) {
    _efree(s as *mut ::core::ffi::c_void);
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
pub const HASH_FLAG_PACKED: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 2 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_hash_index_exists(
    mut ht: *const HashTable,
    mut h: zend_ulong,
) -> bool {
    return !zend_hash_index_find(ht, h).is_null();
}
#[inline(always)]
unsafe extern "C" fn zend_hash_num_elements(mut ht: *const HashTable) -> uint32_t {
    return (*ht).nNumOfElements;
}
#[inline(always)]
unsafe extern "C" fn zend_hash_add_mem(
    mut ht: *mut HashTable,
    mut key: *mut zend_string,
    mut pData: *mut ::core::ffi::c_void,
    mut size: size_t,
) -> *mut ::core::ffi::c_void {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    tmp.value.ptr = ::core::ptr::null_mut::<::core::ffi::c_void>();
    tmp.u1.type_info = IS_PTR as uint32_t;
    zv = zend_hash_add(ht, key, &raw mut tmp);
    if php_zend_type_core::ptr_is_present(zv.is_null()) {
        (*zv).value.ptr = if zval_gc_flags((*ht).gc.u.type_info)
            & ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int) as uint32_t != 0
        {
            __zend_malloc(size)
        } else if false {
            if size <= 8 as size_t {
                _emalloc_8()
            } else if size <= 16 as size_t {
                _emalloc_16()
            } else if size <= 24 as size_t {
                _emalloc_24()
            } else if size <= 32 as size_t {
                _emalloc_32()
            } else if size <= 40 as size_t {
                _emalloc_40()
            } else if size <= 48 as size_t {
                _emalloc_48()
            } else if size <= 56 as size_t {
                _emalloc_56()
            } else if size <= 64 as size_t {
                _emalloc_64()
            } else if size <= 80 as size_t {
                _emalloc_80()
            } else if size <= 96 as size_t {
                _emalloc_96()
            } else if size <= 112 as size_t {
                _emalloc_112()
            } else if size <= 128 as size_t {
                _emalloc_128()
            } else if size <= 160 as size_t {
                _emalloc_160()
            } else if size <= 192 as size_t {
                _emalloc_192()
            } else if size <= 224 as size_t {
                _emalloc_224()
            } else if size <= 256 as size_t {
                _emalloc_256()
            } else if size <= 320 as size_t {
                _emalloc_320()
            } else if size <= 384 as size_t {
                _emalloc_384()
            } else if size <= 448 as size_t {
                _emalloc_448()
            } else if size <= 512 as size_t {
                _emalloc_512()
            } else if size <= 640 as size_t {
                _emalloc_640()
            } else if size <= 768 as size_t {
                _emalloc_768()
            } else if size <= 896 as size_t {
                _emalloc_896()
            } else if size <= 1024 as size_t {
                _emalloc_1024()
            } else if size <= 1280 as size_t {
                _emalloc_1280()
            } else if size <= 1536 as size_t {
                _emalloc_1536()
            } else if size <= 1792 as size_t {
                _emalloc_1792()
            } else if size <= 2048 as size_t {
                _emalloc_2048()
            } else if size <= 2560 as size_t {
                _emalloc_2560()
            } else if size <= 3072 as size_t {
                _emalloc_3072()
            } else if size <= ZEND_MM_MAX_LARGE_SIZE {
                _emalloc_large(size)
            } else {
                _emalloc_huge(size)
            }
        } else {
            _emalloc(size)
        };
        memcpy((*zv).value.ptr, pData, size);
        return (*zv).value.ptr;
    }
    return NULL;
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
unsafe extern "C" fn zend_hash_str_find_ptr(
    mut ht: *const HashTable,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
) -> *mut ::core::ffi::c_void {
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    zv = zend_hash_str_find(ht, str, len);
    if php_zend_type_core::ptr_is_present(zv.is_null()) { return (*zv).value.ptr } else { return NULL };
}
pub const S_IFMT: ::core::ffi::c_int = __S_IFMT;
pub const S_IFDIR: ::core::ffi::c_int = __S_IFDIR;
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
pub const PHP_STREAM_FREE_CALL_DTOR: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const PHP_STREAM_FREE_RELEASE_STREAM: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const PHP_STREAM_FREE_CLOSE: ::core::ffi::c_int = PHP_STREAM_FREE_CALL_DTOR
    | PHP_STREAM_FREE_RELEASE_STREAM;
pub const PHP_STREAM_META_TOUCH: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const DEFAULT_SLASH: ::core::ffi::c_int = '/' as i32;
pub const CWD_EXPAND: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZEND_ATTRIBUTE_PERSISTENT: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_add_function_attribute(
    mut func: *mut zend_function,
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
        0 as uint32_t,
        0 as uint32_t,
    );
}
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
#[inline(always)]
unsafe extern "C" fn zend_add_class_constant_attribute(
    mut ce: *mut zend_class_entry,
    mut c: *mut zend_class_constant,
    mut name: *mut zend_string,
    mut argc: uint32_t,
) -> *mut zend_attribute {
    let mut flags: uint32_t = (if (*ce).type_0 as ::core::ffi::c_int != ZEND_USER_CLASS {
        ZEND_ATTRIBUTE_PERSISTENT
    } else {
        0 as ::core::ffi::c_int
    }) as uint32_t;
    return zend_add_attribute(
        &raw mut (*c).attributes,
        name,
        argc,
        flags,
        0 as uint32_t,
        0 as uint32_t,
    );
}
static mut le_zip_dir: ::core::ffi::c_int = 0;
pub const le_zip_dir_name: [::core::ffi::c_char; 14] = unsafe {
    ::core::mem::transmute::<[u8; 14], [::core::ffi::c_char; 14]>(*b"Zip Directory\0")
};
static mut le_zip_entry: ::core::ffi::c_int = 0;
pub const le_zip_entry_name: [::core::ffi::c_char; 10] = unsafe {
    ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"Zip Entry\0")
};
unsafe extern "C" fn php_zip_set_file_comment(
    mut za: *mut zip,
    mut index: zip_uint64_t,
    mut comment: *const ::core::ffi::c_char,
    mut comment_len: size_t,
) -> bool {
    let mut current_comment_len: zip_uint32_t = 0;
    let mut current_comment: *const ::core::ffi::c_char = zip_file_get_comment(
        za as *mut zip_t,
        index,
        &raw mut current_comment_len,
        ZIP_FL_ENC_RAW as zip_flags_t,
    );
    if php_zend_type_core::ptr_is_present(current_comment.is_null()) && current_comment_len as size_t == comment_len
        && memcmp(
            current_comment as *const ::core::ffi::c_void,
            comment as *const ::core::ffi::c_void,
            comment_len,
        ) == 0 as ::core::ffi::c_int
    {
        return true_0 != 0;
    }
    if php_zend_type_core::value_is_zero(comment_len) {
        return zip_file_set_comment(
            za as *mut zip_t,
            index,
            ::core::ptr::null::<::core::ffi::c_char>(),
            0 as zip_uint16_t,
            0 as zip_flags_t,
        ) == 0 as ::core::ffi::c_int;
    }
    return zip_file_set_comment(
        za as *mut zip_t,
        index,
        comment,
        comment_len as zip_uint16_t,
        0 as zip_flags_t,
    ) == 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn php_zip_make_relative_path(
    mut path: *mut ::core::ffi::c_char,
    mut path_len: size_t,
) -> *mut ::core::ffi::c_char {
    let mut path_begin: *mut ::core::ffi::c_char = path;
    let mut i: size_t = 0;
    if path_len < 1 as size_t || php_zend_type_core::ptr_is_absent(path.is_null()) {
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    if *path.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int == '/' as i32
    {
        return path
            .offset(0 as ::core::ffi::c_int as isize)
            .offset(1 as ::core::ffi::c_int as isize);
    }
    i = path_len;
    loop {
        while php_zend_type_core::value_is_positive(i)
            && !(*path.offset(i as isize) as ::core::ffi::c_int == '/' as i32)
        {
            i = i.wrapping_sub(1);
        }
        if php_zend_type_core::value_is_zero(i) {
            return path;
        }
        if i >= 2 as size_t
            && *path.offset(i.wrapping_sub(1 as size_t) as isize) as ::core::ffi::c_int
                == '.' as i32
        {
            path_begin = path
                .offset(i as isize)
                .offset(1 as ::core::ffi::c_int as isize);
            break;
        } else {
            i = i.wrapping_sub(1);
        }
    }
    return path_begin;
}
unsafe extern "C" fn php_zip_file_error(
    mut zf: *mut zip_file,
    mut message: *mut *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut err: *mut zip_error_t = zip_file_get_error(zf as *mut zip_file_t);
    if php_zend_type_core::ptr_is_present(message.is_null()) {
        *message = zip_error_strerror(err);
    }
    return zip_error_code_zip(err);
}
unsafe extern "C" fn php_zip_extract_file(
    mut za: *mut zip,
    mut dest: *mut ::core::ffi::c_char,
    mut file: *const ::core::ffi::c_char,
    mut file_len: size_t,
    mut idx: zip_int64_t,
) -> ::core::ffi::c_int {
    let mut ssb: php_stream_statbuf = _php_stream_statbuf {
        sb: stat {
            st_dev: 0,
            st_ino: 0,
            st_nlink: 0,
            st_mode: 0,
            st_uid: 0,
            st_gid: 0,
            __pad0: 0,
            st_rdev: 0,
            st_size: 0,
            st_blksize: 0,
            st_blocks: 0,
            st_atim: timespec { tv_sec: 0, tv_nsec: 0 },
            st_mtim: timespec { tv_sec: 0, tv_nsec: 0 },
            st_ctim: timespec { tv_sec: 0, tv_nsec: 0 },
            __glibc_reserved: [0; 3],
        },
    };
    let mut zf: *mut zip_file = ::core::ptr::null_mut::<zip_file>();
    let mut sb: zip_stat = zip_stat {
        valid: 0,
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        index: 0,
        size: 0,
        comp_size: 0,
        mtime: 0,
        crc: 0,
        comp_method: 0,
        encryption_method: 0,
        flags: 0,
    };
    let mut b: [::core::ffi::c_char; 8192] = [0; 8192];
    let mut n: ::core::ffi::c_int = 0;
    let mut ret: ::core::ffi::c_int = 0;
    let mut stream: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    let mut fullpath: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut file_dirname_fullpath: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut file_dirname: [::core::ffi::c_char; 4096] = [0; 4096];
    let mut dir_len: size_t = 0;
    let mut len: size_t = 0;
    let mut is_dir_only: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut path_cleaned: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut path_cleaned_len: size_t = 0;
    let mut new_state: cwd_state = _cwd_state {
        cwd: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        cwd_length: 0,
    };
    let mut file_basename: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if php_zend_type_core::value_is_negative(idx) {
        idx = zip_name_locate(za as *mut zip_t, file, 0 as zip_flags_t);
        if php_zend_type_core::value_is_negative(idx) {
            return 0 as ::core::ffi::c_int;
        }
    }
    new_state.cwd = (if false {
        if 1 as ::core::ffi::c_int <= 8 as ::core::ffi::c_int {
            _emalloc_8()
        } else if 1 as ::core::ffi::c_int <= 16 as ::core::ffi::c_int {
            _emalloc_16()
        } else if 1 as ::core::ffi::c_int <= 24 as ::core::ffi::c_int {
            _emalloc_24()
        } else if 1 as ::core::ffi::c_int <= 32 as ::core::ffi::c_int {
            _emalloc_32()
        } else if 1 as ::core::ffi::c_int <= 40 as ::core::ffi::c_int {
            _emalloc_40()
        } else if 1 as ::core::ffi::c_int <= 48 as ::core::ffi::c_int {
            _emalloc_48()
        } else if 1 as ::core::ffi::c_int <= 56 as ::core::ffi::c_int {
            _emalloc_56()
        } else if 1 as ::core::ffi::c_int <= 64 as ::core::ffi::c_int {
            _emalloc_64()
        } else if 1 as ::core::ffi::c_int <= 80 as ::core::ffi::c_int {
            _emalloc_80()
        } else if 1 as ::core::ffi::c_int <= 96 as ::core::ffi::c_int {
            _emalloc_96()
        } else if 1 as ::core::ffi::c_int <= 112 as ::core::ffi::c_int {
            _emalloc_112()
        } else if 1 as ::core::ffi::c_int <= 128 as ::core::ffi::c_int {
            _emalloc_128()
        } else if 1 as ::core::ffi::c_int <= 160 as ::core::ffi::c_int {
            _emalloc_160()
        } else if 1 as ::core::ffi::c_int <= 192 as ::core::ffi::c_int {
            _emalloc_192()
        } else if 1 as ::core::ffi::c_int <= 224 as ::core::ffi::c_int {
            _emalloc_224()
        } else if 1 as ::core::ffi::c_int <= 256 as ::core::ffi::c_int {
            _emalloc_256()
        } else if 1 as ::core::ffi::c_int <= 320 as ::core::ffi::c_int {
            _emalloc_320()
        } else if 1 as ::core::ffi::c_int <= 384 as ::core::ffi::c_int {
            _emalloc_384()
        } else if 1 as ::core::ffi::c_int <= 448 as ::core::ffi::c_int {
            _emalloc_448()
        } else if 1 as ::core::ffi::c_int <= 512 as ::core::ffi::c_int {
            _emalloc_512()
        } else if 1 as ::core::ffi::c_int <= 640 as ::core::ffi::c_int {
            _emalloc_640()
        } else if 1 as ::core::ffi::c_int <= 768 as ::core::ffi::c_int {
            _emalloc_768()
        } else if 1 as ::core::ffi::c_int <= 896 as ::core::ffi::c_int {
            _emalloc_896()
        } else if 1 as ::core::ffi::c_int <= 1024 as ::core::ffi::c_int {
            _emalloc_1024()
        } else if 1 as ::core::ffi::c_int <= 1280 as ::core::ffi::c_int {
            _emalloc_1280()
        } else if 1 as ::core::ffi::c_int <= 1536 as ::core::ffi::c_int {
            _emalloc_1536()
        } else if 1 as ::core::ffi::c_int <= 1792 as ::core::ffi::c_int {
            _emalloc_1792()
        } else if 1 as ::core::ffi::c_int <= 2048 as ::core::ffi::c_int {
            _emalloc_2048()
        } else if 1 as ::core::ffi::c_int <= 2560 as ::core::ffi::c_int {
            _emalloc_2560()
        } else if 1 as ::core::ffi::c_int <= 3072 as ::core::ffi::c_int {
            _emalloc_3072()
        } else if 1 as size_t <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large(1 as size_t)
        } else {
            _emalloc_huge(1 as size_t)
        }
    } else {
        _emalloc(1 as size_t)
    }) as *mut ::core::ffi::c_char;
    *new_state.cwd.offset(0 as ::core::ffi::c_int as isize) = '\0' as i32
        as ::core::ffi::c_char;
    new_state.cwd_length = 0 as size_t;
    virtual_file_ex(&raw mut new_state, file, None, CWD_EXPAND);
    path_cleaned = php_zip_make_relative_path(new_state.cwd, new_state.cwd_length);
    if php_zend_type_core::ptr_is_absent(path_cleaned.is_null()) {
        _efree(new_state.cwd as *mut ::core::ffi::c_void);
        return 0 as ::core::ffi::c_int;
    }
    path_cleaned_len = strlen(path_cleaned);
    if path_cleaned_len >= MAXPATHLEN as size_t
        || zip_stat_index(
            za as *mut zip_t,
            idx as zip_uint64_t,
            0 as zip_flags_t,
            &raw mut sb,
        ) != 0 as ::core::ffi::c_int
    {
        _efree(new_state.cwd as *mut ::core::ffi::c_void);
        return 0 as ::core::ffi::c_int;
    }
    if path_cleaned_len > 1 as size_t
        && *path_cleaned.offset(path_cleaned_len.wrapping_sub(1 as size_t) as isize)
            as ::core::ffi::c_int == '/' as i32
    {
        len = zend_spprintf(
            &raw mut file_dirname_fullpath,
            0 as size_t,
            b"%s/%s\0" as *const u8 as *const ::core::ffi::c_char,
            dest,
            path_cleaned,
        );
        is_dir_only = 1 as ::core::ffi::c_int;
    } else {
        memcpy(
            &raw mut file_dirname as *mut ::core::ffi::c_char
                as *mut ::core::ffi::c_void,
            path_cleaned as *const ::core::ffi::c_void,
            path_cleaned_len,
        );
        dir_len = zend_dirname(
            &raw mut file_dirname as *mut ::core::ffi::c_char,
            path_cleaned_len,
        );
        if php_zend_type_core::value_is_zero(dir_len)
            || php_zend_type_core::value_is_one(dir_len)
                && file_dirname[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
                    == '.' as i32
        {
            len = zend_spprintf(
                &raw mut file_dirname_fullpath,
                0 as size_t,
                b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                dest,
            );
        } else {
            len = zend_spprintf(
                &raw mut file_dirname_fullpath,
                0 as size_t,
                b"%s/%s\0" as *const u8 as *const ::core::ffi::c_char,
                dest,
                &raw mut file_dirname as *mut ::core::ffi::c_char,
            );
        }
        file_basename = php_basename(
            path_cleaned,
            path_cleaned_len,
            ::core::ptr::null::<::core::ffi::c_char>(),
            0 as size_t,
        );
        if php_check_open_basedir(file_dirname_fullpath) != 0 {
            _efree(file_dirname_fullpath as *mut ::core::ffi::c_void);
            zend_string_release_ex(
                file_basename as *mut zend_string,
                false,
            );
            _efree(new_state.cwd as *mut ::core::ffi::c_void);
            return 0 as ::core::ffi::c_int;
        }
    }
    if _php_stream_stat_path(
        file_dirname_fullpath,
        2 as ::core::ffi::c_int,
        &raw mut ssb,
        ::core::ptr::null_mut::<php_stream_context>(),
    ) < 0 as ::core::ffi::c_int
    {
        ret = _php_stream_mkdir(
            file_dirname_fullpath,
            0o777 as ::core::ffi::c_int,
            1 as ::core::ffi::c_int | 0x8 as ::core::ffi::c_int,
            ::core::ptr::null_mut::<php_stream_context>(),
        );
        if php_zend_type_core::value_is_zero(ret) {
            _efree(file_dirname_fullpath as *mut ::core::ffi::c_void);
            if php_zend_type_core::value_is_zero(is_dir_only) {
                zend_string_release_ex(
                    file_basename as *mut zend_string,
                    false,
                );
            }
            _efree(new_state.cwd as *mut ::core::ffi::c_void);
            return 0 as ::core::ffi::c_int;
        }
    }
    if php_zend_type_core::value_is_nonzero(is_dir_only) {
        _efree(file_dirname_fullpath as *mut ::core::ffi::c_void);
        _efree(new_state.cwd as *mut ::core::ffi::c_void);
        return 1 as ::core::ffi::c_int;
    }
    len = zend_spprintf(
        &raw mut fullpath,
        0 as size_t,
        b"%s/%s\0" as *const u8 as *const ::core::ffi::c_char,
        file_dirname_fullpath,
        &raw mut (*file_basename).val as *mut ::core::ffi::c_char,
    );
    if php_zend_type_core::value_is_zero(len) {
        _efree(file_dirname_fullpath as *mut ::core::ffi::c_void);
        zend_string_release_ex(
            file_basename as *mut zend_string,
            false,
        );
        _efree(new_state.cwd as *mut ::core::ffi::c_void);
        return 0 as ::core::ffi::c_int;
    } else if len > MAXPATHLEN as size_t {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Full extraction path exceed MAXPATHLEN (%i)\0" as *const u8
                as *const ::core::ffi::c_char,
            MAXPATHLEN,
        );
        _efree(fullpath as *mut ::core::ffi::c_void);
        _efree(file_dirname_fullpath as *mut ::core::ffi::c_void);
        zend_string_release_ex(
            file_basename as *mut zend_string,
            false,
        );
        _efree(new_state.cwd as *mut ::core::ffi::c_void);
        return 0 as ::core::ffi::c_int;
    }
    if php_check_open_basedir(fullpath) != 0 {
        _efree(fullpath as *mut ::core::ffi::c_void);
        _efree(file_dirname_fullpath as *mut ::core::ffi::c_void);
        zend_string_release_ex(
            file_basename as *mut zend_string,
            false,
        );
        _efree(new_state.cwd as *mut ::core::ffi::c_void);
        return 0 as ::core::ffi::c_int;
    }
    zf = zip_fopen_index(za as *mut zip_t, idx as zip_uint64_t, 0 as zip_flags_t)
        as *mut zip_file;
    if php_zend_type_core::ptr_is_absent(zf.is_null()) {
        n = -(1 as ::core::ffi::c_int);
    } else {
        stream = _php_stream_open_wrapper_ex(
            fullpath,
            b"w+b\0" as *const u8 as *const ::core::ffi::c_char,
            0x8 as ::core::ffi::c_int,
            ::core::ptr::null_mut::<*mut zend_string>(),
            ::core::ptr::null_mut::<php_stream_context>(),
        );
        if php_zend_type_core::ptr_is_absent(stream.is_null()) {
            n = -(1 as ::core::ffi::c_int);
            zip_fclose(zf as *mut zip_file_t);
        } else {
            n = 0 as ::core::ffi::c_int;
            loop {
                n = zip_fread(
                    zf as *mut zip_file_t,
                    &raw mut b as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
                    ::core::mem::size_of::<[::core::ffi::c_char; 8192]>() as zip_uint64_t,
                ) as ::core::ffi::c_int;
                if !(n > 0 as ::core::ffi::c_int) {
                    break;
                }
                if !(_php_stream_write(
                    stream,
                    &raw mut b as *mut ::core::ffi::c_char,
                    n as size_t,
                ) != n as ssize_t)
                {
                    continue;
                }
                n = -(1 as ::core::ffi::c_int);
                break;
            }
            if n < 0 as ::core::ffi::c_int {
                let mut message: *const ::core::ffi::c_char = ::core::ptr::null::<
                    ::core::ffi::c_char,
                >();
                if php_zip_file_error(zf, &raw mut message) != ZIP_ER_OK {
                    php_error_docref(
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        E_WARNING,
                        b"Cannot extract \"%s\": \"%s\"\0" as *const u8
                            as *const ::core::ffi::c_char,
                        file,
                        message,
                    );
                }
                _php_stream_free(stream, PHP_STREAM_FREE_CLOSE);
                zip_fclose(zf as *mut zip_file_t);
            } else {
                if (*(*(*stream).wrapper).wops).stream_metadata.is_some() {
                    let mut ut: utimbuf = utimbuf { actime: 0, modtime: 0 };
                    ut.actime = sb.mtime as __time_t;
                    ut.modtime = ut.actime;
                    (*(*(*stream).wrapper).wops)
                        .stream_metadata
                        .expect(
                            "non-null function pointer",
                        )(
                        (*stream).wrapper,
                        fullpath,
                        PHP_STREAM_META_TOUCH,
                        &raw mut ut as *mut ::core::ffi::c_void,
                        ::core::ptr::null_mut::<php_stream_context>(),
                    );
                }
                _php_stream_free(stream, PHP_STREAM_FREE_CLOSE);
                n = if zip_fclose(zf as *mut zip_file_t) == 0 as ::core::ffi::c_int {
                    0 as ::core::ffi::c_int
                } else {
                    -(1 as ::core::ffi::c_int)
                };
            }
        }
    }
    _efree(fullpath as *mut ::core::ffi::c_void);
    zend_string_release_ex(
        file_basename as *mut zend_string,
        false,
    );
    _efree(file_dirname_fullpath as *mut ::core::ffi::c_void);
    _efree(new_state.cwd as *mut ::core::ffi::c_void);
    if n < 0 as ::core::ffi::c_int {
        return 0 as ::core::ffi::c_int
    } else {
        return 1 as ::core::ffi::c_int
    };
}
unsafe extern "C" fn php_zip_add_file(
    mut obj: *mut ze_zip_object,
    mut filename: *const ::core::ffi::c_char,
    mut filename_len: size_t,
    mut entry_name: *mut ::core::ffi::c_char,
    mut entry_name_len: size_t,
    mut offset_start: zip_uint64_t,
    mut offset_len: zip_uint64_t,
    mut replace: zend_long,
    mut flags: zip_flags_t,
) -> ::core::ffi::c_int {
    let mut za: *mut zip = php_zip_object_za(obj);
    let mut zs: *mut zip_source = ::core::ptr::null_mut::<zip_source>();
    let mut resolved_path: [::core::ffi::c_char; 4096] = [0; 4096];
    let mut ssb: php_stream_statbuf = _php_stream_statbuf {
        sb: stat {
            st_dev: 0,
            st_ino: 0,
            st_nlink: 0,
            st_mode: 0,
            st_uid: 0,
            st_gid: 0,
            __pad0: 0,
            st_rdev: 0,
            st_size: 0,
            st_blksize: 0,
            st_blocks: 0,
            st_atim: timespec { tv_sec: 0, tv_nsec: 0 },
            st_mtim: timespec { tv_sec: 0, tv_nsec: 0 },
            st_ctim: timespec { tv_sec: 0, tv_nsec: 0 },
            __glibc_reserved: [0; 3],
        },
    };
    if php_check_open_basedir(filename) != 0 {
        return -(1 as ::core::ffi::c_int);
    }
    if expand_filepath(filename, &raw mut resolved_path as *mut ::core::ffi::c_char)
        .is_null()
    {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"No such file or directory\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return -(1 as ::core::ffi::c_int);
    }
    if _php_stream_stat_path(
        &raw mut resolved_path as *mut ::core::ffi::c_char,
        2 as ::core::ffi::c_int,
        &raw mut ssb,
        ::core::ptr::null_mut::<php_stream_context>(),
    ) != 0
    {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"No such file or directory\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return -(1 as ::core::ffi::c_int);
    }
    if php_zend_type_core::flags_any_set(flags, ZIP_FL_OPEN_FILE_NOW as zip_flags_t) {
        let mut fd: *mut FILE = ::core::ptr::null_mut::<FILE>();
        fd = fopen(
            &raw mut resolved_path as *mut ::core::ffi::c_char,
            b"rb\0" as *const u8 as *const ::core::ffi::c_char,
        ) as *mut FILE;
        if php_zend_type_core::ptr_is_absent(fd.is_null()) {
            return -(1 as ::core::ffi::c_int);
        }
        flags = (flags as ::core::ffi::c_uint ^ ZIP_FL_OPEN_FILE_NOW) as zip_flags_t;
        zs = zip_source_filep(
            za as *mut zip_t,
            fd,
            offset_start,
            offset_len as zip_int64_t,
        ) as *mut zip_source;
        if php_zend_type_core::ptr_is_absent(zs.is_null()) {
            fclose(fd);
            return FAILURE as ::core::ffi::c_int;
        }
    } else {
        zs = zip_source_file(
            za as *mut zip_t,
            &raw mut resolved_path as *mut ::core::ffi::c_char,
            offset_start,
            offset_len as zip_int64_t,
        ) as *mut zip_source;
        if php_zend_type_core::ptr_is_absent(zs.is_null()) {
            return FAILURE as ::core::ffi::c_int;
        }
    }
    if php_zend_type_core::value_is_nonnegative(replace) {
        if zip_file_replace(
            za as *mut zip_t,
            replace as zip_uint64_t,
            zs as *mut zip_source_t,
            flags,
        ) < 0 as ::core::ffi::c_int
        {
            zip_source_free(zs as *mut zip_source_t);
            return -(1 as ::core::ffi::c_int);
        }
        zip_error_clear(za as *mut zip_t);
        return 1 as ::core::ffi::c_int;
    }
    (*obj).last_id = zip_file_add(
        za as *mut zip_t,
        entry_name,
        zs as *mut zip_source_t,
        flags,
    );
    if php_zend_type_core::value_is_negative((*obj).last_id) {
        zip_source_free(zs as *mut zip_source_t);
        return -(1 as ::core::ffi::c_int);
    }
    zip_error_clear(za as *mut zip_t);
    return 1 as ::core::ffi::c_int;
}
unsafe extern "C" fn php_zip_parse_options(
    mut options: *mut HashTable,
    mut opts: *mut zip_options,
) -> ::core::ffi::c_int {
    let mut option: *mut zval = ::core::ptr::null_mut::<zval>();
    option = zend_hash_str_find(
        options,
        b"remove_all_path\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) as *mut zval;
    if php_zend_type_core::ptr_is_present(option.is_null()) {
        if zval_get_type(option) as ::core::ffi::c_int != IS_FALSE
            && zval_get_type(option) as ::core::ffi::c_int != IS_TRUE
        {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Option \"remove_all_path\" must be of type bool, %s given\0"
                    as *const u8 as *const ::core::ffi::c_char,
                zend_zval_value_name(option),
            );
        }
        (*opts).remove_all_path = zval_get_long(option);
    }
    option = zend_hash_str_find(
        options,
        b"comp_method\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) as *mut zval;
    if php_zend_type_core::ptr_is_present(option.is_null()) {
        if zval_get_type(option) as ::core::ffi::c_int != IS_LONG {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Option \"comp_method\" must be of type int, %s given\0" as *const u8
                    as *const ::core::ffi::c_char,
                zend_zval_value_name(option),
            );
        }
        (*opts).comp_method = zval_get_long(option) as zip_int32_t;
        option = zend_hash_str_find(
            options,
            b"comp_flags\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as *mut zval;
        if php_zend_type_core::ptr_is_present(option.is_null()) {
            if zval_get_type(option) as ::core::ffi::c_int != IS_LONG {
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_WARNING,
                    b"Option \"comp_flags\" must be of type int, %s given\0" as *const u8
                        as *const ::core::ffi::c_char,
                    zend_zval_value_name(option),
                );
            }
            (*opts).comp_flags = zval_get_long(option) as zip_uint32_t;
        }
    }
    option = zend_hash_str_find(
        options,
        b"enc_method\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) as *mut zval;
    if php_zend_type_core::ptr_is_present(option.is_null()) {
        if zval_get_type(option) as ::core::ffi::c_int != IS_LONG {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Option \"enc_method\" must be of type int, %s given\0" as *const u8
                    as *const ::core::ffi::c_char,
                zend_zval_value_name(option),
            );
        }
        (*opts).enc_method = zval_get_long(option) as zip_int16_t;
        option = zend_hash_str_find(
            options,
            b"enc_password\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as *mut zval;
        if php_zend_type_core::ptr_is_present(option.is_null()) {
            if zval_get_type(option) as ::core::ffi::c_int != IS_STRING {
                zend_type_error(
                    b"Option \"enc_password\" must be of type string, %s given\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    zend_zval_value_name(option),
                );
                return -(1 as ::core::ffi::c_int);
            }
            (*opts).enc_password = &raw mut (*(*option).value.str_0).val
                as *mut ::core::ffi::c_char;
        }
    }
    option = zend_hash_str_find(
        options,
        b"remove_path\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) as *mut zval;
    if php_zend_type_core::ptr_is_present(option.is_null()) {
        if zval_get_type(option) as ::core::ffi::c_int != IS_STRING {
            zend_type_error(
                b"Option \"remove_path\" must be of type string, %s given\0" as *const u8
                    as *const ::core::ffi::c_char,
                zend_zval_value_name(option),
            );
            return -(1 as ::core::ffi::c_int);
        }
        if (*(*option).value.str_0).len == 0 as size_t {
            zend_value_error(
                b"Option \"remove_path\" must not be empty\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return -(1 as ::core::ffi::c_int);
        }
        if (*(*option).value.str_0).len >= MAXPATHLEN as size_t {
            zend_value_error(
                b"Option \"remove_path\" must be less than %d bytes\0" as *const u8
                    as *const ::core::ffi::c_char,
                MAXPATHLEN - 1 as ::core::ffi::c_int,
            );
            return -(1 as ::core::ffi::c_int);
        }
        (*opts).remove_path_len = (*(*option).value.str_0).len;
        (*opts).remove_path = &raw mut (*(*option).value.str_0).val
            as *mut ::core::ffi::c_char;
    }
    option = zend_hash_str_find(
        options,
        b"add_path\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) as *mut zval;
    if php_zend_type_core::ptr_is_present(option.is_null()) {
        if zval_get_type(option) as ::core::ffi::c_int != IS_STRING {
            zend_type_error(
                b"Option \"add_path\" must be of type string, %s given\0" as *const u8
                    as *const ::core::ffi::c_char,
                zend_zval_value_name(option),
            );
            return -(1 as ::core::ffi::c_int);
        }
        if (*(*option).value.str_0).len == 0 as size_t {
            zend_value_error(
                b"Option \"add_path\" must not be empty\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return -(1 as ::core::ffi::c_int);
        }
        if (*(*option).value.str_0).len >= MAXPATHLEN as size_t {
            zend_value_error(
                b"Option \"add_path\" must be less than %d bytes\0" as *const u8
                    as *const ::core::ffi::c_char,
                MAXPATHLEN - 1 as ::core::ffi::c_int,
            );
            return -(1 as ::core::ffi::c_int);
        }
        (*opts).add_path_len = (*(*option).value.str_0).len;
        (*opts).add_path = &raw mut (*(*option).value.str_0).val
            as *mut ::core::ffi::c_char;
    }
    option = zend_hash_str_find(
        options,
        b"flags\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) as *mut zval;
    if php_zend_type_core::ptr_is_present(option.is_null()) {
        if zval_get_type(option) as ::core::ffi::c_int != IS_LONG {
            zend_type_error(
                b"Option \"flags\" must be of type int, %s given\0" as *const u8
                    as *const ::core::ffi::c_char,
                zend_zval_value_name(option),
            );
            return -(1 as ::core::ffi::c_int);
        }
        (*opts).flags = (*option).value.lval as zip_flags_t;
    }
    return 1 as ::core::ffi::c_int;
}
unsafe extern "C" fn php_zip_status(mut obj: *mut ze_zip_object) -> zend_long {
    let mut za: *mut zip = php_zip_object_za(obj);
    let mut zep: ::core::ffi::c_int = (*obj).err_zip;
    if php_zend_type_core::ptr_is_present(za.is_null()) {
        let mut err: *mut zip_error_t = ::core::ptr::null_mut::<zip_error_t>();
        err = zip_get_error(za as *mut zip_t);
        zep = zip_error_code_zip(err);
        zip_error_fini(err);
    }
    return zep as zend_long;
}
unsafe extern "C" fn php_zip_last_id(mut obj: *mut ze_zip_object) -> zend_long {
    return (*obj).last_id as zend_long;
}
unsafe extern "C" fn php_zip_status_sys(mut obj: *mut ze_zip_object) -> zend_long {
    let mut za: *mut zip = php_zip_object_za(obj);
    let mut syp: ::core::ffi::c_int = (*obj).err_sys;
    if php_zend_type_core::ptr_is_present(za.is_null()) {
        let mut err: *mut zip_error_t = ::core::ptr::null_mut::<zip_error_t>();
        err = zip_get_error(za as *mut zip_t);
        syp = zip_error_code_system(err);
        zip_error_fini(err);
    }
    return syp as zend_long;
}
unsafe extern "C" fn php_zip_get_num_files(mut obj: *mut ze_zip_object) -> zend_long {
    let mut za: *mut zip = php_zip_object_za(obj);
    if php_zend_type_core::ptr_is_present(za.is_null()) {
        let mut num: zip_int64_t = zip_get_num_entries(
            za as *mut zip_t,
            0 as zip_flags_t,
        );
        return if num < 9223372036854775807 as zip_int64_t {
            num as zend_long
        } else {
            9223372036854775807 as zend_long
        };
    }
    return 0 as zend_long;
}
unsafe extern "C" fn php_zipobj_get_filename(
    mut obj: *mut ze_zip_object,
    mut len: *mut ::core::ffi::c_int,
) -> *mut ::core::ffi::c_char {
    if php_zend_type_core::ptr_is_present(obj.is_null()) && php_zend_type_core::ptr_is_present((*obj).filename.is_null()) {
        *len = strlen((*obj).filename) as ::core::ffi::c_int;
        return (*obj).filename;
    }
    return ::core::ptr::null_mut::<::core::ffi::c_char>();
}
unsafe extern "C" fn php_zipobj_get_zip_comment(
    mut obj: *mut ze_zip_object,
    mut len: *mut ::core::ffi::c_int,
) -> *mut ::core::ffi::c_char {
    let mut za: *mut zip = php_zip_object_za(obj);
    if php_zend_type_core::ptr_is_present(za.is_null()) {
        return zip_get_archive_comment(za as *mut zip_t, len, 0 as zip_flags_t)
            as *mut ::core::ffi::c_char;
    }
    return ::core::ptr::null_mut::<::core::ffi::c_char>();
}
unsafe extern "C" fn php_zipobj_closing(mut obj: *mut ze_zip_object) -> bool {
    if php_zend_type_core::ptr_is_present((*obj).archive.is_null()) && php_zend_type_core::value_is_nonzero((*(*obj).archive).close as ::core::ffi::c_int) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Already being closed\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return true_0 != 0;
    }
    return false_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn php_zip_glob(
    mut pattern: *mut ::core::ffi::c_char,
    mut pattern_len: ::core::ffi::c_int,
    mut flags: zend_long,
    mut return_value: *mut zval,
) -> ::core::ffi::c_int {
    let mut cwd_skip: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut globbuf: php_glob_t = php_glob_t {
        gl_pathc: 0,
        gl_matchc: 0,
        gl_offs: 0,
        gl_flags: 0,
        gl_pathv: ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
        gl_statv: ::core::ptr::null_mut::<*mut zend_stat_t>(),
        gl_errfunc: None,
        gl_closedir: None,
        gl_readdir: None,
        gl_opendir: None,
        gl_lstat: None,
        gl_stat: None,
    };
    let mut n: size_t = 0;
    let mut ret: ::core::ffi::c_int = 0;
    if pattern_len >= MAXPATHLEN {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Pattern exceeds the maximum allowed length of %d characters\0" as *const u8
                as *const ::core::ffi::c_char,
            MAXPATHLEN,
        );
        return -(1 as ::core::ffi::c_int);
    }
    if PHP_GLOB_AVAILABLE_FLAGS as zend_long & flags != flags {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"At least one of the passed flags is invalid or not supported on this platform\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return -(1 as ::core::ffi::c_int);
    }
    globbuf.gl_offs = 0 as size_t;
    ret = php_glob(
        pattern,
        (flags & PHP_GLOB_FLAGMASK as zend_long) as ::core::ffi::c_int,
        None,
        &raw mut globbuf,
    );
    if 0 as ::core::ffi::c_int != ret {
        if PHP_GLOB_NOMATCH == ret {
            return 0 as ::core::ffi::c_int;
        }
        return 0 as ::core::ffi::c_int;
    }
    if php_zend_type_core::value_is_zero(globbuf.gl_pathc) || php_zend_type_core::ptr_is_absent(globbuf.gl_pathv.is_null()) {
        php_globfree(&raw mut globbuf);
        return 0 as ::core::ffi::c_int;
    }
    if php_check_open_basedir(*globbuf.gl_pathv.offset(0 as ::core::ffi::c_int as isize))
        != 0
    {
        php_globfree(&raw mut globbuf);
        return -(1 as ::core::ffi::c_int);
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
    let mut current_block_28: u64;
    n = 0 as size_t;
    while n < globbuf.gl_pathc {
        if php_zend_type_core::flags_any_set(flags, PHP_GLOB_ONLYDIR as zend_long) {
            let mut s: zend_stat_t = stat {
                st_dev: 0 as __dev_t,
                st_ino: 0,
                st_nlink: 0,
                st_mode: 0,
                st_uid: 0,
                st_gid: 0,
                __pad0: 0,
                st_rdev: 0,
                st_size: 0,
                st_blksize: 0,
                st_blocks: 0,
                st_atim: timespec { tv_sec: 0, tv_nsec: 0 },
                st_mtim: timespec { tv_sec: 0, tv_nsec: 0 },
                st_ctim: timespec { tv_sec: 0, tv_nsec: 0 },
                __glibc_reserved: [0; 3],
            };
            if 0 as ::core::ffi::c_int
                != stat(*globbuf.gl_pathv.offset(n as isize), &raw mut s)
            {
                current_block_28 = 5601891728916014340;
            } else if S_IFDIR as __mode_t != s.st_mode & S_IFMT as __mode_t {
                current_block_28 = 5601891728916014340;
            } else {
                current_block_28 = 11057878835866523405;
            }
        } else {
            current_block_28 = 11057878835866523405;
        }
        match current_block_28 {
            11057878835866523405 => {
                add_next_index_string(
                    return_value,
                    (*globbuf.gl_pathv.offset(n as isize)).offset(cwd_skip as isize),
                );
            }
            _ => {}
        }
        n = n.wrapping_add(1);
    }
    ret = globbuf.gl_pathc as ::core::ffi::c_int;
    php_globfree(&raw mut globbuf);
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn php_zip_pcre(
    mut regexp: *mut zend_string,
    mut path: *mut ::core::ffi::c_char,
    mut path_len: ::core::ffi::c_int,
    mut return_value: *mut zval,
) -> ::core::ffi::c_int {
    let mut files_cnt: ::core::ffi::c_int = 0;
    let mut namelist: *mut *mut zend_string = ::core::ptr::null_mut::<
        *mut zend_string,
    >();
    let mut mctx: *mut pcre2_match_context_8 = php_pcre_mctx();
    if php_check_open_basedir(path) != 0 {
        return -(1 as ::core::ffi::c_int);
    }
    files_cnt = _php_stream_scandir(
        path,
        &raw mut namelist,
        0 as ::core::ffi::c_int,
        ::core::ptr::null_mut::<php_stream_context>(),
        ::core::mem::transmute::<
            *mut ::core::ffi::c_void,
            Option<
                unsafe extern "C" fn(
                    *mut *const zend_string,
                    *mut *const zend_string,
                ) -> ::core::ffi::c_int,
            >,
        >(
            ::core::mem::transmute::<
                Option<
                    unsafe extern "C" fn(
                        *mut *const zend_string,
                        *mut *const zend_string,
                    ) -> ::core::ffi::c_int,
                >,
                *mut ::core::ffi::c_void,
            >(
                Some(
                    php_stream_dirent_alphasort
                        as unsafe extern "C" fn(
                            *mut *const zend_string,
                            *mut *const zend_string,
                        ) -> ::core::ffi::c_int,
                ),
            ),
        ),
    );
    if files_cnt > 0 as ::core::ffi::c_int {
        let mut re: *mut pcre2_code_8 = ::core::ptr::null_mut::<pcre2_code_8>();
        let mut match_data: *mut pcre2_match_data_8 = ::core::ptr::null_mut::<
            pcre2_match_data_8,
        >();
        let mut i: uint32_t = 0;
        let mut capture_count: uint32_t = 0;
        let mut rc: ::core::ffi::c_int = 0;
        re = pcre_get_compiled_regex(regexp, &raw mut capture_count);
        if php_zend_type_core::ptr_is_absent(re.is_null()) {
            i = 0 as uint32_t;
            while i < files_cnt as uint32_t {
                zend_string_release_ex(
                    *namelist.offset(i as isize) as *mut zend_string,
                    false,
                );
                i = i.wrapping_add(1);
            }
            _efree(namelist as *mut ::core::ffi::c_void);
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Invalid expression\0" as *const u8 as *const ::core::ffi::c_char,
            );
            return -(1 as ::core::ffi::c_int);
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
        i = 0 as uint32_t;
        while i < files_cnt as uint32_t {
            let mut s: zend_stat_t = stat {
                st_dev: 0 as __dev_t,
                st_ino: 0,
                st_nlink: 0,
                st_mode: 0,
                st_uid: 0,
                st_gid: 0,
                __pad0: 0,
                st_rdev: 0,
                st_size: 0,
                st_blksize: 0,
                st_blocks: 0,
                st_atim: timespec { tv_sec: 0, tv_nsec: 0 },
                st_mtim: timespec { tv_sec: 0, tv_nsec: 0 },
                st_ctim: timespec { tv_sec: 0, tv_nsec: 0 },
                __glibc_reserved: [0; 3],
            };
            let mut fullpath: [::core::ffi::c_char; 4096] = [0; 4096];
            let mut namelist_len: size_t = (**namelist.offset(i as isize)).len;
            if php_zend_type_core::value_is_one(namelist_len)
                && *(&raw mut (**namelist.offset(i as isize)).val
                    as *mut ::core::ffi::c_char)
                    .offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    == '.' as i32
                || namelist_len == 2 as size_t
                    && *(&raw mut (**namelist.offset(i as isize)).val
                        as *mut ::core::ffi::c_char)
                        .offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                        == '.' as i32
                    && *(&raw mut (**namelist.offset(i as isize)).val
                        as *mut ::core::ffi::c_char)
                        .offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                        == '.' as i32
            {
                zend_string_release_ex(
                    *namelist.offset(i as isize) as *mut zend_string,
                    false,
                );
            } else if (path_len as size_t)
                .wrapping_add(namelist_len)
                .wrapping_add(1 as size_t) >= MAXPATHLEN as size_t
            {
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_WARNING,
                    b"add_path string too long (max: %u, %zu given)\0" as *const u8
                        as *const ::core::ffi::c_char,
                    MAXPATHLEN - 1 as ::core::ffi::c_int,
                    (path_len as size_t)
                        .wrapping_add(namelist_len)
                        .wrapping_add(1 as size_t),
                );
                while i < files_cnt as uint32_t {
                    zend_string_release_ex(
                        *namelist.offset(i as isize) as *mut zend_string,
                        false_0 != 0,
                    );
                    i = i.wrapping_add(1);
                }
                break;
            } else {
                match_data = php_pcre_create_match_data(capture_count, re);
                if php_zend_type_core::ptr_is_absent(match_data.is_null()) {
                    zend_string_release_ex(
                        *namelist.offset(i as isize) as *mut zend_string,
                        false,
                    );
                } else {
                    rc = php_pcre2_match(
                        re,
                        &raw mut (**namelist.offset(i as isize)).val
                            as *mut ::core::ffi::c_char as PCRE2_SPTR8,
                        (**namelist.offset(i as isize)).len,
                        0 as size_t,
                        0 as uint32_t,
                        match_data,
                        mctx,
                    );
                    php_pcre_free_match_data(match_data);
                    if rc < 0 as ::core::ffi::c_int {
                        zend_string_release_ex(
                            *namelist.offset(i as isize) as *mut zend_string,
                            false,
                        );
                    } else {
                        ap_php_snprintf(
                            &raw mut fullpath as *mut ::core::ffi::c_char,
                            MAXPATHLEN as size_t,
                            b"%s%c%s\0" as *const u8 as *const ::core::ffi::c_char,
                            path,
                            DEFAULT_SLASH,
                            &raw mut (**namelist.offset(i as isize)).val
                                as *mut ::core::ffi::c_char,
                        );
                        if 0 as ::core::ffi::c_int
                            != stat(
                                &raw mut fullpath as *mut ::core::ffi::c_char,
                                &raw mut s,
                            )
                        {
                            php_error_docref(
                                ::core::ptr::null::<::core::ffi::c_char>(),
                                E_WARNING,
                                b"Cannot read <%s>\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                &raw mut fullpath as *mut ::core::ffi::c_char,
                            );
                            zend_string_release_ex(
                                *namelist.offset(i as isize) as *mut zend_string,
                                false,
                            );
                        } else if S_IFDIR as __mode_t == s.st_mode & S_IFMT as __mode_t {
                            zend_string_release_ex(
                                *namelist.offset(i as isize) as *mut zend_string,
                                false,
                            );
                        } else {
                            add_next_index_string(
                                return_value,
                                &raw mut fullpath as *mut ::core::ffi::c_char,
                            );
                            zend_string_release_ex(
                                *namelist.offset(i as isize) as *mut zend_string,
                                false,
                            );
                        }
                    }
                }
            }
            i = i.wrapping_add(1);
        }
        _efree(namelist as *mut ::core::ffi::c_void);
    }
    return files_cnt;
}
static mut zip_class_entry: *mut zend_class_entry = ::core::ptr::null::<
    zend_class_entry,
>() as *mut zend_class_entry;
static mut zip_object_handlers: zend_object_handlers = _zend_object_handlers {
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
static mut zip_prop_handlers: HashTable = _zend_array {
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
unsafe extern "C" fn php_zip_register_prop_handler(
    mut prop_handler: *mut HashTable,
    mut name: *mut ::core::ffi::c_char,
    mut read_int_func: zip_read_int_t,
    mut read_char_func: zip_read_const_char_t,
    mut rettype: ::core::ffi::c_int,
) {
    let mut hnd: zip_prop_handler = _zip_prop_handler {
        read_int_func: None,
        read_const_char_func: None,
        type_0: 0,
    };
    let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    hnd.read_const_char_func = read_char_func;
    hnd.read_int_func = read_int_func;
    hnd.type_0 = rettype;
    str = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(name, strlen(name), true) as *mut zend_string;
    zend_hash_add_mem(
        prop_handler,
        str as *mut zend_string,
        &raw mut hnd as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<zip_prop_handler>() as size_t,
    );
    zend_string_release_ex(str as *mut zend_string, true);
}
unsafe extern "C" fn php_zip_property_reader(
    mut obj: *mut ze_zip_object,
    mut hnd: *mut zip_prop_handler,
    mut rv: *mut zval,
) -> *mut zval {
    let mut retchar: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut retint: zend_long = 0 as zend_long;
    let mut len: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    if (*hnd).read_const_char_func.is_some() {
        retchar = (*hnd)
            .read_const_char_func
            .expect("non-null function pointer")(obj, &raw mut len);
    } else if (*hnd).read_int_func.is_some() {
        retint = (*hnd).read_int_func.expect("non-null function pointer")(obj);
    }
    match (*hnd).type_0 {
        IS_STRING => {
            if php_zend_type_core::ptr_is_present(retchar.is_null()) {
                let mut __z: *mut zval = rv;
                let mut __s: *mut zend_string = zend_string_init(
                    retchar as *mut ::core::ffi::c_char,
                    len as size_t,
                    false,
                ) as *mut zend_string;
                (*__z).value.str_0 = __s as *mut zend_string;
                (*__z).u1.type_info = IS_STRING_EX as uint32_t;
            } else {
                let mut __z_0: *mut zval = rv;
                let mut __s_0: *mut zend_string = zend_empty_string as *mut zend_string;
                (*__z_0).value.str_0 = __s_0 as *mut zend_string;
                (*__z_0).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
            }
        }
        IS_LONG => {
            let mut __z_1: *mut zval = rv;
            (*__z_1).value.lval = retint;
            (*__z_1).u1.type_info = IS_LONG as uint32_t;
        }
        _ => {
            (*rv).u1.type_info = IS_NULL as uint32_t;
        }
    }
    return rv;
}
unsafe extern "C" fn php_zip_get_property_ptr_ptr(
    mut object: *mut zend_object,
    mut name: *mut zend_string,
    mut type_0: ::core::ffi::c_int,
    mut cache_slot: *mut *mut ::core::ffi::c_void,
) -> *mut zval {
    let mut obj: *mut ze_zip_object = ::core::ptr::null_mut::<ze_zip_object>();
    let mut retval: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut hnd: *mut zip_prop_handler = ::core::ptr::null_mut::<zip_prop_handler>();
    obj = php_zip_fetch_object(object);
    if php_zend_type_core::ptr_is_present((*obj).prop_handler.is_null()) {
        hnd = zend_hash_find_ptr((*obj).prop_handler, name as *mut zend_string)
            as *mut zip_prop_handler;
    }
    if php_zend_type_core::ptr_is_absent(hnd.is_null()) {
        retval = zend_std_get_property_ptr_ptr(object, name, type_0, cache_slot)
            as *mut zval;
    } else if php_zend_type_core::ptr_is_present(cache_slot.is_null()) {
        let ref mut fresh22 = *cache_slot.offset(2 as ::core::ffi::c_int as isize);
        *fresh22 = NULL_0;
        let ref mut fresh23 = *cache_slot.offset(1 as ::core::ffi::c_int as isize);
        *fresh23 = *fresh22;
        let ref mut fresh24 = *cache_slot.offset(0 as ::core::ffi::c_int as isize);
        *fresh24 = *fresh23;
    }
    return retval;
}
unsafe extern "C" fn php_zip_write_property(
    mut object: *mut zend_object,
    mut name: *mut zend_string,
    mut value: *mut zval,
    mut cache_slot: *mut *mut ::core::ffi::c_void,
) -> *mut zval {
    let mut obj: *mut ze_zip_object = ::core::ptr::null_mut::<ze_zip_object>();
    let mut hnd: *mut zip_prop_handler = ::core::ptr::null_mut::<zip_prop_handler>();
    obj = php_zip_fetch_object(object);
    if php_zend_type_core::ptr_is_present((*obj).prop_handler.is_null()) {
        hnd = zend_hash_find_ptr((*obj).prop_handler, name as *mut zend_string)
            as *mut zip_prop_handler;
    }
    if php_zend_type_core::ptr_is_present(hnd.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Cannot write read-only property %s::$%s\0" as *const u8
                as *const ::core::ffi::c_char,
            &raw mut (*(*(*object).ce).name).val as *mut ::core::ffi::c_char,
            &raw mut (*name).val as *mut ::core::ffi::c_char,
        );
        return &raw mut executor_globals.error_zval;
    }
    return zend_std_write_property(object, name, value as *mut zval, cache_slot)
        as *mut zval;
}
unsafe extern "C" fn php_zip_read_property(
    mut object: *mut zend_object,
    mut name: *mut zend_string,
    mut type_0: ::core::ffi::c_int,
    mut cache_slot: *mut *mut ::core::ffi::c_void,
    mut rv: *mut zval,
) -> *mut zval {
    let mut obj: *mut ze_zip_object = ::core::ptr::null_mut::<ze_zip_object>();
    let mut retval: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut hnd: *mut zip_prop_handler = ::core::ptr::null_mut::<zip_prop_handler>();
    obj = php_zip_fetch_object(object);
    if php_zend_type_core::ptr_is_present((*obj).prop_handler.is_null()) {
        hnd = zend_hash_find_ptr((*obj).prop_handler, name as *mut zend_string)
            as *mut zip_prop_handler;
    }
    if php_zend_type_core::ptr_is_present(hnd.is_null()) {
        retval = php_zip_property_reader(obj, hnd, rv);
        if php_zend_type_core::ptr_is_absent(retval.is_null()) {
            retval = &raw mut executor_globals.uninitialized_zval;
        }
    } else {
        retval = zend_std_read_property(
            object,
            name,
            type_0,
            cache_slot,
            rv as *mut zval,
        ) as *mut zval;
    }
    return retval;
}
unsafe extern "C" fn php_zip_has_property(
    mut object: *mut zend_object,
    mut name: *mut zend_string,
    mut type_0: ::core::ffi::c_int,
    mut cache_slot: *mut *mut ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut obj: *mut ze_zip_object = ::core::ptr::null_mut::<ze_zip_object>();
    let mut hnd: *mut zip_prop_handler = ::core::ptr::null_mut::<zip_prop_handler>();
    let mut retval: bool = false_0 != 0;
    obj = php_zip_fetch_object(object);
    if php_zend_type_core::ptr_is_present((*obj).prop_handler.is_null()) {
        hnd = zend_hash_find_ptr((*obj).prop_handler, name as *mut zend_string)
            as *mut zip_prop_handler;
    }
    if php_zend_type_core::ptr_is_present(hnd.is_null()) {
        let mut tmp: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        let mut prop: *mut zval = ::core::ptr::null_mut::<zval>();
        if type_0 == 2 as ::core::ffi::c_int {
            retval = true_0 != 0;
        } else {
            prop = php_zip_property_reader(obj, hnd, &raw mut tmp);
            if php_zend_type_core::ptr_is_present(prop.is_null()) {
                if type_0 == 1 as ::core::ffi::c_int {
                    retval = zend_is_true(&raw mut tmp);
                } else if type_0 == 0 as ::core::ffi::c_int {
                    retval = zval_get_type(&raw mut tmp) as ::core::ffi::c_int
                        != IS_NULL;
                }
                zval_ptr_dtor(&raw mut tmp);
            }
        }
    } else {
        retval = zend_std_has_property(object, name, type_0, cache_slot) != 0;
    }
    return retval as ::core::ffi::c_int;
}
unsafe extern "C" fn php_zip_get_gc(
    mut object: *mut zend_object,
    mut gc_data: *mut *mut zval,
    mut gc_data_count: *mut ::core::ffi::c_int,
) -> *mut HashTable {
    *gc_data = ::core::ptr::null_mut::<zval>();
    *gc_data_count = 0 as ::core::ffi::c_int;
    return zend_std_get_properties(object);
}
unsafe extern "C" fn php_zip_get_properties(
    mut object: *mut zend_object,
) -> *mut HashTable {
    let mut obj: *mut ze_zip_object = ::core::ptr::null_mut::<ze_zip_object>();
    let mut props: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut hnd: *mut zip_prop_handler = ::core::ptr::null_mut::<zip_prop_handler>();
    let mut key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    obj = php_zip_fetch_object(object);
    props = zend_std_get_properties(object);
    if php_zend_type_core::ptr_is_absent((*obj).prop_handler.is_null()) {
        return ::core::ptr::null_mut::<HashTable>();
    }
    let mut __ht: *const HashTable = (*obj).prop_handler;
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
            key = (*_p).key as *mut zend_string;
            hnd = (*_z).value.ptr as *mut zip_prop_handler;
            let mut ret: *mut zval = ::core::ptr::null_mut::<zval>();
            let mut val: zval = _zval_struct {
                value: _zend_value { lval: 0 },
                u1: C2RustUnnamed_0 { type_info: 0 },
                u2: C2RustUnnamed { next: 0 },
            };
            ret = php_zip_property_reader(obj, hnd, &raw mut val);
            if php_zend_type_core::ptr_is_absent(ret.is_null()) {
                ret = &raw mut executor_globals.uninitialized_zval;
            }
            zend_hash_update(props, key as *mut zend_string, ret as *mut zval);
        }
        _p = _p.offset(1);
    }
    return props;
}
unsafe extern "C" fn php_zip_progress_callback_free(mut ptr: *mut ::core::ffi::c_void) {
    let mut archive: *mut php_zip_archive = ptr as *mut php_zip_archive;
    if !executor_globals.active {
        return;
    }
    if php_zend_type_core::ptr_is_present((*archive).progress_callback.function_handler.is_null()) {
        zend_fcc_dtor(&raw mut (*archive).progress_callback);
    }
}
unsafe extern "C" fn php_zip_cancel_callback_free(mut ptr: *mut ::core::ffi::c_void) {
    let mut archive: *mut php_zip_archive = ptr as *mut php_zip_archive;
    if !executor_globals.active {
        return;
    }
    if php_zend_type_core::ptr_is_present((*archive).cancel_callback.function_handler.is_null()) {
        zend_fcc_dtor(&raw mut (*archive).cancel_callback);
    }
}
unsafe extern "C" fn php_zip_archive_create(mut za: *mut zip) -> *mut php_zip_archive {
    let mut archive: *mut php_zip_archive = _ecalloc(
        1 as size_t,
        ::core::mem::size_of::<php_zip_archive>() as size_t,
    ) as *mut php_zip_archive;
    (*archive).za = za;
    (*archive).refcount = 1 as uint32_t;
    return archive;
}
#[no_mangle]
pub unsafe extern "C" fn php_zip_archive_addref(mut archive: *mut php_zip_archive) {
    (*archive).refcount = (*archive).refcount.wrapping_add(1);
}
#[no_mangle]
pub unsafe extern "C" fn php_zip_archive_release(mut archive: *mut php_zip_archive) {
    (*archive).refcount = (*archive).refcount.wrapping_sub(1);
    if php_zend_type_core::value_is_nonzero((*archive).refcount) {
        return;
    }
    if php_zend_type_core::ptr_is_present((*archive).za.is_null()) {
        (*archive).close = true_0 != 0;
        let mut err: ::core::ffi::c_int = zip_close((*archive).za as *mut zip_t);
        if err != 0 as ::core::ffi::c_int {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Cannot destroy the zip context: %s\0" as *const u8
                    as *const ::core::ffi::c_char,
                zip_strerror((*archive).za as *mut zip_t),
            );
            zip_discard((*archive).za as *mut zip_t);
        }
    }
    php_zip_progress_callback_free(archive as *mut ::core::ffi::c_void);
    php_zip_cancel_callback_free(archive as *mut ::core::ffi::c_void);
    if php_zend_type_core::ptr_is_present((*archive).buffers.is_null()) {
        let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        while i < (*archive).buffers_cnt {
            _efree(*(*archive).buffers.offset(i as isize) as *mut ::core::ffi::c_void);
            i += 1;
        }
        _efree((*archive).buffers as *mut ::core::ffi::c_void);
    }
    _efree(archive as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn php_zip_object_detach_archive(
    mut ze_obj: *mut ze_zip_object,
    mut released_za: *mut zip,
) {
    (*(*ze_obj).archive).za = ::core::ptr::null_mut::<zip>();
    (*(*ze_obj).archive).close = false_0 != 0;
    php_zip_archive_release((*ze_obj).archive);
    (*ze_obj).archive = ::core::ptr::null_mut::<php_zip_archive>();
}
unsafe extern "C" fn php_zip_object_free_storage(mut object: *mut zend_object) {
    let mut intern: *mut ze_zip_object = php_zip_fetch_object(object);
    if php_zend_type_core::ptr_is_present((*intern).archive.is_null()) {
        php_zip_archive_release((*intern).archive);
        (*intern).archive = ::core::ptr::null_mut::<php_zip_archive>();
    }
    zend_object_std_dtor(&raw mut (*intern).zo);
    if php_zend_type_core::ptr_is_present((*intern).filename.is_null()) {
        _efree((*intern).filename as *mut ::core::ffi::c_void);
    }
}
unsafe extern "C" fn php_zip_object_new(
    mut class_type: *mut zend_class_entry,
) -> *mut zend_object {
    let mut intern: *mut ze_zip_object = ::core::ptr::null_mut::<ze_zip_object>();
    intern = zend_object_alloc(
        ::core::mem::size_of::<ze_zip_object>() as size_t,
        class_type,
    ) as *mut ze_zip_object;
    (*intern).prop_handler = &raw mut zip_prop_handlers;
    zend_object_std_init(&raw mut (*intern).zo, class_type);
    object_properties_init(&raw mut (*intern).zo, class_type);
    (*intern).last_id = -(1 as ::core::ffi::c_int) as zip_int64_t;
    return &raw mut (*intern).zo;
}
unsafe extern "C" fn php_zip_free_dir(mut rsrc: *mut zend_resource) {
    let mut zip_int: *mut zip_rsrc = (*rsrc).ptr as *mut zip_rsrc;
    if php_zend_type_core::ptr_is_present(zip_int.is_null()) {
        if php_zend_type_core::ptr_is_present((*zip_int).za.is_null()) {
            if zip_close((*zip_int).za as *mut zip_t) != 0 as ::core::ffi::c_int {
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_WARNING,
                    b"Cannot destroy the zip context\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
            (*zip_int).za = ::core::ptr::null_mut::<zip>();
        }
        _efree((*rsrc).ptr);
        (*rsrc).ptr = NULL_0;
    }
}
unsafe extern "C" fn php_zip_free_entry(mut rsrc: *mut zend_resource) {
    let mut zr_rsrc: *mut zip_read_rsrc = (*rsrc).ptr as *mut zip_read_rsrc;
    if php_zend_type_core::ptr_is_present(zr_rsrc.is_null()) {
        if php_zend_type_core::ptr_is_present((*zr_rsrc).zf.is_null()) {
            zip_fclose((*zr_rsrc).zf as *mut zip_file_t);
            (*zr_rsrc).zf = ::core::ptr::null_mut::<zip_file>();
        }
        _efree(zr_rsrc as *mut ::core::ffi::c_void);
        (*rsrc).ptr = NULL_0;
    }
}
static mut zip_deps: [zend_module_dep; 2] = [
    _zend_module_dep {
        name: b"pcre\0" as *const u8 as *const ::core::ffi::c_char,
        rel: ::core::ptr::null::<::core::ffi::c_char>(),
        version: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: MODULE_DEP_REQUIRED as ::core::ffi::c_uchar,
    },
    _zend_module_dep {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        rel: ::core::ptr::null::<::core::ffi::c_char>(),
        version: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: 0 as ::core::ffi::c_uchar,
    },
];
#[no_mangle]
pub static mut zip_module_entry: zend_module_entry = unsafe {
    _zend_module_entry {
        size: ::core::mem::size_of::<zend_module_entry>() as ::core::ffi::c_ushort,
        zend_api: ZEND_MODULE_API_NO as ::core::ffi::c_uint,
        zend_debug: ZEND_DEBUG as ::core::ffi::c_uchar,
        zts: USING_ZTS as ::core::ffi::c_uchar,
        ini_entry: ::core::ptr::null::<_zend_ini_entry>(),
        deps: &raw const zip_deps as *const _zend_module_dep,
        name: b"zip\0" as *const u8 as *const ::core::ffi::c_char,
        functions: &raw const ext_functions as *const _zend_function_entry,
        module_startup_func: Some(
            zm_startup_zip
                as unsafe extern "C" fn(
                    ::core::ffi::c_int,
                    ::core::ffi::c_int,
                ) -> zend_result,
        ),
        module_shutdown_func: Some(
            zm_shutdown_zip
                as unsafe extern "C" fn(
                    ::core::ffi::c_int,
                    ::core::ffi::c_int,
                ) -> zend_result,
        ),
        request_startup_func: None,
        request_shutdown_func: None,
        info_func: Some(
            zm_info_zip as unsafe extern "C" fn(*mut zend_module_entry) -> (),
        ),
        version: PHP_ZIP_VERSION.as_ptr(),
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
pub unsafe extern "C" fn zif_zip_open(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut resolved_path: [::core::ffi::c_char; 4097] = [0; 4097];
    let mut rsrc_int: *mut zip_rsrc = ::core::ptr::null_mut::<zip_rsrc>();
    let mut err: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut filename: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"P\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut filename,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if php_zend_type_core::value_is_zero((*filename).len) {
        zend_argument_must_not_be_empty_error(1 as uint32_t);
        return;
    }
    if php_check_open_basedir(&raw mut (*filename).val as *mut ::core::ffi::c_char) != 0
    {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if expand_filepath(
            &raw mut (*filename).val as *mut ::core::ffi::c_char,
            &raw mut resolved_path as *mut ::core::ffi::c_char,
        )
        .is_null()
    {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"No such file or directory\0" as *const u8 as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    rsrc_int = (if false {
        if ::core::mem::size_of::<zip_rsrc>() as usize <= 8 as usize {
            _emalloc_8()
        } else if ::core::mem::size_of::<zip_rsrc>() as usize <= 16 as usize {
            _emalloc_16()
        } else if ::core::mem::size_of::<zip_rsrc>() as usize <= 24 as usize {
            _emalloc_24()
        } else if ::core::mem::size_of::<zip_rsrc>() as usize <= 32 as usize {
            _emalloc_32()
        } else if ::core::mem::size_of::<zip_rsrc>() as usize <= 40 as usize {
            _emalloc_40()
        } else if ::core::mem::size_of::<zip_rsrc>() as usize <= 48 as usize {
            _emalloc_48()
        } else if ::core::mem::size_of::<zip_rsrc>() as usize <= 56 as usize {
            _emalloc_56()
        } else if ::core::mem::size_of::<zip_rsrc>() as usize <= 64 as usize {
            _emalloc_64()
        } else if ::core::mem::size_of::<zip_rsrc>() as usize <= 80 as usize {
            _emalloc_80()
        } else if ::core::mem::size_of::<zip_rsrc>() as usize <= 96 as usize {
            _emalloc_96()
        } else if ::core::mem::size_of::<zip_rsrc>() as usize <= 112 as usize {
            _emalloc_112()
        } else if ::core::mem::size_of::<zip_rsrc>() as usize <= 128 as usize {
            _emalloc_128()
        } else if ::core::mem::size_of::<zip_rsrc>() as usize <= 160 as usize {
            _emalloc_160()
        } else if ::core::mem::size_of::<zip_rsrc>() as usize <= 192 as usize {
            _emalloc_192()
        } else if ::core::mem::size_of::<zip_rsrc>() as usize <= 224 as usize {
            _emalloc_224()
        } else if ::core::mem::size_of::<zip_rsrc>() as usize <= 256 as usize {
            _emalloc_256()
        } else if ::core::mem::size_of::<zip_rsrc>() as usize <= 320 as usize {
            _emalloc_320()
        } else if ::core::mem::size_of::<zip_rsrc>() as usize <= 384 as usize {
            _emalloc_384()
        } else if ::core::mem::size_of::<zip_rsrc>() as usize <= 448 as usize {
            _emalloc_448()
        } else if ::core::mem::size_of::<zip_rsrc>() as usize <= 512 as usize {
            _emalloc_512()
        } else if ::core::mem::size_of::<zip_rsrc>() as usize <= 640 as usize {
            _emalloc_640()
        } else if ::core::mem::size_of::<zip_rsrc>() as usize <= 768 as usize {
            _emalloc_768()
        } else if ::core::mem::size_of::<zip_rsrc>() as usize <= 896 as usize {
            _emalloc_896()
        } else if ::core::mem::size_of::<zip_rsrc>() as usize <= 1024 as usize {
            _emalloc_1024()
        } else if ::core::mem::size_of::<zip_rsrc>() as usize <= 1280 as usize {
            _emalloc_1280()
        } else if ::core::mem::size_of::<zip_rsrc>() as usize <= 1536 as usize {
            _emalloc_1536()
        } else if ::core::mem::size_of::<zip_rsrc>() as usize <= 1792 as usize {
            _emalloc_1792()
        } else if ::core::mem::size_of::<zip_rsrc>() as usize <= 2048 as usize {
            _emalloc_2048()
        } else if ::core::mem::size_of::<zip_rsrc>() as usize <= 2560 as usize {
            _emalloc_2560()
        } else if ::core::mem::size_of::<zip_rsrc>() as usize <= 3072 as usize {
            _emalloc_3072()
        } else if ::core::mem::size_of::<zip_rsrc>() as usize <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large(::core::mem::size_of::<zip_rsrc>() as size_t)
        } else {
            _emalloc_huge(::core::mem::size_of::<zip_rsrc>() as size_t)
        }
    } else {
        _emalloc(::core::mem::size_of::<zip_rsrc>() as size_t)
    }) as *mut zip_rsrc;
    (*rsrc_int).za = zip_open(
        &raw mut resolved_path as *mut ::core::ffi::c_char,
        0 as ::core::ffi::c_int,
        &raw mut err,
    ) as *mut zip;
    if php_zend_type_core::ptr_is_absent((*rsrc_int).za.is_null()) {
        _efree(rsrc_int as *mut ::core::ffi::c_void);
        let mut __z: *mut zval = return_value;
        (*__z).value.lval = err as zend_long;
        (*__z).u1.type_info = IS_LONG as uint32_t;
        return;
    }
    (*rsrc_int).index_current = 0 as zip_uint64_t;
    (*rsrc_int).num_files = zip_get_num_entries(
        (*rsrc_int).za as *mut zip_t,
        0 as zip_flags_t,
    );
    let mut __z_0: *mut zval = return_value;
    (*__z_0).value.res = zend_register_resource(
        rsrc_int as *mut ::core::ffi::c_void,
        le_zip_dir,
    );
    (*__z_0).u1.type_info = IS_RESOURCE_EX as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_zip_close(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut zip: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut z_rsrc: *mut zip_rsrc = ::core::ptr::null_mut::<zip_rsrc>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"r\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut zip,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    z_rsrc = zend_fetch_resource((*zip).value.res, le_zip_dir_name.as_ptr(), le_zip_dir)
        as *mut zip_rsrc;
    if php_zend_type_core::ptr_is_absent(z_rsrc.is_null()) {
        return;
    }
    zend_list_close((*zip).value.res);
}
#[no_mangle]
pub unsafe extern "C" fn zif_zip_read(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut zip_dp: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut zr_rsrc: *mut zip_read_rsrc = ::core::ptr::null_mut::<zip_read_rsrc>();
    let mut ret: ::core::ffi::c_int = 0;
    let mut rsrc_int: *mut zip_rsrc = ::core::ptr::null_mut::<zip_rsrc>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"r\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut zip_dp,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    rsrc_int = zend_fetch_resource(
        (*zip_dp).value.res,
        le_zip_dir_name.as_ptr(),
        le_zip_dir,
    ) as *mut zip_rsrc;
    if php_zend_type_core::ptr_is_absent(rsrc_int.is_null()) {
        return;
    }
    if php_zend_type_core::ptr_is_present(rsrc_int.is_null()) && php_zend_type_core::ptr_is_present((*rsrc_int).za.is_null()) {
        if (*rsrc_int).index_current >= (*rsrc_int).num_files as zip_uint64_t {
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        }
        zr_rsrc = (if false {
            if ::core::mem::size_of::<zip_read_rsrc>() as usize <= 8 as usize {
                _emalloc_8()
            } else if ::core::mem::size_of::<zip_read_rsrc>() as usize <= 16 as usize {
                _emalloc_16()
            } else if ::core::mem::size_of::<zip_read_rsrc>() as usize <= 24 as usize {
                _emalloc_24()
            } else if ::core::mem::size_of::<zip_read_rsrc>() as usize <= 32 as usize {
                _emalloc_32()
            } else if ::core::mem::size_of::<zip_read_rsrc>() as usize <= 40 as usize {
                _emalloc_40()
            } else if ::core::mem::size_of::<zip_read_rsrc>() as usize <= 48 as usize {
                _emalloc_48()
            } else if ::core::mem::size_of::<zip_read_rsrc>() as usize <= 56 as usize {
                _emalloc_56()
            } else if ::core::mem::size_of::<zip_read_rsrc>() as usize <= 64 as usize {
                _emalloc_64()
            } else if ::core::mem::size_of::<zip_read_rsrc>() as usize <= 80 as usize {
                _emalloc_80()
            } else if ::core::mem::size_of::<zip_read_rsrc>() as usize <= 96 as usize {
                _emalloc_96()
            } else if ::core::mem::size_of::<zip_read_rsrc>() as usize <= 112 as usize {
                _emalloc_112()
            } else if ::core::mem::size_of::<zip_read_rsrc>() as usize <= 128 as usize {
                _emalloc_128()
            } else if ::core::mem::size_of::<zip_read_rsrc>() as usize <= 160 as usize {
                _emalloc_160()
            } else if ::core::mem::size_of::<zip_read_rsrc>() as usize <= 192 as usize {
                _emalloc_192()
            } else if ::core::mem::size_of::<zip_read_rsrc>() as usize <= 224 as usize {
                _emalloc_224()
            } else if ::core::mem::size_of::<zip_read_rsrc>() as usize <= 256 as usize {
                _emalloc_256()
            } else if ::core::mem::size_of::<zip_read_rsrc>() as usize <= 320 as usize {
                _emalloc_320()
            } else if ::core::mem::size_of::<zip_read_rsrc>() as usize <= 384 as usize {
                _emalloc_384()
            } else if ::core::mem::size_of::<zip_read_rsrc>() as usize <= 448 as usize {
                _emalloc_448()
            } else if ::core::mem::size_of::<zip_read_rsrc>() as usize <= 512 as usize {
                _emalloc_512()
            } else if ::core::mem::size_of::<zip_read_rsrc>() as usize <= 640 as usize {
                _emalloc_640()
            } else if ::core::mem::size_of::<zip_read_rsrc>() as usize <= 768 as usize {
                _emalloc_768()
            } else if ::core::mem::size_of::<zip_read_rsrc>() as usize <= 896 as usize {
                _emalloc_896()
            } else if ::core::mem::size_of::<zip_read_rsrc>() as usize <= 1024 as usize {
                _emalloc_1024()
            } else if ::core::mem::size_of::<zip_read_rsrc>() as usize <= 1280 as usize {
                _emalloc_1280()
            } else if ::core::mem::size_of::<zip_read_rsrc>() as usize <= 1536 as usize {
                _emalloc_1536()
            } else if ::core::mem::size_of::<zip_read_rsrc>() as usize <= 1792 as usize {
                _emalloc_1792()
            } else if ::core::mem::size_of::<zip_read_rsrc>() as usize <= 2048 as usize {
                _emalloc_2048()
            } else if ::core::mem::size_of::<zip_read_rsrc>() as usize <= 2560 as usize {
                _emalloc_2560()
            } else if ::core::mem::size_of::<zip_read_rsrc>() as usize <= 3072 as usize {
                _emalloc_3072()
            } else if ::core::mem::size_of::<zip_read_rsrc>() as usize
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(::core::mem::size_of::<zip_read_rsrc>() as size_t)
            } else {
                _emalloc_huge(::core::mem::size_of::<zip_read_rsrc>() as size_t)
            }
        } else {
            _emalloc(::core::mem::size_of::<zip_read_rsrc>() as size_t)
        }) as *mut zip_read_rsrc;
        ret = zip_stat_index(
            (*rsrc_int).za as *mut zip_t,
            (*rsrc_int).index_current,
            0 as zip_flags_t,
            &raw mut (*zr_rsrc).sb,
        );
        if ret != 0 as ::core::ffi::c_int {
            _efree(zr_rsrc as *mut ::core::ffi::c_void);
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        }
        (*zr_rsrc).zip_rsrc_handle = (*(*zip_dp).value.res).handle;
        (*zr_rsrc).zf = zip_fopen_index(
            (*rsrc_int).za as *mut zip_t,
            (*rsrc_int).index_current,
            0 as zip_flags_t,
        ) as *mut zip_file;
        if php_zend_type_core::ptr_is_present((*zr_rsrc).zf.is_null()) {
            (*rsrc_int).index_current = (*rsrc_int).index_current.wrapping_add(1);
            let mut __z: *mut zval = return_value;
            (*__z).value.res = zend_register_resource(
                zr_rsrc as *mut ::core::ffi::c_void,
                le_zip_entry,
            );
            (*__z).u1.type_info = IS_RESOURCE_EX as uint32_t;
            return;
        } else {
            _efree(zr_rsrc as *mut ::core::ffi::c_void);
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        }
    } else {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zif_zip_entry_open(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut zip: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut zip_entry: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut mode: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut mode_len: size_t = 0 as size_t;
    let mut zr_rsrc: *mut zip_read_rsrc = ::core::ptr::null_mut::<zip_read_rsrc>();
    let mut z_rsrc: *mut zip_rsrc = ::core::ptr::null_mut::<zip_rsrc>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"rr|s\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut zip,
        &raw mut zip_entry,
        &raw mut mode,
        &raw mut mode_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    zr_rsrc = zend_fetch_resource(
        (*zip_entry).value.res,
        le_zip_entry_name.as_ptr(),
        le_zip_entry,
    ) as *mut zip_read_rsrc;
    if php_zend_type_core::ptr_is_absent(zr_rsrc.is_null()) {
        return;
    }
    z_rsrc = zend_fetch_resource((*zip).value.res, le_zip_dir_name.as_ptr(), le_zip_dir)
        as *mut zip_rsrc;
    if php_zend_type_core::ptr_is_absent(z_rsrc.is_null()) {
        return;
    }
    if php_zend_type_core::ptr_is_present((*zr_rsrc).zf.is_null()) {
        (*return_value).u1.type_info = IS_TRUE as uint32_t;
        return;
    } else {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zif_zip_entry_close(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut zip_entry: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut zr_rsrc: *mut zip_read_rsrc = ::core::ptr::null_mut::<zip_read_rsrc>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"r\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut zip_entry,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    zr_rsrc = zend_fetch_resource(
        (*zip_entry).value.res,
        le_zip_entry_name.as_ptr(),
        le_zip_entry,
    ) as *mut zip_read_rsrc;
    if php_zend_type_core::ptr_is_absent(zr_rsrc.is_null()) {
        return;
    }
    zend_list_close((*zip_entry).value.res);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_zip_entry_read(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut zip_entry: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut len: zend_long = 0 as zend_long;
    let mut zr_rsrc: *mut zip_read_rsrc = ::core::ptr::null_mut::<zip_read_rsrc>();
    let mut buffer: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"r|l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut zip_entry,
        &raw mut len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    zr_rsrc = zend_fetch_resource(
        (*zip_entry).value.res,
        le_zip_entry_name.as_ptr(),
        le_zip_entry,
    ) as *mut zip_read_rsrc;
    if php_zend_type_core::ptr_is_absent(zr_rsrc.is_null()) {
        return;
    }
    if php_zend_type_core::value_is_nonpositive(len) {
        len = 1024 as zend_long;
    }
    if php_zend_type_core::ptr_is_present((*zr_rsrc).zf.is_null()) {
        buffer = zend_string_safe_alloc(
            1 as size_t,
            len as size_t,
            0 as size_t,
            false,
        ) as *mut zend_string;
        let mut n: zip_int64_t = zip_fread(
            (*zr_rsrc).zf as *mut zip_file_t,
            &raw mut (*buffer).val as *mut ::core::ffi::c_char
                as *mut ::core::ffi::c_void,
            (*buffer).len as zip_uint64_t,
        );
        if php_zend_type_core::value_is_positive(n) {
            *(&raw mut (*buffer).val as *mut ::core::ffi::c_char).offset(n as isize) = '\0'
                as i32 as ::core::ffi::c_char;
            (*buffer).len = n as size_t;
            let mut __z: *mut zval = return_value;
            let mut __s: *mut zend_string = buffer;
            (*__z).value.str_0 = __s as *mut zend_string;
            (*__z).u1.type_info = IS_STRING_EX as uint32_t;
            return;
        } else {
            zend_string_efree(buffer as *mut zend_string);
            let mut __z_0: *mut zval = return_value;
            let mut __s_0: *mut zend_string = zend_empty_string as *mut zend_string;
            (*__z_0).value.str_0 = __s_0 as *mut zend_string;
            (*__z_0).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
            return;
        }
    } else {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    };
}
unsafe extern "C" fn php_zip_entry_get_info(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut opt: ::core::ffi::c_int,
) {
    let mut zip_entry: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut zr_rsrc: *mut zip_read_rsrc = ::core::ptr::null_mut::<zip_read_rsrc>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"r\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut zip_entry,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    zr_rsrc = zend_fetch_resource(
        (*zip_entry).value.res,
        le_zip_entry_name.as_ptr(),
        le_zip_entry,
    ) as *mut zip_read_rsrc;
    if php_zend_type_core::ptr_is_absent(zr_rsrc.is_null()) {
        return;
    }
    if php_zend_type_core::ptr_is_absent((*zr_rsrc).zf.is_null())
        || !zend_hash_index_exists(
            &raw mut executor_globals.regular_list,
            (*zr_rsrc).zip_rsrc_handle as zend_ulong,
        )
    {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    match opt {
        0 => {
            let mut _s: *const ::core::ffi::c_char = (*zr_rsrc).sb.name
                as *mut ::core::ffi::c_char;
            let mut __z: *mut zval = return_value;
            let mut __s: *mut zend_string = zend_string_init(
                _s,
                strlen(_s),
                false,
            ) as *mut zend_string;
            (*__z).value.str_0 = __s as *mut zend_string;
            (*__z).u1.type_info = IS_STRING_EX as uint32_t;
            return;
        }
        1 => {
            let mut __z_0: *mut zval = return_value;
            (*__z_0).value.lval = (*zr_rsrc).sb.comp_size as zend_long;
            (*__z_0).u1.type_info = IS_LONG as uint32_t;
            return;
        }
        2 => {
            let mut __z_1: *mut zval = return_value;
            (*__z_1).value.lval = (*zr_rsrc).sb.size as zend_long;
            (*__z_1).u1.type_info = IS_LONG as uint32_t;
            return;
        }
        3 => {
            match (*zr_rsrc).sb.comp_method as ::core::ffi::c_int {
                0 => {
                    let mut _s_0: *const ::core::ffi::c_char = b"stored\0" as *const u8
                        as *const ::core::ffi::c_char;
                    let mut __z_2: *mut zval = return_value;
                    let mut __s_0: *mut zend_string = zend_string_init(
                        _s_0,
                        strlen(_s_0),
                        false,
                    ) as *mut zend_string;
                    (*__z_2).value.str_0 = __s_0 as *mut zend_string;
                    (*__z_2).u1.type_info = IS_STRING_EX as uint32_t;
                    return;
                }
                1 => {
                    let mut _s_1: *const ::core::ffi::c_char = b"shrunk\0" as *const u8
                        as *const ::core::ffi::c_char;
                    let mut __z_3: *mut zval = return_value;
                    let mut __s_1: *mut zend_string = zend_string_init(
                        _s_1,
                        strlen(_s_1),
                        false,
                    ) as *mut zend_string;
                    (*__z_3).value.str_0 = __s_1 as *mut zend_string;
                    (*__z_3).u1.type_info = IS_STRING_EX as uint32_t;
                    return;
                }
                2 | 3 | 4 | 5 => {
                    let mut _s_2: *const ::core::ffi::c_char = b"reduced\0" as *const u8
                        as *const ::core::ffi::c_char;
                    let mut __z_4: *mut zval = return_value;
                    let mut __s_2: *mut zend_string = zend_string_init(
                        _s_2,
                        strlen(_s_2),
                        false,
                    ) as *mut zend_string;
                    (*__z_4).value.str_0 = __s_2 as *mut zend_string;
                    (*__z_4).u1.type_info = IS_STRING_EX as uint32_t;
                    return;
                }
                6 => {
                    let mut _s_3: *const ::core::ffi::c_char = b"imploded\0" as *const u8
                        as *const ::core::ffi::c_char;
                    let mut __z_5: *mut zval = return_value;
                    let mut __s_3: *mut zend_string = zend_string_init(
                        _s_3,
                        strlen(_s_3),
                        false,
                    ) as *mut zend_string;
                    (*__z_5).value.str_0 = __s_3 as *mut zend_string;
                    (*__z_5).u1.type_info = IS_STRING_EX as uint32_t;
                    return;
                }
                7 => {
                    let mut _s_4: *const ::core::ffi::c_char = b"tokenized\0"
                        as *const u8 as *const ::core::ffi::c_char;
                    let mut __z_6: *mut zval = return_value;
                    let mut __s_4: *mut zend_string = zend_string_init(
                        _s_4,
                        strlen(_s_4),
                        false,
                    ) as *mut zend_string;
                    (*__z_6).value.str_0 = __s_4 as *mut zend_string;
                    (*__z_6).u1.type_info = IS_STRING_EX as uint32_t;
                    return;
                }
                8 => {
                    let mut _s_5: *const ::core::ffi::c_char = b"deflated\0" as *const u8
                        as *const ::core::ffi::c_char;
                    let mut __z_7: *mut zval = return_value;
                    let mut __s_5: *mut zend_string = zend_string_init(
                        _s_5,
                        strlen(_s_5),
                        false,
                    ) as *mut zend_string;
                    (*__z_7).value.str_0 = __s_5 as *mut zend_string;
                    (*__z_7).u1.type_info = IS_STRING_EX as uint32_t;
                    return;
                }
                9 => {
                    let mut _s_6: *const ::core::ffi::c_char = b"deflatedX\0"
                        as *const u8 as *const ::core::ffi::c_char;
                    let mut __z_8: *mut zval = return_value;
                    let mut __s_6: *mut zend_string = zend_string_init(
                        _s_6,
                        strlen(_s_6),
                        false,
                    ) as *mut zend_string;
                    (*__z_8).value.str_0 = __s_6 as *mut zend_string;
                    (*__z_8).u1.type_info = IS_STRING_EX as uint32_t;
                    return;
                }
                10 => {
                    let mut _s_7: *const ::core::ffi::c_char = b"implodedX\0"
                        as *const u8 as *const ::core::ffi::c_char;
                    let mut __z_9: *mut zval = return_value;
                    let mut __s_7: *mut zend_string = zend_string_init(
                        _s_7,
                        strlen(_s_7),
                        false,
                    ) as *mut zend_string;
                    (*__z_9).value.str_0 = __s_7 as *mut zend_string;
                    (*__z_9).u1.type_info = IS_STRING_EX as uint32_t;
                    return;
                }
                _ => {
                    (*return_value).u1.type_info = IS_FALSE as uint32_t;
                    return;
                }
            }
        }
        _ => {}
    };
}
#[no_mangle]
pub unsafe extern "C" fn zif_zip_entry_name(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    php_zip_entry_get_info(execute_data, return_value, 0 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn zif_zip_entry_compressedsize(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    php_zip_entry_get_info(execute_data, return_value, 1 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn zif_zip_entry_filesize(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    php_zip_entry_get_info(execute_data, return_value, 2 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn zif_zip_entry_compressionmethod(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    php_zip_entry_get_info(execute_data, return_value, 3 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn zim_ZipArchive_open(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut zip = ::core::ptr::null_mut::<zip>();
    let mut err: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut flags: zend_long = 0 as zend_long;
    let mut resolved_path: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut filename: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut self_0: *mut zval = &raw mut (*execute_data).This;
    let mut ze_obj: *mut ze_zip_object = ::core::ptr::null_mut::<ze_zip_object>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"P|l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut filename,
        &raw mut flags,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    ze_obj = php_zip_fetch_object((*self_0).value.obj as *mut zend_object);
    if php_zend_type_core::value_is_zero((*filename).len) {
        zend_argument_must_not_be_empty_error(1 as uint32_t);
        return;
    }
    if php_check_open_basedir(&raw mut (*filename).val as *mut ::core::ffi::c_char) != 0
    {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    resolved_path = expand_filepath(
        &raw mut (*filename).val as *mut ::core::ffi::c_char,
        ::core::ptr::null_mut::<::core::ffi::c_char>(),
    );
    if php_zend_type_core::ptr_is_absent(resolved_path.is_null()) {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"No such file or directory\0" as *const u8 as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if php_zend_type_core::ptr_is_present((*ze_obj).archive.is_null()) {
        if php_zipobj_closing(ze_obj) {
            _efree(resolved_path as *mut ::core::ffi::c_void);
            return;
        }
        intern = (*(*ze_obj).archive).za;
        (*(*ze_obj).archive).close = true_0 != 0;
        err = zip_close(intern as *mut zip_t);
        (*(*ze_obj).archive).close = false_0 != 0;
        if err != 0 as ::core::ffi::c_int {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Empty string as source\0" as *const u8 as *const ::core::ffi::c_char,
            );
            _efree(resolved_path as *mut ::core::ffi::c_void);
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        }
        php_zip_object_detach_archive(ze_obj, intern);
    }
    if php_zend_type_core::ptr_is_present((*ze_obj).filename.is_null()) {
        _efree((*ze_obj).filename as *mut ::core::ffi::c_void);
        (*ze_obj).filename = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    if flags & (ZIP_TRUNCATE | ZIP_RDONLY) as zend_long == 0 as zend_long {
        let mut st: zend_stat_t = stat {
            st_dev: 0 as __dev_t,
            st_ino: 0,
            st_nlink: 0,
            st_mode: 0,
            st_uid: 0,
            st_gid: 0,
            __pad0: 0,
            st_rdev: 0,
            st_size: 0,
            st_blksize: 0,
            st_blocks: 0,
            st_atim: timespec { tv_sec: 0, tv_nsec: 0 },
            st_mtim: timespec { tv_sec: 0, tv_nsec: 0 },
            st_ctim: timespec { tv_sec: 0, tv_nsec: 0 },
            __glibc_reserved: [0; 3],
        };
        if stat(resolved_path, &raw mut st) == 0 as ::core::ffi::c_int
            && php_zend_type_core::value_is_zero(st.st_size)
        {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_DEPRECATED,
                b"Using empty file as ZipArchive is deprecated\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            flags |= ZIP_TRUNCATE as zend_long;
        }
    }
    intern = zip_open(resolved_path, flags as ::core::ffi::c_int, &raw mut err)
        as *mut zip;
    if php_zend_type_core::ptr_is_absent(intern.is_null()) || php_zend_type_core::value_is_nonzero(err) {
        _efree(resolved_path as *mut ::core::ffi::c_void);
        let mut __z: *mut zval = return_value;
        (*__z).value.lval = err as zend_long;
        (*__z).u1.type_info = IS_LONG as uint32_t;
        return;
    }
    (*ze_obj).filename = resolved_path;
    (*ze_obj).filename_len = strlen(resolved_path) as ::core::ffi::c_int;
    (*ze_obj).archive = php_zip_archive_create(intern);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ZipArchive_setPassword(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut zip = ::core::ptr::null_mut::<zip>();
    let mut self_0: *mut zval = &raw mut (*execute_data).This;
    let mut password: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut password_len: size_t = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"s\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut password,
        &raw mut password_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut obj: *mut ze_zip_object = php_zip_fetch_object(
        (*self_0).value.obj as *mut zend_object,
    );
    intern = php_zip_object_za(obj);
    if php_zend_type_core::ptr_is_absent(intern.is_null()) {
        zend_value_error(
            b"Invalid or uninitialized Zip object\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_zipobj_closing(
        php_zip_fetch_object((*self_0).value.obj as *mut zend_object),
    ) {
        return;
    }
    if password_len < 1 as size_t {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    let mut res: ::core::ffi::c_int = zip_set_default_password(
        intern as *mut zip_t,
        password as *const ::core::ffi::c_char,
    );
    if res == 0 as ::core::ffi::c_int {
        (*return_value).u1.type_info = IS_TRUE as uint32_t;
        return;
    } else {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_ZipArchive_close(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut zip = ::core::ptr::null_mut::<zip>();
    let mut self_0: *mut zval = &raw mut (*execute_data).This;
    let mut ze_obj: *mut ze_zip_object = ::core::ptr::null_mut::<ze_zip_object>();
    let mut err: ::core::ffi::c_int = 0;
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
    let mut obj: *mut ze_zip_object = php_zip_fetch_object(
        (*self_0).value.obj as *mut zend_object,
    );
    intern = php_zip_object_za(obj);
    if php_zend_type_core::ptr_is_absent(intern.is_null()) {
        zend_value_error(
            b"Invalid or uninitialized Zip object\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    ze_obj = php_zip_fetch_object((*self_0).value.obj as *mut zend_object);
    if php_zipobj_closing(ze_obj) {
        return;
    }
    (*(*ze_obj).archive).close = true_0 != 0;
    err = zip_close(intern as *mut zip_t);
    if php_zend_type_core::value_is_nonzero(err) {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            zip_strerror(intern as *mut zip_t),
        );
        let mut ziperr: *mut zip_error_t = ::core::ptr::null_mut::<zip_error_t>();
        ziperr = zip_get_error(intern as *mut zip_t);
        (*ze_obj).err_zip = zip_error_code_zip(ziperr);
        (*ze_obj).err_sys = zip_error_code_system(ziperr);
        zip_error_fini(ziperr);
        zip_discard(intern as *mut zip_t);
    } else {
        (*ze_obj).err_zip = 0 as ::core::ffi::c_int;
        (*ze_obj).err_sys = 0 as ::core::ffi::c_int;
    }
    php_clear_stat_cache(
        true,
        (*ze_obj).filename,
        (*ze_obj).filename_len as size_t,
    );
    _efree((*ze_obj).filename as *mut ::core::ffi::c_void);
    (*ze_obj).filename = ::core::ptr::null_mut::<::core::ffi::c_char>();
    (*ze_obj).filename_len = 0 as ::core::ffi::c_int;
    php_zip_object_detach_archive(ze_obj, intern);
    if php_zend_type_core::value_is_zero(err) {
        (*return_value).u1.type_info = IS_TRUE as uint32_t;
        return;
    } else {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_ZipArchive_count(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut zip = ::core::ptr::null_mut::<zip>();
    let mut self_0: *mut zval = &raw mut (*execute_data).This;
    let mut num: zip_int64_t = 0;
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
    let mut obj: *mut ze_zip_object = php_zip_fetch_object(
        (*self_0).value.obj as *mut zend_object,
    );
    intern = php_zip_object_za(obj);
    if php_zend_type_core::ptr_is_absent(intern.is_null()) {
        zend_value_error(
            b"Invalid or uninitialized Zip object\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    num = zip_get_num_entries(intern as *mut zip_t, 0 as zip_flags_t);
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = (if num < 9223372036854775807 as zip_int64_t {
        num
    } else {
        9223372036854775807 as zip_int64_t
    }) as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ZipArchive_clearError(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut self_0: *mut zval = &raw mut (*execute_data).This;
    let mut ze_obj: *mut ze_zip_object = ::core::ptr::null_mut::<ze_zip_object>();
    let mut za: *mut zip = ::core::ptr::null_mut::<zip>();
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
    ze_obj = php_zip_fetch_object((*self_0).value.obj as *mut zend_object);
    za = php_zip_object_za(ze_obj);
    if php_zend_type_core::ptr_is_present(za.is_null()) {
        zip_error_clear(za as *mut zip_t);
    } else {
        (*ze_obj).err_zip = 0 as ::core::ffi::c_int;
        (*ze_obj).err_sys = 0 as ::core::ffi::c_int;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_ZipArchive_getStatusString(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut self_0: *mut zval = &raw mut (*execute_data).This;
    let mut ze_obj: *mut ze_zip_object = ::core::ptr::null_mut::<ze_zip_object>();
    let mut za: *mut zip = ::core::ptr::null_mut::<zip>();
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
    ze_obj = php_zip_fetch_object((*self_0).value.obj as *mut zend_object);
    za = php_zip_object_za(ze_obj);
    if php_zend_type_core::ptr_is_present(za.is_null()) {
        let mut err: *mut zip_error_t = ::core::ptr::null_mut::<zip_error_t>();
        err = zip_get_error(za as *mut zip_t);
        let mut _s: *const ::core::ffi::c_char = zip_error_strerror(err);
        let mut __z: *mut zval = return_value;
        let mut __s: *mut zend_string = zend_string_init(
            _s,
            strlen(_s),
            false,
        ) as *mut zend_string;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = IS_STRING_EX as uint32_t;
        zip_error_fini(err);
    } else {
        let mut err_0: zip_error_t = zip_error {
            zip_err: 0,
            sys_err: 0,
            str_0: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        };
        zip_error_init(&raw mut err_0);
        zip_error_set(&raw mut err_0, (*ze_obj).err_zip, (*ze_obj).err_sys);
        let mut _s_0: *const ::core::ffi::c_char = zip_error_strerror(&raw mut err_0);
        let mut __z_0: *mut zval = return_value;
        let mut __s_0: *mut zend_string = zend_string_init(
            _s_0,
            strlen(_s_0),
            false,
        ) as *mut zend_string;
        (*__z_0).value.str_0 = __s_0 as *mut zend_string;
        (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
        zip_error_fini(&raw mut err_0);
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_ZipArchive_addEmptyDir(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut zip = ::core::ptr::null_mut::<zip>();
    let mut self_0: *mut zval = &raw mut (*execute_data).This;
    let mut dirname: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut dirname_len: size_t = 0;
    let mut s: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut flags: zend_long = 0 as zend_long;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"s|l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut dirname,
        &raw mut dirname_len,
        &raw mut flags,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut obj: *mut ze_zip_object = php_zip_fetch_object(
        (*self_0).value.obj as *mut zend_object,
    );
    intern = php_zip_object_za(obj);
    if php_zend_type_core::ptr_is_absent(intern.is_null()) {
        zend_value_error(
            b"Invalid or uninitialized Zip object\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_zipobj_closing(
        php_zip_fetch_object((*self_0).value.obj as *mut zend_object),
    ) {
        return;
    }
    if dirname_len < 1 as size_t {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if *dirname.offset(dirname_len.wrapping_sub(1 as size_t) as isize)
        as ::core::ffi::c_int != '/' as i32
    {
        s = _safe_emalloc(dirname_len, 1 as size_t, 2 as size_t)
            as *mut ::core::ffi::c_char;
        strcpy(s, dirname);
        *s.offset(dirname_len as isize) = '/' as i32 as ::core::ffi::c_char;
        *s.offset(dirname_len.wrapping_add(1 as size_t) as isize) = '\0' as i32
            as ::core::ffi::c_char;
    } else {
        s = dirname;
    }
    let ref mut fresh21 = (*php_zip_fetch_object(
        (*self_0).value.obj as *mut zend_object,
    ))
        .last_id;
    *fresh21 = zip_dir_add(
        intern as *mut zip_t,
        s as *const ::core::ffi::c_char,
        flags as zip_flags_t,
    );
    if *fresh21 == -(1 as ::core::ffi::c_int) as zip_int64_t {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
    } else {
        zip_error_clear(intern as *mut zip_t);
        (*return_value).u1.type_info = IS_TRUE as uint32_t;
    }
    if s != dirname {
        _efree(s as *mut ::core::ffi::c_void);
    }
}
unsafe extern "C" fn php_zip_add_from_pattern(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut type_0: ::core::ffi::c_int,
) {
    let mut self_0: *mut zval = &raw mut (*execute_data).This;
    let mut path: *mut ::core::ffi::c_char = b".\0" as *const u8
        as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    let mut path_len: size_t = 1 as size_t;
    let mut glob_flags: zend_long = 0 as zend_long;
    let mut options: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut opts: zip_options = zip_options {
        remove_all_path: 0,
        remove_path: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        remove_path_len: 0,
        add_path: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        add_path_len: 0,
        flags: ZIP_FL_OVERWRITE as zip_flags_t,
        comp_method: -(1 as zip_int32_t),
        comp_flags: 0,
        enc_method: -(1 as ::core::ffi::c_int) as zip_int16_t,
        enc_password: ::core::ptr::null_mut::<::core::ffi::c_char>(),
    };
    let mut found: ::core::ffi::c_int = 0;
    let mut pattern: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if type_0 == 1 as ::core::ffi::c_int {
        if zend_parse_parameters(
            (*execute_data).This.u2.num_args,
            b"P|lh\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut pattern,
            &raw mut glob_flags,
            &raw mut options,
        ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
        {
            return;
        }
    } else if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"P|sh\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut pattern,
        &raw mut path,
        &raw mut path_len,
        &raw mut options,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return
    }
    if php_zend_type_core::value_is_zero((*pattern).len) {
        zend_argument_must_not_be_empty_error(1 as uint32_t);
        return;
    }
    if php_zend_type_core::ptr_is_present(options.is_null()) && zend_hash_num_elements(options) > 0 as uint32_t
        && php_zip_parse_options(options, &raw mut opts) < 0 as ::core::ffi::c_int
    {
        return;
    }
    if php_zipobj_closing(
        php_zip_fetch_object((*self_0).value.obj as *mut zend_object),
    ) {
        return;
    }
    if type_0 == 1 as ::core::ffi::c_int {
        found = php_zip_glob(
            &raw mut (*pattern).val as *mut ::core::ffi::c_char,
            (*pattern).len as ::core::ffi::c_int,
            glob_flags,
            return_value,
        );
    } else {
        found = php_zip_pcre(
            pattern,
            path,
            path_len as ::core::ffi::c_int,
            return_value,
        );
    }
    if found > 0 as ::core::ffi::c_int {
        let mut i: ::core::ffi::c_int = 0;
        let mut zval_file: *mut zval = ::core::ptr::null_mut::<zval>();
        let mut ze_obj: *mut ze_zip_object = ::core::ptr::null_mut::<ze_zip_object>();
        let mut za: *mut zip = ::core::ptr::null_mut::<zip>();
        ze_obj = php_zip_fetch_object((*self_0).value.obj as *mut zend_object);
        za = php_zip_object_za(ze_obj);
        i = 0 as ::core::ffi::c_int;
        while i < found {
            let mut file_stripped: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                ::core::ffi::c_char,
            >();
            let mut entry_name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                ::core::ffi::c_char,
            >();
            let mut entry_name_len: size_t = 0;
            let mut file_stripped_len: size_t = 0;
            let mut entry_name_buf: [::core::ffi::c_char; 4096] = [0; 4096];
            let mut basename: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
            zval_file = zend_hash_index_find((*return_value).value.arr, i as zend_ulong)
                as *mut zval;
            if php_zend_type_core::ptr_is_present(zval_file.is_null()) {
                if php_zend_type_core::value_is_nonzero(opts.remove_all_path) {
                    basename = php_basename(
                        &raw mut (*(*zval_file).value.str_0).val
                            as *mut ::core::ffi::c_char,
                        (*(*zval_file).value.str_0).len,
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        0 as size_t,
                    );
                    file_stripped = &raw mut (*basename).val as *mut ::core::ffi::c_char;
                    file_stripped_len = (*basename).len;
                } else if php_zend_type_core::ptr_is_present(opts.remove_path.is_null())
                    && (*(*zval_file).value.str_0).len > opts.remove_path_len
                    && memcmp(
                        &raw mut (*(*zval_file).value.str_0).val
                            as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
                        opts.remove_path as *const ::core::ffi::c_void,
                        opts.remove_path_len,
                    ) == 0
                {
                    if *(&raw mut (*(*zval_file).value.str_0).val
                        as *mut ::core::ffi::c_char)
                        .offset(opts.remove_path_len as isize) as ::core::ffi::c_int
                        == '/' as i32
                    {
                        file_stripped = (&raw mut (*(*zval_file).value.str_0).val
                            as *mut ::core::ffi::c_char)
                            .offset(opts.remove_path_len as isize)
                            .offset(1 as ::core::ffi::c_int as isize);
                        file_stripped_len = (*(*zval_file).value.str_0)
                            .len
                            .wrapping_sub(opts.remove_path_len)
                            .wrapping_sub(1 as size_t);
                    } else {
                        file_stripped = (&raw mut (*(*zval_file).value.str_0).val
                            as *mut ::core::ffi::c_char)
                            .offset(opts.remove_path_len as isize);
                        file_stripped_len = (*(*zval_file).value.str_0)
                            .len
                            .wrapping_sub(opts.remove_path_len);
                    }
                } else {
                    file_stripped = &raw mut (*(*zval_file).value.str_0).val
                        as *mut ::core::ffi::c_char;
                    file_stripped_len = (*(*zval_file).value.str_0).len;
                }
                if php_zend_type_core::ptr_is_present(opts.add_path.is_null()) {
                    if opts.add_path_len.wrapping_add(file_stripped_len)
                        > MAXPATHLEN as size_t
                    {
                        if php_zend_type_core::ptr_is_present(basename.is_null()) {
                            zend_string_release_ex(
                                basename as *mut zend_string,
                                false,
                            );
                        }
                        php_error_docref(
                            ::core::ptr::null::<::core::ffi::c_char>(),
                            E_WARNING,
                            b"Entry name too long (max: %d, %zd given)\0" as *const u8
                                as *const ::core::ffi::c_char,
                            MAXPATHLEN - 1 as ::core::ffi::c_int,
                            opts.add_path_len.wrapping_add(file_stripped_len),
                        );
                        zend_array_destroy((*return_value).value.arr as *mut HashTable);
                        (*return_value).u1.type_info = IS_FALSE as uint32_t;
                        return;
                    }
                    ap_php_snprintf(
                        &raw mut entry_name_buf as *mut ::core::ffi::c_char,
                        MAXPATHLEN as size_t,
                        b"%s%s\0" as *const u8 as *const ::core::ffi::c_char,
                        opts.add_path,
                        file_stripped,
                    );
                } else {
                    ap_php_snprintf(
                        &raw mut entry_name_buf as *mut ::core::ffi::c_char,
                        MAXPATHLEN as size_t,
                        b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                        file_stripped,
                    );
                }
                entry_name = &raw mut entry_name_buf as *mut ::core::ffi::c_char;
                entry_name_len = strlen(entry_name);
                if php_zend_type_core::ptr_is_present(basename.is_null()) {
                    zend_string_release_ex(
                        basename as *mut zend_string,
                        false,
                    );
                    basename = ::core::ptr::null_mut::<zend_string>();
                }
                if php_zip_add_file(
                    ze_obj,
                    &raw mut (*(*zval_file).value.str_0).val as *mut ::core::ffi::c_char,
                    (*(*zval_file).value.str_0).len,
                    entry_name,
                    entry_name_len,
                    0 as zip_uint64_t,
                    0 as zip_uint64_t,
                    -(1 as ::core::ffi::c_int) as zend_long,
                    opts.flags,
                ) < 0 as ::core::ffi::c_int
                {
                    zend_array_destroy((*return_value).value.arr as *mut HashTable);
                    (*return_value).u1.type_info = IS_FALSE as uint32_t;
                    return;
                }
                if php_zend_type_core::value_is_nonnegative(opts.comp_method) {
                    if zip_set_file_compression(
                        za as *mut zip_t,
                        (*ze_obj).last_id as zip_uint64_t,
                        opts.comp_method,
                        opts.comp_flags,
                    ) != 0
                    {
                        zend_array_destroy((*return_value).value.arr as *mut HashTable);
                        (*return_value).u1.type_info = IS_FALSE as uint32_t;
                        return;
                    }
                }
                if php_zend_type_core::value_is_nonnegative(opts.enc_method as ::core::ffi::c_int) {
                    if (zip_file_set_encryption(
                        za as *mut zip_t,
                        (*ze_obj).last_id as zip_uint64_t,
                        0 as zip_uint16_t,
                        ::core::ptr::null::<::core::ffi::c_char>(),
                    ) < 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                        as ::core::ffi::c_long != 0
                    {
                        zend_array_destroy((*return_value).value.arr as *mut HashTable);
                        php_error_docref(
                            ::core::ptr::null::<::core::ffi::c_char>(),
                            E_WARNING,
                            b"password reset failed\0" as *const u8
                                as *const ::core::ffi::c_char,
                        );
                        (*return_value).u1.type_info = IS_FALSE as uint32_t;
                        return;
                    }
                    if zip_file_set_encryption(
                        za as *mut zip_t,
                        (*ze_obj).last_id as zip_uint64_t,
                        opts.enc_method as zip_uint16_t,
                        opts.enc_password,
                    ) != 0
                    {
                        zend_array_destroy((*return_value).value.arr as *mut HashTable);
                        (*return_value).u1.type_info = IS_FALSE as uint32_t;
                        return;
                    }
                }
            }
            i += 1;
        }
    } else if found == 0 as ::core::ffi::c_int {
        let mut __z: *mut zval = return_value;
        (*__z).value.arr = &raw const zend_empty_array as *mut zend_array
            as *mut zend_array;
        (*__z).u1.type_info = IS_ARRAY as uint32_t;
        return;
    } else {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_ZipArchive_addGlob(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    php_zip_add_from_pattern(execute_data, return_value, 1 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn zim_ZipArchive_addPattern(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    php_zip_add_from_pattern(execute_data, return_value, 2 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn zim_ZipArchive_addFile(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut self_0: *mut zval = &raw mut (*execute_data).This;
    let mut entry_name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut entry_name_len: size_t = 0 as size_t;
    let mut offset_start: zend_long = 0 as zend_long;
    let mut offset_len: zend_long = 0 as zend_long;
    let mut filename: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut flags: zend_long = ZIP_FL_OVERWRITE as zend_long;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"P|slll\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut filename,
        &raw mut entry_name,
        &raw mut entry_name_len,
        &raw mut offset_start,
        &raw mut offset_len,
        &raw mut flags,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if php_zend_type_core::value_is_zero((*filename).len) {
        zend_argument_must_not_be_empty_error(1 as uint32_t);
        return;
    }
    if php_zend_type_core::value_is_zero(entry_name_len) {
        entry_name = &raw mut (*filename).val as *mut ::core::ffi::c_char;
        entry_name_len = (*filename).len;
    }
    if php_zipobj_closing(
        php_zip_fetch_object((*self_0).value.obj as *mut zend_object),
    ) {
        return;
    }
    if php_zip_add_file(
        php_zip_fetch_object((*self_0).value.obj as *mut zend_object),
        &raw mut (*filename).val as *mut ::core::ffi::c_char,
        (*filename).len,
        entry_name,
        entry_name_len,
        offset_start as zip_uint64_t,
        offset_len as zip_uint64_t,
        -(1 as ::core::ffi::c_int) as zend_long,
        flags as zip_flags_t,
    ) < 0 as ::core::ffi::c_int
    {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    } else {
        (*return_value).u1.type_info = IS_TRUE as uint32_t;
        return;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_ZipArchive_replaceFile(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut self_0: *mut zval = &raw mut (*execute_data).This;
    let mut index: zend_long = 0;
    let mut offset_start: zend_long = 0 as zend_long;
    let mut offset_len: zend_long = 0 as zend_long;
    let mut filename: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut flags: zend_long = 0 as zend_long;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"Pl|lll\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut filename,
        &raw mut index,
        &raw mut offset_start,
        &raw mut offset_len,
        &raw mut flags,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if php_zend_type_core::value_is_zero((*filename).len) {
        zend_argument_must_not_be_empty_error(1 as uint32_t);
        return;
    }
    if php_zend_type_core::value_is_negative(index) {
        zend_argument_value_error(
            2 as uint32_t,
            b"must be greater than or equal to 0\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_zipobj_closing(
        php_zip_fetch_object((*self_0).value.obj as *mut zend_object),
    ) {
        return;
    }
    if php_zip_add_file(
        php_zip_fetch_object((*self_0).value.obj as *mut zend_object),
        &raw mut (*filename).val as *mut ::core::ffi::c_char,
        (*filename).len,
        ::core::ptr::null_mut::<::core::ffi::c_char>(),
        0 as size_t,
        offset_start as zip_uint64_t,
        offset_len as zip_uint64_t,
        index,
        flags as zip_flags_t,
    ) < 0 as ::core::ffi::c_int
    {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    } else {
        (*return_value).u1.type_info = IS_TRUE as uint32_t;
        return;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_ZipArchive_addFromString(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut zip = ::core::ptr::null_mut::<zip>();
    let mut self_0: *mut zval = &raw mut (*execute_data).This;
    let mut buffer: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut name_len: size_t = 0;
    let mut ze_obj: *mut ze_zip_object = ::core::ptr::null_mut::<ze_zip_object>();
    let mut archive: *mut php_zip_archive = ::core::ptr::null_mut::<php_zip_archive>();
    let mut zs: *mut zip_source = ::core::ptr::null_mut::<zip_source>();
    let mut pos: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut flags: zend_long = ZIP_FL_OVERWRITE as zend_long;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"sS|l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut name,
        &raw mut name_len,
        &raw mut buffer,
        &raw mut flags,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut obj: *mut ze_zip_object = php_zip_fetch_object(
        (*self_0).value.obj as *mut zend_object,
    );
    intern = php_zip_object_za(obj);
    if php_zend_type_core::ptr_is_absent(intern.is_null()) {
        zend_value_error(
            b"Invalid or uninitialized Zip object\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_zipobj_closing(
        php_zip_fetch_object((*self_0).value.obj as *mut zend_object),
    ) {
        return;
    }
    ze_obj = php_zip_fetch_object((*self_0).value.obj as *mut zend_object);
    archive = (*ze_obj).archive;
    if php_zend_type_core::value_is_nonzero((*archive).buffers_cnt) {
        (*archive).buffers = _safe_erealloc(
            (*archive).buffers as *mut ::core::ffi::c_void,
            ::core::mem::size_of::<*mut ::core::ffi::c_char>() as size_t,
            ((*archive).buffers_cnt + 1 as ::core::ffi::c_int) as size_t,
            0 as size_t,
        ) as *mut *mut ::core::ffi::c_char;
        let fresh19 = (*archive).buffers_cnt;
        (*archive).buffers_cnt = (*archive).buffers_cnt + 1;
        pos = fresh19;
    } else {
        (*archive).buffers = (if false {
            if ::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize <= 8 as usize
            {
                _emalloc_8()
            } else if ::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize
                <= 16 as usize
            {
                _emalloc_16()
            } else if ::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize
                <= 24 as usize
            {
                _emalloc_24()
            } else if ::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize
                <= 32 as usize
            {
                _emalloc_32()
            } else if ::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize
                <= 40 as usize
            {
                _emalloc_40()
            } else if ::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize
                <= 48 as usize
            {
                _emalloc_48()
            } else if ::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize
                <= 56 as usize
            {
                _emalloc_56()
            } else if ::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize
                <= 64 as usize
            {
                _emalloc_64()
            } else if ::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize
                <= 80 as usize
            {
                _emalloc_80()
            } else if ::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize
                <= 96 as usize
            {
                _emalloc_96()
            } else if ::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize
                <= 112 as usize
            {
                _emalloc_112()
            } else if ::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize
                <= 128 as usize
            {
                _emalloc_128()
            } else if ::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize
                <= 160 as usize
            {
                _emalloc_160()
            } else if ::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize
                <= 192 as usize
            {
                _emalloc_192()
            } else if ::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize
                <= 224 as usize
            {
                _emalloc_224()
            } else if ::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize
                <= 256 as usize
            {
                _emalloc_256()
            } else if ::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize
                <= 320 as usize
            {
                _emalloc_320()
            } else if ::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize
                <= 384 as usize
            {
                _emalloc_384()
            } else if ::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize
                <= 448 as usize
            {
                _emalloc_448()
            } else if ::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize
                <= 512 as usize
            {
                _emalloc_512()
            } else if ::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize
                <= 640 as usize
            {
                _emalloc_640()
            } else if ::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize
                <= 768 as usize
            {
                _emalloc_768()
            } else if ::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize
                <= 896 as usize
            {
                _emalloc_896()
            } else if ::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize
                <= 1024 as usize
            {
                _emalloc_1024()
            } else if ::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize
                <= 1280 as usize
            {
                _emalloc_1280()
            } else if ::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize
                <= 1536 as usize
            {
                _emalloc_1536()
            } else if ::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize
                <= 1792 as usize
            {
                _emalloc_1792()
            } else if ::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize
                <= 2048 as usize
            {
                _emalloc_2048()
            } else if ::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize
                <= 2560 as usize
            {
                _emalloc_2560()
            } else if ::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize
                <= 3072 as usize
            {
                _emalloc_3072()
            } else if ::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(
                    ::core::mem::size_of::<*mut ::core::ffi::c_char>() as size_t,
                )
            } else {
                _emalloc_huge(
                    ::core::mem::size_of::<*mut ::core::ffi::c_char>() as size_t,
                )
            }
        } else {
            _emalloc(::core::mem::size_of::<*mut ::core::ffi::c_char>() as size_t)
        }) as *mut *mut ::core::ffi::c_char;
        (*archive).buffers_cnt += 1;
        pos = 0 as ::core::ffi::c_int;
    }
    let ref mut fresh20 = *(*archive).buffers.offset(pos as isize);
    *fresh20 = _safe_emalloc((*buffer).len, 1 as size_t, 1 as size_t)
        as *mut ::core::ffi::c_char;
    memcpy(
        *(*archive).buffers.offset(pos as isize) as *mut ::core::ffi::c_void,
        &raw mut (*buffer).val as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
        (*buffer).len.wrapping_add(1 as size_t),
    );
    zs = zip_source_buffer(
        intern as *mut zip_t,
        *(*archive).buffers.offset(pos as isize) as *const ::core::ffi::c_void,
        (*buffer).len as zip_uint64_t,
        0 as ::core::ffi::c_int,
    ) as *mut zip_source;
    if php_zend_type_core::ptr_is_absent(zs.is_null()) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*ze_obj).last_id = zip_file_add(
        intern as *mut zip_t,
        name,
        zs as *mut zip_source_t,
        flags as zip_flags_t,
    );
    if (*ze_obj).last_id == -(1 as ::core::ffi::c_int) as zip_int64_t {
        zip_source_free(zs as *mut zip_source_t);
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    } else {
        zip_error_clear(intern as *mut zip_t);
        (*return_value).u1.type_info = IS_TRUE as uint32_t;
        return;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_ZipArchive_statName(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut zip = ::core::ptr::null_mut::<zip>();
    let mut self_0: *mut zval = &raw mut (*execute_data).This;
    let mut flags: zend_long = 0 as zend_long;
    let mut sb: zip_stat = zip_stat {
        valid: 0,
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        index: 0,
        size: 0,
        comp_size: 0,
        mtime: 0,
        crc: 0,
        comp_method: 0,
        encryption_method: 0,
        flags: 0,
    };
    let mut name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"P|l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut name,
        &raw mut flags,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut obj: *mut ze_zip_object = php_zip_fetch_object(
        (*self_0).value.obj as *mut zend_object,
    );
    intern = php_zip_object_za(obj);
    if php_zend_type_core::ptr_is_absent(intern.is_null()) {
        zend_value_error(
            b"Invalid or uninitialized Zip object\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::value_is_zero((*name).len) {
        zend_argument_must_not_be_empty_error(1 as uint32_t);
        return;
    }
    if zip_stat(
        intern as *mut zip_t,
        &raw mut (*name).val as *mut ::core::ffi::c_char,
        flags as zip_flags_t,
        &raw mut sb,
    ) != 0 as ::core::ffi::c_int
    {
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
    add_assoc_string(
        return_value,
        b"name\0" as *const u8 as *const ::core::ffi::c_char,
        sb.name as *mut ::core::ffi::c_char,
    );
    add_assoc_long(
        return_value,
        b"index\0" as *const u8 as *const ::core::ffi::c_char,
        sb.index as zend_long,
    );
    add_assoc_long(
        return_value,
        b"crc\0" as *const u8 as *const ::core::ffi::c_char,
        sb.crc as zend_long,
    );
    add_assoc_long(
        return_value,
        b"size\0" as *const u8 as *const ::core::ffi::c_char,
        sb.size as zend_long,
    );
    add_assoc_long(
        return_value,
        b"mtime\0" as *const u8 as *const ::core::ffi::c_char,
        sb.mtime as zend_long,
    );
    add_assoc_long(
        return_value,
        b"comp_size\0" as *const u8 as *const ::core::ffi::c_char,
        sb.comp_size as zend_long,
    );
    add_assoc_long(
        return_value,
        b"comp_method\0" as *const u8 as *const ::core::ffi::c_char,
        sb.comp_method as zend_long,
    );
    add_assoc_long(
        return_value,
        b"encryption_method\0" as *const u8 as *const ::core::ffi::c_char,
        sb.encryption_method as zend_long,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zim_ZipArchive_statIndex(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut zip = ::core::ptr::null_mut::<zip>();
    let mut self_0: *mut zval = &raw mut (*execute_data).This;
    let mut index: zend_long = 0;
    let mut flags: zend_long = 0 as zend_long;
    let mut sb: zip_stat = zip_stat {
        valid: 0,
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        index: 0,
        size: 0,
        comp_size: 0,
        mtime: 0,
        crc: 0,
        comp_method: 0,
        encryption_method: 0,
        flags: 0,
    };
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"l|l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut index,
        &raw mut flags,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut obj: *mut ze_zip_object = php_zip_fetch_object(
        (*self_0).value.obj as *mut zend_object,
    );
    intern = php_zip_object_za(obj);
    if php_zend_type_core::ptr_is_absent(intern.is_null()) {
        zend_value_error(
            b"Invalid or uninitialized Zip object\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if zip_stat_index(
        intern as *mut zip_t,
        index as zip_uint64_t,
        flags as zip_flags_t,
        &raw mut sb,
    ) != 0 as ::core::ffi::c_int
    {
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
    add_assoc_string(
        return_value,
        b"name\0" as *const u8 as *const ::core::ffi::c_char,
        sb.name as *mut ::core::ffi::c_char,
    );
    add_assoc_long(
        return_value,
        b"index\0" as *const u8 as *const ::core::ffi::c_char,
        sb.index as zend_long,
    );
    add_assoc_long(
        return_value,
        b"crc\0" as *const u8 as *const ::core::ffi::c_char,
        sb.crc as zend_long,
    );
    add_assoc_long(
        return_value,
        b"size\0" as *const u8 as *const ::core::ffi::c_char,
        sb.size as zend_long,
    );
    add_assoc_long(
        return_value,
        b"mtime\0" as *const u8 as *const ::core::ffi::c_char,
        sb.mtime as zend_long,
    );
    add_assoc_long(
        return_value,
        b"comp_size\0" as *const u8 as *const ::core::ffi::c_char,
        sb.comp_size as zend_long,
    );
    add_assoc_long(
        return_value,
        b"comp_method\0" as *const u8 as *const ::core::ffi::c_char,
        sb.comp_method as zend_long,
    );
    add_assoc_long(
        return_value,
        b"encryption_method\0" as *const u8 as *const ::core::ffi::c_char,
        sb.encryption_method as zend_long,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zim_ZipArchive_locateName(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut zip = ::core::ptr::null_mut::<zip>();
    let mut self_0: *mut zval = &raw mut (*execute_data).This;
    let mut flags: zend_long = 0 as zend_long;
    let mut idx: zend_long = -(1 as ::core::ffi::c_int) as zend_long;
    let mut name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"P|l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut name,
        &raw mut flags,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut obj: *mut ze_zip_object = php_zip_fetch_object(
        (*self_0).value.obj as *mut zend_object,
    );
    intern = php_zip_object_za(obj);
    if php_zend_type_core::ptr_is_absent(intern.is_null()) {
        zend_value_error(
            b"Invalid or uninitialized Zip object\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if (*name).len < 1 as size_t {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    idx = zip_name_locate(
        intern as *mut zip_t,
        &raw mut (*name).val as *mut ::core::ffi::c_char as *const ::core::ffi::c_char,
        flags as zip_flags_t,
    );
    if php_zend_type_core::value_is_nonnegative(idx) {
        let mut __z: *mut zval = return_value;
        (*__z).value.lval = idx;
        (*__z).u1.type_info = IS_LONG as uint32_t;
        return;
    } else {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_ZipArchive_getNameIndex(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut zip = ::core::ptr::null_mut::<zip>();
    let mut self_0: *mut zval = &raw mut (*execute_data).This;
    let mut name: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut flags: zend_long = 0 as zend_long;
    let mut index: zend_long = 0 as zend_long;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"l|l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut index,
        &raw mut flags,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut obj: *mut ze_zip_object = php_zip_fetch_object(
        (*self_0).value.obj as *mut zend_object,
    );
    intern = php_zip_object_za(obj);
    if php_zend_type_core::ptr_is_absent(intern.is_null()) {
        zend_value_error(
            b"Invalid or uninitialized Zip object\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    name = zip_get_name(
        intern as *mut zip_t,
        index as zip_uint64_t,
        flags as zip_flags_t,
    );
    if php_zend_type_core::ptr_is_present(name.is_null()) {
        let mut _s: *const ::core::ffi::c_char = name as *mut ::core::ffi::c_char;
        let mut __z: *mut zval = return_value;
        let mut __s: *mut zend_string = zend_string_init(
            _s,
            strlen(_s),
            false,
        ) as *mut zend_string;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    } else {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_ZipArchive_setArchiveComment(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut zip = ::core::ptr::null_mut::<zip>();
    let mut self_0: *mut zval = &raw mut (*execute_data).This;
    let mut comment_len: size_t = 0;
    let mut comment: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"s\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut comment,
        &raw mut comment_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut obj: *mut ze_zip_object = php_zip_fetch_object(
        (*self_0).value.obj as *mut zend_object,
    );
    intern = php_zip_object_za(obj);
    if php_zend_type_core::ptr_is_absent(intern.is_null()) {
        zend_value_error(
            b"Invalid or uninitialized Zip object\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_zipobj_closing(
        php_zip_fetch_object((*self_0).value.obj as *mut zend_object),
    ) {
        return;
    }
    if comment_len > 0xffff as size_t {
        zend_argument_value_error(
            1 as uint32_t,
            b"must be less than 65535 bytes\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if zip_set_archive_comment(
        intern as *mut zip_t,
        comment as *const ::core::ffi::c_char,
        comment_len as zip_uint16_t,
    ) != 0
    {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    } else {
        (*return_value).u1.type_info = IS_TRUE as uint32_t;
        return;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_ZipArchive_getArchiveComment(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut zip = ::core::ptr::null_mut::<zip>();
    let mut self_0: *mut zval = &raw mut (*execute_data).This;
    let mut flags: zend_long = 0 as zend_long;
    let mut comment: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut comment_len: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"|l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut flags,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut obj: *mut ze_zip_object = php_zip_fetch_object(
        (*self_0).value.obj as *mut zend_object,
    );
    intern = php_zip_object_za(obj);
    if php_zend_type_core::ptr_is_absent(intern.is_null()) {
        zend_value_error(
            b"Invalid or uninitialized Zip object\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    comment = zip_get_archive_comment(
        intern as *mut zip_t,
        &raw mut comment_len,
        flags as ::core::ffi::c_int as zip_flags_t,
    );
    if php_zend_type_core::ptr_is_absent(comment.is_null()) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    let mut __z: *mut zval = return_value;
    let mut __s: *mut zend_string = zend_string_init(
        comment as *mut ::core::ffi::c_char,
        comment_len as zend_long as size_t,
        false,
    ) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ZipArchive_setArchiveFlag(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut zip = ::core::ptr::null_mut::<zip>();
    let mut self_0: *mut zval = &raw mut (*execute_data).This;
    let mut flag: zend_long = 0;
    let mut value: zend_long = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"ll\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut flag,
        &raw mut value,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut obj: *mut ze_zip_object = php_zip_fetch_object(
        (*self_0).value.obj as *mut zend_object,
    );
    intern = php_zip_object_za(obj);
    if php_zend_type_core::ptr_is_absent(intern.is_null()) {
        zend_value_error(
            b"Invalid or uninitialized Zip object\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_zipobj_closing(
        php_zip_fetch_object((*self_0).value.obj as *mut zend_object),
    ) {
        return;
    }
    if zip_set_archive_flag(
        intern as *mut zip_t,
        flag as zip_flags_t,
        value as ::core::ffi::c_int,
    ) != 0
    {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    } else {
        (*return_value).u1.type_info = IS_TRUE as uint32_t;
        return;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_ZipArchive_getArchiveFlag(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut zip = ::core::ptr::null_mut::<zip>();
    let mut self_0: *mut zval = &raw mut (*execute_data).This;
    let mut flag: zend_long = 0;
    let mut flags: zend_long = 0 as zend_long;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"l|l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut flag,
        &raw mut flags,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut obj: *mut ze_zip_object = php_zip_fetch_object(
        (*self_0).value.obj as *mut zend_object,
    );
    intern = php_zip_object_za(obj);
    if php_zend_type_core::ptr_is_absent(intern.is_null()) {
        zend_value_error(
            b"Invalid or uninitialized Zip object\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = zip_get_archive_flag(
        intern as *mut zip_t,
        flag as zip_flags_t,
        flags as zip_flags_t,
    ) as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ZipArchive_setCommentName(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut zip = ::core::ptr::null_mut::<zip>();
    let mut self_0: *mut zval = &raw mut (*execute_data).This;
    let mut comment_len: size_t = 0;
    let mut name_len: size_t = 0;
    let mut comment: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut idx: zip_int64_t = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"ss\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut name,
        &raw mut name_len,
        &raw mut comment,
        &raw mut comment_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if php_zend_type_core::value_is_zero(name_len) {
        zend_argument_must_not_be_empty_error(1 as uint32_t);
        return;
    }
    let mut obj: *mut ze_zip_object = php_zip_fetch_object(
        (*self_0).value.obj as *mut zend_object,
    );
    intern = php_zip_object_za(obj);
    if php_zend_type_core::ptr_is_absent(intern.is_null()) {
        zend_value_error(
            b"Invalid or uninitialized Zip object\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_zipobj_closing(
        php_zip_fetch_object((*self_0).value.obj as *mut zend_object),
    ) {
        return;
    }
    if comment_len > 0xffff as size_t {
        zend_argument_value_error(
            2 as uint32_t,
            b"must be less than 65535 bytes\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    idx = zip_name_locate(intern as *mut zip_t, name, 0 as zip_flags_t);
    if php_zend_type_core::value_is_negative(idx) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*return_value).u1.type_info = (if php_zip_set_file_comment(
        intern,
        idx as zip_uint64_t,
        comment,
        comment_len,
    ) as ::core::ffi::c_int != 0
    {
        IS_TRUE
    } else {
        IS_FALSE
    }) as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ZipArchive_setCommentIndex(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut zip = ::core::ptr::null_mut::<zip>();
    let mut self_0: *mut zval = &raw mut (*execute_data).This;
    let mut index: zend_long = 0;
    let mut comment_len: size_t = 0;
    let mut comment: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut sb: zip_stat = zip_stat {
        valid: 0,
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        index: 0,
        size: 0,
        comp_size: 0,
        mtime: 0,
        crc: 0,
        comp_method: 0,
        encryption_method: 0,
        flags: 0,
    };
    let mut idx: zip_uint64_t = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"ls\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut index,
        &raw mut comment,
        &raw mut comment_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut obj: *mut ze_zip_object = php_zip_fetch_object(
        (*self_0).value.obj as *mut zend_object,
    );
    intern = php_zip_object_za(obj);
    if php_zend_type_core::ptr_is_absent(intern.is_null()) {
        zend_value_error(
            b"Invalid or uninitialized Zip object\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_zipobj_closing(
        php_zip_fetch_object((*self_0).value.obj as *mut zend_object),
    ) {
        return;
    }
    if comment_len > 0xffff as size_t {
        zend_argument_value_error(
            2 as uint32_t,
            b"must be less than 65535 bytes\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if zip_stat_index(
        intern as *mut zip_t,
        index as zip_uint64_t,
        0 as zip_flags_t,
        &raw mut sb,
    ) != 0 as ::core::ffi::c_int
    {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    idx = index as zip_uint64_t;
    (*return_value).u1.type_info = (if php_zip_set_file_comment(
        intern,
        idx,
        comment,
        comment_len,
    ) as ::core::ffi::c_int != 0
    {
        IS_TRUE
    } else {
        IS_FALSE
    }) as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ZipArchive_setExternalAttributesName(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut zip = ::core::ptr::null_mut::<zip>();
    let mut self_0: *mut zval = &raw mut (*execute_data).This;
    let mut name_len: size_t = 0;
    let mut name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut flags: zend_long = 0 as zend_long;
    let mut opsys: zend_long = 0;
    let mut attr: zend_long = 0;
    let mut idx: zip_int64_t = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"sll|l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut name,
        &raw mut name_len,
        &raw mut opsys,
        &raw mut attr,
        &raw mut flags,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut obj: *mut ze_zip_object = php_zip_fetch_object(
        (*self_0).value.obj as *mut zend_object,
    );
    intern = php_zip_object_za(obj);
    if php_zend_type_core::ptr_is_absent(intern.is_null()) {
        zend_value_error(
            b"Invalid or uninitialized Zip object\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_zipobj_closing(
        php_zip_fetch_object((*self_0).value.obj as *mut zend_object),
    ) {
        return;
    }
    if php_zend_type_core::value_is_zero(name_len) {
        zend_argument_must_not_be_empty_error(1 as uint32_t);
        return;
    }
    idx = zip_name_locate(intern as *mut zip_t, name, 0 as zip_flags_t);
    if php_zend_type_core::value_is_negative(idx) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if zip_file_set_external_attributes(
        intern as *mut zip_t,
        idx as zip_uint64_t,
        flags as zip_flags_t,
        (opsys & 0xff as zend_long) as zip_uint8_t,
        attr as zip_uint32_t,
    ) < 0 as ::core::ffi::c_int
    {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ZipArchive_setExternalAttributesIndex(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut zip = ::core::ptr::null_mut::<zip>();
    let mut self_0: *mut zval = &raw mut (*execute_data).This;
    let mut index: zend_long = 0;
    let mut flags: zend_long = 0 as zend_long;
    let mut opsys: zend_long = 0;
    let mut attr: zend_long = 0;
    let mut sb: zip_stat = zip_stat {
        valid: 0,
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        index: 0,
        size: 0,
        comp_size: 0,
        mtime: 0,
        crc: 0,
        comp_method: 0,
        encryption_method: 0,
        flags: 0,
    };
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"lll|l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut index,
        &raw mut opsys,
        &raw mut attr,
        &raw mut flags,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut obj: *mut ze_zip_object = php_zip_fetch_object(
        (*self_0).value.obj as *mut zend_object,
    );
    intern = php_zip_object_za(obj);
    if php_zend_type_core::ptr_is_absent(intern.is_null()) {
        zend_value_error(
            b"Invalid or uninitialized Zip object\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_zipobj_closing(
        php_zip_fetch_object((*self_0).value.obj as *mut zend_object),
    ) {
        return;
    }
    if zip_stat_index(
        intern as *mut zip_t,
        index as zip_uint64_t,
        0 as zip_flags_t,
        &raw mut sb,
    ) != 0 as ::core::ffi::c_int
    {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if zip_file_set_external_attributes(
        intern as *mut zip_t,
        index as zip_uint64_t,
        flags as zip_flags_t,
        (opsys & 0xff as zend_long) as zip_uint8_t,
        attr as zip_uint32_t,
    ) < 0 as ::core::ffi::c_int
    {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ZipArchive_getExternalAttributesName(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut zip = ::core::ptr::null_mut::<zip>();
    let mut self_0: *mut zval = &raw mut (*execute_data).This;
    let mut z_opsys: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut z_attr: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut name_len: size_t = 0;
    let mut name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut flags: zend_long = 0 as zend_long;
    let mut opsys: zip_uint8_t = 0;
    let mut attr: zip_uint32_t = 0;
    let mut idx: zip_int64_t = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"szz|l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut name,
        &raw mut name_len,
        &raw mut z_opsys,
        &raw mut z_attr,
        &raw mut flags,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut obj: *mut ze_zip_object = php_zip_fetch_object(
        (*self_0).value.obj as *mut zend_object,
    );
    intern = php_zip_object_za(obj);
    if php_zend_type_core::ptr_is_absent(intern.is_null()) {
        zend_value_error(
            b"Invalid or uninitialized Zip object\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::value_is_zero(name_len) {
        zend_argument_must_not_be_empty_error(1 as uint32_t);
        return;
    }
    idx = zip_name_locate(intern as *mut zip_t, name, 0 as zip_flags_t);
    if php_zend_type_core::value_is_negative(idx) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if zip_file_get_external_attributes(
        intern as *mut zip_t,
        idx as zip_uint64_t,
        flags as zip_flags_t,
        &raw mut opsys,
        &raw mut attr,
    ) < 0 as ::core::ffi::c_int
    {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    let mut current_block_50: u64;
    let mut _zv: *mut zval = z_opsys;
    if true
        || (zval_get_type(_zv) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
    {
        let mut ref_0: *mut zend_reference = (*_zv).value.ref_0;
        if php_zend_type_core::ptr_is_present((*ref_0).sources.ptr.is_null())
        {
            zend_try_assign_typed_ref_long(ref_0, opsys as zend_long);
            current_block_50 = 11626999923138678822;
        } else {
            _zv = &raw mut (*ref_0).val as *mut zval;
            current_block_50 = 10891380440665537214;
        }
    } else {
        current_block_50 = 10891380440665537214;
    }
    match current_block_50 {
        10891380440665537214 => {
            zval_ptr_safe_dtor(_zv as *mut zval);
            let mut __z: *mut zval = _zv;
            (*__z).value.lval = opsys as zend_long;
            (*__z).u1.type_info = IS_LONG as uint32_t;
        }
        _ => {}
    }
    let mut current_block_61: u64;
    let mut _zv_0: *mut zval = z_attr;
    if true
        || (zval_get_type(_zv_0) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
    {
        let mut ref_1: *mut zend_reference = (*_zv_0).value.ref_0;
        if php_zend_type_core::ptr_is_present((*ref_1).sources.ptr.is_null())
        {
            zend_try_assign_typed_ref_long(ref_1, attr as zend_long);
            current_block_61 = 2116367355679836638;
        } else {
            _zv_0 = &raw mut (*ref_1).val as *mut zval;
            current_block_61 = 13763002826403452995;
        }
    } else {
        current_block_61 = 13763002826403452995;
    }
    match current_block_61 {
        13763002826403452995 => {
            zval_ptr_safe_dtor(_zv_0 as *mut zval);
            let mut __z_0: *mut zval = _zv_0;
            (*__z_0).value.lval = attr as zend_long;
            (*__z_0).u1.type_info = IS_LONG as uint32_t;
        }
        _ => {}
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ZipArchive_getExternalAttributesIndex(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut zip = ::core::ptr::null_mut::<zip>();
    let mut self_0: *mut zval = &raw mut (*execute_data).This;
    let mut z_opsys: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut z_attr: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut index: zend_long = 0;
    let mut flags: zend_long = 0 as zend_long;
    let mut opsys: zip_uint8_t = 0;
    let mut attr: zip_uint32_t = 0;
    let mut sb: zip_stat = zip_stat {
        valid: 0,
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        index: 0,
        size: 0,
        comp_size: 0,
        mtime: 0,
        crc: 0,
        comp_method: 0,
        encryption_method: 0,
        flags: 0,
    };
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"lzz|l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut index,
        &raw mut z_opsys,
        &raw mut z_attr,
        &raw mut flags,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut obj: *mut ze_zip_object = php_zip_fetch_object(
        (*self_0).value.obj as *mut zend_object,
    );
    intern = php_zip_object_za(obj);
    if php_zend_type_core::ptr_is_absent(intern.is_null()) {
        zend_value_error(
            b"Invalid or uninitialized Zip object\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if zip_stat_index(
        intern as *mut zip_t,
        index as zip_uint64_t,
        0 as zip_flags_t,
        &raw mut sb,
    ) != 0 as ::core::ffi::c_int
    {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if zip_file_get_external_attributes(
        intern as *mut zip_t,
        index as zip_uint64_t,
        flags as zip_flags_t,
        &raw mut opsys,
        &raw mut attr,
    ) < 0 as ::core::ffi::c_int
    {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    let mut current_block_42: u64;
    let mut _zv: *mut zval = z_opsys;
    if true
        || (zval_get_type(_zv) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
    {
        let mut ref_0: *mut zend_reference = (*_zv).value.ref_0;
        if php_zend_type_core::ptr_is_present((*ref_0).sources.ptr.is_null())
        {
            zend_try_assign_typed_ref_long(ref_0, opsys as zend_long);
            current_block_42 = 9007357115414505193;
        } else {
            _zv = &raw mut (*ref_0).val as *mut zval;
            current_block_42 = 9520865839495247062;
        }
    } else {
        current_block_42 = 9520865839495247062;
    }
    match current_block_42 {
        9520865839495247062 => {
            zval_ptr_safe_dtor(_zv as *mut zval);
            let mut __z: *mut zval = _zv;
            (*__z).value.lval = opsys as zend_long;
            (*__z).u1.type_info = IS_LONG as uint32_t;
        }
        _ => {}
    }
    let mut current_block_53: u64;
    let mut _zv_0: *mut zval = z_attr;
    if true
        || (zval_get_type(_zv_0) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
    {
        let mut ref_1: *mut zend_reference = (*_zv_0).value.ref_0;
        if php_zend_type_core::ptr_is_present((*ref_1).sources.ptr.is_null())
        {
            zend_try_assign_typed_ref_long(ref_1, attr as zend_long);
            current_block_53 = 13826291924415791078;
        } else {
            _zv_0 = &raw mut (*ref_1).val as *mut zval;
            current_block_53 = 11763295167351361500;
        }
    } else {
        current_block_53 = 11763295167351361500;
    }
    match current_block_53 {
        11763295167351361500 => {
            zval_ptr_safe_dtor(_zv_0 as *mut zval);
            let mut __z_0: *mut zval = _zv_0;
            (*__z_0).value.lval = attr as zend_long;
            (*__z_0).u1.type_info = IS_LONG as uint32_t;
        }
        _ => {}
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ZipArchive_setEncryptionName(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut zip = ::core::ptr::null_mut::<zip>();
    let mut self_0: *mut zval = &raw mut (*execute_data).This;
    let mut method: zend_long = 0;
    let mut idx: zip_int64_t = 0;
    let mut name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut password: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut name_len: size_t = 0;
    let mut password_len: size_t = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"sl|s!\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut name,
        &raw mut name_len,
        &raw mut method,
        &raw mut password,
        &raw mut password_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut obj: *mut ze_zip_object = php_zip_fetch_object(
        (*self_0).value.obj as *mut zend_object,
    );
    intern = php_zip_object_za(obj);
    if php_zend_type_core::ptr_is_absent(intern.is_null()) {
        zend_value_error(
            b"Invalid or uninitialized Zip object\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_zipobj_closing(
        php_zip_fetch_object((*self_0).value.obj as *mut zend_object),
    ) {
        return;
    }
    if php_zend_type_core::value_is_zero(name_len) {
        zend_argument_must_not_be_empty_error(1 as uint32_t);
        return;
    }
    idx = zip_name_locate(intern as *mut zip_t, name, 0 as zip_flags_t);
    if php_zend_type_core::value_is_negative(idx) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if (zip_file_set_encryption(
        intern as *mut zip_t,
        idx as zip_uint64_t,
        0 as zip_uint16_t,
        ::core::ptr::null::<::core::ffi::c_char>(),
    ) < 0 as ::core::ffi::c_int)
    {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"password reset failed\0" as *const u8 as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if zip_file_set_encryption(
        intern as *mut zip_t,
        idx as zip_uint64_t,
        method as zip_uint16_t,
        password,
    ) != 0
    {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ZipArchive_setEncryptionIndex(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut zip = ::core::ptr::null_mut::<zip>();
    let mut self_0: *mut zval = &raw mut (*execute_data).This;
    let mut index: zend_long = 0;
    let mut method: zend_long = 0;
    let mut password: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut password_len: size_t = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"ll|s!\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut index,
        &raw mut method,
        &raw mut password,
        &raw mut password_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut obj: *mut ze_zip_object = php_zip_fetch_object(
        (*self_0).value.obj as *mut zend_object,
    );
    intern = php_zip_object_za(obj);
    if php_zend_type_core::ptr_is_absent(intern.is_null()) {
        zend_value_error(
            b"Invalid or uninitialized Zip object\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_zipobj_closing(
        php_zip_fetch_object((*self_0).value.obj as *mut zend_object),
    ) {
        return;
    }
    if (zip_file_set_encryption(
        intern as *mut zip_t,
        index as zip_uint64_t,
        0 as zip_uint16_t,
        ::core::ptr::null::<::core::ffi::c_char>(),
    ) < 0 as ::core::ffi::c_int)
    {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"password reset failed\0" as *const u8 as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if zip_file_set_encryption(
        intern as *mut zip_t,
        index as zip_uint64_t,
        method as zip_uint16_t,
        password,
    ) != 0
    {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ZipArchive_getCommentName(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut zip = ::core::ptr::null_mut::<zip>();
    let mut self_0: *mut zval = &raw mut (*execute_data).This;
    let mut name_len: size_t = 0;
    let mut idx: ::core::ffi::c_int = 0;
    let mut flags: zend_long = 0 as zend_long;
    let mut comment_len: zip_uint32_t = 0 as zip_uint32_t;
    let mut comment: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"s|l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut name,
        &raw mut name_len,
        &raw mut flags,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut obj: *mut ze_zip_object = php_zip_fetch_object(
        (*self_0).value.obj as *mut zend_object,
    );
    intern = php_zip_object_za(obj);
    if php_zend_type_core::ptr_is_absent(intern.is_null()) {
        zend_value_error(
            b"Invalid or uninitialized Zip object\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::value_is_zero(name_len) {
        zend_argument_must_not_be_empty_error(1 as uint32_t);
        return;
    }
    idx = zip_name_locate(intern as *mut zip_t, name, 0 as zip_flags_t)
        as ::core::ffi::c_int;
    if idx < 0 as ::core::ffi::c_int {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    comment = zip_file_get_comment(
        intern as *mut zip_t,
        idx as zip_uint64_t,
        &raw mut comment_len,
        flags as zip_flags_t,
    );
    let mut __z: *mut zval = return_value;
    let mut __s: *mut zend_string = zend_string_init(
        comment as *mut ::core::ffi::c_char,
        comment_len as size_t,
        false,
    ) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ZipArchive_getCommentIndex(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut zip = ::core::ptr::null_mut::<zip>();
    let mut self_0: *mut zval = &raw mut (*execute_data).This;
    let mut index: zend_long = 0;
    let mut flags: zend_long = 0 as zend_long;
    let mut comment: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut comment_len: zip_uint32_t = 0 as zip_uint32_t;
    let mut sb: zip_stat = zip_stat {
        valid: 0,
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        index: 0,
        size: 0,
        comp_size: 0,
        mtime: 0,
        crc: 0,
        comp_method: 0,
        encryption_method: 0,
        flags: 0,
    };
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"l|l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut index,
        &raw mut flags,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut obj: *mut ze_zip_object = php_zip_fetch_object(
        (*self_0).value.obj as *mut zend_object,
    );
    intern = php_zip_object_za(obj);
    if php_zend_type_core::ptr_is_absent(intern.is_null()) {
        zend_value_error(
            b"Invalid or uninitialized Zip object\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if zip_stat_index(
        intern as *mut zip_t,
        index as zip_uint64_t,
        0 as zip_flags_t,
        &raw mut sb,
    ) != 0 as ::core::ffi::c_int
    {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    comment = zip_file_get_comment(
        intern as *mut zip_t,
        index as zip_uint64_t,
        &raw mut comment_len,
        flags as zip_flags_t,
    );
    let mut __z: *mut zval = return_value;
    let mut __s: *mut zend_string = zend_string_init(
        comment as *mut ::core::ffi::c_char,
        comment_len as size_t,
        false,
    ) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ZipArchive_setCompressionName(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut zip = ::core::ptr::null_mut::<zip>();
    let mut this: *mut zval = &raw mut (*execute_data).This;
    let mut name_len: size_t = 0;
    let mut name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut idx: zip_int64_t = 0;
    let mut comp_method: zend_long = 0;
    let mut comp_flags: zend_long = 0 as zend_long;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"sl|l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut name,
        &raw mut name_len,
        &raw mut comp_method,
        &raw mut comp_flags,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut obj: *mut ze_zip_object = php_zip_fetch_object(
        (*this).value.obj as *mut zend_object,
    );
    intern = php_zip_object_za(obj);
    if php_zend_type_core::ptr_is_absent(intern.is_null()) {
        zend_value_error(
            b"Invalid or uninitialized Zip object\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_zipobj_closing(php_zip_fetch_object((*this).value.obj as *mut zend_object)) {
        return;
    }
    if php_zend_type_core::value_is_zero(name_len) {
        zend_argument_must_not_be_empty_error(1 as uint32_t);
        return;
    }
    idx = zip_name_locate(intern as *mut zip_t, name, 0 as zip_flags_t);
    if php_zend_type_core::value_is_negative(idx) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if zip_set_file_compression(
        intern as *mut zip_t,
        idx as zip_uint64_t,
        comp_method as zip_int32_t,
        comp_flags as zip_uint32_t,
    ) != 0 as ::core::ffi::c_int
    {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ZipArchive_setCompressionIndex(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut zip = ::core::ptr::null_mut::<zip>();
    let mut this: *mut zval = &raw mut (*execute_data).This;
    let mut index: zend_long = 0;
    let mut comp_method: zend_long = 0;
    let mut comp_flags: zend_long = 0 as zend_long;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"ll|l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut index,
        &raw mut comp_method,
        &raw mut comp_flags,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut obj: *mut ze_zip_object = php_zip_fetch_object(
        (*this).value.obj as *mut zend_object,
    );
    intern = php_zip_object_za(obj);
    if php_zend_type_core::ptr_is_absent(intern.is_null()) {
        zend_value_error(
            b"Invalid or uninitialized Zip object\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_zipobj_closing(php_zip_fetch_object((*this).value.obj as *mut zend_object)) {
        return;
    }
    if zip_set_file_compression(
        intern as *mut zip_t,
        index as zip_uint64_t,
        comp_method as zip_int32_t,
        comp_flags as zip_uint32_t,
    ) != 0 as ::core::ffi::c_int
    {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ZipArchive_setMtimeName(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut zip = ::core::ptr::null_mut::<zip>();
    let mut this: *mut zval = &raw mut (*execute_data).This;
    let mut name_len: size_t = 0;
    let mut name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut idx: zip_int64_t = 0;
    let mut mtime: zend_long = 0;
    let mut flags: zend_long = 0 as zend_long;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"sl|l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut name,
        &raw mut name_len,
        &raw mut mtime,
        &raw mut flags,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut obj: *mut ze_zip_object = php_zip_fetch_object(
        (*this).value.obj as *mut zend_object,
    );
    intern = php_zip_object_za(obj);
    if php_zend_type_core::ptr_is_absent(intern.is_null()) {
        zend_value_error(
            b"Invalid or uninitialized Zip object\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_zipobj_closing(php_zip_fetch_object((*this).value.obj as *mut zend_object)) {
        return;
    }
    if php_zend_type_core::value_is_zero(name_len) {
        zend_argument_must_not_be_empty_error(1 as uint32_t);
        return;
    }
    idx = zip_name_locate(intern as *mut zip_t, name, 0 as zip_flags_t);
    if php_zend_type_core::value_is_negative(idx) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if zip_file_set_mtime(
        intern as *mut zip_t,
        idx as zip_uint64_t,
        mtime as time_t,
        flags as zip_flags_t,
    ) != 0 as ::core::ffi::c_int
    {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ZipArchive_setMtimeIndex(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut zip = ::core::ptr::null_mut::<zip>();
    let mut this: *mut zval = &raw mut (*execute_data).This;
    let mut index: zend_long = 0;
    let mut mtime: zend_long = 0;
    let mut flags: zend_long = 0 as zend_long;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"ll|l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut index,
        &raw mut mtime,
        &raw mut flags,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut obj: *mut ze_zip_object = php_zip_fetch_object(
        (*this).value.obj as *mut zend_object,
    );
    intern = php_zip_object_za(obj);
    if php_zend_type_core::ptr_is_absent(intern.is_null()) {
        zend_value_error(
            b"Invalid or uninitialized Zip object\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_zipobj_closing(php_zip_fetch_object((*this).value.obj as *mut zend_object)) {
        return;
    }
    if zip_file_set_mtime(
        intern as *mut zip_t,
        index as zip_uint64_t,
        mtime as time_t,
        flags as zip_flags_t,
    ) != 0 as ::core::ffi::c_int
    {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ZipArchive_deleteIndex(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut zip = ::core::ptr::null_mut::<zip>();
    let mut self_0: *mut zval = &raw mut (*execute_data).This;
    let mut index: zend_long = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut index,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut obj: *mut ze_zip_object = php_zip_fetch_object(
        (*self_0).value.obj as *mut zend_object,
    );
    intern = php_zip_object_za(obj);
    if php_zend_type_core::ptr_is_absent(intern.is_null()) {
        zend_value_error(
            b"Invalid or uninitialized Zip object\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_zipobj_closing(
        php_zip_fetch_object((*self_0).value.obj as *mut zend_object),
    ) {
        return;
    }
    if php_zend_type_core::value_is_negative(index) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if zip_delete(intern as *mut zip_t, index as zip_uint64_t) < 0 as ::core::ffi::c_int
    {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ZipArchive_deleteName(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut zip = ::core::ptr::null_mut::<zip>();
    let mut self_0: *mut zval = &raw mut (*execute_data).This;
    let mut name_len: size_t = 0;
    let mut name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut sb: zip_stat = zip_stat {
        valid: 0,
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        index: 0,
        size: 0,
        comp_size: 0,
        mtime: 0,
        crc: 0,
        comp_method: 0,
        encryption_method: 0,
        flags: 0,
    };
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"s\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut name,
        &raw mut name_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut obj: *mut ze_zip_object = php_zip_fetch_object(
        (*self_0).value.obj as *mut zend_object,
    );
    intern = php_zip_object_za(obj);
    if php_zend_type_core::ptr_is_absent(intern.is_null()) {
        zend_value_error(
            b"Invalid or uninitialized Zip object\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_zipobj_closing(
        php_zip_fetch_object((*self_0).value.obj as *mut zend_object),
    ) {
        return;
    }
    if name_len < 1 as size_t {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if php_zend_type_core::value_is_zero(name_len) {
        zend_argument_must_not_be_empty_error(1 as uint32_t);
        return;
    }
    if zip_stat(intern as *mut zip_t, name, 0 as zip_flags_t, &raw mut sb)
        != 0 as ::core::ffi::c_int
    {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if zip_delete(intern as *mut zip_t, sb.index) != 0 {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ZipArchive_renameIndex(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut zip = ::core::ptr::null_mut::<zip>();
    let mut self_0: *mut zval = &raw mut (*execute_data).This;
    let mut new_name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut new_name_len: size_t = 0;
    let mut index: zend_long = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"ls\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut index,
        &raw mut new_name,
        &raw mut new_name_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if php_zend_type_core::value_is_negative(index) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    let mut obj: *mut ze_zip_object = php_zip_fetch_object(
        (*self_0).value.obj as *mut zend_object,
    );
    intern = php_zip_object_za(obj);
    if php_zend_type_core::ptr_is_absent(intern.is_null()) {
        zend_value_error(
            b"Invalid or uninitialized Zip object\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_zipobj_closing(
        php_zip_fetch_object((*self_0).value.obj as *mut zend_object),
    ) {
        return;
    }
    if php_zend_type_core::value_is_zero(new_name_len) {
        zend_argument_must_not_be_empty_error(2 as uint32_t);
        return;
    }
    if zip_file_rename(
        intern as *mut zip_t,
        index as zip_uint64_t,
        new_name as *const ::core::ffi::c_char,
        0 as zip_flags_t,
    ) != 0 as ::core::ffi::c_int
    {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ZipArchive_renameName(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut zip = ::core::ptr::null_mut::<zip>();
    let mut self_0: *mut zval = &raw mut (*execute_data).This;
    let mut sb: zip_stat = zip_stat {
        valid: 0,
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        index: 0,
        size: 0,
        comp_size: 0,
        mtime: 0,
        crc: 0,
        comp_method: 0,
        encryption_method: 0,
        flags: 0,
    };
    let mut name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut new_name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut name_len: size_t = 0;
    let mut new_name_len: size_t = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"ss\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut name,
        &raw mut name_len,
        &raw mut new_name,
        &raw mut new_name_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut obj: *mut ze_zip_object = php_zip_fetch_object(
        (*self_0).value.obj as *mut zend_object,
    );
    intern = php_zip_object_za(obj);
    if php_zend_type_core::ptr_is_absent(intern.is_null()) {
        zend_value_error(
            b"Invalid or uninitialized Zip object\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_zipobj_closing(
        php_zip_fetch_object((*self_0).value.obj as *mut zend_object),
    ) {
        return;
    }
    if php_zend_type_core::value_is_zero(new_name_len) {
        zend_argument_must_not_be_empty_error(2 as uint32_t);
        return;
    }
    if php_zend_type_core::value_is_zero(name_len) {
        zend_argument_must_not_be_empty_error(1 as uint32_t);
        return;
    }
    if zip_stat(intern as *mut zip_t, name, 0 as zip_flags_t, &raw mut sb)
        != 0 as ::core::ffi::c_int
    {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if zip_file_rename(
        intern as *mut zip_t,
        sb.index,
        new_name as *const ::core::ffi::c_char,
        0 as zip_flags_t,
    ) != 0
    {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ZipArchive_unchangeIndex(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut zip = ::core::ptr::null_mut::<zip>();
    let mut self_0: *mut zval = &raw mut (*execute_data).This;
    let mut index: zend_long = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut index,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut obj: *mut ze_zip_object = php_zip_fetch_object(
        (*self_0).value.obj as *mut zend_object,
    );
    intern = php_zip_object_za(obj);
    if php_zend_type_core::ptr_is_absent(intern.is_null()) {
        zend_value_error(
            b"Invalid or uninitialized Zip object\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_zipobj_closing(
        php_zip_fetch_object((*self_0).value.obj as *mut zend_object),
    ) {
        return;
    }
    if php_zend_type_core::value_is_negative(index) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if zip_unchange(intern as *mut zip_t, index as zip_uint64_t)
        != 0 as ::core::ffi::c_int
    {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    } else {
        (*return_value).u1.type_info = IS_TRUE as uint32_t;
        return;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_ZipArchive_unchangeName(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut zip = ::core::ptr::null_mut::<zip>();
    let mut self_0: *mut zval = &raw mut (*execute_data).This;
    let mut sb: zip_stat = zip_stat {
        valid: 0,
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        index: 0,
        size: 0,
        comp_size: 0,
        mtime: 0,
        crc: 0,
        comp_method: 0,
        encryption_method: 0,
        flags: 0,
    };
    let mut name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut name_len: size_t = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"s\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut name,
        &raw mut name_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut obj: *mut ze_zip_object = php_zip_fetch_object(
        (*self_0).value.obj as *mut zend_object,
    );
    intern = php_zip_object_za(obj);
    if php_zend_type_core::ptr_is_absent(intern.is_null()) {
        zend_value_error(
            b"Invalid or uninitialized Zip object\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_zipobj_closing(
        php_zip_fetch_object((*self_0).value.obj as *mut zend_object),
    ) {
        return;
    }
    if name_len < 1 as size_t {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if php_zend_type_core::value_is_zero(name_len) {
        zend_argument_must_not_be_empty_error(1 as uint32_t);
        return;
    }
    if zip_stat(intern as *mut zip_t, name, 0 as zip_flags_t, &raw mut sb)
        != 0 as ::core::ffi::c_int
    {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if zip_unchange(intern as *mut zip_t, sb.index) != 0 as ::core::ffi::c_int {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    } else {
        (*return_value).u1.type_info = IS_TRUE as uint32_t;
        return;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_ZipArchive_unchangeAll(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut zip = ::core::ptr::null_mut::<zip>();
    let mut self_0: *mut zval = &raw mut (*execute_data).This;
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
    let mut obj: *mut ze_zip_object = php_zip_fetch_object(
        (*self_0).value.obj as *mut zend_object,
    );
    intern = php_zip_object_za(obj);
    if php_zend_type_core::ptr_is_absent(intern.is_null()) {
        zend_value_error(
            b"Invalid or uninitialized Zip object\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_zipobj_closing(
        php_zip_fetch_object((*self_0).value.obj as *mut zend_object),
    ) {
        return;
    }
    if zip_unchange_all(intern as *mut zip_t) != 0 as ::core::ffi::c_int {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    } else {
        (*return_value).u1.type_info = IS_TRUE as uint32_t;
        return;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_ZipArchive_unchangeArchive(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut zip = ::core::ptr::null_mut::<zip>();
    let mut self_0: *mut zval = &raw mut (*execute_data).This;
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
    let mut obj: *mut ze_zip_object = php_zip_fetch_object(
        (*self_0).value.obj as *mut zend_object,
    );
    intern = php_zip_object_za(obj);
    if php_zend_type_core::ptr_is_absent(intern.is_null()) {
        zend_value_error(
            b"Invalid or uninitialized Zip object\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_zipobj_closing(
        php_zip_fetch_object((*self_0).value.obj as *mut zend_object),
    ) {
        return;
    }
    if zip_unchange_archive(intern as *mut zip_t) != 0 as ::core::ffi::c_int {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    } else {
        (*return_value).u1.type_info = IS_TRUE as uint32_t;
        return;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_ZipArchive_extractTo(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut zip = ::core::ptr::null_mut::<zip>();
    let mut self_0: *mut zval = &raw mut (*execute_data).This;
    let mut files_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut files_ht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut ssb: php_stream_statbuf = _php_stream_statbuf {
        sb: stat {
            st_dev: 0,
            st_ino: 0,
            st_nlink: 0,
            st_mode: 0,
            st_uid: 0,
            st_gid: 0,
            __pad0: 0,
            st_rdev: 0,
            st_size: 0,
            st_blksize: 0,
            st_blocks: 0,
            st_atim: timespec { tv_sec: 0, tv_nsec: 0 },
            st_mtim: timespec { tv_sec: 0, tv_nsec: 0 },
            st_ctim: timespec { tv_sec: 0, tv_nsec: 0 },
            __glibc_reserved: [0; 3],
        },
    };
    let mut pathto: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut pathto_len: size_t = 0;
    let mut ret: ::core::ffi::c_int = 0;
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
    let mut _dummy: bool = false;
    let mut _optional: bool = false;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_72: u64;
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
                current_block_72 = 13723035087248630346;
            } else {
                current_block_72 = 18317007320854588510;
            }
        } else {
            current_block_72 = 18317007320854588510;
        }
        match current_block_72 {
            13723035087248630346 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_path(
                    _arg,
                    &raw mut pathto,
                    &raw mut pathto_len,
                    false,
                    _i,
                )
                {
                    _expected_type = (if false {
                        Z_EXPECTED_PATH_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_PATH as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    _optional = true;
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args)
                        {
                            current_block_72 = 13723035087248630346;
                        } else {
                            current_block_72 = 10095721787123848864;
                        }
                    } else {
                        current_block_72 = 10095721787123848864;
                    }
                    match current_block_72 {
                        13723035087248630346 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_array_ht_or_str(
                                _arg,
                                &raw mut files_ht,
                                &raw mut files_str,
                                true,
                                _i,
                            )
                            {
                                _expected_type = (if true {
                                    Z_EXPECTED_ARRAY_OR_STRING_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_ARRAY_OR_STRING as ::core::ffi::c_int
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
    let mut obj: *mut ze_zip_object = php_zip_fetch_object(
        (*self_0).value.obj as *mut zend_object,
    );
    intern = php_zip_object_za(obj);
    if php_zend_type_core::ptr_is_absent(intern.is_null()) {
        zend_value_error(
            b"Invalid or uninitialized Zip object\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if pathto_len < 1 as size_t {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if _php_stream_stat_path(
        pathto,
        2 as ::core::ffi::c_int,
        &raw mut ssb,
        ::core::ptr::null_mut::<php_stream_context>(),
    ) < 0 as ::core::ffi::c_int
    {
        ret = _php_stream_mkdir(
            pathto,
            0o777 as ::core::ffi::c_int,
            1 as ::core::ffi::c_int,
            ::core::ptr::null_mut::<php_stream_context>(),
        );
        if php_zend_type_core::value_is_zero(ret) {
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        }
    }
    let mut nelems: uint32_t = 0;
    if php_zend_type_core::ptr_is_present(files_str.is_null()) {
        if php_zip_extract_file(
            intern,
            pathto,
            &raw mut (*files_str).val as *mut ::core::ffi::c_char,
            (*files_str).len,
            -(1 as ::core::ffi::c_int) as zip_int64_t,
        ) == 0
        {
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        }
    } else if php_zend_type_core::ptr_is_present(files_ht.is_null()) {
        nelems = zend_hash_num_elements(files_ht);
        if php_zend_type_core::value_is_zero(nelems) {
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        }
        let mut zval_file: *mut zval = ::core::ptr::null_mut::<zval>();
        let mut __ht: *const HashTable = files_ht;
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
                zval_file = _z;
                if (zval_get_type(zval_file) as ::core::ffi::c_int
                    == 10 as ::core::ffi::c_int) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
                {
                    zval_file = &raw mut (*(*zval_file).value.ref_0).val as *mut zval;
                }
                match zval_get_type(zval_file) as ::core::ffi::c_int {
                    IS_STRING => {
                        if php_zip_extract_file(
                            intern,
                            pathto,
                            &raw mut (*(*zval_file).value.str_0).val
                                as *mut ::core::ffi::c_char,
                            (*(*zval_file).value.str_0).len,
                            -(1 as ::core::ffi::c_int) as zip_int64_t,
                        ) == 0
                        {
                            (*return_value).u1.type_info = IS_FALSE as uint32_t;
                            return;
                        }
                    }
                    IS_LONG | _ => {}
                }
            }
            _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize) as *mut zval;
            _count = _count.wrapping_sub(1);
        }
    } else {
        let mut i: zip_int64_t = 0;
        let mut filecount: zip_int64_t = zip_get_num_entries(
            intern as *mut zip_t,
            0 as zip_flags_t,
        );
        if filecount == -(1 as ::core::ffi::c_int) as zip_int64_t {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Illegal archive\0" as *const u8 as *const ::core::ffi::c_char,
            );
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        }
        i = 0 as zip_int64_t;
        while i < filecount {
            let mut file: *const ::core::ffi::c_char = zip_get_name(
                intern as *mut zip_t,
                i as zip_uint64_t,
                ZIP_FL_UNCHANGED as zip_flags_t,
            );
            if php_zend_type_core::ptr_is_absent(file.is_null())
                || php_zip_extract_file(intern, pathto, file, strlen(file), i) == 0
            {
                (*return_value).u1.type_info = IS_FALSE as uint32_t;
                return;
            }
            i += 1;
        }
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
unsafe extern "C" fn php_zip_get_from(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut type_0: ::core::ffi::c_int,
) {
    let mut intern: *mut zip = ::core::ptr::null_mut::<zip>();
    let mut self_0: *mut zval = &raw mut (*execute_data).This;
    let mut sb: zip_stat = zip_stat {
        valid: 0,
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        index: 0,
        size: 0,
        comp_size: 0,
        mtime: 0,
        crc: 0,
        comp_method: 0,
        encryption_method: 0,
        flags: 0,
    };
    let mut zf: *mut zip_file = ::core::ptr::null_mut::<zip_file>();
    let mut index: zend_long = -(1 as ::core::ffi::c_int) as zend_long;
    let mut flags: zend_long = 0 as zend_long;
    let mut len: zend_long = 0 as zend_long;
    let mut filename: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut buffer: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if type_0 == 1 as ::core::ffi::c_int {
        if zend_parse_parameters(
            (*execute_data).This.u2.num_args,
            b"P|ll\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut filename,
            &raw mut len,
            &raw mut flags,
        ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
        {
            return;
        }
        let mut obj: *mut ze_zip_object = php_zip_fetch_object(
            (*self_0).value.obj as *mut zend_object,
        );
        intern = php_zip_object_za(obj);
        if php_zend_type_core::ptr_is_absent(intern.is_null()) {
            zend_value_error(
                b"Invalid or uninitialized Zip object\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return;
        }
        if php_zend_type_core::value_is_zero((*filename).len) {
            zend_argument_must_not_be_empty_error(1 as uint32_t);
            return;
        }
        if zip_stat(
            intern as *mut zip_t,
            &raw mut (*filename).val as *mut ::core::ffi::c_char,
            flags as zip_flags_t,
            &raw mut sb,
        ) != 0 as ::core::ffi::c_int
        {
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        }
    } else {
        if zend_parse_parameters(
            (*execute_data).This.u2.num_args,
            b"l|ll\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut index,
            &raw mut len,
            &raw mut flags,
        ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
        {
            return;
        }
        let mut obj_0: *mut ze_zip_object = php_zip_fetch_object(
            (*self_0).value.obj as *mut zend_object,
        );
        intern = php_zip_object_za(obj_0);
        if php_zend_type_core::ptr_is_absent(intern.is_null()) {
            zend_value_error(
                b"Invalid or uninitialized Zip object\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return;
        }
        if zip_stat_index(
            intern as *mut zip_t,
            index as zip_uint64_t,
            flags as zip_flags_t,
            &raw mut sb,
        ) != 0 as ::core::ffi::c_int
        {
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        }
    }
    if len < 1 as zend_long {
        len = sb.size as zend_long;
    }
    if php_zend_type_core::value_is_nonnegative(index) {
        zf = zip_fopen_index(
            intern as *mut zip_t,
            index as zip_uint64_t,
            flags as zip_flags_t,
        ) as *mut zip_file;
    } else {
        zf = zip_fopen(
            intern as *mut zip_t,
            &raw mut (*filename).val as *mut ::core::ffi::c_char,
            flags as zip_flags_t,
        ) as *mut zip_file;
    }
    if php_zend_type_core::ptr_is_absent(zf.is_null()) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    buffer = zend_string_safe_alloc(
        1 as size_t,
        len as size_t,
        0 as size_t,
        false,
    ) as *mut zend_string;
    let mut n: zip_int64_t = 0 as zip_int64_t;
    while (n as zip_uint64_t) < (*buffer).len as zip_uint64_t {
        let mut rd: zip_int64_t = zip_fread(
            zf as *mut zip_file_t,
            (&raw mut (*buffer).val as *mut ::core::ffi::c_char).offset(n as isize)
                as *mut ::core::ffi::c_void,
            ((*buffer).len as zip_uint64_t).wrapping_sub(n as zip_uint64_t),
        );
        if php_zend_type_core::value_is_negative(rd) {
            n = -(1 as ::core::ffi::c_int) as zip_int64_t;
            break;
        } else {
            if php_zend_type_core::value_is_zero(rd) {
                break;
            }
            n += rd;
        }
    }
    if php_zend_type_core::value_is_nonnegative(n) && n as zip_uint64_t == sb.size {
        let mut tmp: ::core::ffi::c_char = 0;
        if zip_fread(
            zf as *mut zip_file_t,
            &raw mut tmp as *mut ::core::ffi::c_void,
            1 as zip_uint64_t,
        ) < 0 as zip_int64_t
        {
            n = -(1 as ::core::ffi::c_int) as zip_int64_t;
        }
    }
    if php_zend_type_core::value_is_negative(n) {
        let mut message: *const ::core::ffi::c_char = ::core::ptr::null::<
            ::core::ffi::c_char,
        >();
        php_zip_file_error(zf, &raw mut message);
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Cannot read entry: %s\0" as *const u8 as *const ::core::ffi::c_char,
            message,
        );
        zip_fclose(zf as *mut zip_file_t);
        zend_string_efree(buffer as *mut zend_string);
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if php_zend_type_core::value_is_zero(n) {
        zip_fclose(zf as *mut zip_file_t);
        zend_string_efree(buffer as *mut zend_string);
        let mut __z: *mut zval = return_value;
        let mut __s: *mut zend_string = zend_empty_string as *mut zend_string;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
        return;
    }
    zip_fclose(zf as *mut zip_file_t);
    *(&raw mut (*buffer).val as *mut ::core::ffi::c_char).offset(n as isize) = '\0'
        as i32 as ::core::ffi::c_char;
    (*buffer).len = n as size_t;
    let mut __z_0: *mut zval = return_value;
    let mut __s_0: *mut zend_string = buffer;
    (*__z_0).value.str_0 = __s_0 as *mut zend_string;
    (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ZipArchive_getFromName(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    php_zip_get_from(execute_data, return_value, 1 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn zim_ZipArchive_getFromIndex(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    php_zip_get_from(execute_data, return_value, 0 as ::core::ffi::c_int);
}
unsafe extern "C" fn php_zip_get_stream(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut type_0: ::core::ffi::c_int,
    mut accept_flags: bool,
) {
    let mut intern: *mut zip = ::core::ptr::null_mut::<zip>();
    let mut self_0: *mut zval = &raw mut (*execute_data).This;
    let mut index: zend_long = 0;
    let mut flags: zend_long = 0 as zend_long;
    let mut sb: zip_stat = zip_stat {
        valid: 0,
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        index: 0,
        size: 0,
        comp_size: 0,
        mtime: 0,
        crc: 0,
        comp_method: 0,
        encryption_method: 0,
        flags: 0,
    };
    let mut mode: *mut ::core::ffi::c_char = b"rb\0" as *const u8
        as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    let mut filename: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut stream: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    if php_zend_type_core::value_is_nonzero(type_0) {
        if accept_flags {
            if zend_parse_parameters(
                (*execute_data).This.u2.num_args,
                b"P|l\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut filename,
                &raw mut flags,
            ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
            {
                return;
            }
        } else if zend_parse_parameters(
            (*execute_data).This.u2.num_args,
            b"P\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut filename,
        ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
        {
            return
        }
    } else if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"l|l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut index,
        &raw mut flags,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return
    }
    let mut obj: *mut ze_zip_object = php_zip_fetch_object(
        (*self_0).value.obj as *mut zend_object,
    );
    intern = php_zip_object_za(obj);
    if php_zend_type_core::ptr_is_absent(intern.is_null()) {
        zend_value_error(
            b"Invalid or uninitialized Zip object\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if (*(*php_zip_fetch_object((*self_0).value.obj as *mut zend_object)).archive).close
    {
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Already being closed\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::value_is_nonzero(type_0) {
        if php_zend_type_core::value_is_zero((*filename).len) {
            zend_argument_must_not_be_empty_error(1 as uint32_t);
            return;
        }
        if zip_stat(
            intern as *mut zip_t,
            &raw mut (*filename).val as *mut ::core::ffi::c_char,
            flags as zip_flags_t,
            &raw mut sb,
        ) != 0 as ::core::ffi::c_int
        {
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        }
    } else if zip_stat_index(
        intern as *mut zip_t,
        index as zip_uint64_t,
        flags as zip_flags_t,
        &raw mut sb,
    ) != 0 as ::core::ffi::c_int
    {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    stream = php_stream_zip_open(
        php_zip_fetch_object((*self_0).value.obj as *mut zend_object),
        &raw mut sb,
        mode,
        flags as zip_flags_t,
    );
    if php_zend_type_core::ptr_is_present(stream.is_null()) {
        let mut __z: *mut zval = return_value;
        (*__z).value.res = (*stream).res;
        (*__z).u1.type_info = IS_RESOURCE_EX as uint32_t;
        (*stream).set___exposed(1 as uint16_t as uint16_t);
    } else {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_ZipArchive_getStreamName(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    php_zip_get_stream(execute_data, return_value, 1 as ::core::ffi::c_int, true_0 != 0);
}
#[no_mangle]
pub unsafe extern "C" fn zim_ZipArchive_getStreamIndex(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    php_zip_get_stream(execute_data, return_value, 0 as ::core::ffi::c_int, true_0 != 0);
}
#[no_mangle]
pub unsafe extern "C" fn zim_ZipArchive_getStream(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    php_zip_get_stream(
        execute_data,
        return_value,
        1 as ::core::ffi::c_int,
        false_0 != 0,
    );
}
unsafe extern "C" fn php_zip_progress_callback(
    mut arch: *mut zip_t,
    mut state: ::core::ffi::c_double,
    mut ptr: *mut ::core::ffi::c_void,
) {
    let mut cb_args: [zval; 1] = [_zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    }; 1];
    let mut archive: *mut php_zip_archive = ptr as *mut php_zip_archive;
    let mut __z: *mut zval = (&raw mut cb_args as *mut zval)
        .offset(0 as ::core::ffi::c_int as isize) as *mut zval;
    (*__z).value.dval = state;
    (*__z).u1.type_info = IS_DOUBLE as uint32_t;
    zend_call_known_fcc(
        &raw mut (*archive).progress_callback,
        ::core::ptr::null_mut::<zval>(),
        1 as uint32_t,
        &raw mut cb_args as *mut zval,
        ::core::ptr::null_mut::<HashTable>(),
    );
}
#[no_mangle]
pub unsafe extern "C" fn zim_ZipArchive_registerProgressCallback(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut zip = ::core::ptr::null_mut::<zip>();
    let mut rate: ::core::ffi::c_double = 0.;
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
    let mut fcc: zend_fcall_info_cache = _zend_fcall_info_cache {
        function_handler: ::core::ptr::null_mut::<zend_function>(),
        calling_scope: ::core::ptr::null_mut::<zend_class_entry>(),
        called_scope: ::core::ptr::null_mut::<zend_class_entry>(),
        object: ::core::ptr::null_mut::<zend_object>(),
        closure: ::core::ptr::null_mut::<zend_object>(),
    };
    let mut archive: *mut php_zip_archive = ::core::ptr::null_mut::<php_zip_archive>();
    let mut obj: *mut ze_zip_object = ::core::ptr::null_mut::<ze_zip_object>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"dF\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut rate,
        &raw mut dummy_fci,
        &raw mut fcc,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    obj = php_zip_fetch_object((*execute_data).This.value.obj as *mut zend_object);
    intern = php_zip_object_za(obj);
    if php_zend_type_core::ptr_is_absent(intern.is_null()) {
        zend_value_error(
            b"Invalid or uninitialized Zip object\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        zend_release_fcall_info_cache(&raw mut fcc);
        return;
    }
    if php_zipobj_closing(obj) {
        zend_release_fcall_info_cache(&raw mut fcc);
        return;
    }
    archive = (*obj).archive;
    if zip_register_progress_callback_with_state(
        intern as *mut zip_t,
        rate,
        Some(
            php_zip_progress_callback
                as unsafe extern "C" fn(
                    *mut zip_t,
                    ::core::ffi::c_double,
                    *mut ::core::ffi::c_void,
                ) -> (),
        ),
        Some(
            php_zip_progress_callback_free
                as unsafe extern "C" fn(*mut ::core::ffi::c_void) -> (),
        ),
        archive as *mut ::core::ffi::c_void,
    ) != 0
    {
        zend_release_fcall_info_cache(&raw mut fcc);
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    zend_fcc_dup(&raw mut (*archive).progress_callback, &raw mut fcc);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
unsafe extern "C" fn php_zip_cancel_callback(
    mut arch: *mut zip_t,
    mut ptr: *mut ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut cb_retval: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut archive: *mut php_zip_archive = ptr as *mut php_zip_archive;
    zend_call_known_fcc(
        &raw mut (*archive).cancel_callback,
        &raw mut cb_retval,
        0 as uint32_t,
        ::core::ptr::null_mut::<zval>(),
        ::core::ptr::null_mut::<HashTable>(),
    );
    if zval_get_type(&raw mut cb_retval) as ::core::ffi::c_int == IS_UNDEF {
        return -(1 as ::core::ffi::c_int);
    }
    let mut failed: bool = false;
    let mut retval: zend_long = zval_try_get_long(&raw mut cb_retval, &raw mut failed);
    if failed {
        zend_type_error(
            b"Return value of callback provided to ZipArchive::registerCancelCallback() must be of type int, %s returned\0"
                as *const u8 as *const ::core::ffi::c_char,
            zend_zval_value_name(&raw mut cb_retval),
        );
        zval_ptr_dtor(&raw mut cb_retval);
        return -(1 as ::core::ffi::c_int);
    }
    zval_ptr_dtor(&raw mut cb_retval);
    return retval as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ZipArchive_registerCancelCallback(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut intern: *mut zip = ::core::ptr::null_mut::<zip>();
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
    let mut fcc: zend_fcall_info_cache = _zend_fcall_info_cache {
        function_handler: ::core::ptr::null_mut::<zend_function>(),
        calling_scope: ::core::ptr::null_mut::<zend_class_entry>(),
        called_scope: ::core::ptr::null_mut::<zend_class_entry>(),
        object: ::core::ptr::null_mut::<zend_object>(),
        closure: ::core::ptr::null_mut::<zend_object>(),
    };
    let mut archive: *mut php_zip_archive = ::core::ptr::null_mut::<php_zip_archive>();
    let mut obj: *mut ze_zip_object = ::core::ptr::null_mut::<ze_zip_object>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"F\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut dummy_fci,
        &raw mut fcc,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    obj = php_zip_fetch_object((*execute_data).This.value.obj as *mut zend_object);
    intern = php_zip_object_za(obj);
    if php_zend_type_core::ptr_is_absent(intern.is_null()) {
        zend_value_error(
            b"Invalid or uninitialized Zip object\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        zend_release_fcall_info_cache(&raw mut fcc);
        return;
    }
    if php_zipobj_closing(obj) {
        zend_release_fcall_info_cache(&raw mut fcc);
        return;
    }
    archive = (*obj).archive;
    if zip_register_cancel_callback_with_state(
        intern as *mut zip_t,
        Some(
            php_zip_cancel_callback
                as unsafe extern "C" fn(
                    *mut zip_t,
                    *mut ::core::ffi::c_void,
                ) -> ::core::ffi::c_int,
        ),
        Some(
            php_zip_cancel_callback_free
                as unsafe extern "C" fn(*mut ::core::ffi::c_void) -> (),
        ),
        archive as *mut ::core::ffi::c_void,
    ) != 0
    {
        zend_release_fcall_info_cache(&raw mut fcc);
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    zend_fcc_dup(&raw mut (*archive).cancel_callback, &raw mut fcc);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ZipArchive_isCompressionMethodSupported(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut method: zend_long = 0;
    let mut enc: bool = true;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"l|b\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut method,
        &raw mut enc,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    (*return_value).u1.type_info = (if zip_compression_method_supported(
        method as zip_int32_t,
        enc as ::core::ffi::c_int,
    ) != 0
    {
        IS_TRUE
    } else {
        IS_FALSE
    }) as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_ZipArchive_isEncryptionMethodSupported(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut method: zend_long = 0;
    let mut enc: bool = true;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"l|b\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut method,
        &raw mut enc,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    (*return_value).u1.type_info = (if zip_encryption_method_supported(
        method as zip_uint16_t,
        enc as ::core::ffi::c_int,
    ) != 0
    {
        IS_TRUE
    } else {
        IS_FALSE
    }) as uint32_t;
}
unsafe extern "C" fn php_zip_free_prop_handler(mut el: *mut zval) {
    if true {
        free((*el).value.ptr);
    } else {
        _efree((*el).value.ptr);
    };
}
pub unsafe extern "C" fn zm_startup_zip(
    mut type_0: ::core::ffi::c_int,
    mut module_number: ::core::ffi::c_int,
) -> zend_result {
    memcpy(
        &raw mut zip_object_handlers as *mut ::core::ffi::c_void,
        &raw const std_object_handlers as *const ::core::ffi::c_void,
        ::core::mem::size_of::<zend_object_handlers>() as size_t,
    );
    zip_object_handlers.offset = 48 as ::core::ffi::c_ulong as ::core::ffi::c_int;
    zip_object_handlers.free_obj = Some(
        php_zip_object_free_storage as unsafe extern "C" fn(*mut zend_object) -> (),
    ) as zend_object_free_obj_t;
    zip_object_handlers.clone_obj = None;
    zip_object_handlers.get_property_ptr_ptr = Some(
        php_zip_get_property_ptr_ptr
            as unsafe extern "C" fn(
                *mut zend_object,
                *mut zend_string,
                ::core::ffi::c_int,
                *mut *mut ::core::ffi::c_void,
            ) -> *mut zval,
    ) as zend_object_get_property_ptr_ptr_t;
    zip_object_handlers.get_gc = Some(
        php_zip_get_gc
            as unsafe extern "C" fn(
                *mut zend_object,
                *mut *mut zval,
                *mut ::core::ffi::c_int,
            ) -> *mut HashTable,
    ) as zend_object_get_gc_t;
    zip_object_handlers.get_properties = Some(
        php_zip_get_properties
            as unsafe extern "C" fn(*mut zend_object) -> *mut HashTable,
    ) as zend_object_get_properties_t;
    zip_object_handlers.read_property = Some(
        php_zip_read_property
            as unsafe extern "C" fn(
                *mut zend_object,
                *mut zend_string,
                ::core::ffi::c_int,
                *mut *mut ::core::ffi::c_void,
                *mut zval,
            ) -> *mut zval,
    ) as zend_object_read_property_t;
    zip_object_handlers.has_property = Some(
        php_zip_has_property
            as unsafe extern "C" fn(
                *mut zend_object,
                *mut zend_string,
                ::core::ffi::c_int,
                *mut *mut ::core::ffi::c_void,
            ) -> ::core::ffi::c_int,
    ) as zend_object_has_property_t;
    zip_object_handlers.write_property = Some(
        php_zip_write_property
            as unsafe extern "C" fn(
                *mut zend_object,
                *mut zend_string,
                *mut zval,
                *mut *mut ::core::ffi::c_void,
            ) -> *mut zval,
    ) as zend_object_write_property_t;
    zip_class_entry = register_class_ZipArchive(zend_ce_countable);
    (*zip_class_entry).c2rust_unnamed_0.create_object = Some(
        php_zip_object_new
            as unsafe extern "C" fn(*mut zend_class_entry) -> *mut zend_object,
    ) as Option<unsafe extern "C" fn(*mut zend_class_entry) -> *mut zend_object>;
    (*zip_class_entry).default_object_handlers = &raw mut zip_object_handlers;
    _zend_hash_init(
        &raw mut zip_prop_handlers,
        0 as uint32_t,
        Some(php_zip_free_prop_handler as unsafe extern "C" fn(*mut zval) -> ()),
        true,
    );
    php_zip_register_prop_handler(
        &raw mut zip_prop_handlers,
        b"lastId\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        Some(php_zip_last_id as unsafe extern "C" fn(*mut ze_zip_object) -> zend_long),
        None,
        IS_LONG,
    );
    php_zip_register_prop_handler(
        &raw mut zip_prop_handlers,
        b"status\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        Some(php_zip_status as unsafe extern "C" fn(*mut ze_zip_object) -> zend_long),
        None,
        IS_LONG,
    );
    php_zip_register_prop_handler(
        &raw mut zip_prop_handlers,
        b"statusSys\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        Some(
            php_zip_status_sys as unsafe extern "C" fn(*mut ze_zip_object) -> zend_long,
        ),
        None,
        IS_LONG,
    );
    php_zip_register_prop_handler(
        &raw mut zip_prop_handlers,
        b"numFiles\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        Some(
            php_zip_get_num_files
                as unsafe extern "C" fn(*mut ze_zip_object) -> zend_long,
        ),
        None,
        IS_LONG,
    );
    php_zip_register_prop_handler(
        &raw mut zip_prop_handlers,
        b"filename\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        None,
        Some(
            php_zipobj_get_filename
                as unsafe extern "C" fn(
                    *mut ze_zip_object,
                    *mut ::core::ffi::c_int,
                ) -> *mut ::core::ffi::c_char,
        ),
        IS_STRING,
    );
    php_zip_register_prop_handler(
        &raw mut zip_prop_handlers,
        b"comment\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        None,
        Some(
            php_zipobj_get_zip_comment
                as unsafe extern "C" fn(
                    *mut ze_zip_object,
                    *mut ::core::ffi::c_int,
                ) -> *mut ::core::ffi::c_char,
        ),
        IS_STRING,
    );
    php_register_url_stream_wrapper(
        b"zip\0" as *const u8 as *const ::core::ffi::c_char,
        &raw const php_stream_zip_wrapper,
    );
    register_php_zip_symbols(module_number);
    le_zip_dir = zend_register_list_destructors_ex(
        Some(php_zip_free_dir as unsafe extern "C" fn(*mut zend_resource) -> ()),
        None,
        le_zip_dir_name.as_ptr(),
        module_number,
    );
    le_zip_entry = zend_register_list_destructors_ex(
        Some(php_zip_free_entry as unsafe extern "C" fn(*mut zend_resource) -> ()),
        None,
        le_zip_entry_name.as_ptr(),
        module_number,
    );
    return SUCCESS;
}
pub unsafe extern "C" fn zm_shutdown_zip(
    mut type_0: ::core::ffi::c_int,
    mut module_number: ::core::ffi::c_int,
) -> zend_result {
    zend_hash_destroy(&raw mut zip_prop_handlers);
    php_unregister_url_stream_wrapper(
        b"zip\0" as *const u8 as *const ::core::ffi::c_char,
    );
    return SUCCESS;
}
pub unsafe extern "C" fn zm_info_zip(mut zend_module: *mut zend_module_entry) {
    php_info_print_table_start();
    php_info_print_table_row(
        2 as ::core::ffi::c_int,
        b"Zip\0" as *const u8 as *const ::core::ffi::c_char,
        b"enabled\0" as *const u8 as *const ::core::ffi::c_char,
    );
    php_info_print_table_row(
        2 as ::core::ffi::c_int,
        b"Zip version\0" as *const u8 as *const ::core::ffi::c_char,
        PHP_ZIP_VERSION.as_ptr(),
    );
    if strcmp(LIBZIP_VERSION.as_ptr(), zip_libzip_version()) != 0 {
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"Libzip headers version\0" as *const u8 as *const ::core::ffi::c_char,
            LIBZIP_VERSION.as_ptr(),
        );
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"Libzip library version\0" as *const u8 as *const ::core::ffi::c_char,
            zip_libzip_version(),
        );
    } else {
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"Libzip version\0" as *const u8 as *const ::core::ffi::c_char,
            LIBZIP_VERSION.as_ptr(),
        );
    }
    php_info_print_table_row(
        2 as ::core::ffi::c_int,
        b"BZIP2 compression\0" as *const u8 as *const ::core::ffi::c_char,
        if zip_compression_method_supported(
            ZIP_CM_BZIP2 as zip_int32_t,
            1 as ::core::ffi::c_int,
        ) != 0
        {
            b"Yes\0" as *const u8 as *const ::core::ffi::c_char
        } else {
            b"No\0" as *const u8 as *const ::core::ffi::c_char
        },
    );
    php_info_print_table_row(
        2 as ::core::ffi::c_int,
        b"XZ compression\0" as *const u8 as *const ::core::ffi::c_char,
        if zip_compression_method_supported(
            ZIP_CM_XZ as zip_int32_t,
            1 as ::core::ffi::c_int,
        ) != 0
        {
            b"Yes\0" as *const u8 as *const ::core::ffi::c_char
        } else {
            b"No\0" as *const u8 as *const ::core::ffi::c_char
        },
    );
    php_info_print_table_row(
        2 as ::core::ffi::c_int,
        b"ZSTD compression\0" as *const u8 as *const ::core::ffi::c_char,
        b"No\0" as *const u8 as *const ::core::ffi::c_char,
    );
    php_info_print_table_row(
        2 as ::core::ffi::c_int,
        b"AES-128 encryption\0" as *const u8 as *const ::core::ffi::c_char,
        if zip_encryption_method_supported(
            ZIP_EM_AES_128 as zip_uint16_t,
            1 as ::core::ffi::c_int,
        ) != 0
        {
            b"Yes\0" as *const u8 as *const ::core::ffi::c_char
        } else {
            b"No\0" as *const u8 as *const ::core::ffi::c_char
        },
    );
    php_info_print_table_row(
        2 as ::core::ffi::c_int,
        b"AES-192 encryption\0" as *const u8 as *const ::core::ffi::c_char,
        if zip_encryption_method_supported(
            ZIP_EM_AES_192 as zip_uint16_t,
            1 as ::core::ffi::c_int,
        ) != 0
        {
            b"Yes\0" as *const u8 as *const ::core::ffi::c_char
        } else {
            b"No\0" as *const u8 as *const ::core::ffi::c_char
        },
    );
    php_info_print_table_row(
        2 as ::core::ffi::c_int,
        b"AES-256 encryption\0" as *const u8 as *const ::core::ffi::c_char,
        if zip_encryption_method_supported(
            ZIP_EM_AES_256 as zip_uint16_t,
            1 as ::core::ffi::c_int,
        ) != 0
        {
            b"Yes\0" as *const u8 as *const ::core::ffi::c_char
        } else {
            b"No\0" as *const u8 as *const ::core::ffi::c_char
        },
    );
    php_info_print_table_end();
}
pub const LIBZIP_VERSION: [::core::ffi::c_char; 6] = unsafe {
    ::core::mem::transmute::<[u8; 6], [::core::ffi::c_char; 6]>(*b"1.7.3\0")
};
pub const ZIP_TRUNCATE: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const ZIP_RDONLY: ::core::ffi::c_int = 16 as ::core::ffi::c_int;
pub const ZIP_FL_UNCHANGED: ::core::ffi::c_uint = 8 as ::core::ffi::c_uint;
pub const ZIP_FL_ENC_RAW: ::core::ffi::c_uint = 64 as ::core::ffi::c_uint;
pub const ZIP_FL_OVERWRITE: ::core::ffi::c_uint = 8192 as ::core::ffi::c_uint;
pub const ZIP_ER_OK: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZIP_CM_BZIP2: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
pub const ZIP_CM_XZ: ::core::ffi::c_int = 95 as ::core::ffi::c_int;
pub const ZIP_EM_AES_128: ::core::ffi::c_int = 0x101 as ::core::ffi::c_int;
pub const ZIP_EM_AES_192: ::core::ffi::c_int = 0x102 as ::core::ffi::c_int;
pub const ZIP_EM_AES_256: ::core::ffi::c_int = 0x103 as ::core::ffi::c_int;
pub const ZIP_FL_OPEN_FILE_NOW: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 30 as ::core::ffi::c_int;
pub const PHP_ZIP_VERSION: [::core::ffi::c_char; 7] = unsafe {
    ::core::mem::transmute::<[u8; 7], [::core::ffi::c_char; 7]>(*b"1.22.8\0")
};
#[inline]
unsafe extern "C" fn php_zip_fetch_object(
    mut obj: *mut zend_object,
) -> *mut ze_zip_object {
    return (obj as *mut ::core::ffi::c_char)
        .offset(-(48 as ::core::ffi::c_ulong as isize)) as *mut ze_zip_object;
}
#[inline(always)]
unsafe extern "C" fn php_zip_object_za(mut obj: *const ze_zip_object) -> *mut zip {
    return if php_zend_type_core::ptr_is_present((*obj).archive.is_null()) {
        (*(*obj).archive).za
    } else {
        ::core::ptr::null_mut::<zip>()
    };
}
static mut arginfo_zip_open: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_zip_close: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_zip_read: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_zip_entry_open: [zend_internal_arg_info; 4] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 4];
static mut arginfo_zip_entry_close: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_zip_entry_read: [zend_internal_arg_info; 3] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
static mut arginfo_zip_entry_name: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_zip_entry_compressedsize: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_class_ZipArchive_open: [zend_internal_arg_info; 3] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
static mut arginfo_class_ZipArchive_setPassword: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_class_ZipArchive_close: [zend_internal_arg_info; 1] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 1];
static mut arginfo_class_ZipArchive_count: [zend_internal_arg_info; 1] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 1];
static mut arginfo_class_ZipArchive_getStatusString: [zend_internal_arg_info; 1] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 1];
static mut arginfo_class_ZipArchive_clearError: [zend_internal_arg_info; 1] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 1];
static mut arginfo_class_ZipArchive_addEmptyDir: [zend_internal_arg_info; 3] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
static mut arginfo_class_ZipArchive_addFromString: [zend_internal_arg_info; 4] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 4];
static mut arginfo_class_ZipArchive_addFile: [zend_internal_arg_info; 6] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 6];
static mut arginfo_class_ZipArchive_replaceFile: [zend_internal_arg_info; 6] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 6];
static mut arginfo_class_ZipArchive_addGlob: [zend_internal_arg_info; 4] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 4];
static mut arginfo_class_ZipArchive_addPattern: [zend_internal_arg_info; 4] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 4];
static mut arginfo_class_ZipArchive_renameIndex: [zend_internal_arg_info; 3] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
static mut arginfo_class_ZipArchive_renameName: [zend_internal_arg_info; 3] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
static mut arginfo_class_ZipArchive_setArchiveComment: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_class_ZipArchive_getArchiveComment: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_class_ZipArchive_setArchiveFlag: [zend_internal_arg_info; 3] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
static mut arginfo_class_ZipArchive_getArchiveFlag: [zend_internal_arg_info; 3] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
static mut arginfo_class_ZipArchive_setCommentIndex: [zend_internal_arg_info; 3] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
static mut arginfo_class_ZipArchive_setCommentName: [zend_internal_arg_info; 3] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
static mut arginfo_class_ZipArchive_setMtimeIndex: [zend_internal_arg_info; 4] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 4];
static mut arginfo_class_ZipArchive_setMtimeName: [zend_internal_arg_info; 4] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 4];
static mut arginfo_class_ZipArchive_getCommentIndex: [zend_internal_arg_info; 3] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
static mut arginfo_class_ZipArchive_getCommentName: [zend_internal_arg_info; 3] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
static mut arginfo_class_ZipArchive_deleteIndex: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_class_ZipArchive_deleteName: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_class_ZipArchive_statName: [zend_internal_arg_info; 3] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
static mut arginfo_class_ZipArchive_statIndex: [zend_internal_arg_info; 3] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
static mut arginfo_class_ZipArchive_locateName: [zend_internal_arg_info; 3] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
static mut arginfo_class_ZipArchive_extractTo: [zend_internal_arg_info; 3] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
static mut arginfo_class_ZipArchive_getFromName: [zend_internal_arg_info; 4] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 4];
static mut arginfo_class_ZipArchive_getFromIndex: [zend_internal_arg_info; 4] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 4];
static mut arginfo_class_ZipArchive_getStreamIndex: [zend_internal_arg_info; 3] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
static mut arginfo_class_ZipArchive_getStreamName: [zend_internal_arg_info; 3] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
static mut arginfo_class_ZipArchive_getStream: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_class_ZipArchive_setExternalAttributesName: [zend_internal_arg_info; 5] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 5];
static mut arginfo_class_ZipArchive_setExternalAttributesIndex: [zend_internal_arg_info; 5] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 5];
static mut arginfo_class_ZipArchive_getExternalAttributesName: [zend_internal_arg_info; 5] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 5];
static mut arginfo_class_ZipArchive_getExternalAttributesIndex: [zend_internal_arg_info; 5] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 5];
static mut arginfo_class_ZipArchive_setCompressionName: [zend_internal_arg_info; 4] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 4];
static mut arginfo_class_ZipArchive_setCompressionIndex: [zend_internal_arg_info; 4] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 4];
static mut arginfo_class_ZipArchive_setEncryptionName: [zend_internal_arg_info; 4] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 4];
static mut arginfo_class_ZipArchive_setEncryptionIndex: [zend_internal_arg_info; 4] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 4];
static mut arginfo_class_ZipArchive_registerProgressCallback: [zend_internal_arg_info; 3] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
static mut arginfo_class_ZipArchive_registerCancelCallback: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_class_ZipArchive_isCompressionMethodSupported: [zend_internal_arg_info; 3] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
pub static mut ext_functions: [zend_function_entry; 11] = [_zend_function_entry {
    fname: ::core::ptr::null::<::core::ffi::c_char>(),
    handler: None,
    arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
    num_args: 0,
    flags: 0,
    frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
    doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
}; 11];
static mut class_ZipArchive_methods: [zend_function_entry; 53] = [_zend_function_entry {
    fname: ::core::ptr::null::<::core::ffi::c_char>(),
    handler: None,
    arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
    num_args: 0,
    flags: 0,
    frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
    doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
}; 53];
unsafe extern "C" fn register_php_zip_symbols(mut module_number: ::core::ffi::c_int) {
    let mut attribute_Deprecated_func_zip_open_0: *mut zend_attribute = zend_add_function_attribute(
        zend_hash_str_find_ptr(
            compiler_globals.function_table,
            b"zip_open\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as *mut zend_function,
        *zend_known_strings
            .offset(ZEND_STR_DEPRECATED_CAPITALIZED as ::core::ffi::c_int as isize)
            as *mut zend_string,
        2 as uint32_t,
    );
    let mut __z: *mut zval = &raw mut (*(&raw mut (*attribute_Deprecated_func_zip_open_0)
        .args as *mut zend_attribute_arg)
        .offset(0 as ::core::ffi::c_int as isize))
        .value;
    let mut __s: *mut zend_string = *zend_known_strings
        .offset(ZEND_STR_8_DOT_0 as ::core::ffi::c_int as isize) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t)
    {
        IS_INTERNED_STRING_EX
    } else {
        IS_STRING_EX
    }) as uint32_t;
    let ref mut fresh0 = (*(&raw mut (*attribute_Deprecated_func_zip_open_0).args
        as *mut zend_attribute_arg)
        .offset(0 as ::core::ffi::c_int as isize))
        .name;
    *fresh0 = *zend_known_strings.offset(ZEND_STR_SINCE as ::core::ffi::c_int as isize)
        as *mut zend_string;
    let mut attribute_Deprecated_func_zip_open_0_arg1_str: *mut zend_string = zend_string_init(
        b"use ZipArchive::open() instead\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(
            b"use ZipArchive::open() instead\0" as *const u8
                as *const ::core::ffi::c_char,
        ),
        true,
    ) as *mut zend_string;
    let mut __z_0: *mut zval = &raw mut (*(&raw mut (*attribute_Deprecated_func_zip_open_0)
        .args as *mut zend_attribute_arg)
        .offset(1 as ::core::ffi::c_int as isize))
        .value;
    let mut __s_0: *mut zend_string = attribute_Deprecated_func_zip_open_0_arg1_str;
    (*__z_0).value.str_0 = __s_0 as *mut zend_string;
    (*__z_0).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s_0).gc.u.type_info), IS_STR_INTERNED as uint32_t)
    {
        IS_INTERNED_STRING_EX
    } else {
        IS_STRING_EX
    }) as uint32_t;
    let ref mut fresh1 = (*(&raw mut (*attribute_Deprecated_func_zip_open_0).args
        as *mut zend_attribute_arg)
        .offset(1 as ::core::ffi::c_int as isize))
        .name;
    *fresh1 = *zend_known_strings.offset(ZEND_STR_MESSAGE as ::core::ffi::c_int as isize)
        as *mut zend_string;
    let mut attribute_Deprecated_func_zip_close_0: *mut zend_attribute = zend_add_function_attribute(
        zend_hash_str_find_ptr(
            compiler_globals.function_table,
            b"zip_close\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as *mut zend_function,
        *zend_known_strings
            .offset(ZEND_STR_DEPRECATED_CAPITALIZED as ::core::ffi::c_int as isize)
            as *mut zend_string,
        2 as uint32_t,
    );
    let mut __z_1: *mut zval = &raw mut (*(&raw mut (*attribute_Deprecated_func_zip_close_0)
        .args as *mut zend_attribute_arg)
        .offset(0 as ::core::ffi::c_int as isize))
        .value;
    let mut __s_1: *mut zend_string = *zend_known_strings
        .offset(ZEND_STR_8_DOT_0 as ::core::ffi::c_int as isize) as *mut zend_string;
    (*__z_1).value.str_0 = __s_1 as *mut zend_string;
    (*__z_1).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s_1).gc.u.type_info), IS_STR_INTERNED as uint32_t)
    {
        IS_INTERNED_STRING_EX
    } else {
        IS_STRING_EX
    }) as uint32_t;
    let ref mut fresh2 = (*(&raw mut (*attribute_Deprecated_func_zip_close_0).args
        as *mut zend_attribute_arg)
        .offset(0 as ::core::ffi::c_int as isize))
        .name;
    *fresh2 = *zend_known_strings.offset(ZEND_STR_SINCE as ::core::ffi::c_int as isize)
        as *mut zend_string;
    let mut attribute_Deprecated_func_zip_close_0_arg1_str: *mut zend_string = zend_string_init(
        b"use ZipArchive::close() instead\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(
            b"use ZipArchive::close() instead\0" as *const u8
                as *const ::core::ffi::c_char,
        ),
        true,
    ) as *mut zend_string;
    let mut __z_2: *mut zval = &raw mut (*(&raw mut (*attribute_Deprecated_func_zip_close_0)
        .args as *mut zend_attribute_arg)
        .offset(1 as ::core::ffi::c_int as isize))
        .value;
    let mut __s_2: *mut zend_string = attribute_Deprecated_func_zip_close_0_arg1_str;
    (*__z_2).value.str_0 = __s_2 as *mut zend_string;
    (*__z_2).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s_2).gc.u.type_info), IS_STR_INTERNED as uint32_t)
    {
        IS_INTERNED_STRING_EX
    } else {
        IS_STRING_EX
    }) as uint32_t;
    let ref mut fresh3 = (*(&raw mut (*attribute_Deprecated_func_zip_close_0).args
        as *mut zend_attribute_arg)
        .offset(1 as ::core::ffi::c_int as isize))
        .name;
    *fresh3 = *zend_known_strings.offset(ZEND_STR_MESSAGE as ::core::ffi::c_int as isize)
        as *mut zend_string;
    let mut attribute_Deprecated_func_zip_read_0: *mut zend_attribute = zend_add_function_attribute(
        zend_hash_str_find_ptr(
            compiler_globals.function_table,
            b"zip_read\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as *mut zend_function,
        *zend_known_strings
            .offset(ZEND_STR_DEPRECATED_CAPITALIZED as ::core::ffi::c_int as isize)
            as *mut zend_string,
        2 as uint32_t,
    );
    let mut __z_3: *mut zval = &raw mut (*(&raw mut (*attribute_Deprecated_func_zip_read_0)
        .args as *mut zend_attribute_arg)
        .offset(0 as ::core::ffi::c_int as isize))
        .value;
    let mut __s_3: *mut zend_string = *zend_known_strings
        .offset(ZEND_STR_8_DOT_0 as ::core::ffi::c_int as isize) as *mut zend_string;
    (*__z_3).value.str_0 = __s_3 as *mut zend_string;
    (*__z_3).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s_3).gc.u.type_info), IS_STR_INTERNED as uint32_t)
    {
        IS_INTERNED_STRING_EX
    } else {
        IS_STRING_EX
    }) as uint32_t;
    let ref mut fresh4 = (*(&raw mut (*attribute_Deprecated_func_zip_read_0).args
        as *mut zend_attribute_arg)
        .offset(0 as ::core::ffi::c_int as isize))
        .name;
    *fresh4 = *zend_known_strings.offset(ZEND_STR_SINCE as ::core::ffi::c_int as isize)
        as *mut zend_string;
    let mut attribute_Deprecated_func_zip_read_0_arg1_str: *mut zend_string = zend_string_init(
        b"use ZipArchive::statIndex() instead\0" as *const u8
            as *const ::core::ffi::c_char,
        strlen(
            b"use ZipArchive::statIndex() instead\0" as *const u8
                as *const ::core::ffi::c_char,
        ),
        true,
    ) as *mut zend_string;
    let mut __z_4: *mut zval = &raw mut (*(&raw mut (*attribute_Deprecated_func_zip_read_0)
        .args as *mut zend_attribute_arg)
        .offset(1 as ::core::ffi::c_int as isize))
        .value;
    let mut __s_4: *mut zend_string = attribute_Deprecated_func_zip_read_0_arg1_str;
    (*__z_4).value.str_0 = __s_4 as *mut zend_string;
    (*__z_4).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s_4).gc.u.type_info), IS_STR_INTERNED as uint32_t)
    {
        IS_INTERNED_STRING_EX
    } else {
        IS_STRING_EX
    }) as uint32_t;
    let ref mut fresh5 = (*(&raw mut (*attribute_Deprecated_func_zip_read_0).args
        as *mut zend_attribute_arg)
        .offset(1 as ::core::ffi::c_int as isize))
        .name;
    *fresh5 = *zend_known_strings.offset(ZEND_STR_MESSAGE as ::core::ffi::c_int as isize)
        as *mut zend_string;
    let mut attribute_Deprecated_func_zip_entry_open_0: *mut zend_attribute = zend_add_function_attribute(
        zend_hash_str_find_ptr(
            compiler_globals.function_table,
            b"zip_entry_open\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as *mut zend_function,
        *zend_known_strings
            .offset(ZEND_STR_DEPRECATED_CAPITALIZED as ::core::ffi::c_int as isize)
            as *mut zend_string,
        1 as uint32_t,
    );
    let mut __z_5: *mut zval = &raw mut (*(&raw mut (*attribute_Deprecated_func_zip_entry_open_0)
        .args as *mut zend_attribute_arg)
        .offset(0 as ::core::ffi::c_int as isize))
        .value;
    let mut __s_5: *mut zend_string = *zend_known_strings
        .offset(ZEND_STR_8_DOT_0 as ::core::ffi::c_int as isize) as *mut zend_string;
    (*__z_5).value.str_0 = __s_5 as *mut zend_string;
    (*__z_5).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s_5).gc.u.type_info), IS_STR_INTERNED as uint32_t)
    {
        IS_INTERNED_STRING_EX
    } else {
        IS_STRING_EX
    }) as uint32_t;
    let ref mut fresh6 = (*(&raw mut (*attribute_Deprecated_func_zip_entry_open_0).args
        as *mut zend_attribute_arg)
        .offset(0 as ::core::ffi::c_int as isize))
        .name;
    *fresh6 = *zend_known_strings.offset(ZEND_STR_SINCE as ::core::ffi::c_int as isize)
        as *mut zend_string;
    let mut attribute_Deprecated_func_zip_entry_close_0: *mut zend_attribute = zend_add_function_attribute(
        zend_hash_str_find_ptr(
            compiler_globals.function_table,
            b"zip_entry_close\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as *mut zend_function,
        *zend_known_strings
            .offset(ZEND_STR_DEPRECATED_CAPITALIZED as ::core::ffi::c_int as isize)
            as *mut zend_string,
        1 as uint32_t,
    );
    let mut __z_6: *mut zval = &raw mut (*(&raw mut (*attribute_Deprecated_func_zip_entry_close_0)
        .args as *mut zend_attribute_arg)
        .offset(0 as ::core::ffi::c_int as isize))
        .value;
    let mut __s_6: *mut zend_string = *zend_known_strings
        .offset(ZEND_STR_8_DOT_0 as ::core::ffi::c_int as isize) as *mut zend_string;
    (*__z_6).value.str_0 = __s_6 as *mut zend_string;
    (*__z_6).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s_6).gc.u.type_info), IS_STR_INTERNED as uint32_t)
    {
        IS_INTERNED_STRING_EX
    } else {
        IS_STRING_EX
    }) as uint32_t;
    let ref mut fresh7 = (*(&raw mut (*attribute_Deprecated_func_zip_entry_close_0).args
        as *mut zend_attribute_arg)
        .offset(0 as ::core::ffi::c_int as isize))
        .name;
    *fresh7 = *zend_known_strings.offset(ZEND_STR_SINCE as ::core::ffi::c_int as isize)
        as *mut zend_string;
    let mut attribute_Deprecated_func_zip_entry_read_0: *mut zend_attribute = zend_add_function_attribute(
        zend_hash_str_find_ptr(
            compiler_globals.function_table,
            b"zip_entry_read\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as *mut zend_function,
        *zend_known_strings
            .offset(ZEND_STR_DEPRECATED_CAPITALIZED as ::core::ffi::c_int as isize)
            as *mut zend_string,
        2 as uint32_t,
    );
    let mut __z_7: *mut zval = &raw mut (*(&raw mut (*attribute_Deprecated_func_zip_entry_read_0)
        .args as *mut zend_attribute_arg)
        .offset(0 as ::core::ffi::c_int as isize))
        .value;
    let mut __s_7: *mut zend_string = *zend_known_strings
        .offset(ZEND_STR_8_DOT_0 as ::core::ffi::c_int as isize) as *mut zend_string;
    (*__z_7).value.str_0 = __s_7 as *mut zend_string;
    (*__z_7).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s_7).gc.u.type_info), IS_STR_INTERNED as uint32_t)
    {
        IS_INTERNED_STRING_EX
    } else {
        IS_STRING_EX
    }) as uint32_t;
    let ref mut fresh8 = (*(&raw mut (*attribute_Deprecated_func_zip_entry_read_0).args
        as *mut zend_attribute_arg)
        .offset(0 as ::core::ffi::c_int as isize))
        .name;
    *fresh8 = *zend_known_strings.offset(ZEND_STR_SINCE as ::core::ffi::c_int as isize)
        as *mut zend_string;
    let mut attribute_Deprecated_func_zip_entry_read_0_arg1_str: *mut zend_string = zend_string_init(
        b"use ZipArchive::getFromIndex() instead\0" as *const u8
            as *const ::core::ffi::c_char,
        strlen(
            b"use ZipArchive::getFromIndex() instead\0" as *const u8
                as *const ::core::ffi::c_char,
        ),
        true,
    ) as *mut zend_string;
    let mut __z_8: *mut zval = &raw mut (*(&raw mut (*attribute_Deprecated_func_zip_entry_read_0)
        .args as *mut zend_attribute_arg)
        .offset(1 as ::core::ffi::c_int as isize))
        .value;
    let mut __s_8: *mut zend_string = attribute_Deprecated_func_zip_entry_read_0_arg1_str;
    (*__z_8).value.str_0 = __s_8 as *mut zend_string;
    (*__z_8).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s_8).gc.u.type_info), IS_STR_INTERNED as uint32_t)
    {
        IS_INTERNED_STRING_EX
    } else {
        IS_STRING_EX
    }) as uint32_t;
    let ref mut fresh9 = (*(&raw mut (*attribute_Deprecated_func_zip_entry_read_0).args
        as *mut zend_attribute_arg)
        .offset(1 as ::core::ffi::c_int as isize))
        .name;
    *fresh9 = *zend_known_strings.offset(ZEND_STR_MESSAGE as ::core::ffi::c_int as isize)
        as *mut zend_string;
    let mut attribute_Deprecated_func_zip_entry_name_0: *mut zend_attribute = zend_add_function_attribute(
        zend_hash_str_find_ptr(
            compiler_globals.function_table,
            b"zip_entry_name\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as *mut zend_function,
        *zend_known_strings
            .offset(ZEND_STR_DEPRECATED_CAPITALIZED as ::core::ffi::c_int as isize)
            as *mut zend_string,
        2 as uint32_t,
    );
    let mut __z_9: *mut zval = &raw mut (*(&raw mut (*attribute_Deprecated_func_zip_entry_name_0)
        .args as *mut zend_attribute_arg)
        .offset(0 as ::core::ffi::c_int as isize))
        .value;
    let mut __s_9: *mut zend_string = *zend_known_strings
        .offset(ZEND_STR_8_DOT_0 as ::core::ffi::c_int as isize) as *mut zend_string;
    (*__z_9).value.str_0 = __s_9 as *mut zend_string;
    (*__z_9).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s_9).gc.u.type_info), IS_STR_INTERNED as uint32_t)
    {
        IS_INTERNED_STRING_EX
    } else {
        IS_STRING_EX
    }) as uint32_t;
    let ref mut fresh10 = (*(&raw mut (*attribute_Deprecated_func_zip_entry_name_0).args
        as *mut zend_attribute_arg)
        .offset(0 as ::core::ffi::c_int as isize))
        .name;
    *fresh10 = *zend_known_strings.offset(ZEND_STR_SINCE as ::core::ffi::c_int as isize)
        as *mut zend_string;
    let mut __z_10: *mut zval = &raw mut (*(&raw mut (*attribute_Deprecated_func_zip_entry_name_0)
        .args as *mut zend_attribute_arg)
        .offset(1 as ::core::ffi::c_int as isize))
        .value;
    let mut __s_10: *mut zend_string = attribute_Deprecated_func_zip_read_0_arg1_str;
    (*__z_10).value.str_0 = __s_10 as *mut zend_string;
    if php_zend_type_core::flags_any_set(zval_gc_flags((*__s_10).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        (*__z_10).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
    } else {
        zend_gc_addref(&raw mut (*__s_10).gc);
        (*__z_10).u1.type_info = IS_STRING_EX as uint32_t;
    }
    let ref mut fresh11 = (*(&raw mut (*attribute_Deprecated_func_zip_entry_name_0).args
        as *mut zend_attribute_arg)
        .offset(1 as ::core::ffi::c_int as isize))
        .name;
    *fresh11 = *zend_known_strings
        .offset(ZEND_STR_MESSAGE as ::core::ffi::c_int as isize) as *mut zend_string;
    let mut attribute_Deprecated_func_zip_entry_compressedsize_0: *mut zend_attribute = zend_add_function_attribute(
        zend_hash_str_find_ptr(
            compiler_globals.function_table,
            b"zip_entry_compressedsize\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as *mut zend_function,
        *zend_known_strings
            .offset(ZEND_STR_DEPRECATED_CAPITALIZED as ::core::ffi::c_int as isize)
            as *mut zend_string,
        2 as uint32_t,
    );
    let mut __z_11: *mut zval = &raw mut (*(&raw mut (*attribute_Deprecated_func_zip_entry_compressedsize_0)
        .args as *mut zend_attribute_arg)
        .offset(0 as ::core::ffi::c_int as isize))
        .value;
    let mut __s_11: *mut zend_string = *zend_known_strings
        .offset(ZEND_STR_8_DOT_0 as ::core::ffi::c_int as isize) as *mut zend_string;
    (*__z_11).value.str_0 = __s_11 as *mut zend_string;
    (*__z_11).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s_11).gc.u.type_info), IS_STR_INTERNED as uint32_t)
    {
        IS_INTERNED_STRING_EX
    } else {
        IS_STRING_EX
    }) as uint32_t;
    let ref mut fresh12 = (*(&raw mut (*attribute_Deprecated_func_zip_entry_compressedsize_0)
        .args as *mut zend_attribute_arg)
        .offset(0 as ::core::ffi::c_int as isize))
        .name;
    *fresh12 = *zend_known_strings.offset(ZEND_STR_SINCE as ::core::ffi::c_int as isize)
        as *mut zend_string;
    let mut __z_12: *mut zval = &raw mut (*(&raw mut (*attribute_Deprecated_func_zip_entry_compressedsize_0)
        .args as *mut zend_attribute_arg)
        .offset(1 as ::core::ffi::c_int as isize))
        .value;
    let mut __s_12: *mut zend_string = attribute_Deprecated_func_zip_read_0_arg1_str;
    (*__z_12).value.str_0 = __s_12 as *mut zend_string;
    if php_zend_type_core::flags_any_set(zval_gc_flags((*__s_12).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        (*__z_12).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
    } else {
        zend_gc_addref(&raw mut (*__s_12).gc);
        (*__z_12).u1.type_info = IS_STRING_EX as uint32_t;
    }
    let ref mut fresh13 = (*(&raw mut (*attribute_Deprecated_func_zip_entry_compressedsize_0)
        .args as *mut zend_attribute_arg)
        .offset(1 as ::core::ffi::c_int as isize))
        .name;
    *fresh13 = *zend_known_strings
        .offset(ZEND_STR_MESSAGE as ::core::ffi::c_int as isize) as *mut zend_string;
    let mut attribute_Deprecated_func_zip_entry_filesize_0: *mut zend_attribute = zend_add_function_attribute(
        zend_hash_str_find_ptr(
            compiler_globals.function_table,
            b"zip_entry_filesize\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as *mut zend_function,
        *zend_known_strings
            .offset(ZEND_STR_DEPRECATED_CAPITALIZED as ::core::ffi::c_int as isize)
            as *mut zend_string,
        2 as uint32_t,
    );
    let mut __z_13: *mut zval = &raw mut (*(&raw mut (*attribute_Deprecated_func_zip_entry_filesize_0)
        .args as *mut zend_attribute_arg)
        .offset(0 as ::core::ffi::c_int as isize))
        .value;
    let mut __s_13: *mut zend_string = *zend_known_strings
        .offset(ZEND_STR_8_DOT_0 as ::core::ffi::c_int as isize) as *mut zend_string;
    (*__z_13).value.str_0 = __s_13 as *mut zend_string;
    (*__z_13).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s_13).gc.u.type_info), IS_STR_INTERNED as uint32_t)
    {
        IS_INTERNED_STRING_EX
    } else {
        IS_STRING_EX
    }) as uint32_t;
    let ref mut fresh14 = (*(&raw mut (*attribute_Deprecated_func_zip_entry_filesize_0)
        .args as *mut zend_attribute_arg)
        .offset(0 as ::core::ffi::c_int as isize))
        .name;
    *fresh14 = *zend_known_strings.offset(ZEND_STR_SINCE as ::core::ffi::c_int as isize)
        as *mut zend_string;
    let mut __z_14: *mut zval = &raw mut (*(&raw mut (*attribute_Deprecated_func_zip_entry_filesize_0)
        .args as *mut zend_attribute_arg)
        .offset(1 as ::core::ffi::c_int as isize))
        .value;
    let mut __s_14: *mut zend_string = attribute_Deprecated_func_zip_read_0_arg1_str;
    (*__z_14).value.str_0 = __s_14 as *mut zend_string;
    if php_zend_type_core::flags_any_set(zval_gc_flags((*__s_14).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        (*__z_14).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
    } else {
        zend_gc_addref(&raw mut (*__s_14).gc);
        (*__z_14).u1.type_info = IS_STRING_EX as uint32_t;
    }
    let ref mut fresh15 = (*(&raw mut (*attribute_Deprecated_func_zip_entry_filesize_0)
        .args as *mut zend_attribute_arg)
        .offset(1 as ::core::ffi::c_int as isize))
        .name;
    *fresh15 = *zend_known_strings
        .offset(ZEND_STR_MESSAGE as ::core::ffi::c_int as isize) as *mut zend_string;
    let mut attribute_Deprecated_func_zip_entry_compressionmethod_0: *mut zend_attribute = zend_add_function_attribute(
        zend_hash_str_find_ptr(
            compiler_globals.function_table,
            b"zip_entry_compressionmethod\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 28]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as *mut zend_function,
        *zend_known_strings
            .offset(ZEND_STR_DEPRECATED_CAPITALIZED as ::core::ffi::c_int as isize)
            as *mut zend_string,
        2 as uint32_t,
    );
    let mut __z_15: *mut zval = &raw mut (*(&raw mut (*attribute_Deprecated_func_zip_entry_compressionmethod_0)
        .args as *mut zend_attribute_arg)
        .offset(0 as ::core::ffi::c_int as isize))
        .value;
    let mut __s_15: *mut zend_string = *zend_known_strings
        .offset(ZEND_STR_8_DOT_0 as ::core::ffi::c_int as isize) as *mut zend_string;
    (*__z_15).value.str_0 = __s_15 as *mut zend_string;
    (*__z_15).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s_15).gc.u.type_info), IS_STR_INTERNED as uint32_t)
    {
        IS_INTERNED_STRING_EX
    } else {
        IS_STRING_EX
    }) as uint32_t;
    let ref mut fresh16 = (*(&raw mut (*attribute_Deprecated_func_zip_entry_compressionmethod_0)
        .args as *mut zend_attribute_arg)
        .offset(0 as ::core::ffi::c_int as isize))
        .name;
    *fresh16 = *zend_known_strings.offset(ZEND_STR_SINCE as ::core::ffi::c_int as isize)
        as *mut zend_string;
    let mut __z_16: *mut zval = &raw mut (*(&raw mut (*attribute_Deprecated_func_zip_entry_compressionmethod_0)
        .args as *mut zend_attribute_arg)
        .offset(1 as ::core::ffi::c_int as isize))
        .value;
    let mut __s_16: *mut zend_string = attribute_Deprecated_func_zip_read_0_arg1_str;
    (*__z_16).value.str_0 = __s_16 as *mut zend_string;
    if php_zend_type_core::flags_any_set(zval_gc_flags((*__s_16).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        (*__z_16).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
    } else {
        zend_gc_addref(&raw mut (*__s_16).gc);
        (*__z_16).u1.type_info = IS_STRING_EX as uint32_t;
    }
    let ref mut fresh17 = (*(&raw mut (*attribute_Deprecated_func_zip_entry_compressionmethod_0)
        .args as *mut zend_attribute_arg)
        .offset(1 as ::core::ffi::c_int as isize))
        .name;
    *fresh17 = *zend_known_strings
        .offset(ZEND_STR_MESSAGE as ::core::ffi::c_int as isize) as *mut zend_string;
}
unsafe extern "C" fn register_class_ZipArchive(
    mut class_entry_Countable: *mut zend_class_entry,
) -> *mut zend_class_entry {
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
        b"ZipArchive\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"ZipArchive\0" as *const u8 as *const ::core::ffi::c_char),
        true,
    ) as *mut zend_string;
    ce.default_object_handlers = &raw const std_object_handlers;
    ce.info.internal.builtin_functions = &raw const class_ZipArchive_methods
        as *const zend_function_entry as *const _zend_function_entry;
    class_entry = zend_register_internal_class_with_flags(
        &raw mut ce,
        ::core::ptr::null_mut::<zend_class_entry>(),
        0 as uint32_t,
    );
    zend_class_implements(class_entry, 1 as ::core::ffi::c_int, class_entry_Countable);
    let mut const_CREATE_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z: *mut zval = &raw mut const_CREATE_value;
    (*__z).value.lval = 1 as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
    let mut const_CREATE_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"CREATE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_CREATE_name,
        &raw mut const_CREATE_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_CREATE_name as *mut zend_string);
    let mut const_EXCL_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_0: *mut zval = &raw mut const_EXCL_value;
    (*__z_0).value.lval = 2 as zend_long;
    (*__z_0).u1.type_info = IS_LONG as uint32_t;
    let mut const_EXCL_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"EXCL\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_EXCL_name,
        &raw mut const_EXCL_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_EXCL_name as *mut zend_string);
    let mut const_CHECKCONS_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_1: *mut zval = &raw mut const_CHECKCONS_value;
    (*__z_1).value.lval = 4 as zend_long;
    (*__z_1).u1.type_info = IS_LONG as uint32_t;
    let mut const_CHECKCONS_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"CHECKCONS\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_CHECKCONS_name,
        &raw mut const_CHECKCONS_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_CHECKCONS_name as *mut zend_string);
    let mut const_OVERWRITE_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_2: *mut zval = &raw mut const_OVERWRITE_value;
    (*__z_2).value.lval = 8 as zend_long;
    (*__z_2).u1.type_info = IS_LONG as uint32_t;
    let mut const_OVERWRITE_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"OVERWRITE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_OVERWRITE_name,
        &raw mut const_OVERWRITE_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_OVERWRITE_name as *mut zend_string);
    let mut const_RDONLY_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_3: *mut zval = &raw mut const_RDONLY_value;
    (*__z_3).value.lval = 16 as zend_long;
    (*__z_3).u1.type_info = IS_LONG as uint32_t;
    let mut const_RDONLY_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"RDONLY\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_RDONLY_name,
        &raw mut const_RDONLY_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_RDONLY_name as *mut zend_string);
    let mut const_FL_NOCASE_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_4: *mut zval = &raw mut const_FL_NOCASE_value;
    (*__z_4).value.lval = 1 as zend_long;
    (*__z_4).u1.type_info = IS_LONG as uint32_t;
    let mut const_FL_NOCASE_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"FL_NOCASE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_FL_NOCASE_name,
        &raw mut const_FL_NOCASE_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_FL_NOCASE_name as *mut zend_string);
    let mut const_FL_NODIR_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_5: *mut zval = &raw mut const_FL_NODIR_value;
    (*__z_5).value.lval = 2 as zend_long;
    (*__z_5).u1.type_info = IS_LONG as uint32_t;
    let mut const_FL_NODIR_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"FL_NODIR\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_FL_NODIR_name,
        &raw mut const_FL_NODIR_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_FL_NODIR_name as *mut zend_string);
    let mut const_FL_COMPRESSED_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_6: *mut zval = &raw mut const_FL_COMPRESSED_value;
    (*__z_6).value.lval = 4 as zend_long;
    (*__z_6).u1.type_info = IS_LONG as uint32_t;
    let mut const_FL_COMPRESSED_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"FL_COMPRESSED\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_FL_COMPRESSED_name,
        &raw mut const_FL_COMPRESSED_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_FL_COMPRESSED_name as *mut zend_string);
    let mut const_FL_UNCHANGED_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_7: *mut zval = &raw mut const_FL_UNCHANGED_value;
    (*__z_7).value.lval = 8 as zend_long;
    (*__z_7).u1.type_info = IS_LONG as uint32_t;
    let mut const_FL_UNCHANGED_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"FL_UNCHANGED\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_FL_UNCHANGED_name,
        &raw mut const_FL_UNCHANGED_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_FL_UNCHANGED_name as *mut zend_string);
    let mut const_FL_RECOMPRESS_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_8: *mut zval = &raw mut const_FL_RECOMPRESS_value;
    (*__z_8).value.lval = 16 as zend_long;
    (*__z_8).u1.type_info = IS_LONG as uint32_t;
    let mut const_FL_RECOMPRESS_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"FL_RECOMPRESS\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    let mut const_FL_RECOMPRESS: *mut zend_class_constant = zend_declare_typed_class_constant(
        class_entry,
        const_FL_RECOMPRESS_name,
        &raw mut const_FL_RECOMPRESS_value,
        ZEND_ACC_PUBLIC | ZEND_ACC_DEPRECATED,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_FL_RECOMPRESS_name as *mut zend_string);
    let mut const_FL_ENCRYPTED_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_9: *mut zval = &raw mut const_FL_ENCRYPTED_value;
    (*__z_9).value.lval = 32 as zend_long;
    (*__z_9).u1.type_info = IS_LONG as uint32_t;
    let mut const_FL_ENCRYPTED_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"FL_ENCRYPTED\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_FL_ENCRYPTED_name,
        &raw mut const_FL_ENCRYPTED_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_FL_ENCRYPTED_name as *mut zend_string);
    let mut const_FL_OVERWRITE_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_10: *mut zval = &raw mut const_FL_OVERWRITE_value;
    (*__z_10).value.lval = 8192 as zend_long;
    (*__z_10).u1.type_info = IS_LONG as uint32_t;
    let mut const_FL_OVERWRITE_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"FL_OVERWRITE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_FL_OVERWRITE_name,
        &raw mut const_FL_OVERWRITE_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_FL_OVERWRITE_name as *mut zend_string);
    let mut const_FL_LOCAL_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_11: *mut zval = &raw mut const_FL_LOCAL_value;
    (*__z_11).value.lval = 256 as zend_long;
    (*__z_11).u1.type_info = IS_LONG as uint32_t;
    let mut const_FL_LOCAL_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"FL_LOCAL\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_FL_LOCAL_name,
        &raw mut const_FL_LOCAL_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_FL_LOCAL_name as *mut zend_string);
    let mut const_FL_CENTRAL_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_12: *mut zval = &raw mut const_FL_CENTRAL_value;
    (*__z_12).value.lval = 512 as zend_long;
    (*__z_12).u1.type_info = IS_LONG as uint32_t;
    let mut const_FL_CENTRAL_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"FL_CENTRAL\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_FL_CENTRAL_name,
        &raw mut const_FL_CENTRAL_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_FL_CENTRAL_name as *mut zend_string);
    let mut const_FL_ENC_GUESS_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_13: *mut zval = &raw mut const_FL_ENC_GUESS_value;
    (*__z_13).value.lval = 0 as zend_long;
    (*__z_13).u1.type_info = IS_LONG as uint32_t;
    let mut const_FL_ENC_GUESS_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"FL_ENC_GUESS\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_FL_ENC_GUESS_name,
        &raw mut const_FL_ENC_GUESS_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_FL_ENC_GUESS_name as *mut zend_string);
    let mut const_FL_ENC_RAW_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_14: *mut zval = &raw mut const_FL_ENC_RAW_value;
    (*__z_14).value.lval = 64 as zend_long;
    (*__z_14).u1.type_info = IS_LONG as uint32_t;
    let mut const_FL_ENC_RAW_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"FL_ENC_RAW\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_FL_ENC_RAW_name,
        &raw mut const_FL_ENC_RAW_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_FL_ENC_RAW_name as *mut zend_string);
    let mut const_FL_ENC_STRICT_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_15: *mut zval = &raw mut const_FL_ENC_STRICT_value;
    (*__z_15).value.lval = 128 as zend_long;
    (*__z_15).u1.type_info = IS_LONG as uint32_t;
    let mut const_FL_ENC_STRICT_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"FL_ENC_STRICT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_FL_ENC_STRICT_name,
        &raw mut const_FL_ENC_STRICT_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_FL_ENC_STRICT_name as *mut zend_string);
    let mut const_FL_ENC_UTF_8_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_16: *mut zval = &raw mut const_FL_ENC_UTF_8_value;
    (*__z_16).value.lval = 2048 as zend_long;
    (*__z_16).u1.type_info = IS_LONG as uint32_t;
    let mut const_FL_ENC_UTF_8_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"FL_ENC_UTF_8\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_FL_ENC_UTF_8_name,
        &raw mut const_FL_ENC_UTF_8_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_FL_ENC_UTF_8_name as *mut zend_string);
    let mut const_FL_ENC_CP437_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_17: *mut zval = &raw mut const_FL_ENC_CP437_value;
    (*__z_17).value.lval = 4096 as zend_long;
    (*__z_17).u1.type_info = IS_LONG as uint32_t;
    let mut const_FL_ENC_CP437_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"FL_ENC_CP437\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_FL_ENC_CP437_name,
        &raw mut const_FL_ENC_CP437_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_FL_ENC_CP437_name as *mut zend_string);
    let mut const_FL_OPEN_FILE_NOW_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_18: *mut zval = &raw mut const_FL_OPEN_FILE_NOW_value;
    (*__z_18).value.lval = ((1 as ::core::ffi::c_uint) << 30 as ::core::ffi::c_int)
        as zend_long;
    (*__z_18).u1.type_info = IS_LONG as uint32_t;
    let mut const_FL_OPEN_FILE_NOW_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"FL_OPEN_FILE_NOW\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_FL_OPEN_FILE_NOW_name,
        &raw mut const_FL_OPEN_FILE_NOW_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_FL_OPEN_FILE_NOW_name as *mut zend_string);
    let mut const_CM_DEFAULT_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_19: *mut zval = &raw mut const_CM_DEFAULT_value;
    (*__z_19).value.lval = -(1 as ::core::ffi::c_int) as zend_long;
    (*__z_19).u1.type_info = IS_LONG as uint32_t;
    let mut const_CM_DEFAULT_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"CM_DEFAULT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_CM_DEFAULT_name,
        &raw mut const_CM_DEFAULT_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_CM_DEFAULT_name as *mut zend_string);
    let mut const_CM_STORE_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_20: *mut zval = &raw mut const_CM_STORE_value;
    (*__z_20).value.lval = 0 as zend_long;
    (*__z_20).u1.type_info = IS_LONG as uint32_t;
    let mut const_CM_STORE_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"CM_STORE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_CM_STORE_name,
        &raw mut const_CM_STORE_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_CM_STORE_name as *mut zend_string);
    let mut const_CM_SHRINK_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_21: *mut zval = &raw mut const_CM_SHRINK_value;
    (*__z_21).value.lval = 1 as zend_long;
    (*__z_21).u1.type_info = IS_LONG as uint32_t;
    let mut const_CM_SHRINK_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"CM_SHRINK\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_CM_SHRINK_name,
        &raw mut const_CM_SHRINK_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_CM_SHRINK_name as *mut zend_string);
    let mut const_CM_REDUCE_1_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_22: *mut zval = &raw mut const_CM_REDUCE_1_value;
    (*__z_22).value.lval = 2 as zend_long;
    (*__z_22).u1.type_info = IS_LONG as uint32_t;
    let mut const_CM_REDUCE_1_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"CM_REDUCE_1\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_CM_REDUCE_1_name,
        &raw mut const_CM_REDUCE_1_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_CM_REDUCE_1_name as *mut zend_string);
    let mut const_CM_REDUCE_2_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_23: *mut zval = &raw mut const_CM_REDUCE_2_value;
    (*__z_23).value.lval = 3 as zend_long;
    (*__z_23).u1.type_info = IS_LONG as uint32_t;
    let mut const_CM_REDUCE_2_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"CM_REDUCE_2\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_CM_REDUCE_2_name,
        &raw mut const_CM_REDUCE_2_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_CM_REDUCE_2_name as *mut zend_string);
    let mut const_CM_REDUCE_3_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_24: *mut zval = &raw mut const_CM_REDUCE_3_value;
    (*__z_24).value.lval = 4 as zend_long;
    (*__z_24).u1.type_info = IS_LONG as uint32_t;
    let mut const_CM_REDUCE_3_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"CM_REDUCE_3\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_CM_REDUCE_3_name,
        &raw mut const_CM_REDUCE_3_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_CM_REDUCE_3_name as *mut zend_string);
    let mut const_CM_REDUCE_4_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_25: *mut zval = &raw mut const_CM_REDUCE_4_value;
    (*__z_25).value.lval = 5 as zend_long;
    (*__z_25).u1.type_info = IS_LONG as uint32_t;
    let mut const_CM_REDUCE_4_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"CM_REDUCE_4\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_CM_REDUCE_4_name,
        &raw mut const_CM_REDUCE_4_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_CM_REDUCE_4_name as *mut zend_string);
    let mut const_CM_IMPLODE_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_26: *mut zval = &raw mut const_CM_IMPLODE_value;
    (*__z_26).value.lval = 6 as zend_long;
    (*__z_26).u1.type_info = IS_LONG as uint32_t;
    let mut const_CM_IMPLODE_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"CM_IMPLODE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_CM_IMPLODE_name,
        &raw mut const_CM_IMPLODE_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_CM_IMPLODE_name as *mut zend_string);
    let mut const_CM_DEFLATE_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_27: *mut zval = &raw mut const_CM_DEFLATE_value;
    (*__z_27).value.lval = 8 as zend_long;
    (*__z_27).u1.type_info = IS_LONG as uint32_t;
    let mut const_CM_DEFLATE_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"CM_DEFLATE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_CM_DEFLATE_name,
        &raw mut const_CM_DEFLATE_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_CM_DEFLATE_name as *mut zend_string);
    let mut const_CM_DEFLATE64_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_28: *mut zval = &raw mut const_CM_DEFLATE64_value;
    (*__z_28).value.lval = 9 as zend_long;
    (*__z_28).u1.type_info = IS_LONG as uint32_t;
    let mut const_CM_DEFLATE64_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"CM_DEFLATE64\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_CM_DEFLATE64_name,
        &raw mut const_CM_DEFLATE64_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_CM_DEFLATE64_name as *mut zend_string);
    let mut const_CM_PKWARE_IMPLODE_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_29: *mut zval = &raw mut const_CM_PKWARE_IMPLODE_value;
    (*__z_29).value.lval = 10 as zend_long;
    (*__z_29).u1.type_info = IS_LONG as uint32_t;
    let mut const_CM_PKWARE_IMPLODE_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"CM_PKWARE_IMPLODE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_CM_PKWARE_IMPLODE_name,
        &raw mut const_CM_PKWARE_IMPLODE_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_CM_PKWARE_IMPLODE_name as *mut zend_string);
    let mut const_CM_BZIP2_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_30: *mut zval = &raw mut const_CM_BZIP2_value;
    (*__z_30).value.lval = 12 as zend_long;
    (*__z_30).u1.type_info = IS_LONG as uint32_t;
    let mut const_CM_BZIP2_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"CM_BZIP2\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_CM_BZIP2_name,
        &raw mut const_CM_BZIP2_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_CM_BZIP2_name as *mut zend_string);
    let mut const_CM_LZMA_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_31: *mut zval = &raw mut const_CM_LZMA_value;
    (*__z_31).value.lval = 14 as zend_long;
    (*__z_31).u1.type_info = IS_LONG as uint32_t;
    let mut const_CM_LZMA_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"CM_LZMA\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_CM_LZMA_name,
        &raw mut const_CM_LZMA_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_CM_LZMA_name as *mut zend_string);
    let mut const_CM_LZMA2_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_32: *mut zval = &raw mut const_CM_LZMA2_value;
    (*__z_32).value.lval = 33 as zend_long;
    (*__z_32).u1.type_info = IS_LONG as uint32_t;
    let mut const_CM_LZMA2_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"CM_LZMA2\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_CM_LZMA2_name,
        &raw mut const_CM_LZMA2_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_CM_LZMA2_name as *mut zend_string);
    let mut const_CM_XZ_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_33: *mut zval = &raw mut const_CM_XZ_value;
    (*__z_33).value.lval = 95 as zend_long;
    (*__z_33).u1.type_info = IS_LONG as uint32_t;
    let mut const_CM_XZ_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"CM_XZ\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_CM_XZ_name,
        &raw mut const_CM_XZ_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_CM_XZ_name as *mut zend_string);
    let mut const_CM_TERSE_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_34: *mut zval = &raw mut const_CM_TERSE_value;
    (*__z_34).value.lval = 18 as zend_long;
    (*__z_34).u1.type_info = IS_LONG as uint32_t;
    let mut const_CM_TERSE_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"CM_TERSE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_CM_TERSE_name,
        &raw mut const_CM_TERSE_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_CM_TERSE_name as *mut zend_string);
    let mut const_CM_LZ77_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_35: *mut zval = &raw mut const_CM_LZ77_value;
    (*__z_35).value.lval = 19 as zend_long;
    (*__z_35).u1.type_info = IS_LONG as uint32_t;
    let mut const_CM_LZ77_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"CM_LZ77\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_CM_LZ77_name,
        &raw mut const_CM_LZ77_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_CM_LZ77_name as *mut zend_string);
    let mut const_CM_WAVPACK_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_36: *mut zval = &raw mut const_CM_WAVPACK_value;
    (*__z_36).value.lval = 97 as zend_long;
    (*__z_36).u1.type_info = IS_LONG as uint32_t;
    let mut const_CM_WAVPACK_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"CM_WAVPACK\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_CM_WAVPACK_name,
        &raw mut const_CM_WAVPACK_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_CM_WAVPACK_name as *mut zend_string);
    let mut const_CM_PPMD_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_37: *mut zval = &raw mut const_CM_PPMD_value;
    (*__z_37).value.lval = 98 as zend_long;
    (*__z_37).u1.type_info = IS_LONG as uint32_t;
    let mut const_CM_PPMD_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"CM_PPMD\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_CM_PPMD_name,
        &raw mut const_CM_PPMD_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_CM_PPMD_name as *mut zend_string);
    let mut const_ER_OK_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_38: *mut zval = &raw mut const_ER_OK_value;
    (*__z_38).value.lval = 0 as zend_long;
    (*__z_38).u1.type_info = IS_LONG as uint32_t;
    let mut const_ER_OK_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"ER_OK\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_ER_OK_name,
        &raw mut const_ER_OK_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_ER_OK_name as *mut zend_string);
    let mut const_ER_MULTIDISK_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_39: *mut zval = &raw mut const_ER_MULTIDISK_value;
    (*__z_39).value.lval = 1 as zend_long;
    (*__z_39).u1.type_info = IS_LONG as uint32_t;
    let mut const_ER_MULTIDISK_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"ER_MULTIDISK\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_ER_MULTIDISK_name,
        &raw mut const_ER_MULTIDISK_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_ER_MULTIDISK_name as *mut zend_string);
    let mut const_ER_RENAME_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_40: *mut zval = &raw mut const_ER_RENAME_value;
    (*__z_40).value.lval = 2 as zend_long;
    (*__z_40).u1.type_info = IS_LONG as uint32_t;
    let mut const_ER_RENAME_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"ER_RENAME\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_ER_RENAME_name,
        &raw mut const_ER_RENAME_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_ER_RENAME_name as *mut zend_string);
    let mut const_ER_CLOSE_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_41: *mut zval = &raw mut const_ER_CLOSE_value;
    (*__z_41).value.lval = 3 as zend_long;
    (*__z_41).u1.type_info = IS_LONG as uint32_t;
    let mut const_ER_CLOSE_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"ER_CLOSE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_ER_CLOSE_name,
        &raw mut const_ER_CLOSE_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_ER_CLOSE_name as *mut zend_string);
    let mut const_ER_SEEK_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_42: *mut zval = &raw mut const_ER_SEEK_value;
    (*__z_42).value.lval = 4 as zend_long;
    (*__z_42).u1.type_info = IS_LONG as uint32_t;
    let mut const_ER_SEEK_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"ER_SEEK\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_ER_SEEK_name,
        &raw mut const_ER_SEEK_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_ER_SEEK_name as *mut zend_string);
    let mut const_ER_READ_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_43: *mut zval = &raw mut const_ER_READ_value;
    (*__z_43).value.lval = 5 as zend_long;
    (*__z_43).u1.type_info = IS_LONG as uint32_t;
    let mut const_ER_READ_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"ER_READ\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_ER_READ_name,
        &raw mut const_ER_READ_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_ER_READ_name as *mut zend_string);
    let mut const_ER_WRITE_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_44: *mut zval = &raw mut const_ER_WRITE_value;
    (*__z_44).value.lval = 6 as zend_long;
    (*__z_44).u1.type_info = IS_LONG as uint32_t;
    let mut const_ER_WRITE_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"ER_WRITE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_ER_WRITE_name,
        &raw mut const_ER_WRITE_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_ER_WRITE_name as *mut zend_string);
    let mut const_ER_CRC_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_45: *mut zval = &raw mut const_ER_CRC_value;
    (*__z_45).value.lval = 7 as zend_long;
    (*__z_45).u1.type_info = IS_LONG as uint32_t;
    let mut const_ER_CRC_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"ER_CRC\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_ER_CRC_name,
        &raw mut const_ER_CRC_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_ER_CRC_name as *mut zend_string);
    let mut const_ER_ZIPCLOSED_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_46: *mut zval = &raw mut const_ER_ZIPCLOSED_value;
    (*__z_46).value.lval = 8 as zend_long;
    (*__z_46).u1.type_info = IS_LONG as uint32_t;
    let mut const_ER_ZIPCLOSED_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"ER_ZIPCLOSED\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_ER_ZIPCLOSED_name,
        &raw mut const_ER_ZIPCLOSED_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_ER_ZIPCLOSED_name as *mut zend_string);
    let mut const_ER_NOENT_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_47: *mut zval = &raw mut const_ER_NOENT_value;
    (*__z_47).value.lval = 9 as zend_long;
    (*__z_47).u1.type_info = IS_LONG as uint32_t;
    let mut const_ER_NOENT_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"ER_NOENT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_ER_NOENT_name,
        &raw mut const_ER_NOENT_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_ER_NOENT_name as *mut zend_string);
    let mut const_ER_EXISTS_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_48: *mut zval = &raw mut const_ER_EXISTS_value;
    (*__z_48).value.lval = 10 as zend_long;
    (*__z_48).u1.type_info = IS_LONG as uint32_t;
    let mut const_ER_EXISTS_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"ER_EXISTS\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_ER_EXISTS_name,
        &raw mut const_ER_EXISTS_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_ER_EXISTS_name as *mut zend_string);
    let mut const_ER_OPEN_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_49: *mut zval = &raw mut const_ER_OPEN_value;
    (*__z_49).value.lval = 11 as zend_long;
    (*__z_49).u1.type_info = IS_LONG as uint32_t;
    let mut const_ER_OPEN_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"ER_OPEN\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_ER_OPEN_name,
        &raw mut const_ER_OPEN_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_ER_OPEN_name as *mut zend_string);
    let mut const_ER_TMPOPEN_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_50: *mut zval = &raw mut const_ER_TMPOPEN_value;
    (*__z_50).value.lval = 12 as zend_long;
    (*__z_50).u1.type_info = IS_LONG as uint32_t;
    let mut const_ER_TMPOPEN_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"ER_TMPOPEN\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_ER_TMPOPEN_name,
        &raw mut const_ER_TMPOPEN_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_ER_TMPOPEN_name as *mut zend_string);
    let mut const_ER_ZLIB_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_51: *mut zval = &raw mut const_ER_ZLIB_value;
    (*__z_51).value.lval = 13 as zend_long;
    (*__z_51).u1.type_info = IS_LONG as uint32_t;
    let mut const_ER_ZLIB_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"ER_ZLIB\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_ER_ZLIB_name,
        &raw mut const_ER_ZLIB_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_ER_ZLIB_name as *mut zend_string);
    let mut const_ER_MEMORY_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_52: *mut zval = &raw mut const_ER_MEMORY_value;
    (*__z_52).value.lval = 14 as zend_long;
    (*__z_52).u1.type_info = IS_LONG as uint32_t;
    let mut const_ER_MEMORY_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"ER_MEMORY\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_ER_MEMORY_name,
        &raw mut const_ER_MEMORY_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_ER_MEMORY_name as *mut zend_string);
    let mut const_ER_CHANGED_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_53: *mut zval = &raw mut const_ER_CHANGED_value;
    (*__z_53).value.lval = 15 as zend_long;
    (*__z_53).u1.type_info = IS_LONG as uint32_t;
    let mut const_ER_CHANGED_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"ER_CHANGED\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_ER_CHANGED_name,
        &raw mut const_ER_CHANGED_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_ER_CHANGED_name as *mut zend_string);
    let mut const_ER_COMPNOTSUPP_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_54: *mut zval = &raw mut const_ER_COMPNOTSUPP_value;
    (*__z_54).value.lval = 16 as zend_long;
    (*__z_54).u1.type_info = IS_LONG as uint32_t;
    let mut const_ER_COMPNOTSUPP_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"ER_COMPNOTSUPP\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_ER_COMPNOTSUPP_name,
        &raw mut const_ER_COMPNOTSUPP_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_ER_COMPNOTSUPP_name as *mut zend_string);
    let mut const_ER_EOF_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_55: *mut zval = &raw mut const_ER_EOF_value;
    (*__z_55).value.lval = 17 as zend_long;
    (*__z_55).u1.type_info = IS_LONG as uint32_t;
    let mut const_ER_EOF_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"ER_EOF\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_ER_EOF_name,
        &raw mut const_ER_EOF_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_ER_EOF_name as *mut zend_string);
    let mut const_ER_INVAL_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_56: *mut zval = &raw mut const_ER_INVAL_value;
    (*__z_56).value.lval = 18 as zend_long;
    (*__z_56).u1.type_info = IS_LONG as uint32_t;
    let mut const_ER_INVAL_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"ER_INVAL\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_ER_INVAL_name,
        &raw mut const_ER_INVAL_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_ER_INVAL_name as *mut zend_string);
    let mut const_ER_NOZIP_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_57: *mut zval = &raw mut const_ER_NOZIP_value;
    (*__z_57).value.lval = 19 as zend_long;
    (*__z_57).u1.type_info = IS_LONG as uint32_t;
    let mut const_ER_NOZIP_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"ER_NOZIP\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_ER_NOZIP_name,
        &raw mut const_ER_NOZIP_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_ER_NOZIP_name as *mut zend_string);
    let mut const_ER_INTERNAL_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_58: *mut zval = &raw mut const_ER_INTERNAL_value;
    (*__z_58).value.lval = 20 as zend_long;
    (*__z_58).u1.type_info = IS_LONG as uint32_t;
    let mut const_ER_INTERNAL_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"ER_INTERNAL\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_ER_INTERNAL_name,
        &raw mut const_ER_INTERNAL_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_ER_INTERNAL_name as *mut zend_string);
    let mut const_ER_INCONS_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_59: *mut zval = &raw mut const_ER_INCONS_value;
    (*__z_59).value.lval = 21 as zend_long;
    (*__z_59).u1.type_info = IS_LONG as uint32_t;
    let mut const_ER_INCONS_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"ER_INCONS\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_ER_INCONS_name,
        &raw mut const_ER_INCONS_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_ER_INCONS_name as *mut zend_string);
    let mut const_ER_REMOVE_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_60: *mut zval = &raw mut const_ER_REMOVE_value;
    (*__z_60).value.lval = 22 as zend_long;
    (*__z_60).u1.type_info = IS_LONG as uint32_t;
    let mut const_ER_REMOVE_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"ER_REMOVE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_ER_REMOVE_name,
        &raw mut const_ER_REMOVE_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_ER_REMOVE_name as *mut zend_string);
    let mut const_ER_DELETED_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_61: *mut zval = &raw mut const_ER_DELETED_value;
    (*__z_61).value.lval = 23 as zend_long;
    (*__z_61).u1.type_info = IS_LONG as uint32_t;
    let mut const_ER_DELETED_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"ER_DELETED\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_ER_DELETED_name,
        &raw mut const_ER_DELETED_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_ER_DELETED_name as *mut zend_string);
    let mut const_ER_ENCRNOTSUPP_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_62: *mut zval = &raw mut const_ER_ENCRNOTSUPP_value;
    (*__z_62).value.lval = 24 as zend_long;
    (*__z_62).u1.type_info = IS_LONG as uint32_t;
    let mut const_ER_ENCRNOTSUPP_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"ER_ENCRNOTSUPP\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_ER_ENCRNOTSUPP_name,
        &raw mut const_ER_ENCRNOTSUPP_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_ER_ENCRNOTSUPP_name as *mut zend_string);
    let mut const_ER_RDONLY_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_63: *mut zval = &raw mut const_ER_RDONLY_value;
    (*__z_63).value.lval = 25 as zend_long;
    (*__z_63).u1.type_info = IS_LONG as uint32_t;
    let mut const_ER_RDONLY_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"ER_RDONLY\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_ER_RDONLY_name,
        &raw mut const_ER_RDONLY_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_ER_RDONLY_name as *mut zend_string);
    let mut const_ER_NOPASSWD_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_64: *mut zval = &raw mut const_ER_NOPASSWD_value;
    (*__z_64).value.lval = 26 as zend_long;
    (*__z_64).u1.type_info = IS_LONG as uint32_t;
    let mut const_ER_NOPASSWD_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"ER_NOPASSWD\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_ER_NOPASSWD_name,
        &raw mut const_ER_NOPASSWD_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_ER_NOPASSWD_name as *mut zend_string);
    let mut const_ER_WRONGPASSWD_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_65: *mut zval = &raw mut const_ER_WRONGPASSWD_value;
    (*__z_65).value.lval = 27 as zend_long;
    (*__z_65).u1.type_info = IS_LONG as uint32_t;
    let mut const_ER_WRONGPASSWD_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"ER_WRONGPASSWD\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_ER_WRONGPASSWD_name,
        &raw mut const_ER_WRONGPASSWD_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_ER_WRONGPASSWD_name as *mut zend_string);
    let mut const_ER_OPNOTSUPP_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_66: *mut zval = &raw mut const_ER_OPNOTSUPP_value;
    (*__z_66).value.lval = 28 as zend_long;
    (*__z_66).u1.type_info = IS_LONG as uint32_t;
    let mut const_ER_OPNOTSUPP_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"ER_OPNOTSUPP\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_ER_OPNOTSUPP_name,
        &raw mut const_ER_OPNOTSUPP_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_ER_OPNOTSUPP_name as *mut zend_string);
    let mut const_ER_INUSE_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_67: *mut zval = &raw mut const_ER_INUSE_value;
    (*__z_67).value.lval = 29 as zend_long;
    (*__z_67).u1.type_info = IS_LONG as uint32_t;
    let mut const_ER_INUSE_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"ER_INUSE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_ER_INUSE_name,
        &raw mut const_ER_INUSE_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_ER_INUSE_name as *mut zend_string);
    let mut const_ER_TELL_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_68: *mut zval = &raw mut const_ER_TELL_value;
    (*__z_68).value.lval = 30 as zend_long;
    (*__z_68).u1.type_info = IS_LONG as uint32_t;
    let mut const_ER_TELL_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"ER_TELL\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_ER_TELL_name,
        &raw mut const_ER_TELL_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_ER_TELL_name as *mut zend_string);
    let mut const_ER_COMPRESSED_DATA_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_69: *mut zval = &raw mut const_ER_COMPRESSED_DATA_value;
    (*__z_69).value.lval = 31 as zend_long;
    (*__z_69).u1.type_info = IS_LONG as uint32_t;
    let mut const_ER_COMPRESSED_DATA_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"ER_COMPRESSED_DATA\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_ER_COMPRESSED_DATA_name,
        &raw mut const_ER_COMPRESSED_DATA_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_ER_COMPRESSED_DATA_name as *mut zend_string);
    let mut const_ER_CANCELLED_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_70: *mut zval = &raw mut const_ER_CANCELLED_value;
    (*__z_70).value.lval = 32 as zend_long;
    (*__z_70).u1.type_info = IS_LONG as uint32_t;
    let mut const_ER_CANCELLED_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"ER_CANCELLED\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_ER_CANCELLED_name,
        &raw mut const_ER_CANCELLED_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_ER_CANCELLED_name as *mut zend_string);
    let mut const_AFL_RDONLY_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_71: *mut zval = &raw mut const_AFL_RDONLY_value;
    (*__z_71).value.lval = 2 as zend_long;
    (*__z_71).u1.type_info = IS_LONG as uint32_t;
    let mut const_AFL_RDONLY_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"AFL_RDONLY\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_AFL_RDONLY_name,
        &raw mut const_AFL_RDONLY_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_AFL_RDONLY_name as *mut zend_string);
    let mut const_OPSYS_DOS_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_72: *mut zval = &raw mut const_OPSYS_DOS_value;
    (*__z_72).value.lval = 0 as zend_long;
    (*__z_72).u1.type_info = IS_LONG as uint32_t;
    let mut const_OPSYS_DOS_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"OPSYS_DOS\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_OPSYS_DOS_name,
        &raw mut const_OPSYS_DOS_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_OPSYS_DOS_name as *mut zend_string);
    let mut const_OPSYS_AMIGA_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_73: *mut zval = &raw mut const_OPSYS_AMIGA_value;
    (*__z_73).value.lval = 0x1 as zend_long;
    (*__z_73).u1.type_info = IS_LONG as uint32_t;
    let mut const_OPSYS_AMIGA_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"OPSYS_AMIGA\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_OPSYS_AMIGA_name,
        &raw mut const_OPSYS_AMIGA_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_OPSYS_AMIGA_name as *mut zend_string);
    let mut const_OPSYS_OPENVMS_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_74: *mut zval = &raw mut const_OPSYS_OPENVMS_value;
    (*__z_74).value.lval = 0x2 as zend_long;
    (*__z_74).u1.type_info = IS_LONG as uint32_t;
    let mut const_OPSYS_OPENVMS_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"OPSYS_OPENVMS\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_OPSYS_OPENVMS_name,
        &raw mut const_OPSYS_OPENVMS_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_OPSYS_OPENVMS_name as *mut zend_string);
    let mut const_OPSYS_UNIX_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_75: *mut zval = &raw mut const_OPSYS_UNIX_value;
    (*__z_75).value.lval = 0x3 as zend_long;
    (*__z_75).u1.type_info = IS_LONG as uint32_t;
    let mut const_OPSYS_UNIX_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"OPSYS_UNIX\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_OPSYS_UNIX_name,
        &raw mut const_OPSYS_UNIX_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_OPSYS_UNIX_name as *mut zend_string);
    let mut const_OPSYS_VM_CMS_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_76: *mut zval = &raw mut const_OPSYS_VM_CMS_value;
    (*__z_76).value.lval = 0x4 as zend_long;
    (*__z_76).u1.type_info = IS_LONG as uint32_t;
    let mut const_OPSYS_VM_CMS_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"OPSYS_VM_CMS\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_OPSYS_VM_CMS_name,
        &raw mut const_OPSYS_VM_CMS_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_OPSYS_VM_CMS_name as *mut zend_string);
    let mut const_OPSYS_ATARI_ST_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_77: *mut zval = &raw mut const_OPSYS_ATARI_ST_value;
    (*__z_77).value.lval = 0x5 as zend_long;
    (*__z_77).u1.type_info = IS_LONG as uint32_t;
    let mut const_OPSYS_ATARI_ST_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"OPSYS_ATARI_ST\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_OPSYS_ATARI_ST_name,
        &raw mut const_OPSYS_ATARI_ST_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_OPSYS_ATARI_ST_name as *mut zend_string);
    let mut const_OPSYS_OS_2_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_78: *mut zval = &raw mut const_OPSYS_OS_2_value;
    (*__z_78).value.lval = 0x6 as zend_long;
    (*__z_78).u1.type_info = IS_LONG as uint32_t;
    let mut const_OPSYS_OS_2_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"OPSYS_OS_2\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_OPSYS_OS_2_name,
        &raw mut const_OPSYS_OS_2_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_OPSYS_OS_2_name as *mut zend_string);
    let mut const_OPSYS_MACINTOSH_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_79: *mut zval = &raw mut const_OPSYS_MACINTOSH_value;
    (*__z_79).value.lval = 0x7 as zend_long;
    (*__z_79).u1.type_info = IS_LONG as uint32_t;
    let mut const_OPSYS_MACINTOSH_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"OPSYS_MACINTOSH\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_OPSYS_MACINTOSH_name,
        &raw mut const_OPSYS_MACINTOSH_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_OPSYS_MACINTOSH_name as *mut zend_string);
    let mut const_OPSYS_Z_SYSTEM_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_80: *mut zval = &raw mut const_OPSYS_Z_SYSTEM_value;
    (*__z_80).value.lval = 0x8 as zend_long;
    (*__z_80).u1.type_info = IS_LONG as uint32_t;
    let mut const_OPSYS_Z_SYSTEM_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"OPSYS_Z_SYSTEM\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_OPSYS_Z_SYSTEM_name,
        &raw mut const_OPSYS_Z_SYSTEM_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_OPSYS_Z_SYSTEM_name as *mut zend_string);
    let mut const_OPSYS_CPM_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_81: *mut zval = &raw mut const_OPSYS_CPM_value;
    (*__z_81).value.lval = 0x9 as zend_long;
    (*__z_81).u1.type_info = IS_LONG as uint32_t;
    let mut const_OPSYS_CPM_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"OPSYS_CPM\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_OPSYS_CPM_name,
        &raw mut const_OPSYS_CPM_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_OPSYS_CPM_name as *mut zend_string);
    let mut const_OPSYS_WINDOWS_NTFS_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_82: *mut zval = &raw mut const_OPSYS_WINDOWS_NTFS_value;
    (*__z_82).value.lval = 0xa as zend_long;
    (*__z_82).u1.type_info = IS_LONG as uint32_t;
    let mut const_OPSYS_WINDOWS_NTFS_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"OPSYS_WINDOWS_NTFS\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_OPSYS_WINDOWS_NTFS_name,
        &raw mut const_OPSYS_WINDOWS_NTFS_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_OPSYS_WINDOWS_NTFS_name as *mut zend_string);
    let mut const_OPSYS_MVS_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_83: *mut zval = &raw mut const_OPSYS_MVS_value;
    (*__z_83).value.lval = 0xb as zend_long;
    (*__z_83).u1.type_info = IS_LONG as uint32_t;
    let mut const_OPSYS_MVS_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"OPSYS_MVS\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_OPSYS_MVS_name,
        &raw mut const_OPSYS_MVS_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_OPSYS_MVS_name as *mut zend_string);
    let mut const_OPSYS_VSE_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_84: *mut zval = &raw mut const_OPSYS_VSE_value;
    (*__z_84).value.lval = 0xc as zend_long;
    (*__z_84).u1.type_info = IS_LONG as uint32_t;
    let mut const_OPSYS_VSE_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"OPSYS_VSE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_OPSYS_VSE_name,
        &raw mut const_OPSYS_VSE_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_OPSYS_VSE_name as *mut zend_string);
    let mut const_OPSYS_ACORN_RISC_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_85: *mut zval = &raw mut const_OPSYS_ACORN_RISC_value;
    (*__z_85).value.lval = 0xd as zend_long;
    (*__z_85).u1.type_info = IS_LONG as uint32_t;
    let mut const_OPSYS_ACORN_RISC_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"OPSYS_ACORN_RISC\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_OPSYS_ACORN_RISC_name,
        &raw mut const_OPSYS_ACORN_RISC_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_OPSYS_ACORN_RISC_name as *mut zend_string);
    let mut const_OPSYS_VFAT_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_86: *mut zval = &raw mut const_OPSYS_VFAT_value;
    (*__z_86).value.lval = 0xe as zend_long;
    (*__z_86).u1.type_info = IS_LONG as uint32_t;
    let mut const_OPSYS_VFAT_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"OPSYS_VFAT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_OPSYS_VFAT_name,
        &raw mut const_OPSYS_VFAT_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_OPSYS_VFAT_name as *mut zend_string);
    let mut const_OPSYS_ALTERNATE_MVS_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_87: *mut zval = &raw mut const_OPSYS_ALTERNATE_MVS_value;
    (*__z_87).value.lval = 0xf as zend_long;
    (*__z_87).u1.type_info = IS_LONG as uint32_t;
    let mut const_OPSYS_ALTERNATE_MVS_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"OPSYS_ALTERNATE_MVS\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_OPSYS_ALTERNATE_MVS_name,
        &raw mut const_OPSYS_ALTERNATE_MVS_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_OPSYS_ALTERNATE_MVS_name as *mut zend_string);
    let mut const_OPSYS_BEOS_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_88: *mut zval = &raw mut const_OPSYS_BEOS_value;
    (*__z_88).value.lval = 0x10 as zend_long;
    (*__z_88).u1.type_info = IS_LONG as uint32_t;
    let mut const_OPSYS_BEOS_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"OPSYS_BEOS\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_OPSYS_BEOS_name,
        &raw mut const_OPSYS_BEOS_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_OPSYS_BEOS_name as *mut zend_string);
    let mut const_OPSYS_TANDEM_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_89: *mut zval = &raw mut const_OPSYS_TANDEM_value;
    (*__z_89).value.lval = 0x11 as zend_long;
    (*__z_89).u1.type_info = IS_LONG as uint32_t;
    let mut const_OPSYS_TANDEM_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"OPSYS_TANDEM\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_OPSYS_TANDEM_name,
        &raw mut const_OPSYS_TANDEM_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_OPSYS_TANDEM_name as *mut zend_string);
    let mut const_OPSYS_OS_400_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_90: *mut zval = &raw mut const_OPSYS_OS_400_value;
    (*__z_90).value.lval = 0x12 as zend_long;
    (*__z_90).u1.type_info = IS_LONG as uint32_t;
    let mut const_OPSYS_OS_400_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"OPSYS_OS_400\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_OPSYS_OS_400_name,
        &raw mut const_OPSYS_OS_400_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_OPSYS_OS_400_name as *mut zend_string);
    let mut const_OPSYS_OS_X_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_91: *mut zval = &raw mut const_OPSYS_OS_X_value;
    (*__z_91).value.lval = 0x13 as zend_long;
    (*__z_91).u1.type_info = IS_LONG as uint32_t;
    let mut const_OPSYS_OS_X_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"OPSYS_OS_X\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_OPSYS_OS_X_name,
        &raw mut const_OPSYS_OS_X_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_OPSYS_OS_X_name as *mut zend_string);
    let mut const_OPSYS_DEFAULT_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_92: *mut zval = &raw mut const_OPSYS_DEFAULT_value;
    (*__z_92).value.lval = 0x3 as zend_long;
    (*__z_92).u1.type_info = IS_LONG as uint32_t;
    let mut const_OPSYS_DEFAULT_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"OPSYS_DEFAULT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_OPSYS_DEFAULT_name,
        &raw mut const_OPSYS_DEFAULT_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_OPSYS_DEFAULT_name as *mut zend_string);
    let mut const_EM_NONE_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_93: *mut zval = &raw mut const_EM_NONE_value;
    (*__z_93).value.lval = 0 as zend_long;
    (*__z_93).u1.type_info = IS_LONG as uint32_t;
    let mut const_EM_NONE_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"EM_NONE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_EM_NONE_name,
        &raw mut const_EM_NONE_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_EM_NONE_name as *mut zend_string);
    let mut const_EM_TRAD_PKWARE_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_94: *mut zval = &raw mut const_EM_TRAD_PKWARE_value;
    (*__z_94).value.lval = 1 as zend_long;
    (*__z_94).u1.type_info = IS_LONG as uint32_t;
    let mut const_EM_TRAD_PKWARE_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"EM_TRAD_PKWARE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_EM_TRAD_PKWARE_name,
        &raw mut const_EM_TRAD_PKWARE_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_EM_TRAD_PKWARE_name as *mut zend_string);
    let mut const_EM_AES_128_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_95: *mut zval = &raw mut const_EM_AES_128_value;
    (*__z_95).value.lval = 0x101 as zend_long;
    (*__z_95).u1.type_info = IS_LONG as uint32_t;
    let mut const_EM_AES_128_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"EM_AES_128\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_EM_AES_128_name,
        &raw mut const_EM_AES_128_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_EM_AES_128_name as *mut zend_string);
    let mut const_EM_AES_192_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_96: *mut zval = &raw mut const_EM_AES_192_value;
    (*__z_96).value.lval = 0x102 as zend_long;
    (*__z_96).u1.type_info = IS_LONG as uint32_t;
    let mut const_EM_AES_192_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"EM_AES_192\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_EM_AES_192_name,
        &raw mut const_EM_AES_192_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_EM_AES_192_name as *mut zend_string);
    let mut const_EM_AES_256_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_97: *mut zval = &raw mut const_EM_AES_256_value;
    (*__z_97).value.lval = 0x103 as zend_long;
    (*__z_97).u1.type_info = IS_LONG as uint32_t;
    let mut const_EM_AES_256_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"EM_AES_256\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_EM_AES_256_name,
        &raw mut const_EM_AES_256_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_EM_AES_256_name as *mut zend_string);
    let mut const_EM_UNKNOWN_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_98: *mut zval = &raw mut const_EM_UNKNOWN_value;
    (*__z_98).value.lval = 0xffff as zend_long;
    (*__z_98).u1.type_info = IS_LONG as uint32_t;
    let mut const_EM_UNKNOWN_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"EM_UNKNOWN\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_EM_UNKNOWN_name,
        &raw mut const_EM_UNKNOWN_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_EM_UNKNOWN_name as *mut zend_string);
    let mut const_LIBZIP_VERSION_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut const_LIBZIP_VERSION_value_str: *mut zend_string = zend_string_init(
        zip_libzip_version(),
        strlen(zip_libzip_version()),
        true,
    ) as *mut zend_string;
    let mut __z_99: *mut zval = &raw mut const_LIBZIP_VERSION_value;
    let mut __s: *mut zend_string = const_LIBZIP_VERSION_value_str;
    (*__z_99).value.str_0 = __s as *mut zend_string;
    (*__z_99).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t)
    {
        IS_INTERNED_STRING_EX
    } else {
        IS_STRING_EX
    }) as uint32_t;
    let mut const_LIBZIP_VERSION_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"LIBZIP_VERSION\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_LIBZIP_VERSION_name,
        &raw mut const_LIBZIP_VERSION_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_LIBZIP_VERSION_name as *mut zend_string);
    let mut const_LENGTH_TO_END_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_100: *mut zval = &raw mut const_LENGTH_TO_END_value;
    (*__z_100).value.lval = 0 as zend_long;
    (*__z_100).u1.type_info = IS_LONG as uint32_t;
    let mut const_LENGTH_TO_END_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"LENGTH_TO_END\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_LENGTH_TO_END_name,
        &raw mut const_LENGTH_TO_END_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_LENGTH_TO_END_name as *mut zend_string);
    let mut property_lastId_default_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    property_lastId_default_value.u1.type_info = IS_UNDEF as uint32_t;
    let mut property_lastId_name: *mut zend_string = zend_string_init(
        b"lastId\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_property(
        class_entry,
        property_lastId_name,
        &raw mut property_lastId_default_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(property_lastId_name as *mut zend_string);
    let mut property_status_default_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    property_status_default_value.u1.type_info = IS_UNDEF as uint32_t;
    let mut property_status_name: *mut zend_string = zend_string_init(
        b"status\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_property(
        class_entry,
        property_status_name,
        &raw mut property_status_default_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(property_status_name as *mut zend_string);
    let mut property_statusSys_default_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    property_statusSys_default_value.u1.type_info = IS_UNDEF as uint32_t;
    let mut property_statusSys_name: *mut zend_string = zend_string_init(
        b"statusSys\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_property(
        class_entry,
        property_statusSys_name,
        &raw mut property_statusSys_default_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(property_statusSys_name as *mut zend_string);
    let mut property_numFiles_default_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    property_numFiles_default_value.u1.type_info = IS_UNDEF as uint32_t;
    let mut property_numFiles_name: *mut zend_string = zend_string_init(
        b"numFiles\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_property(
        class_entry,
        property_numFiles_name,
        &raw mut property_numFiles_default_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(property_numFiles_name as *mut zend_string);
    let mut property_filename_default_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    property_filename_default_value.u1.type_info = IS_UNDEF as uint32_t;
    let mut property_filename_name: *mut zend_string = zend_string_init(
        b"filename\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_property(
        class_entry,
        property_filename_name,
        &raw mut property_filename_default_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(property_filename_name as *mut zend_string);
    let mut property_comment_default_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    property_comment_default_value.u1.type_info = IS_UNDEF as uint32_t;
    let mut property_comment_name: *mut zend_string = zend_string_init(
        b"comment\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_property(
        class_entry,
        property_comment_name,
        &raw mut property_comment_default_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(property_comment_name as *mut zend_string);
    let mut attribute_Deprecated_const_FL_RECOMPRESS_0: *mut zend_attribute = zend_add_class_constant_attribute(
        class_entry,
        const_FL_RECOMPRESS,
        *zend_known_strings
            .offset(ZEND_STR_DEPRECATED_CAPITALIZED as ::core::ffi::c_int as isize)
            as *mut zend_string,
        1 as uint32_t,
    );
    let mut __z_101: *mut zval = &raw mut (*(&raw mut (*attribute_Deprecated_const_FL_RECOMPRESS_0)
        .args as *mut zend_attribute_arg)
        .offset(0 as ::core::ffi::c_int as isize))
        .value;
    let mut __s_0: *mut zend_string = *zend_known_strings
        .offset(ZEND_STR_8_DOT_3 as ::core::ffi::c_int as isize) as *mut zend_string;
    (*__z_101).value.str_0 = __s_0 as *mut zend_string;
    (*__z_101).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s_0).gc.u.type_info), IS_STR_INTERNED as uint32_t)
    {
        IS_INTERNED_STRING_EX
    } else {
        IS_STRING_EX
    }) as uint32_t;
    let ref mut fresh18 = (*(&raw mut (*attribute_Deprecated_const_FL_RECOMPRESS_0).args
        as *mut zend_attribute_arg)
        .offset(0 as ::core::ffi::c_int as isize))
        .name;
    *fresh18 = *zend_known_strings.offset(ZEND_STR_SINCE as ::core::ffi::c_int as isize)
        as *mut zend_string;
    zend_add_parameter_attribute(
        zend_hash_str_find_ptr(
            &raw mut (*class_entry).function_table,
            b"setpassword\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as *mut zend_function,
        0 as uint32_t,
        *zend_known_strings
            .offset(ZEND_STR_SENSITIVEPARAMETER as ::core::ffi::c_int as isize)
            as *mut zend_string,
        0 as uint32_t,
    );
    zend_add_parameter_attribute(
        zend_hash_str_find_ptr(
            &raw mut (*class_entry).function_table,
            b"setencryptionname\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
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
            &raw mut (*class_entry).function_table,
            b"setencryptionindex\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as *mut zend_function,
        2 as uint32_t,
        *zend_known_strings
            .offset(ZEND_STR_SENSITIVEPARAMETER as ::core::ffi::c_int as isize)
            as *mut zend_string,
        0 as uint32_t,
    );
    return class_entry;
}
pub const PHP_GLOB_ERR: ::core::ffi::c_int = 0x4 as ::core::ffi::c_int;
pub const PHP_GLOB_MARK: ::core::ffi::c_int = 0x8 as ::core::ffi::c_int;
pub const PHP_GLOB_NOCHECK: ::core::ffi::c_int = 0x10 as ::core::ffi::c_int;
pub const PHP_GLOB_NOSORT: ::core::ffi::c_int = 0x20 as ::core::ffi::c_int;
pub const PHP_GLOB_NOESCAPE: ::core::ffi::c_int = 0x1000 as ::core::ffi::c_int;
pub const PHP_GLOB_NOMATCH: ::core::ffi::c_int = -(3 as ::core::ffi::c_int);
pub const PHP_GLOB_BRACE: ::core::ffi::c_int = 0x80 as ::core::ffi::c_int;
pub const PHP_GLOB_ONLYDIR: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 30 as ::core::ffi::c_int;
pub const PHP_GLOB_FLAGMASK: ::core::ffi::c_int = !PHP_GLOB_ONLYDIR;
pub const PHP_GLOB_AVAILABLE_FLAGS: ::core::ffi::c_int = 0 as ::core::ffi::c_int
    | PHP_GLOB_BRACE | PHP_GLOB_MARK | PHP_GLOB_NOSORT | PHP_GLOB_NOCHECK
    | PHP_GLOB_NOESCAPE | PHP_GLOB_ERR | PHP_GLOB_ONLYDIR;
pub const ZEND_DEBUG: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const PATH_MAX: ::core::ffi::c_int = 4096 as ::core::ffi::c_int;
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_long;
pub const E_DEPRECATED: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 13 as ::core::ffi::c_long;
pub const __S_IFMT: ::core::ffi::c_int = 0o170000 as ::core::ffi::c_int;
pub const __S_IFDIR: ::core::ffi::c_int = 0o40000 as ::core::ffi::c_int;
pub const MAXPATHLEN: ::core::ffi::c_int = PATH_MAX;
pub const ZEND_MM_CHUNK_SIZE: size_t = (2 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int = 4 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t = ZEND_MM_CHUNK_SIZE
    .wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
unsafe extern "C" fn run_static_initializers() {
    class_ZipArchive_methods = [
        _zend_function_entry {
            fname: b"open\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_ZipArchive_open
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_ZipArchive_open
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
            fname: b"setPassword\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_ZipArchive_setPassword
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_ZipArchive_setPassword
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
            fname: b"close\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_ZipArchive_close
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_ZipArchive_close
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
            fname: b"count\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_ZipArchive_count
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_ZipArchive_count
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
            fname: b"getStatusString\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_ZipArchive_getStatusString
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_ZipArchive_getStatusString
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
            fname: b"clearError\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_ZipArchive_clearError
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_ZipArchive_clearError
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
            fname: b"addEmptyDir\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_ZipArchive_addEmptyDir
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_ZipArchive_addEmptyDir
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
            fname: b"addFromString\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_ZipArchive_addFromString
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_ZipArchive_addFromString
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 4]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"addFile\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_ZipArchive_addFile
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_ZipArchive_addFile
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 6]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"replaceFile\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_ZipArchive_replaceFile
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_ZipArchive_replaceFile
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 6]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"addGlob\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_ZipArchive_addGlob
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_ZipArchive_addGlob
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 4]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"addPattern\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_ZipArchive_addPattern
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_ZipArchive_addPattern
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 4]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"renameIndex\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_ZipArchive_renameIndex
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_ZipArchive_renameIndex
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
            fname: b"renameName\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_ZipArchive_renameName
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_ZipArchive_renameName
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
            fname: b"setArchiveComment\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_ZipArchive_setArchiveComment
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_ZipArchive_setArchiveComment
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
            fname: b"getArchiveComment\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_ZipArchive_getArchiveComment
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_ZipArchive_getArchiveComment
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
            fname: b"setArchiveFlag\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_ZipArchive_setArchiveFlag
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_ZipArchive_setArchiveFlag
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
            fname: b"getArchiveFlag\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_ZipArchive_getArchiveFlag
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_ZipArchive_getArchiveFlag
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
            fname: b"setCommentIndex\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_ZipArchive_setCommentIndex
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_ZipArchive_setCommentIndex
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
            fname: b"setCommentName\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_ZipArchive_setCommentName
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_ZipArchive_setCommentName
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
            fname: b"setMtimeIndex\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_ZipArchive_setMtimeIndex
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_ZipArchive_setMtimeIndex
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 4]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"setMtimeName\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_ZipArchive_setMtimeName
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_ZipArchive_setMtimeName
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 4]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"getCommentIndex\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_ZipArchive_getCommentIndex
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_ZipArchive_getCommentIndex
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
            fname: b"getCommentName\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_ZipArchive_getCommentName
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_ZipArchive_getCommentName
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
            fname: b"deleteIndex\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_ZipArchive_deleteIndex
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_ZipArchive_deleteIndex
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
            fname: b"deleteName\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_ZipArchive_deleteName
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_ZipArchive_deleteName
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
            fname: b"statName\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_ZipArchive_statName
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_ZipArchive_statName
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
            fname: b"statIndex\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_ZipArchive_statIndex
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_ZipArchive_statIndex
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
            fname: b"locateName\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_ZipArchive_locateName
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_ZipArchive_locateName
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
            fname: b"getNameIndex\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_ZipArchive_getNameIndex
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_ZipArchive_getCommentIndex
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
            fname: b"unchangeArchive\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_ZipArchive_unchangeArchive
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_ZipArchive_close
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
            fname: b"unchangeAll\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_ZipArchive_unchangeAll
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_ZipArchive_close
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
            fname: b"unchangeIndex\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_ZipArchive_unchangeIndex
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_ZipArchive_deleteIndex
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
            fname: b"unchangeName\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_ZipArchive_unchangeName
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_ZipArchive_deleteName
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
            fname: b"extractTo\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_ZipArchive_extractTo
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_ZipArchive_extractTo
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
            fname: b"getFromName\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_ZipArchive_getFromName
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_ZipArchive_getFromName
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 4]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"getFromIndex\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_ZipArchive_getFromIndex
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_ZipArchive_getFromIndex
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 4]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"getStreamIndex\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_ZipArchive_getStreamIndex
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_ZipArchive_getStreamIndex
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
            fname: b"getStreamName\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_ZipArchive_getStreamName
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_ZipArchive_getStreamName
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
            fname: b"getStream\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_ZipArchive_getStream
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_ZipArchive_getStream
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
            fname: b"setExternalAttributesName\0" as *const u8
                as *const ::core::ffi::c_char,
            handler: Some(
                zim_ZipArchive_setExternalAttributesName
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_ZipArchive_setExternalAttributesName
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 5]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"setExternalAttributesIndex\0" as *const u8
                as *const ::core::ffi::c_char,
            handler: Some(
                zim_ZipArchive_setExternalAttributesIndex
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_ZipArchive_setExternalAttributesIndex
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 5]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"getExternalAttributesName\0" as *const u8
                as *const ::core::ffi::c_char,
            handler: Some(
                zim_ZipArchive_getExternalAttributesName
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_ZipArchive_getExternalAttributesName
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 5]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"getExternalAttributesIndex\0" as *const u8
                as *const ::core::ffi::c_char,
            handler: Some(
                zim_ZipArchive_getExternalAttributesIndex
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_ZipArchive_getExternalAttributesIndex
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 5]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"setCompressionName\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_ZipArchive_setCompressionName
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_ZipArchive_setCompressionName
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 4]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"setCompressionIndex\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_ZipArchive_setCompressionIndex
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_ZipArchive_setCompressionIndex
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 4]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"setEncryptionName\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_ZipArchive_setEncryptionName
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_ZipArchive_setEncryptionName
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 4]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"setEncryptionIndex\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_ZipArchive_setEncryptionIndex
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_ZipArchive_setEncryptionIndex
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 4]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"registerProgressCallback\0" as *const u8
                as *const ::core::ffi::c_char,
            handler: Some(
                zim_ZipArchive_registerProgressCallback
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_ZipArchive_registerProgressCallback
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
            fname: b"registerCancelCallback\0" as *const u8
                as *const ::core::ffi::c_char,
            handler: Some(
                zim_ZipArchive_registerCancelCallback
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_ZipArchive_registerCancelCallback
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
            fname: b"isCompressionMethodSupported\0" as *const u8
                as *const ::core::ffi::c_char,
            handler: Some(
                zim_ZipArchive_isCompressionMethodSupported
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_ZipArchive_isCompressionMethodSupported
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 3]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"isEncryptionMethodSupported\0" as *const u8
                as *const ::core::ffi::c_char,
            handler: Some(
                zim_ZipArchive_isEncryptionMethodSupported
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_ZipArchive_isCompressionMethodSupported
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 3]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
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
    arginfo_class_ZipArchive_isCompressionMethodSupported = [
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
            name: b"method\0" as *const u8 as *const ::core::ffi::c_char,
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
            name: b"enc\0" as *const u8 as *const ::core::ffi::c_char,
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
            default_value: b"true\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_class_ZipArchive_registerCancelCallback = [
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
                        | (if true {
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
    arginfo_class_ZipArchive_registerProgressCallback = [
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
                        | (if true {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"rate\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 5 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 5 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 5 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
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
                            (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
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
    arginfo_class_ZipArchive_setEncryptionIndex = [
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
                        | (if true {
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
            name: b"method\0" as *const u8 as *const ::core::ffi::c_char,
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
    arginfo_class_ZipArchive_setEncryptionName = [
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
                        | (if true {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"name\0" as *const u8 as *const ::core::ffi::c_char,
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
            name: b"method\0" as *const u8 as *const ::core::ffi::c_char,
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
    arginfo_class_ZipArchive_setCompressionIndex = [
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
                        | (if true {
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
            name: b"method\0" as *const u8 as *const ::core::ffi::c_char,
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
            name: b"compflags\0" as *const u8 as *const ::core::ffi::c_char,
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
    arginfo_class_ZipArchive_setCompressionName = [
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
                        | (if true {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"name\0" as *const u8 as *const ::core::ffi::c_char,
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
            name: b"method\0" as *const u8 as *const ::core::ffi::c_char,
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
            name: b"compflags\0" as *const u8 as *const ::core::ffi::c_char,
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
    arginfo_class_ZipArchive_getExternalAttributesIndex = [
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
                        | (if true {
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
            name: b"opsys\0" as *const u8 as *const ::core::ffi::c_char,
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
            name: b"attr\0" as *const u8 as *const ::core::ffi::c_char,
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
    arginfo_class_ZipArchive_getExternalAttributesName = [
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
                        | (if true {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"name\0" as *const u8 as *const ::core::ffi::c_char,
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
            name: b"opsys\0" as *const u8 as *const ::core::ffi::c_char,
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
            name: b"attr\0" as *const u8 as *const ::core::ffi::c_char,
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
    arginfo_class_ZipArchive_setExternalAttributesIndex = [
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
                        | (if true {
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
            name: b"opsys\0" as *const u8 as *const ::core::ffi::c_char,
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
            name: b"attr\0" as *const u8 as *const ::core::ffi::c_char,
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
    arginfo_class_ZipArchive_setExternalAttributesName = [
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
                        | (if true {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"name\0" as *const u8 as *const ::core::ffi::c_char,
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
            name: b"opsys\0" as *const u8 as *const ::core::ffi::c_char,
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
            name: b"attr\0" as *const u8 as *const ::core::ffi::c_char,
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
    arginfo_class_ZipArchive_getStream = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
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
            name: b"name\0" as *const u8 as *const ::core::ffi::c_char,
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
    arginfo_class_ZipArchive_getStreamName = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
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
            name: b"name\0" as *const u8 as *const ::core::ffi::c_char,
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
    arginfo_class_ZipArchive_getStreamIndex = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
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
    arginfo_class_ZipArchive_getFromIndex = [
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
                        | (if true {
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
            name: b"len\0" as *const u8 as *const ::core::ffi::c_char,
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
    arginfo_class_ZipArchive_getFromName = [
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
                        | (if true {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"name\0" as *const u8 as *const ::core::ffi::c_char,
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
            name: b"len\0" as *const u8 as *const ::core::ffi::c_char,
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
    arginfo_class_ZipArchive_extractTo = [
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
                        | (if true {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"pathto\0" as *const u8 as *const ::core::ffi::c_char,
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
            name: b"files\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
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
            default_value: b"null\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_class_ZipArchive_deleteName = [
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
                        | (if true {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"name\0" as *const u8 as *const ::core::ffi::c_char,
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
    arginfo_class_ZipArchive_deleteIndex = [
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
                        | (if true {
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
    arginfo_class_ZipArchive_close = [
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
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
                        | (if true {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_class_ZipArchive_getCommentIndex = [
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
                        | (if true {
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
    arginfo_class_ZipArchive_locateName = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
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
                        | (if true {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"name\0" as *const u8 as *const ::core::ffi::c_char,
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
    arginfo_class_ZipArchive_statIndex = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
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
                        | (if true {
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
    arginfo_class_ZipArchive_statName = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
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
                        | (if true {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"name\0" as *const u8 as *const ::core::ffi::c_char,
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
    arginfo_class_ZipArchive_getCommentName = [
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
                        | (if true {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"name\0" as *const u8 as *const ::core::ffi::c_char,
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
    arginfo_class_ZipArchive_setMtimeName = [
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
                        | (if true {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"name\0" as *const u8 as *const ::core::ffi::c_char,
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
            name: b"timestamp\0" as *const u8 as *const ::core::ffi::c_char,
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
    arginfo_class_ZipArchive_setMtimeIndex = [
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
                        | (if true {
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
            name: b"timestamp\0" as *const u8 as *const ::core::ffi::c_char,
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
    arginfo_class_ZipArchive_setCommentName = [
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
                        | (if true {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"name\0" as *const u8 as *const ::core::ffi::c_char,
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
            name: b"comment\0" as *const u8 as *const ::core::ffi::c_char,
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
    arginfo_class_ZipArchive_setCommentIndex = [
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
                        | (if true {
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
            name: b"comment\0" as *const u8 as *const ::core::ffi::c_char,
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
    arginfo_class_ZipArchive_getArchiveFlag = [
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
            name: b"flag\0" as *const u8 as *const ::core::ffi::c_char,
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
    arginfo_class_ZipArchive_setArchiveFlag = [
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
            name: b"flag\0" as *const u8 as *const ::core::ffi::c_char,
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
    arginfo_class_ZipArchive_getArchiveComment = [
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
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
                        | (if true {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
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
    arginfo_class_ZipArchive_setArchiveComment = [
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
                        | (if true {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"comment\0" as *const u8 as *const ::core::ffi::c_char,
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
    arginfo_class_ZipArchive_renameName = [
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
                        | (if true {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"name\0" as *const u8 as *const ::core::ffi::c_char,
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
            name: b"new_name\0" as *const u8 as *const ::core::ffi::c_char,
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
    arginfo_class_ZipArchive_renameIndex = [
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
                        | (if true {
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
            name: b"new_name\0" as *const u8 as *const ::core::ffi::c_char,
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
    arginfo_class_ZipArchive_addPattern = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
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
                        | (if true {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"pattern\0" as *const u8 as *const ::core::ffi::c_char,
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
            name: b"path\0" as *const u8 as *const ::core::ffi::c_char,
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
            default_value: b"\".\"\0" as *const u8 as *const ::core::ffi::c_char,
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
    ];
    arginfo_class_ZipArchive_addGlob = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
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
                        | (if true {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"pattern\0" as *const u8 as *const ::core::ffi::c_char,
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
    ];
    arginfo_class_ZipArchive_replaceFile = [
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
                        | (if true {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"filepath\0" as *const u8 as *const ::core::ffi::c_char,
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
            name: b"length\0" as *const u8 as *const ::core::ffi::c_char,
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
            default_value: b"ZipArchive::LENGTH_TO_END\0" as *const u8
                as *const ::core::ffi::c_char,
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
    arginfo_class_ZipArchive_addFile = [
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
                        | (if true {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"filepath\0" as *const u8 as *const ::core::ffi::c_char,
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
            name: b"entryname\0" as *const u8 as *const ::core::ffi::c_char,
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
            name: b"length\0" as *const u8 as *const ::core::ffi::c_char,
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
            default_value: b"ZipArchive::LENGTH_TO_END\0" as *const u8
                as *const ::core::ffi::c_char,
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
            default_value: b"ZipArchive::FL_OVERWRITE\0" as *const u8
                as *const ::core::ffi::c_char,
        },
    ];
    arginfo_class_ZipArchive_addFromString = [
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
                        | (if true {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"name\0" as *const u8 as *const ::core::ffi::c_char,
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
            name: b"content\0" as *const u8 as *const ::core::ffi::c_char,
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
            default_value: b"ZipArchive::FL_OVERWRITE\0" as *const u8
                as *const ::core::ffi::c_char,
        },
    ];
    arginfo_class_ZipArchive_addEmptyDir = [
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
                        | (if true {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"dirname\0" as *const u8 as *const ::core::ffi::c_char,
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
    arginfo_class_ZipArchive_clearError = [
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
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
    arginfo_class_ZipArchive_getStatusString = [
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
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
                        | (if true {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_class_ZipArchive_count = [
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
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
                        | (if true {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_class_ZipArchive_setPassword = [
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
                        | (if true {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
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
    arginfo_class_ZipArchive_open = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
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
                        | (if true {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"filename\0" as *const u8 as *const ::core::ffi::c_char,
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
    ext_functions = [
        _zend_function_entry {
            fname: b"zip_open\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_zip_open
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_zip_open as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 11 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"zip_close\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_zip_close
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_zip_close as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 11 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"zip_read\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_zip_read
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_zip_read as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 11 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"zip_entry_open\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_zip_entry_open
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_zip_entry_open
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 4]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 11 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"zip_entry_close\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_zip_entry_close
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_zip_entry_close
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 11 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"zip_entry_read\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_zip_entry_read
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_zip_entry_read
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 3]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 11 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"zip_entry_name\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_zip_entry_name
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_zip_entry_name
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 11 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"zip_entry_compressedsize\0" as *const u8
                as *const ::core::ffi::c_char,
            handler: Some(
                zif_zip_entry_compressedsize
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_zip_entry_compressedsize
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 11 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"zip_entry_filesize\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_zip_entry_filesize
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_zip_entry_compressedsize
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 11 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"zip_entry_compressionmethod\0" as *const u8
                as *const ::core::ffi::c_char,
            handler: Some(
                zif_zip_entry_compressionmethod
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_zip_entry_name
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 11 as ::core::ffi::c_int) as uint32_t,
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
    arginfo_zip_entry_name = [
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
            name: b"zip_entry\0" as *const u8 as *const ::core::ffi::c_char,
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
    arginfo_zip_entry_compressedsize = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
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
            name: b"zip_entry\0" as *const u8 as *const ::core::ffi::c_char,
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
    arginfo_zip_entry_read = [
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
            name: b"zip_entry\0" as *const u8 as *const ::core::ffi::c_char,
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
            name: b"len\0" as *const u8 as *const ::core::ffi::c_char,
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
            default_value: b"1024\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_zip_entry_close = [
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
            name: b"zip_entry\0" as *const u8 as *const ::core::ffi::c_char,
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
    arginfo_zip_entry_open = [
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
            name: b"zip_dp\0" as *const u8 as *const ::core::ffi::c_char,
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
            name: b"zip_entry\0" as *const u8 as *const ::core::ffi::c_char,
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
            name: b"mode\0" as *const u8 as *const ::core::ffi::c_char,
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
            default_value: b"\"rb\"\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_zip_read = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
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
            name: b"zip\0" as *const u8 as *const ::core::ffi::c_char,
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
    arginfo_zip_close = [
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
            name: b"zip\0" as *const u8 as *const ::core::ffi::c_char,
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
    arginfo_zip_open = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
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
            name: b"filename\0" as *const u8 as *const ::core::ffi::c_char,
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
}
#[used]
#[cfg_attr(target_os = "linux", link_section = ".init_array")]
#[cfg_attr(target_os = "windows", link_section = ".CRT$XIB")]
#[cfg_attr(target_os = "macos", link_section = "__DATA,__mod_init_func")]
static INIT_ARRAY: [unsafe extern "C" fn(); 1] = [run_static_initializers];
