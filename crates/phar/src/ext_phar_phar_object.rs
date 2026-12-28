pub type _IO_wide_data = php_zend_layout::IoWideData;
pub type _IO_codecvt = php_zend_layout::IoCodecvt;
pub type _IO_marker = php_zend_layout::IoMarker;
pub type _zend_unserialize_data = php_zend_layout::ZendUnserializeData;
pub type _zend_serialize_data = php_zend_layout::ZendSerializeData;
pub type _zend_strtod_bigint = php_zend_layout::ZendStrtodBigint;
pub type _zend_fiber = php_zend_layout::ZendFiber;
pub type _zend_fiber_context = php_zend_layout::ZendFiberContext;
pub type php_serialize_data = php_zend_layout::PhpSerializeData;
pub type php_unserialize_data = php_zend_layout::PhpUnserializeData;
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
    fn memchr(
        __s: *const ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn memrchr(
        __s: *const ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn strncmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn strrchr(
        __s: *const ::core::ffi::c_char,
        __c: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
    fn strstr(
        __haystack: *const ::core::ffi::c_char,
        __needle: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn strncasecmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    static std_object_handlers: zend_object_handlers;
    fn _zend_bailout(filename: *const ::core::ffi::c_char, lineno: uint32_t) -> !;
    fn zend_spprintf(
        message: *mut *mut ::core::ffi::c_char,
        max_len: size_t,
        format: *const ::core::ffi::c_char,
        ...
    ) -> size_t;
    fn zend_strpprintf(
        max_len: size_t,
        format: *const ::core::ffi::c_char,
        ...
    ) -> *mut zend_string;
    fn zend_error(type_0: ::core::ffi::c_int, format: *const ::core::ffi::c_char, ...);
    static mut zend_compile_file: php_zend_layout::OptExternFn2<*mut zend_file_handle, ::core::ffi::c_int, *mut zend_op_array>;
    fn destroy_op_array(op_array: *mut zend_op_array);
    fn zend_parse_parameters(
        num_args: uint32_t,
        type_spec: *const ::core::ffi::c_char,
        ...
    ) -> zend_result;
    fn zend_parse_parameters_ex(
        flags: ::core::ffi::c_int,
        num_args: uint32_t,
        type_spec: *const ::core::ffi::c_char,
        ...
    ) -> zend_result;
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
    fn zend_declare_typed_class_constant(
        ce: *mut zend_class_entry,
        name: *mut zend_string,
        value: *mut zval,
        access_type: ::core::ffi::c_int,
        doc_comment: *mut zend_string,
        type_0: zend_type,
    ) -> *mut zend_class_constant;
    fn object_init_ex(arg: *mut zval, ce: *mut zend_class_entry) -> zend_result;
    fn object_init_with_constructor(
        arg: *mut zval,
        class_type: *mut zend_class_entry,
        param_count: uint32_t,
        params: *mut zval,
        named_params: *mut HashTable,
    ) -> zend_result;
    fn add_assoc_str_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
        str: *mut zend_string,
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
    fn add_next_index_stringl(
        arg: *mut zval,
        str: *const ::core::ffi::c_char,
        length: size_t,
    ) -> zend_result;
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
    fn zend_call_known_instance_method_with_2_params(
        fn_0: *mut zend_function,
        object: *mut zend_object,
        retval_ptr: *mut zval,
        param1: *mut zval,
        param2: *mut zval,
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
    fn zend_argument_value_error(
        arg_num: uint32_t,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn zend_parse_arg_bool_slow(
        arg: *const zval,
        dest: *mut bool,
        arg_num: uint32_t,
    ) -> bool;
    fn zend_parse_arg_str_slow(
        arg: *mut zval,
        dest: *mut *mut zend_string,
        arg_num: uint32_t,
    ) -> bool;
    fn zend_flf_parse_arg_bool_slow(
        arg: *const zval,
        dest: *mut bool,
        arg_num: uint32_t,
    ) -> bool;
    fn zend_flf_parse_arg_str_slow(
        arg: *mut zval,
        dest: *mut *mut zend_string,
        arg_num: uint32_t,
    ) -> bool;
    fn zend_strndup(
        s: *const ::core::ffi::c_char,
        length: size_t,
    ) -> *mut ::core::ffi::c_char;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _ecalloc(nmemb: size_t, size: size_t) -> *mut ::core::ffi::c_void;
    fn _estrdup(s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn _estrndup(
        s: *const ::core::ffi::c_char,
        length: size_t,
    ) -> *mut ::core::ffi::c_char;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn unlink(__name: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn zend_stream_init_filename(
        handle: *mut zend_file_handle,
        filename: *const ::core::ffi::c_char,
    );
    fn zend_destroy_file_handle(file_handle: *mut zend_file_handle);
    fn __errno_location() -> *mut ::core::ffi::c_int;
    fn instanceof_function_slow(
        instance_ce: *const zend_class_entry,
        ce: *const zend_class_entry,
    ) -> bool;
    fn __sigsetjmp(
        __env: *mut __jmp_buf_tag,
        __savemask: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    static mut executor_globals: zend_executor_globals;
    fn zend_execute(op_array: *mut zend_op_array, return_value: *mut zval);
    fn get_active_function_or_method_name() -> *mut zend_string;
    fn zend_get_executed_filename_ex() -> *mut zend_string;
    fn zend_fetch_resource2_ex(
        res: *mut zval,
        resource_type_name: *const ::core::ffi::c_char,
        resource_type: ::core::ffi::c_int,
        resource_type2: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_void;
    static mut zend_string_init_interned: zend_string_init_interned_func_t;
    fn zend_hash_func(str: *const ::core::ffi::c_char, len: size_t) -> zend_ulong;
    static mut zend_empty_string: *mut zend_string;
    fn php_file_le_stream() -> ::core::ffi::c_int;
    fn php_file_le_pstream() -> ::core::ffi::c_int;
    fn _php_stream_free(
        stream: *mut php_stream,
        close_options: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn _php_stream_seek(
        stream: *mut php_stream,
        offset: zend_off_t,
        whence: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn _php_stream_tell(stream: *const php_stream) -> zend_off_t;
    fn _php_stream_read(
        stream: *mut php_stream,
        buf: *mut ::core::ffi::c_char,
        count: size_t,
    ) -> ssize_t;
    fn _php_stream_write(
        stream: *mut php_stream,
        buf: *const ::core::ffi::c_char,
        count: size_t,
    ) -> ssize_t;
    fn _php_stream_stat(
        stream: *mut php_stream,
        ssb: *mut php_stream_statbuf,
    ) -> ::core::ffi::c_int;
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
    fn _php_stream_copy_to_stream_ex(
        src: *mut php_stream,
        dest: *mut php_stream,
        maxlen: size_t,
        len: *mut size_t,
    ) -> zend_result;
    fn _php_stream_copy_to_mem(
        src: *mut php_stream,
        maxlen: size_t,
        persistent: bool,
    ) -> *mut zend_string;
    fn _php_stream_open_wrapper_ex(
        path: *const ::core::ffi::c_char,
        mode: *const ::core::ffi::c_char,
        options: ::core::ffi::c_int,
        opened_path: *mut *mut zend_string,
        context: *mut php_stream_context,
    ) -> *mut php_stream;
    fn php_output_write(str: *const ::core::ffi::c_char, len: size_t) -> size_t;
    fn _php_stream_filter_append(
        chain: *mut php_stream_filter_chain,
        filter: *mut php_stream_filter,
    );
    fn _php_stream_filter_flush(
        filter: *mut php_stream_filter,
        finish: bool,
    ) -> zend_result;
    fn php_stream_filter_remove(
        filter: *mut php_stream_filter,
        call_dtor: bool,
    ) -> *mut php_stream_filter;
    fn php_stream_filter_create(
        filtername: *const ::core::ffi::c_char,
        filterparams: *mut zval,
        persistent: uint8_t,
    ) -> *mut php_stream_filter;
    fn _zend_hash_init(
        ht: *mut HashTable,
        nSize: uint32_t,
        pDestructor: dtor_func_t,
        persistent: bool,
    );
    fn zend_hash_destroy(ht: *mut HashTable);
    fn zend_hash_add(
        ht: *mut HashTable,
        key: *mut zend_string,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_str_update(
        ht: *mut HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_str_add(
        ht: *mut HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_apply_with_argument(
        ht: *mut HashTable,
        apply_func: apply_func_arg_t,
        _: *mut ::core::ffi::c_void,
    );
    fn zend_hash_str_del(
        ht: *mut HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
    ) -> zend_result;
    fn zend_hash_find(ht: *const HashTable, key: *mut zend_string) -> *mut zval;
    fn zend_hash_str_find(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
    ) -> *mut zval;
    fn _zend_new_array_0() -> *mut HashTable;
    fn _zend_new_array(size: uint32_t) -> *mut HashTable;
    fn zend_array_dup(source: *const HashTable) -> *mut HashTable;
    fn chmod(__file: *const ::core::ffi::c_char, __mode: __mode_t) -> ::core::ffi::c_int;
    fn umask(__mask: __mode_t) -> __mode_t;
    fn _php_stream_fopen_tmpfile(dummy: ::core::ffi::c_int) -> *mut php_stream;
    static mut core_globals: _php_core_globals;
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
    static mut spl_ce_SplFileInfo: *mut zend_class_entry;
    static mut spl_ce_RecursiveDirectoryIterator: *mut zend_class_entry;
    fn spl_filesystem_object_get_path(
        intern: *const spl_filesystem_object,
    ) -> *mut zend_string;
    static mut phar_globals: zend_phar_globals;
    fn phar_request_initialize();
    fn phar_destroy_phar_data(phar: *mut phar_archive_data);
    fn phar_open_from_filename(
        fname: *mut ::core::ffi::c_char,
        fname_len: size_t,
        alias: *mut ::core::ffi::c_char,
        alias_len: size_t,
        options: uint32_t,
        pphar: *mut *mut phar_archive_data,
        error: *mut *mut ::core::ffi::c_char,
    ) -> zend_result;
    fn phar_open_or_create_filename(
        fname: *mut ::core::ffi::c_char,
        fname_len: size_t,
        alias: *mut ::core::ffi::c_char,
        alias_len: size_t,
        is_data: bool,
        options: uint32_t,
        pphar: *mut *mut phar_archive_data,
        error: *mut *mut ::core::ffi::c_char,
    ) -> zend_result;
    fn phar_open_executed_filename(
        alias: *mut ::core::ffi::c_char,
        alias_len: size_t,
        error: *mut *mut ::core::ffi::c_char,
    ) -> zend_result;
    fn phar_free_alias(
        phar: *mut phar_archive_data,
        alias: *mut ::core::ffi::c_char,
        alias_len: size_t,
    ) -> zend_result;
    fn phar_get_archive(
        archive: *mut *mut phar_archive_data,
        fname: *mut ::core::ffi::c_char,
        fname_len: size_t,
        alias: *mut ::core::ffi::c_char,
        alias_len: size_t,
        error: *mut *mut ::core::ffi::c_char,
    ) -> zend_result;
    fn phar_create_default_stub(
        index_php: *const ::core::ffi::c_char,
        web_index: *const ::core::ffi::c_char,
        error: *mut *mut ::core::ffi::c_char,
    ) -> *mut zend_string;
    fn phar_decompress_filter(
        entry: *mut phar_entry_info,
        return_unknown: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
    fn phar_add_virtual_dirs(
        phar: *mut phar_archive_data,
        filename: *mut ::core::ffi::c_char,
        filename_len: size_t,
    );
    fn phar_mount_entry(
        phar: *mut phar_archive_data,
        filename: *mut ::core::ffi::c_char,
        filename_len: size_t,
        path: *mut ::core::ffi::c_char,
        path_len: size_t,
    ) -> zend_result;
    fn phar_open_jit(
        phar: *mut phar_archive_data,
        entry: *mut phar_entry_info,
        error: *mut *mut ::core::ffi::c_char,
    ) -> *mut phar_entry_info;
    fn phar_metadata_tracker_has_data(
        tracker: *const phar_metadata_tracker,
        persistent: bool,
    ) -> bool;
    fn phar_metadata_tracker_free(val: *mut phar_metadata_tracker, persistent: bool);
    fn phar_metadata_tracker_copy(
        dest: *mut phar_metadata_tracker,
        source: *const phar_metadata_tracker,
        persistent: bool,
    );
    fn phar_metadata_tracker_clone(tracker: *mut phar_metadata_tracker);
    fn phar_metadata_tracker_unserialize_or_copy(
        tracker: *mut phar_metadata_tracker,
        value: *mut zval,
        persistent: bool,
        unserialize_options: *mut HashTable,
        method_name: *const ::core::ffi::c_char,
    ) -> zend_result;
    fn destroy_phar_manifest_entry(zv: *mut zval);
    fn phar_seek_efp(
        entry: *mut phar_entry_info,
        offset: zend_off_t,
        whence: ::core::ffi::c_int,
        position: zend_off_t,
        follow_links: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn phar_get_efp(
        entry: *mut phar_entry_info,
        follow_links: ::core::ffi::c_int,
    ) -> *mut php_stream;
    fn phar_copy_entry_fp(
        source: *mut phar_entry_info,
        dest: *mut phar_entry_info,
        error: *mut *mut ::core::ffi::c_char,
    ) -> zend_result;
    fn phar_open_entry_fp(
        entry: *mut phar_entry_info,
        error: *mut *mut ::core::ffi::c_char,
        follow_links: ::core::ffi::c_int,
    ) -> zend_result;
    fn phar_get_link_source(entry: *mut phar_entry_info) -> *mut phar_entry_info;
    fn phar_copy_on_write(pphar: *mut *mut phar_archive_data) -> zend_result;
    static mut cached_phars: HashTable;
    fn phar_archive_delref(phar: *mut phar_archive_data) -> bool;
    fn phar_entry_delref(idata: *mut phar_entry_data);
    fn phar_get_entry_info(
        phar: *mut phar_archive_data,
        path: *mut ::core::ffi::c_char,
        path_len: size_t,
        error: *mut *mut ::core::ffi::c_char,
        security: ::core::ffi::c_int,
    ) -> *mut phar_entry_info;
    fn phar_get_entry_info_dir(
        phar: *mut phar_archive_data,
        path: *mut ::core::ffi::c_char,
        path_len: size_t,
        dir: ::core::ffi::c_char,
        error: *mut *mut ::core::ffi::c_char,
        security: ::core::ffi::c_int,
    ) -> *mut phar_entry_info;
    fn phar_get_or_create_entry_data(
        fname: *mut ::core::ffi::c_char,
        fname_len: size_t,
        path: *mut ::core::ffi::c_char,
        path_len: size_t,
        mode: *const ::core::ffi::c_char,
        allow_dir: ::core::ffi::c_char,
        error: *mut *mut ::core::ffi::c_char,
        security: ::core::ffi::c_int,
    ) -> *mut phar_entry_data;
    fn phar_flush_ex(
        archive: *mut phar_archive_data,
        user_stub: *mut zend_string,
        is_default_stub: bool,
        error: *mut *mut ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn phar_flush(
        archive: *mut phar_archive_data,
        error: *mut *mut ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn phar_detect_phar_fname_ext(
        filename: *const ::core::ffi::c_char,
        filename_len: size_t,
        ext_str: *mut *const ::core::ffi::c_char,
        ext_len: *mut size_t,
        executable: ::core::ffi::c_int,
        for_create: ::core::ffi::c_int,
        is_complete: ::core::ffi::c_int,
    ) -> zend_result;
    fn phar_split_fname(
        filename: *const ::core::ffi::c_char,
        filename_len: size_t,
        arch: *mut *mut ::core::ffi::c_char,
        arch_len: *mut size_t,
        entry: *mut *mut ::core::ffi::c_char,
        entry_len: *mut size_t,
        executable: ::core::ffi::c_int,
        for_create: ::core::ffi::c_int,
    ) -> zend_result;
    fn phar_path_check(
        p: *mut *mut ::core::ffi::c_char,
        len: *mut size_t,
        error: *mut *const ::core::ffi::c_char,
    ) -> phar_path_check_result;
    fn phar_intercept_functions();
    static mut spl_ce_BadMethodCallException: *mut zend_class_entry;
    static mut spl_ce_InvalidArgumentException: *mut zend_class_entry;
    static mut spl_ce_RuntimeException: *mut zend_class_entry;
    static mut spl_ce_UnexpectedValueException: *mut zend_class_entry;
    fn zval_ptr_dtor(zval_ptr: *mut zval);
    static mut spl_ce_RecursiveIteratorIterator: *mut zend_class_entry;
    static mut spl_ce_RegexIterator: *mut zend_class_entry;
    fn spl_iterator_apply(
        obj: *mut zval,
        apply_func: spl_iterator_apply_func_t,
        puser: *mut ::core::ffi::c_void,
    ) -> zend_result;
    fn highlight_file(
        filename: *const ::core::ffi::c_char,
        syntax_highlighter_ini: *mut zend_syntax_highlighter_ini,
    ) -> zend_result;
    fn php_get_highlight_struct(
        syntax_highlighter_ini: *mut zend_syntax_highlighter_ini,
    );
    static mut basic_globals: php_basic_globals;
    fn php_var_serialize(
        buf: *mut smart_str,
        struc: *mut zval,
        data: *mut php_serialize_data_t,
    );
    fn php_var_serialize_init() -> php_serialize_data_t;
    fn php_var_serialize_destroy(d: php_serialize_data_t);
    static mut sapi_module: sapi_module_struct;
    static mut sapi_globals: sapi_globals_struct;
    fn sapi_header_op(
        op: sapi_header_op_enum,
        arg: *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn sapi_send_headers() -> ::core::ffi::c_int;
    fn sapi_getenv(
        name: *const ::core::ffi::c_char,
        name_len: size_t,
    ) -> *mut ::core::ffi::c_char;
    static mut zend_ce_exception: *mut zend_class_entry;
    fn zend_throw_exception_ex(
        exception_ce: *mut zend_class_entry,
        code: zend_long,
        format: *const ::core::ffi::c_char,
        ...
    ) -> *mut zend_object;
    static mut zend_ce_traversable: *mut zend_class_entry;
    static mut zend_ce_arrayaccess: *mut zend_class_entry;
    static mut zend_ce_countable: *mut zend_class_entry;
}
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
pub type __off64_t = ::core::ffi::c_long;
pub type __time_t = ::core::ffi::c_long;
pub type __blksize_t = ::core::ffi::c_long;
pub type __blkcnt_t = ::core::ffi::c_long;
pub type __syscall_slong_t = ::core::ffi::c_long;
pub type time_t = __time_t;
pub type timespec = php_zend_layout::Timespec;
pub type gid_t = __gid_t;
pub type mode_t = __mode_t;
pub type uid_t = __uid_t;
pub type ssize_t = isize;
pub type int64_t = __int64_t;
pub type __sigset_t = php_zend_layout::Sigset;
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
pub type _zend_object_handlers = php_zend_layout::NominalHandlers;
pub type zend_object_get_properties_for_t = php_zend_layout::NominalObjectGetPropertiesFor;
pub type zend_prop_purpose = _zend_prop_purpose;
pub type _zend_prop_purpose = ::core::ffi::c_uint;
pub const _ZEND_PROP_PURPOSE_NON_EXHAUSTIVE_ENUM: _zend_prop_purpose = 6;
pub const ZEND_PROP_PURPOSE_GET_OBJECT_VARS: _zend_prop_purpose = 5;
pub const ZEND_PROP_PURPOSE_JSON: _zend_prop_purpose = 4;
pub const ZEND_PROP_PURPOSE_VAR_EXPORT: _zend_prop_purpose = 3;
pub const ZEND_PROP_PURPOSE_SERIALIZE: _zend_prop_purpose = 2;
pub const ZEND_PROP_PURPOSE_ARRAY_CAST: _zend_prop_purpose = 1;
pub const ZEND_PROP_PURPOSE_DEBUG: _zend_prop_purpose = 0;
pub type zend_object = php_zend_layout::NominalObject;
pub type _zend_object = php_zend_layout::NominalObject;
pub type zval = php_zend_layout::NominalZval;
pub type _zval_struct = php_zend_layout::NominalZval;
pub type C2RustUnnamed = php_zend_layout::ZvalU2;
pub type C2RustUnnamed_0 = php_zend_layout::ZvalU1;
pub type C2RustUnnamed_1 = php_zend_layout::ZvalU1V;
pub type C2RustUnnamed_2 = php_zend_layout::ZvalU1Extra;
pub type zend_value = php_zend_layout::NominalZendValue;
pub type _zend_value = php_zend_layout::NominalZendValue;
pub type C2RustUnnamed_3 = php_zend_layout::ZendValueWw;
pub type zend_function = php_zend_layout::NominalFunction;
pub type _zend_function = php_zend_layout::NominalFunction;
pub type zend_internal_function = php_zend_layout::NominalInternalFunction;
pub type _zend_internal_function = php_zend_layout::NominalInternalFunction;
pub type zend_frameless_function_info = php_zend_layout::ZendFramelessFunctionInfo;
pub type _zend_module_entry = php_zend_layout::NominalModuleEntry;
pub type zend_module_entry = php_zend_layout::NominalModuleEntry;
pub type _zend_function_entry = php_zend_layout::NominalFunctionEntry;
pub type _zend_internal_arg_info = php_zend_layout::NominalInternalArgInfo;
pub type zend_type = php_zend_layout::ZendType;
pub type zif_handler = php_zend_layout::NominalZifHandler;
pub type zend_execute_data = php_zend_layout::NominalExecuteData;
pub type _zend_execute_data = php_zend_layout::NominalExecuteData;
pub type zend_array = php_zend_layout::NominalArray;
pub type _zend_array = php_zend_layout::NominalArray;
pub type dtor_func_t = php_zend_layout::NominalDtorFunc;
pub type C2RustUnnamed_4 = php_zend_layout::NominalArrayData;
pub type Bucket = php_zend_layout::NominalBucket;
pub type _Bucket = php_zend_layout::NominalBucket;
pub type zend_string = _zend_string;
pub type _zend_string = php_zend_layout::ZendString;
pub type zend_refcounted_h = _zend_refcounted_h;
pub type _zend_refcounted_h = php_zend_layout::ZendRefcountedH;
pub type C2RustUnnamed_5 = php_zend_layout::GcHeaderU;
pub type C2RustUnnamed_6 = php_zend_layout::ZendArrayU;
pub type C2RustUnnamed_7 = php_zend_layout::ZendArrayUV;
pub type zend_op = php_zend_layout::NominalOp;
pub type _zend_op = php_zend_layout::NominalOp;
pub type znode_op = _znode_op;
pub type _znode_op = php_zend_layout::ZnodeOp;
pub type zend_vm_opcode_handler_t = *const ::core::ffi::c_void;
pub type _zend_module_dep = php_zend_layout::ZendModuleDep;
pub type _zend_ini_entry = php_zend_layout::ZendIniEntry<zend_string>;
pub type zend_ini_entry_def = _zend_ini_entry_def;
pub type _zend_ini_entry_def = php_zend_layout::ZendIniEntryDef<zend_ini_entry, zend_string>;
pub type zend_ini_entry = _zend_ini_entry;
pub type zend_property_info = php_zend_layout::NominalPropertyInfo;
pub type _zend_property_info = php_zend_layout::NominalPropertyInfo;
pub type zend_class_entry = php_zend_layout::NominalClassEntry;
pub type _zend_class_entry = php_zend_layout::NominalClassEntry;
pub type C2RustUnnamed_8 = php_zend_layout::NominalClassInfo;
pub type C2RustUnnamed_9 = php_zend_layout::NominalClassInfoInternal;
pub type C2RustUnnamed_10 = php_zend_layout::NominalClassInfoUser;
pub type HashTable = php_zend_layout::NominalArray;
pub type zend_trait_precedence = php_zend_layout::NominalTraitPrecedence;
pub type _zend_trait_precedence = php_zend_layout::NominalTraitPrecedence;
pub type zend_trait_method_reference = php_zend_layout::NominalTraitMethodReference;
pub type _zend_trait_method_reference = php_zend_layout::NominalTraitMethodReference;
pub type zend_trait_alias = php_zend_layout::NominalTraitAlias;
pub type _zend_trait_alias = php_zend_layout::NominalTraitAlias;
pub type zend_class_name = php_zend_layout::NominalClassName;
pub type _zend_class_name = php_zend_layout::NominalClassName;
pub type C2RustUnnamed_11 = php_zend_layout::NominalClassInterfaces;
pub type zend_unserialize_data = _zend_unserialize_data;
pub type zend_serialize_data = _zend_serialize_data;
pub type zend_object_iterator = php_zend_layout::NominalObjectIterator;
pub type _zend_object_iterator = php_zend_layout::NominalObjectIterator;
pub type zend_object_iterator_funcs = php_zend_layout::NominalObjectIteratorFuncs;
pub type _zend_object_iterator_funcs = php_zend_layout::NominalObjectIteratorFuncs;
pub type C2RustUnnamed_12 = php_zend_layout::NominalClassCreateObject;
pub type zend_class_arrayaccess_funcs = php_zend_layout::NominalClassArrayAccessFuncs;
pub type _zend_class_arrayaccess_funcs = php_zend_layout::NominalClassArrayAccessFuncs;
pub type zend_class_iterator_funcs = php_zend_layout::NominalClassIteratorFuncs;
pub type _zend_class_iterator_funcs = php_zend_layout::NominalClassIteratorFuncs;
pub type zend_object_handlers = php_zend_layout::NominalHandlers;
pub type zend_inheritance_cache_entry = php_zend_layout::NominalInheritanceCacheEntry;
pub type _zend_inheritance_cache_entry = php_zend_layout::NominalInheritanceCacheEntry;
pub type zend_error_info = php_zend_layout::NominalErrorInfo;
pub type _zend_error_info = php_zend_layout::NominalErrorInfo;
pub type zend_class_dependency = php_zend_layout::NominalClassDependency;
pub type _zend_class_dependency = php_zend_layout::NominalClassDependency;
pub type zend_class_mutable_data = php_zend_layout::NominalClassMutableData;
pub type _zend_class_mutable_data = php_zend_layout::NominalClassMutableData;
pub type C2RustUnnamed_13 = php_zend_layout::NominalClassParent;
pub type zend_internal_arg_info = php_zend_layout::NominalInternalArgInfo;
pub type zend_op_array = php_zend_layout::NominalOpArray;
pub type _zend_op_array = php_zend_layout::NominalOpArray;
pub type zend_try_catch_element = _zend_try_catch_element;
pub type _zend_try_catch_element = php_zend_layout::ZendTryCatchElement;
pub type zend_live_range = _zend_live_range;
pub type _zend_live_range = php_zend_layout::ZendLiveRange;
pub type zend_arg_info = php_zend_layout::NominalArgInfo;
pub type _zend_arg_info = php_zend_layout::NominalArgInfo;
pub type C2RustUnnamed_14 = php_zend_layout::NominalFunctionCommon;
pub type zend_ast_ref = _zend_ast_ref;
pub type _zend_ast_ref = php_zend_layout::ZendAstRef;
pub type zend_reference = php_zend_layout::NominalReference;
pub type _zend_reference = php_zend_layout::NominalReference;
pub type zend_property_info_source_list = php_zend_layout::NominalPropertyInfoSourceList;
pub type zend_resource = _zend_resource;
pub type _zend_resource = php_zend_layout::ZendResource;
pub type zend_refcounted = _zend_refcounted;
pub type _zend_refcounted = php_zend_layout::ZendRefcounted;
pub type zend_object_compare_t = php_zend_layout::NominalObjectCompare;
pub type zend_object_do_operation_t = php_zend_layout::NominalObjectDoOperation;
pub type zend_object_get_gc_t = php_zend_layout::NominalObjectGetGc;
pub type zend_object_get_closure_t = php_zend_layout::NominalObjectGetClosure;
pub type zend_object_get_debug_info_t = php_zend_layout::NominalObjectGetDebugInfo;
pub type zend_object_count_elements_t = php_zend_layout::NominalObjectCountElements;
pub type zend_object_cast_t = php_zend_layout::NominalObjectCastObject;
pub type zend_object_get_class_name_t = php_zend_layout::NominalObjectGetClassName;
pub type zend_object_get_constructor_t = php_zend_layout::NominalObjectGetConstructor;
pub type zend_object_get_method_t = php_zend_layout::NominalObjectGetMethod;
pub type zend_object_get_properties_t = php_zend_layout::NominalObjectGetProperties;
pub type zend_object_unset_dimension_t = php_zend_layout::NominalObjectUnsetDimension;
pub type zend_object_has_dimension_t = php_zend_layout::NominalObjectHasDimension;
pub type zend_object_unset_property_t = php_zend_layout::NominalObjectUnsetProperty;
pub type zend_object_has_property_t = php_zend_layout::NominalObjectHasProperty;
pub type zend_object_get_property_ptr_ptr_t = php_zend_layout::NominalObjectGetPropertyPtrPtr;
pub type zend_object_write_dimension_t = php_zend_layout::NominalObjectWriteDimension;
pub type zend_object_read_dimension_t = php_zend_layout::NominalObjectReadDimension;
pub type zend_object_write_property_t = php_zend_layout::NominalObjectWriteProperty;
pub type zend_object_read_property_t = php_zend_layout::NominalObjectReadProperty;
pub type zend_object_clone_obj_with_t = php_zend_layout::NominalObjectCloneObjWith;
pub type zend_object_clone_obj_t = php_zend_layout::NominalObjectCloneObj;
pub type zend_object_dtor_obj_t = php_zend_layout::NominalObjectDtorObj;
pub type zend_object_free_obj_t = php_zend_layout::NominalObjectFreeObj;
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
pub type llist_dtor_func_t = php_zend_layout::LlistDtorFuncT;
pub type _zend_llist = php_zend_layout::ZendLlist;
pub type zend_llist = _zend_llist;
pub type zend_get_gc_buffer = php_zend_layout::ZendGetGcBuffer<zval>;
pub type zend_string_init_interned_func_t = php_zend_layout::ZendStringInitInternedFuncT<zend_string>;
pub type apply_func_arg_t = php_zend_layout::ApplyFuncArgT<zval>;
pub type stat = php_zend_layout::Stat;
pub type zend_stream_fsizer_t = php_zend_layout::ZendStreamFsizerT;
pub type zend_stream_reader_t = php_zend_layout::ZendStreamReaderT;
pub type zend_stream_closer_t = php_zend_layout::ZendStreamCloserT;
pub type _zend_stream = php_zend_layout::ZendStream;
pub type zend_stream = _zend_stream;
pub type _zend_file_handle = php_zend_layout::ZendFileHandle<C2RustUnnamed_15, zend_string>;
pub type C2RustUnnamed_15 = php_zend_layout::C2rustunnamed15<FILE, zend_stream>;
pub type zend_file_handle = _zend_file_handle;
pub type zend_stat_t = stat;
pub type smart_str = php_zend_layout::SmartStr<zend_string>;
pub type zend_error_handling_t = ::core::ffi::c_uint;
pub const EH_THROW: zend_error_handling_t = 1;
pub const EH_NORMAL: zend_error_handling_t = 0;
pub type _zend_lazy_objects_store = php_zend_layout::ZendLazyObjectsStore<HashTable>;
pub type zend_lazy_objects_store = _zend_lazy_objects_store;
pub type _zend_fcall_info = php_zend_layout::ZendFcallInfo<zval, zend_object, HashTable>;
pub type zend_fcall_info = _zend_fcall_info;
pub type _zend_fcall_info_cache = php_zend_layout::ZendFcallInfoCache<zend_function, zend_class_entry, zend_object>;
pub type zend_fcall_info_cache = _zend_fcall_info_cache;
pub type zend_strtod_bigint = _zend_strtod_bigint;
pub type _zend_strtod_state = php_zend_layout::ZendStrtodState<zend_strtod_bigint>;
pub type zend_strtod_state = _zend_strtod_state;
pub type _zend_class_constant = php_zend_layout::ZendClassConstant<zval, zend_string, HashTable, zend_class_entry, zend_type>;
pub type zend_class_constant = _zend_class_constant;
pub type __jmp_buf = [::core::ffi::c_long; 8];
pub type __jmp_buf_tag = php_zend_layout::JmpBufTag;
pub type sigjmp_buf = [__jmp_buf_tag; 1];
pub type zend_stack = _zend_stack;
pub type _zend_stack = php_zend_layout::ZendStack;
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
pub type zend_function_entry = php_zend_layout::NominalFunctionEntry;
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
// Hand-written bitfield accessors (round 509): c2rust-bitfields derive dropped, layout mirrors C.
pub type php_stream_wrapper = _php_stream_wrapper;
pub type _php_stream_wrapper = php_zend_layout::PhpStreamWrapper<zval, zend_resource, zend_string, ssize_t>;
pub type php_stream_wrapper_ops = _php_stream_wrapper_ops;
pub type _php_stream_wrapper_ops = php_zend_layout::PhpStreamWrapperOps<zval, zend_resource, zend_string, ssize_t>;
pub type php_stream_context = _php_stream_context;
pub type _php_stream_context = php_zend_layout::PhpStreamContext<zval, zend_resource, ssize_t>;
pub type php_stream_notifier = _php_stream_notifier;
pub type _php_stream_notifier = php_zend_layout::PhpStreamNotifier<zval, zend_resource, ssize_t>;
pub type php_stream_notification_func = php_zend_layout::PhpStreamNotificationFunc<php_stream_context>;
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
pub type _php_stream_dirent = php_zend_layout::PhpStreamDirent;
pub type php_stream_dirent = _php_stream_dirent;
pub type _php_core_globals = php_zend_layout::PhpCoreGlobals<zend_string, HashTable, zval>;
pub type arg_separators = _arg_separators;
pub type _arg_separators = php_zend_layout::ArgSeparators<zend_string>;
pub type _cwd_state = php_zend_layout::CwdState;
pub type cwd_state = _cwd_state;
pub type verify_path_func = php_zend_layout::VerifyPathFunc<cwd_state>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _spl_filesystem_object {
    pub oth: *mut ::core::ffi::c_void,
    pub oth_handler: *const spl_other_handler,
    pub path: *mut zend_string,
    pub orig_path: *mut zend_string,
    pub file_name: *mut zend_string,
    pub type_0: SPL_FS_OBJ_TYPE,
    pub flags: zend_long,
    pub file_class: *mut zend_class_entry,
    pub info_class: *mut zend_class_entry,
    pub u: C2RustUnnamed_16,
    pub std: zend_object,
}
pub type C2RustUnnamed_16 = php_zend_layout::C2rustunnamed16V23<C2RustUnnamed_18, C2RustUnnamed_17>;
pub type C2RustUnnamed_17 = php_zend_layout::C2rustunnamed17V16<zend_string, zval, php_stream, php_stream_context, zend_function>;
pub type C2RustUnnamed_18 = php_zend_layout::C2rustunnamed18V13<zend_string, php_stream, zend_function, php_stream_dirent>;
pub type SPL_FS_OBJ_TYPE = ::core::ffi::c_uint;
pub const SPL_FS_FILE: SPL_FS_OBJ_TYPE = 2;
pub const SPL_FS_DIR: SPL_FS_OBJ_TYPE = 1;
pub const SPL_FS_INFO: SPL_FS_OBJ_TYPE = 0;
pub type spl_other_handler = _spl_other_handler;
pub type _spl_other_handler = php_zend_layout::SplOtherHandler<spl_foreign_dtor_t, spl_foreign_clone_t>;
pub type spl_foreign_clone_t = php_zend_layout::SplForeignCloneT<spl_filesystem_object>;
pub type spl_filesystem_object = _spl_filesystem_object;
pub type spl_foreign_dtor_t = php_zend_layout::SplForeignDtorT<spl_filesystem_object>;
pub type _phar_entry_fp = php_zend_layout::PharEntryFp<php_stream, phar_entry_fp_info>;
pub type phar_entry_fp_info = _phar_entry_fp_info;
pub type _phar_entry_fp_info = php_zend_layout::PharEntryFpInfo<phar_fp_type>;
pub type phar_fp_type = ::core::ffi::c_uint;
pub const PHAR_TMP: phar_fp_type = 3;
pub const PHAR_MOD: phar_fp_type = 2;
pub const PHAR_UFP: phar_fp_type = 1;
pub const PHAR_FP: phar_fp_type = 0;
pub type phar_entry_fp = _phar_entry_fp;
pub type _phar_archive_data = php_zend_layout::PharArchiveData<HashTable, php_stream, phar_metadata_tracker>;
// Hand-written bitfield accessors (round 509): c2rust-bitfields derive dropped, layout mirrors C.
pub type phar_metadata_tracker = _phar_metadata_tracker;
pub type _phar_metadata_tracker = php_zend_layout::PharMetadataTracker<zend_string, zval>;
pub type phar_archive_data = _phar_archive_data;
pub type _zend_phar_globals = php_zend_layout::ZendPharGlobals<zend_string, HashTable, phar_entry_fp, zif_handler, phar_archive_data>;
pub type zend_phar_globals = _zend_phar_globals;
#[derive(Copy, Clone)]
#[repr(C)]
pub union _phar_archive_object {
    pub spl: spl_filesystem_object,
    pub archive: *mut phar_archive_data,
}
pub type phar_archive_object = _phar_archive_object;
#[derive(Copy, Clone)]
#[repr(C)]
pub union _phar_entry_object {
    pub spl: spl_filesystem_object,
    pub entry: *mut phar_entry_info,
}
pub type phar_entry_info = _phar_entry_info;
pub type _phar_entry_info = php_zend_layout::PharEntryInfo<zend_string, phar_metadata_tracker, phar_fp_type, php_stream, phar_archive_data>;
// Hand-written bitfield accessors (round 509): c2rust-bitfields derive dropped, layout mirrors C.
pub type phar_entry_object = _phar_entry_object;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _phar_mime_type {
    pub mime: *mut ::core::ffi::c_char,
    pub len: uint32_t,
    pub type_0: ::core::ffi::c_char,
}
pub type phar_mime_type = _phar_mime_type;
pub type _phar_entry_data = php_zend_layout::PharEntryData<phar_archive_data, php_stream, zend_off_t, phar_entry_info>;
pub type phar_entry_data = _phar_entry_data;
pub type php_serialize_data_t = *mut php_serialize_data;
pub type php_basic_globals = _php_basic_globals;
pub type _php_basic_globals = php_zend_layout::PhpBasicGlobals<C2RustUnnamed_20, C2RustUnnamed_19, zend_string, zval, HashTable, zend_fcall_info, zend_fcall_info_cache, zend_llist, time_t, php_stream_statbuf, url_adapt_state_ex_t>;
pub type url_adapt_state_ex_t = php_zend_layout::UrlAdaptStateEx<HashTable, smart_str>;
pub type C2RustUnnamed_19 = php_zend_layout::C2rustunnamed19V9<php_unserialize_data>;
pub type C2RustUnnamed_20 = php_zend_layout::C2rustunnamed20V8<php_serialize_data>;
pub type sapi_header_line = php_zend_layout::SapiHeaderLine<C2RustUnnamed_21>;
pub type C2RustUnnamed_21 = php_zend_layout::C2rustunnamed21V14;
pub type sapi_header_op_enum = ::core::ffi::c_uint;
pub const SAPI_HEADER_SET_STATUS: sapi_header_op_enum = 5;
pub const SAPI_HEADER_DELETE_ALL: sapi_header_op_enum = 4;
pub const SAPI_HEADER_DELETE_PREFIX: sapi_header_op_enum = 3;
pub const SAPI_HEADER_DELETE: sapi_header_op_enum = 2;
pub const SAPI_HEADER_ADD: sapi_header_op_enum = 1;
pub const SAPI_HEADER_REPLACE: sapi_header_op_enum = 0;
pub type zend_syntax_highlighter_ini = _zend_syntax_highlighter_ini;
pub type _zend_syntax_highlighter_ini = php_zend_layout::ZendSyntaxHighlighterIni;
pub type sapi_request_info = php_zend_layout::SapiRequestInfo<_php_stream, sapi_post_entry>;
pub type sapi_post_entry = _sapi_post_entry;
pub type _sapi_post_entry = php_zend_layout::SapiPostEntry;
pub type sapi_globals_struct = _sapi_globals_struct;
pub type _sapi_globals_struct = php_zend_layout::SapiGlobals<sapi_request_info, sapi_headers_struct, zend_stat_t, HashTable, zval, zend_fcall_info_cache, sapi_request_parse_body_context>;
pub type sapi_request_parse_body_context = php_zend_layout::SapiRequestParseBodyContext<C2RustUnnamed_22>;
pub type C2RustUnnamed_22 = php_zend_layout::C2rustunnamed22V12;
pub type sapi_headers_struct = php_zend_layout::SapiHeaders<zend_llist>;
pub type sapi_module_struct = _sapi_module_struct;
pub type _sapi_module_struct = php_zend_layout::SapiModuleStruct<zval, HashTable, zend_stat_t, sapi_header_struct, sapi_header_op_enum, sapi_headers_struct, zend_result, uid_t, gid_t, zend_function_entry>;
pub type sapi_header_struct = php_zend_layout::SapiHeader;
pub const pcr_is_ok: phar_path_check_result = 1;
pub type phar_path_check_result = ::core::ffi::c_uint;
pub const pcr_err_empty_entry: phar_path_check_result = 8;
pub const pcr_err_illegal_char: phar_path_check_result = 7;
pub const pcr_err_star: phar_path_check_result = 6;
pub const pcr_err_back_slash: phar_path_check_result = 5;
pub const pcr_err_curr_dir: phar_path_check_result = 4;
pub const pcr_err_up_dir: phar_path_check_result = 3;
pub const pcr_err_double_slash: phar_path_check_result = 2;
pub const pcr_use_query: phar_path_check_result = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct phar_compression_args {
    pub compress: uint32_t,
    pub error: *mut ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _phar_t {
    pub p: *mut phar_archive_object,
    pub c: *mut zend_class_entry,
    pub base: *mut zend_string,
    pub ret: *mut zval,
    pub fp: *mut php_stream,
    pub count: ::core::ffi::c_int,
}
pub type spl_iterator_apply_func_t = php_zend_layout::OptExternFn2<*mut zend_object_iterator, *mut ::core::ffi::c_void, ::core::ffi::c_int>;
pub const SEEK_SET: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const _ZEND_TYPE_NULLABLE_BIT: ::core::ffi::c_uint = 0x2 as ::core::ffi::c_uint;
pub const IS_UNDEF: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_FALSE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const IS_TRUE: ::core::ffi::c_int = 3;
pub const IS_LONG: ::core::ffi::c_int = 4;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const IS_OBJECT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const IS_RESOURCE: ::core::ffi::c_int = 9;
pub const IS_INDIRECT: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
pub const IS_PTR: ::core::ffi::c_int = 13 as ::core::ffi::c_int;
use php_zend_helpers::zval_get_type;

pub const Z_TYPE_FLAGS_MASK: ::core::ffi::c_int = 0xff00 as ::core::ffi::c_int;
pub const Z_TYPE_FLAGS_SHIFT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const GC_FLAGS_MASK: ::core::ffi::c_int = 0x3f0 as ::core::ffi::c_int;
pub const GC_FLAGS_SHIFT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
use php_zend_helpers::zval_gc_flags;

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
pub const IS_RESOURCE_EX: ::core::ffi::c_int = IS_RESOURCE
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT;
pub const IS_STR_INTERNED: ::core::ffi::c_int = GC_IMMUTABLE;
pub const IS_STR_PERSISTENT: ::core::ffi::c_int = GC_PERSISTENT;
use php_zend_helpers::zend_gc_refcount;

use php_zend_helpers::zend_gc_set_refcount;

use php_zend_helpers::zend_gc_addref;

use php_zend_helpers::zend_gc_try_delref;

use php_zend_helpers::zend_gc_delref;

use php_zend_helpers::zval_delref_p;

pub const ZEND_ACC_PUBLIC: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_int;
pub const ZEND_CALL_FRAME_SLOT: ::core::ffi::c_int = (::core::mem::size_of::<
    zend_execute_data,
>() as ::core::ffi::c_ulong)
    .wrapping_add(::core::mem::size_of::<zval>() as ::core::ffi::c_ulong)
    .wrapping_sub(1 as ::core::ffi::c_ulong)
    .wrapping_div(::core::mem::size_of::<zval>() as ::core::ffi::c_ulong)
    as ::core::ffi::c_int;
pub const ZEND_REQUIRE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 3 as ::core::ffi::c_int;
pub const ZEND_PARSE_PARAMS_QUIET: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_int;
use php_zend_helpers::add_assoc_str;

use php_zend_helpers::add_assoc_string;

use php_zend_helpers::add_assoc_stringl;

use php_zend_helpers::zend_call_known_instance_method;

use php_zend_helpers::zend_call_known_instance_method_with_1_params;

use php_zend_helpers::zend_str_has_nul_byte;

pub const ZPP_ERROR_OK: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZPP_ERROR_FAILURE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZPP_ERROR_WRONG_ARG: ::core::ffi::c_int = 9 as ::core::ffi::c_int;
use php_zend_helpers::zend_parse_arg_bool_ex;

use php_zend_helpers::zend_parse_arg_bool;

use php_zend_helpers::zend_parse_arg_str_ex;

use php_zend_helpers::zend_parse_arg_str;

use php_zend_helpers::zend_parse_arg_path_str;

use php_zend_helpers::zend_parse_arg_path;

use php_zend_helpers::zend_parse_arg_array_ht;

use php_zend_helpers::zend_parse_arg_array_ht_or_str;

use php_zend_helpers::instanceof_function;

use php_zend_helpers::zend_memrchr;

use php_zend_helpers::zend_string_falloc;

use php_zend_helpers::zend_string_alloc;

use php_zend_helpers::zend_string_init;

use php_zend_helpers::zend_string_copy;

use php_zend_helpers::zend_string_free;

use php_zend_helpers::zend_string_efree;

use php_zend_helpers::zend_string_release;

use php_zend_helpers::zend_string_release_ex;

use php_zend_helpers::zend_string_equals_cstr;

use php_zend_helpers::zend_string_starts_with_cstr;

#[inline(always)]
unsafe fn zend_string_starts_with(
    mut str: *const zend_string,
    mut prefix: *const zend_string,
) -> bool {
    return zend_string_starts_with_cstr(
        str,
        &raw const (*prefix).val as *const ::core::ffi::c_char,
        (*prefix).len,
    );
}
use php_zend_helpers::zend_string_starts_with_cstr_ci;

pub const PHP_STREAM_FREE_CALL_DTOR: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const PHP_STREAM_FREE_RELEASE_STREAM: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const PHP_STREAM_FREE_CLOSE: ::core::ffi::c_int = PHP_STREAM_FREE_CALL_DTOR
    | PHP_STREAM_FREE_RELEASE_STREAM;
pub const REPORT_ERRORS: ::core::ffi::c_int = 0x8 as ::core::ffi::c_int;
pub const HASH_FLAG_PACKED: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 2 as ::core::ffi::c_int;
pub const HASH_FLAG_UNINITIALIZED: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 3 as ::core::ffi::c_int;
pub const ZEND_HASH_APPLY_KEEP: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZEND_HASH_APPLY_STOP: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_int;
use php_zend_helpers::zend_hash_exists;

use php_zend_helpers::zend_hash_str_exists;

use php_zend_helpers::zend_hash_num_elements;

use php_zend_helpers::zend_hash_add_ptr;

use php_zend_helpers::zend_hash_str_add_ptr;

use php_zend_helpers::zend_hash_str_update_ptr;

use php_zend_helpers::zend_hash_add_mem;

use php_zend_helpers::zend_hash_find_ptr;

use php_zend_helpers::zend_hash_str_find_ptr;

pub const S_IFDIR: ::core::ffi::c_int = __S_IFDIR;
pub const DEFAULT_SLASH: ::core::ffi::c_int = '/' as i32;
pub const CWD_EXPAND: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const SPL_FILE_DIR_SKIPDOTS: ::core::ffi::c_int = 0x1000 as ::core::ffi::c_int;
pub const SPL_FILE_DIR_UNIXPATHS: ::core::ffi::c_int = 0x2000 as ::core::ffi::c_int;
pub const PHAR_FILE_COMPRESSION_MASK: ::core::ffi::c_int = 0xf00000
    as ::core::ffi::c_int;
pub const PHAR_FILE_COMPRESSED_NONE: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const PHAR_FILE_COMPRESSED_GZ: ::core::ffi::c_int = 0x100000 as ::core::ffi::c_int;
pub const PHAR_FILE_COMPRESSED_BZ2: ::core::ffi::c_int = 0x200000 as ::core::ffi::c_int;
pub const PHAR_ENT_COMPRESSION_MASK: ::core::ffi::c_int = 0xf000 as ::core::ffi::c_int;
pub const PHAR_ENT_COMPRESSED_NONE: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const PHAR_ENT_PERM_MASK: ::core::ffi::c_int = 0x1ff as ::core::ffi::c_int;
pub const PHAR_FORMAT_SAME: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const PHAR_FORMAT_PHAR: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const PHAR_FORMAT_TAR: ::core::ffi::c_int = 2;
pub const PHAR_FORMAT_ZIP: ::core::ffi::c_int = 3;
pub const TAR_FILE: ::core::ffi::c_int = '0' as i32;
pub const TAR_DIR: ::core::ffi::c_int = '5' as i32;
pub const PHAR_MUNG_PHP_SELF: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_int;
pub const PHAR_MUNG_REQUEST_URI: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_int;
pub const PHAR_MUNG_SCRIPT_NAME: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 2 as ::core::ffi::c_int;
pub const PHAR_MUNG_SCRIPT_FILENAME: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 3 as ::core::ffi::c_int;
#[inline]
pub(crate) unsafe extern "C" fn phar_get_fp_type(
    mut entry: *const phar_entry_info,
) -> phar_fp_type {
    if (*entry).is_persistent() == 0 {
        return (*entry).fp_type;
    }
    return (*(*phar_globals.cached_fp.offset((*(*entry).phar).phar_pos as isize))
        .manifest
        .offset((*entry).manifest_pos as isize))
        .fp_type;
}
pub const PHAR_MIME_PHP: ::core::ffi::c_int = '\0' as i32;
pub const PHAR_MIME_PHPS: ::core::ffi::c_int = 1;
pub const PHAR_MIME_OTHER: ::core::ffi::c_int = 2;
use php_zend_helpers::phar_validate_alias;

use php_zend_helpers::phar_path_is_magic_phar_ex;

use crate::ext_phar_dirstream::phar_is_magic_phar as phar_is_magic_phar;
use php_zend_helpers::phar_set_inode;

static mut phar_ce_archive: *mut zend_class_entry = ::core::ptr::null::<
    zend_class_entry,
>() as *mut zend_class_entry;
static mut phar_ce_data: *mut zend_class_entry = ::core::ptr::null::<zend_class_entry>()
    as *mut zend_class_entry;
static mut phar_ce_PharException: *mut zend_class_entry = ::core::ptr::null::<
    zend_class_entry,
>() as *mut zend_class_entry;
static mut phar_ce_entry: *mut zend_class_entry = ::core::ptr::null::<zend_class_entry>()
    as *mut zend_class_entry;
unsafe fn phar_file_type(
    mut mimes: *mut HashTable,
    mut file: *mut ::core::ffi::c_char,
    mut mime_type: *mut *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut ext: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut mime: *mut phar_mime_type = ::core::ptr::null_mut::<phar_mime_type>();
    ext = strrchr(file, '.' as i32);
    if php_zend_type_core::ptr_is_absent(ext.is_null()) {
        *mime_type = b"text/plain\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char;
        return PHAR_MIME_OTHER;
    }
    ext = ext.offset(1);
    mime = zend_hash_str_find_ptr(mimes, ext, strlen(ext)) as *mut phar_mime_type;
    if php_zend_type_core::ptr_is_absent(mime.is_null()) {
        *mime_type = b"application/octet-stream\0" as *const u8
            as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
        return PHAR_MIME_OTHER;
    }
    *mime_type = (*mime).mime;
    return (*mime).type_0 as ::core::ffi::c_int;
}
unsafe fn phar_mung_server_vars(
    mut fname: *mut ::core::ffi::c_char,
    mut entry: *mut ::core::ffi::c_char,
    mut entry_len: size_t,
    mut basename: *mut ::core::ffi::c_char,
    mut request_uri_len: size_t,
) {
    let mut _SERVER: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut stuff: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut path_info: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut basename_len: size_t = strlen(basename);
    let mut code: size_t = 0;
    let mut temp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    if zval_get_type(
        (&raw mut core_globals.http_globals as *mut zval)
            .offset(3 as ::core::ffi::c_int as isize) as *mut zval,
    ) as ::core::ffi::c_int == IS_UNDEF
    {
        return;
    }
    _SERVER = core_globals.http_globals[3 as ::core::ffi::c_int as usize].value.arr
        as *mut HashTable;
    stuff = zend_hash_str_find(
        _SERVER,
        b"PATH_INFO\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) as *mut zval;
    if php_zend_type_core::ptr_is_present(stuff.is_null()) {
        path_info = &raw mut (*(*stuff).value.str_0).val as *mut ::core::ffi::c_char;
        code = (*(*stuff).value.str_0).len;
        if code > entry_len
            && memcmp(
                path_info as *const ::core::ffi::c_void,
                entry as *const ::core::ffi::c_void,
                entry_len,
            ) == 0
        {
            let mut __z: *mut zval = &raw mut temp;
            let mut __s: *mut zend_string = (*stuff).value.str_0 as *mut zend_string;
            (*__z).value.str_0 = __s as *mut zend_string;
            (*__z).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t)
            {
                IS_INTERNED_STRING_EX
            } else {
                IS_STRING_EX
            }) as uint32_t;
            let mut __z_0: *mut zval = stuff;
            let mut __s_0: *mut zend_string = zend_string_init(
                path_info.offset(entry_len as isize),
                request_uri_len,
                false,
            ) as *mut zend_string;
            (*__z_0).value.str_0 = __s_0 as *mut zend_string;
            (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
            zend_hash_str_update(
                _SERVER,
                b"PHAR_PATH_INFO\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
                    .wrapping_sub(1 as size_t),
                &raw mut temp,
            );
        }
    }
    stuff = zend_hash_str_find(
        _SERVER,
        b"PATH_TRANSLATED\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) as *mut zval;
    if php_zend_type_core::ptr_is_present(stuff.is_null()) {
        let mut str: *mut zend_string = zend_strpprintf(
            4096 as size_t,
            b"phar://%s%s\0" as *const u8 as *const ::core::ffi::c_char,
            fname,
            entry,
        );
        let mut __z_1: *mut zval = &raw mut temp;
        let mut __s_1: *mut zend_string = (*stuff).value.str_0 as *mut zend_string;
        (*__z_1).value.str_0 = __s_1 as *mut zend_string;
        (*__z_1).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s_1).gc.u.type_info), IS_STR_INTERNED as uint32_t)
        {
            IS_INTERNED_STRING_EX
        } else {
            IS_STRING_EX
        }) as uint32_t;
        let mut __z_2: *mut zval = stuff;
        let mut __s_2: *mut zend_string = str;
        (*__z_2).value.str_0 = __s_2 as *mut zend_string;
        (*__z_2).u1.type_info = IS_STRING_EX as uint32_t;
        zend_hash_str_update(
            _SERVER,
            b"PHAR_PATH_TRANSLATED\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as size_t)
                .wrapping_sub(1 as size_t),
            &raw mut temp,
        );
    }
    if php_zend_type_core::value_is_zero(phar_globals.phar_SERVER_mung_list) {
        return;
    }
    if php_zend_type_core::flags_any_set(phar_globals.phar_SERVER_mung_list, PHAR_MUNG_REQUEST_URI) {
        stuff = zend_hash_str_find(
            _SERVER,
            b"REQUEST_URI\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as *mut zval;
        if php_zend_type_core::ptr_is_present(stuff.is_null()) {
            path_info = &raw mut (*(*stuff).value.str_0).val as *mut ::core::ffi::c_char;
            code = (*(*stuff).value.str_0).len;
            if code > basename_len
                && memcmp(
                    path_info as *const ::core::ffi::c_void,
                    basename as *const ::core::ffi::c_void,
                    basename_len,
                ) == 0
            {
                let mut __z_3: *mut zval = &raw mut temp;
                let mut __s_3: *mut zend_string = (*stuff).value.str_0
                    as *mut zend_string;
                (*__z_3).value.str_0 = __s_3 as *mut zend_string;
                (*__z_3).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s_3).gc.u.type_info), IS_STR_INTERNED as uint32_t)
                {
                    IS_INTERNED_STRING_EX
                } else {
                    IS_STRING_EX
                }) as uint32_t;
                let mut __z_4: *mut zval = stuff;
                let mut __s_4: *mut zend_string = zend_string_init(
                    path_info.offset(basename_len as isize),
                    code.wrapping_sub(basename_len),
                    false,
                ) as *mut zend_string;
                (*__z_4).value.str_0 = __s_4 as *mut zend_string;
                (*__z_4).u1.type_info = IS_STRING_EX as uint32_t;
                zend_hash_str_update(
                    _SERVER,
                    b"PHAR_REQUEST_URI\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
                        .wrapping_sub(1 as size_t),
                    &raw mut temp,
                );
            }
        }
    }
    if php_zend_type_core::flags_any_set(phar_globals.phar_SERVER_mung_list, PHAR_MUNG_PHP_SELF) {
        stuff = zend_hash_str_find(
            _SERVER,
            b"PHP_SELF\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as *mut zval;
        if php_zend_type_core::ptr_is_present(stuff.is_null()) {
            path_info = &raw mut (*(*stuff).value.str_0).val as *mut ::core::ffi::c_char;
            code = (*(*stuff).value.str_0).len;
            if code > basename_len
                && memcmp(
                    path_info as *const ::core::ffi::c_void,
                    basename as *const ::core::ffi::c_void,
                    basename_len,
                ) == 0
            {
                let mut __z_5: *mut zval = &raw mut temp;
                let mut __s_5: *mut zend_string = (*stuff).value.str_0
                    as *mut zend_string;
                (*__z_5).value.str_0 = __s_5 as *mut zend_string;
                (*__z_5).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s_5).gc.u.type_info), IS_STR_INTERNED as uint32_t)
                {
                    IS_INTERNED_STRING_EX
                } else {
                    IS_STRING_EX
                }) as uint32_t;
                let mut __z_6: *mut zval = stuff;
                let mut __s_6: *mut zend_string = zend_string_init(
                    path_info.offset(basename_len as isize),
                    code.wrapping_sub(basename_len),
                    false,
                ) as *mut zend_string;
                (*__z_6).value.str_0 = __s_6 as *mut zend_string;
                (*__z_6).u1.type_info = IS_STRING_EX as uint32_t;
                zend_hash_str_update(
                    _SERVER,
                    b"PHAR_PHP_SELF\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
                        .wrapping_sub(1 as size_t),
                    &raw mut temp,
                );
            }
        }
    }
    if php_zend_type_core::flags_any_set(phar_globals.phar_SERVER_mung_list, PHAR_MUNG_SCRIPT_NAME) {
        stuff = zend_hash_str_find(
            _SERVER,
            b"SCRIPT_NAME\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as *mut zval;
        if php_zend_type_core::ptr_is_present(stuff.is_null()) {
            let mut __z_7: *mut zval = &raw mut temp;
            let mut __s_7: *mut zend_string = (*stuff).value.str_0 as *mut zend_string;
            (*__z_7).value.str_0 = __s_7 as *mut zend_string;
            (*__z_7).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s_7).gc.u.type_info), IS_STR_INTERNED as uint32_t)
            {
                IS_INTERNED_STRING_EX
            } else {
                IS_STRING_EX
            }) as uint32_t;
            let mut __z_8: *mut zval = stuff;
            let mut __s_8: *mut zend_string = zend_string_init(
                entry,
                entry_len,
                false,
            ) as *mut zend_string;
            (*__z_8).value.str_0 = __s_8 as *mut zend_string;
            (*__z_8).u1.type_info = IS_STRING_EX as uint32_t;
            zend_hash_str_update(
                _SERVER,
                b"PHAR_SCRIPT_NAME\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
                    .wrapping_sub(1 as size_t),
                &raw mut temp,
            );
        }
    }
    if php_zend_type_core::flags_any_set(phar_globals.phar_SERVER_mung_list, PHAR_MUNG_SCRIPT_FILENAME) {
        stuff = zend_hash_str_find(
            _SERVER,
            b"SCRIPT_FILENAME\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as *mut zval;
        if php_zend_type_core::ptr_is_present(stuff.is_null()) {
            let mut str_0: *mut zend_string = zend_strpprintf(
                4096 as size_t,
                b"phar://%s%s\0" as *const u8 as *const ::core::ffi::c_char,
                fname,
                entry,
            );
            let mut __z_9: *mut zval = &raw mut temp;
            let mut __s_9: *mut zend_string = (*stuff).value.str_0 as *mut zend_string;
            (*__z_9).value.str_0 = __s_9 as *mut zend_string;
            (*__z_9).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s_9).gc.u.type_info), IS_STR_INTERNED as uint32_t)
            {
                IS_INTERNED_STRING_EX
            } else {
                IS_STRING_EX
            }) as uint32_t;
            let mut __z_10: *mut zval = stuff;
            let mut __s_10: *mut zend_string = str_0;
            (*__z_10).value.str_0 = __s_10 as *mut zend_string;
            (*__z_10).u1.type_info = IS_STRING_EX as uint32_t;
            zend_hash_str_update(
                _SERVER,
                b"PHAR_SCRIPT_FILENAME\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as size_t)
                    .wrapping_sub(1 as size_t),
                &raw mut temp,
            );
        }
    }
}
unsafe fn phar_file_action(
    mut phar: *mut phar_archive_data,
    mut info: *mut phar_entry_info,
    mut mime_type: *mut ::core::ffi::c_char,
    mut code: ::core::ffi::c_int,
    mut entry: *mut ::core::ffi::c_char,
    mut entry_len: size_t,
    mut arch: *mut ::core::ffi::c_char,
    mut basename: *mut ::core::ffi::c_char,
    mut ru: *mut ::core::ffi::c_char,
    mut ru_len: size_t,
) -> ::core::ffi::c_int {
    let mut name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut buf: [::core::ffi::c_char; 8192] = [0; 8192];
    let mut cwd: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut syntax_highlighter_ini: zend_syntax_highlighter_ini = _zend_syntax_highlighter_ini {
        highlight_html: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        highlight_comment: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        highlight_default: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        highlight_string: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        highlight_keyword: ::core::ptr::null_mut::<::core::ffi::c_char>(),
    };
    let mut ctr: sapi_header_line = sapi_header_line {
        line: ::core::ptr::null::<::core::ffi::c_char>(),
        line_len: 0,
        c2rust_unnamed: C2RustUnnamed_21 {
            response_code: 0,
        },
    };
    let mut got: size_t = 0;
    let mut dummy: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut name_len: size_t = 0;
    let mut file_handle: zend_file_handle = _zend_file_handle {
        handle: C2RustUnnamed_15 {
            fp: ::core::ptr::null_mut::<FILE>(),
        },
        filename: ::core::ptr::null_mut::<zend_string>(),
        opened_path: ::core::ptr::null_mut::<zend_string>(),
        type_0: 0,
        primary_script: false,
        in_list: false,
        buf: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        len: 0,
    };
    let mut new_op_array: *mut zend_op_array = ::core::ptr::null_mut::<zend_op_array>();
    let mut result: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut fp: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    let mut position: zend_off_t = 0;
    match code {
        PHAR_MIME_PHPS => {
            _efree(basename as *mut ::core::ffi::c_void);
            if *entry.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                == '/' as i32
            {
                zend_spprintf(
                    &raw mut name,
                    4096 as size_t,
                    b"phar://%s%s\0" as *const u8 as *const ::core::ffi::c_char,
                    arch,
                    entry,
                );
            } else {
                zend_spprintf(
                    &raw mut name,
                    4096 as size_t,
                    b"phar://%s/%s\0" as *const u8 as *const ::core::ffi::c_char,
                    arch,
                    entry,
                );
            }
            php_get_highlight_struct(&raw mut syntax_highlighter_ini);
            highlight_file(name, &raw mut syntax_highlighter_ini);
            _efree(name as *mut ::core::ffi::c_void);
            _zend_bailout(
                b"/home/hatch/workspace/php-src/ext/phar/phar_object.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                175 as uint32_t,
            );
        }
        PHAR_MIME_OTHER => {
            _efree(basename as *mut ::core::ffi::c_void);
            ctr.line_len = zend_spprintf(
                &raw mut ctr.line as *mut *mut ::core::ffi::c_char,
                0 as size_t,
                b"Content-type: %s\0" as *const u8 as *const ::core::ffi::c_char,
                mime_type,
            );
            sapi_header_op(
                SAPI_HEADER_REPLACE,
                &raw mut ctr as *mut ::core::ffi::c_void,
            );
            _efree(ctr.line as *mut ::core::ffi::c_void);
            ctr.line_len = zend_spprintf(
                &raw mut ctr.line as *mut *mut ::core::ffi::c_char,
                0 as size_t,
                b"Content-length: %u\0" as *const u8 as *const ::core::ffi::c_char,
                (*info).uncompressed_filesize,
            );
            sapi_header_op(
                SAPI_HEADER_REPLACE,
                &raw mut ctr as *mut ::core::ffi::c_void,
            );
            _efree(ctr.line as *mut ::core::ffi::c_void);
            if FAILURE as ::core::ffi::c_int == sapi_send_headers() {
                _zend_bailout(
                    b"/home/hatch/workspace/php-src/ext/phar/phar_object.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    187 as uint32_t,
                );
            }
            fp = phar_get_efp(info, 1 as ::core::ffi::c_int);
            if php_zend_type_core::ptr_is_absent(fp.is_null()) {
                let mut error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                    ::core::ffi::c_char,
                >();
                if phar_open_jit(phar, info, &raw mut error).is_null() {
                    if php_zend_type_core::ptr_is_present(error.is_null()) {
                        zend_throw_exception_ex(
                            phar_ce_PharException,
                            0 as zend_long,
                            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                            error,
                        );
                        _efree(error as *mut ::core::ffi::c_void);
                    }
                    return -(1 as ::core::ffi::c_int);
                }
                fp = phar_get_efp(info, 1 as ::core::ffi::c_int);
            }
            position = 0 as zend_off_t;
            phar_seek_efp(
                info,
                0 as zend_off_t,
                SEEK_SET,
                0 as zend_off_t,
                1 as ::core::ffi::c_int,
            );
            loop {
                got = _php_stream_read(
                    fp,
                    &raw mut buf as *mut ::core::ffi::c_char,
                    (if (8192 as zend_off_t)
                        < (*info).uncompressed_filesize as zend_off_t - position
                    {
                        8192 as zend_off_t
                    } else {
                        (*info).uncompressed_filesize as zend_off_t - position
                    }) as size_t,
                ) as size_t;
                if !(php_zend_type_core::value_is_positive(got)) {
                    continue;
                }
                php_output_write(&raw mut buf as *mut ::core::ffi::c_char, got);
                position = (position as size_t).wrapping_add(got) as zend_off_t
                    as zend_off_t;
                if position == (*info).uncompressed_filesize as zend_off_t {
                    break;
                }
            }
            _zend_bailout(
                b"/home/hatch/workspace/php-src/ext/phar/phar_object.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                218 as uint32_t,
            );
        }
        PHAR_MIME_PHP => {
            if php_zend_type_core::ptr_is_present(basename.is_null()) {
                phar_mung_server_vars(arch, entry, entry_len, basename, ru_len);
                _efree(basename as *mut ::core::ffi::c_void);
            }
            if *entry.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                == '/' as i32
            {
                name_len = zend_spprintf(
                    &raw mut name,
                    4096 as size_t,
                    b"phar://%s%s\0" as *const u8 as *const ::core::ffi::c_char,
                    arch,
                    entry,
                );
            } else {
                name_len = zend_spprintf(
                    &raw mut name,
                    4096 as size_t,
                    b"phar://%s/%s\0" as *const u8 as *const ::core::ffi::c_char,
                    arch,
                    entry,
                );
            }
            zend_stream_init_filename(&raw mut file_handle, name);
            phar_globals.cwd = ::core::ptr::null_mut::<::core::ffi::c_char>();
            phar_globals.cwd_len = 0 as uint32_t;
            dummy.u1.type_info = IS_NULL as uint32_t;
            if !zend_hash_str_add(
                    &raw mut executor_globals.included_files,
                    name,
                    name_len,
                    &raw mut dummy,
                )
                .is_null()
            {
                cwd = zend_memrchr(
                    entry as *const ::core::ffi::c_void,
                    '/' as i32,
                    entry_len,
                ) as *const ::core::ffi::c_char;
                if php_zend_type_core::ptr_is_present(cwd.is_null()) {
                    phar_globals.cwd_init = true;
                    if entry == cwd as *mut ::core::ffi::c_char {
                        phar_globals.cwd_len = 0 as uint32_t;
                        phar_globals.cwd = ::core::ptr::null_mut::<
                            ::core::ffi::c_char,
                        >();
                    } else if *entry.offset(0 as ::core::ffi::c_int as isize)
                        as ::core::ffi::c_int == '/' as i32
                    {
                        phar_globals.cwd_len = cwd
                            .offset_from(entry.offset(1 as ::core::ffi::c_int as isize))
                            as ::core::ffi::c_long as uint32_t;
                        phar_globals.cwd = _estrndup(
                            entry.offset(1 as ::core::ffi::c_int as isize),
                            phar_globals.cwd_len as size_t,
                        );
                    } else {
                        phar_globals.cwd_len = cwd.offset_from(entry)
                            as ::core::ffi::c_long as uint32_t;
                        phar_globals.cwd = _estrndup(
                            entry,
                            phar_globals.cwd_len as size_t,
                        );
                    }
                }
                new_op_array = zend_compile_file
                    .expect(
                        "non-null function pointer",
                    )(&raw mut file_handle, ZEND_REQUIRE);
                if php_zend_type_core::ptr_is_absent(new_op_array.is_null()) {
                    zend_hash_str_del(
                        &raw mut executor_globals.included_files,
                        name,
                        name_len,
                    );
                }
            } else {
                _efree(name as *mut ::core::ffi::c_void);
                new_op_array = ::core::ptr::null_mut::<zend_op_array>();
            }
            zend_destroy_file_handle(&raw mut file_handle);
            if php_zend_type_core::ptr_is_present(new_op_array.is_null()) {
                result.u1.type_info = IS_UNDEF as uint32_t;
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
                    zend_execute(new_op_array, &raw mut result);
                    if php_zend_type_core::ptr_is_present(phar_globals.cwd.is_null()) {
                        _efree(phar_globals.cwd as *mut ::core::ffi::c_void);
                        phar_globals.cwd = ::core::ptr::null_mut::<
                            ::core::ffi::c_char,
                        >();
                        phar_globals.cwd_len = 0 as uint32_t;
                    }
                    phar_globals.cwd_init = false;
                    _efree(name as *mut ::core::ffi::c_void);
                    destroy_op_array(new_op_array);
                    _efree(new_op_array as *mut ::core::ffi::c_void);
                    zval_ptr_dtor(&raw mut result);
                } else {
                    executor_globals.bailout = __orig_bailout;
                    if php_zend_type_core::ptr_is_present(phar_globals.cwd.is_null()) {
                        _efree(phar_globals.cwd as *mut ::core::ffi::c_void);
                        phar_globals.cwd = ::core::ptr::null_mut::<
                            ::core::ffi::c_char,
                        >();
                        phar_globals.cwd_len = 0 as uint32_t;
                    }
                    phar_globals.cwd_init = false;
                    _efree(name as *mut ::core::ffi::c_void);
                }
                executor_globals.bailout = __orig_bailout;
                _zend_bailout(
                    b"/home/hatch/workspace/php-src/ext/phar/phar_object.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    294 as uint32_t,
                );
            }
            return PHAR_MIME_PHP;
        }
        _ => {}
    }
    return -(1 as ::core::ffi::c_int);
}
unsafe fn phar_do_403(
    mut entry: *mut ::core::ffi::c_char,
    mut entry_len: size_t,
) {
    let mut ctr: sapi_header_line = sapi_header_line {
        line: ::core::ptr::null::<::core::ffi::c_char>(),
        line_len: 0,
        c2rust_unnamed: C2RustUnnamed_21 {
            response_code: 0,
        },
    };
    ctr.c2rust_unnamed.response_code = 403 as zend_long;
    ctr.line_len = (::core::mem::size_of::<[::core::ffi::c_char; 27]>() as usize)
        .wrapping_sub(1 as usize) as size_t;
    ctr.line = b"HTTP/1.0 403 Access Denied\0" as *const u8
        as *const ::core::ffi::c_char;
    sapi_header_op(SAPI_HEADER_REPLACE, &raw mut ctr as *mut ::core::ffi::c_void);
    sapi_send_headers();
    php_output_write(
        b"<html>\n <head>\n  <title>Access Denied</title>\n </head>\n <body>\n  <h1>403 - File \0"
            as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 81]>() as size_t)
            .wrapping_sub(1 as size_t),
    );
    php_output_write(
        b"Access Denied</h1>\n </body>\n</html>\0" as *const u8
            as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 36]>() as size_t)
            .wrapping_sub(1 as size_t),
    );
}
unsafe fn phar_do_404(
    mut phar: *mut phar_archive_data,
    mut fname: *mut ::core::ffi::c_char,
    mut fname_len: size_t,
    mut f404: *mut ::core::ffi::c_char,
    mut f404_len: size_t,
    mut entry: *mut ::core::ffi::c_char,
    mut entry_len: size_t,
) {
    let mut ctr: sapi_header_line = sapi_header_line {
        line: ::core::ptr::null::<::core::ffi::c_char>(),
        line_len: 0,
        c2rust_unnamed: C2RustUnnamed_21 {
            response_code: 0,
        },
    };
    let mut info: *mut phar_entry_info = ::core::ptr::null_mut::<phar_entry_info>();
    if php_zend_type_core::ptr_is_present(phar.is_null()) && php_zend_type_core::value_is_nonzero(f404_len) {
        info = phar_get_entry_info(
            phar,
            f404,
            f404_len,
            ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
            1 as ::core::ffi::c_int,
        );
        if php_zend_type_core::ptr_is_present(info.is_null()) {
            phar_file_action(
                phar,
                info,
                b"text/html\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                PHAR_MIME_PHP,
                f404,
                f404_len,
                fname,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
                0 as size_t,
            );
            return;
        }
    }
    ctr.c2rust_unnamed.response_code = 404 as zend_long;
    ctr.line_len = (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as usize)
        .wrapping_sub(1 as usize) as size_t;
    ctr.line = b"HTTP/1.0 404 Not Found\0" as *const u8 as *const ::core::ffi::c_char;
    sapi_header_op(SAPI_HEADER_REPLACE, &raw mut ctr as *mut ::core::ffi::c_void);
    sapi_send_headers();
    php_output_write(
        b"<html>\n <head>\n  <title>File Not Found</title>\n </head>\n <body>\n  <h1>404 - File \0"
            as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 82]>() as size_t)
            .wrapping_sub(1 as size_t),
    );
    php_output_write(
        b"Not Found</h1>\n </body>\n</html>\0" as *const u8
            as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 32]>() as size_t)
            .wrapping_sub(1 as size_t),
    );
}
unsafe fn phar_postprocess_ru_web(
    mut fname: *mut ::core::ffi::c_char,
    mut fname_len: size_t,
    mut entry: *mut *mut ::core::ffi::c_char,
    mut entry_len: *mut size_t,
    mut ru: *mut *mut ::core::ffi::c_char,
    mut ru_len: *mut size_t,
) {
    let mut e: *mut ::core::ffi::c_char = (*entry)
        .offset(1 as ::core::ffi::c_int as isize);
    let mut u: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut u1: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut saveu: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut e_len: size_t = (*entry_len).wrapping_sub(1 as size_t);
    let mut u_len: size_t = 0 as size_t;
    let mut pphar: *mut phar_archive_data = ::core::ptr::null_mut::<phar_archive_data>();
    pphar = zend_hash_str_find_ptr(
        &raw mut phar_globals.phar_fname_map,
        fname,
        fname_len,
    ) as *mut phar_archive_data;
    if php_zend_type_core::ptr_is_absent(pphar.is_null()) && phar_globals.manifest_cached as ::core::ffi::c_int != 0 {
        pphar = zend_hash_str_find_ptr(&raw mut cached_phars, fname, fname_len)
            as *mut phar_archive_data;
    }
    loop {
        if zend_hash_str_exists(&raw mut (*pphar).manifest, e, e_len) {
            if php_zend_type_core::ptr_is_present(u.is_null()) {
                *u.offset(0 as ::core::ffi::c_int as isize) = '/' as i32
                    as ::core::ffi::c_char;
                *ru = _estrndup(u, u_len.wrapping_add(1 as size_t));
                u_len = u_len.wrapping_add(1);
                *u.offset(0 as ::core::ffi::c_int as isize) = '\0' as i32
                    as ::core::ffi::c_char;
            } else {
                *ru = ::core::ptr::null_mut::<::core::ffi::c_char>();
            }
            *ru_len = u_len;
            *entry_len = e_len.wrapping_add(1 as size_t);
            return;
        }
        if php_zend_type_core::ptr_is_present(u.is_null()) {
            u1 = strrchr(e, '/' as i32);
            *u.offset(0 as ::core::ffi::c_int as isize) = '/' as i32
                as ::core::ffi::c_char;
            saveu = u;
            e_len = e_len.wrapping_add(u_len.wrapping_add(1 as size_t));
            u = u1;
            if php_zend_type_core::ptr_is_absent(u.is_null()) {
                return;
            }
        } else {
            u = strrchr(e, '/' as i32);
            if php_zend_type_core::ptr_is_absent(u.is_null()) {
                if php_zend_type_core::ptr_is_present(saveu.is_null()) {
                    *saveu.offset(0 as ::core::ffi::c_int as isize) = '/' as i32
                        as ::core::ffi::c_char;
                }
                return;
            }
        }
        *u.offset(0 as ::core::ffi::c_int as isize) = '\0' as i32 as ::core::ffi::c_char;
        u_len = strlen(u.offset(1 as ::core::ffi::c_int as isize));
        e_len = e_len.wrapping_sub(u_len.wrapping_add(1 as size_t));
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_Phar_running(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut fname: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut arch: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut entry: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut arch_len: size_t = 0;
    let mut entry_len: size_t = 0;
    let mut retphar: bool = true;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"|b\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut retphar,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    fname = zend_get_executed_filename_ex();
    if php_zend_type_core::ptr_is_absent(fname.is_null()) {
        let mut __z: *mut zval = return_value;
        let mut __s: *mut zend_string = zend_empty_string as *mut zend_string;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
        return;
    }
    if zend_string_starts_with_cstr_ci(
        fname,
        b"phar://\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"phar://\0" as *const u8 as *const ::core::ffi::c_char),
    ) as ::core::ffi::c_int != 0
        && SUCCESS as ::core::ffi::c_int
            == phar_split_fname(
                &raw mut (*fname).val as *mut ::core::ffi::c_char,
                (*fname).len,
                &raw mut arch,
                &raw mut arch_len,
                &raw mut entry,
                &raw mut entry_len,
                2 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            ) as ::core::ffi::c_int
    {
        _efree(entry as *mut ::core::ffi::c_void);
        if retphar {
            let mut __z_0: *mut zval = return_value;
            let mut __s_0: *mut zend_string = zend_string_init(
                &raw mut (*fname).val as *mut ::core::ffi::c_char,
                arch_len.wrapping_add(7 as size_t),
                false,
            ) as *mut zend_string;
            (*__z_0).value.str_0 = __s_0 as *mut zend_string;
            (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
            _efree(arch as *mut ::core::ffi::c_void);
            return;
        } else {
            let mut __z_1: *mut zval = return_value;
            let mut __s_1: *mut zend_string = zend_string_init(
                arch,
                arch_len,
                false,
            ) as *mut zend_string;
            (*__z_1).value.str_0 = __s_1 as *mut zend_string;
            (*__z_1).u1.type_info = IS_STRING_EX as uint32_t;
            _efree(arch as *mut ::core::ffi::c_void);
            return;
        }
    }
    let mut __z_2: *mut zval = return_value;
    let mut __s_2: *mut zend_string = zend_empty_string as *mut zend_string;
    (*__z_2).value.str_0 = __s_2 as *mut zend_string;
    (*__z_2).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Phar_mount(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut current_block: u64;
    let mut fname: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut arch: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut entry: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut path: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut actual: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut fname_len: size_t = 0;
    let mut arch_len: size_t = 0;
    let mut entry_len: size_t = 0;
    let mut path_len: size_t = 0;
    let mut actual_len: size_t = 0;
    let mut pphar: *mut phar_archive_data = ::core::ptr::null_mut::<phar_archive_data>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"pp\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut path,
        &raw mut path_len,
        &raw mut actual,
        &raw mut actual_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut zend_file_name: *mut zend_string = zend_get_executed_filename_ex();
    if php_zend_type_core::ptr_is_absent(zend_file_name.is_null()) {
        fname = b"\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char;
        fname_len = 0 as size_t;
    } else {
        fname = &raw mut (*zend_file_name).val as *mut ::core::ffi::c_char;
        fname_len = (*zend_file_name).len;
    }
    if fname_len > 7 as size_t
        && memcmp(
            fname as *const ::core::ffi::c_void,
            b"phar://\0" as *const u8 as *const ::core::ffi::c_char
                as *const ::core::ffi::c_void,
            7 as size_t,
        ) == 0
        && SUCCESS as ::core::ffi::c_int
            == phar_split_fname(
                fname,
                fname_len,
                &raw mut arch,
                &raw mut arch_len,
                &raw mut entry,
                &raw mut entry_len,
                2 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            ) as ::core::ffi::c_int
    {
        _efree(entry as *mut ::core::ffi::c_void);
        entry = ::core::ptr::null_mut::<::core::ffi::c_char>();
        if path_len > 7 as size_t
            && memcmp(
                path as *const ::core::ffi::c_void,
                b"phar://\0" as *const u8 as *const ::core::ffi::c_char
                    as *const ::core::ffi::c_void,
                7 as size_t,
            ) == 0
        {
            zend_throw_exception_ex(
                phar_ce_PharException,
                0 as zend_long,
                b"Can only mount internal paths within a phar archive, use a relative path instead of \"%s\"\0"
                    as *const u8 as *const ::core::ffi::c_char,
                path,
            );
            _efree(arch as *mut ::core::ffi::c_void);
            current_block = 572715077006366937;
        } else {
            current_block = 6129884537606858816;
        }
    } else if php_zend_type_core::flags_are_clear(phar_globals.phar_fname_map.u.flags, HASH_FLAG_UNINITIALIZED as uint32_t)
        && {
            pphar = zend_hash_str_find_ptr(
                &raw mut phar_globals.phar_fname_map,
                fname,
                fname_len,
            ) as *mut phar_archive_data;
            php_zend_type_core::ptr_is_present(pphar.is_null())
        }
    {
        current_block = 8530471584333274978;
    } else if phar_globals.manifest_cached as ::core::ffi::c_int != 0
        && {
            pphar = zend_hash_str_find_ptr(&raw mut cached_phars, fname, fname_len)
                as *mut phar_archive_data;
            php_zend_type_core::ptr_is_present(pphar.is_null())
        }
    {
        SUCCESS as ::core::ffi::c_int
            == phar_copy_on_write(&raw mut pphar) as ::core::ffi::c_int;
        current_block = 8530471584333274978;
    } else if SUCCESS as ::core::ffi::c_int
        == phar_split_fname(
            path,
            path_len,
            &raw mut arch,
            &raw mut arch_len,
            &raw mut entry,
            &raw mut entry_len,
            2 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        ) as ::core::ffi::c_int
    {
        path = entry;
        path_len = entry_len;
        current_block = 6129884537606858816;
    } else {
        zend_throw_exception_ex(
            phar_ce_PharException,
            0 as zend_long,
            b"Mounting of %s to %s failed\0" as *const u8 as *const ::core::ffi::c_char,
            path,
            actual,
        );
        current_block = 572715077006366937;
    }
    match current_block {
        6129884537606858816 => {
            pphar = zend_hash_str_find_ptr(
                &raw mut phar_globals.phar_fname_map,
                arch,
                arch_len,
            ) as *mut phar_archive_data;
            if php_zend_type_core::ptr_is_absent(pphar.is_null()) {
                if phar_globals.manifest_cached as ::core::ffi::c_int != 0
                    && {
                        pphar = zend_hash_str_find_ptr(
                            &raw mut cached_phars,
                            arch,
                            arch_len,
                        ) as *mut phar_archive_data;
                        php_zend_type_core::ptr_is_present(pphar.is_null())
                    }
                {
                    if SUCCESS as ::core::ffi::c_int
                        == phar_copy_on_write(&raw mut pphar) as ::core::ffi::c_int
                    {
                        current_block = 8530471584333274978;
                    } else {
                        current_block = 2838571290723028321;
                    }
                } else {
                    current_block = 2838571290723028321;
                }
                match current_block {
                    8530471584333274978 => {}
                    _ => {
                        zend_throw_exception_ex(
                            phar_ce_PharException,
                            0 as zend_long,
                            b"%s is not a phar archive, cannot mount\0" as *const u8
                                as *const ::core::ffi::c_char,
                            arch,
                        );
                        if php_zend_type_core::ptr_is_present(arch.is_null()) {
                            _efree(arch as *mut ::core::ffi::c_void);
                        }
                        current_block = 572715077006366937;
                    }
                }
            } else {
                current_block = 8530471584333274978;
            }
        }
        _ => {}
    }
    match current_block {
        8530471584333274978 => {
            if SUCCESS as ::core::ffi::c_int
                != phar_mount_entry(pphar, actual, actual_len, path, path_len)
                    as ::core::ffi::c_int
            {
                zend_throw_exception_ex(
                    phar_ce_PharException,
                    0 as zend_long,
                    b"Mounting of %s to %s within phar %s failed\0" as *const u8
                        as *const ::core::ffi::c_char,
                    path,
                    actual,
                    arch,
                );
            }
            if php_zend_type_core::ptr_is_present(entry.is_null()) && path == entry {
                _efree(entry as *mut ::core::ffi::c_void);
            }
            if php_zend_type_core::ptr_is_present(arch.is_null()) {
                _efree(arch as *mut ::core::ffi::c_void);
            }
        }
        _ => {}
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_Phar_webPhar(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut current_block: u64;
    let mut mimeoverride: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut rewrite_fci: zend_fcall_info = _zend_fcall_info {
        size: 0 as size_t,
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
    let mut rewrite_fcc: zend_fcall_info_cache = _zend_fcall_info_cache {
        function_handler: ::core::ptr::null::<zend_function>() as *mut zend_function,
        calling_scope: ::core::ptr::null::<zend_class_entry>() as *mut zend_class_entry,
        called_scope: ::core::ptr::null::<zend_class_entry>() as *mut zend_class_entry,
        object: ::core::ptr::null::<zend_object>() as *mut zend_object,
        closure: ::core::ptr::null::<zend_object>() as *mut zend_object,
    };
    let mut alias: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut index_php: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut f404: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut ru: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut alias_len: size_t = 0 as size_t;
    let mut f404_len: size_t = 0 as size_t;
    let mut free_pathinfo: size_t = 0 as size_t;
    let mut ru_len: size_t = 0 as size_t;
    let mut fname: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut path_info: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut mime_type: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut entry: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut pt: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut basename: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut fname_len: size_t = 0;
    let mut index_php_len: size_t = 0 as size_t;
    let mut entry_len: size_t = 0;
    let mut code: ::core::ffi::c_int = 0;
    let mut not_cgi: ::core::ffi::c_int = 0;
    let mut phar: *mut phar_archive_data = ::core::ptr::null_mut::<phar_archive_data>();
    let mut info: *mut phar_entry_info = ::core::ptr::null_mut::<phar_entry_info>();
    let mut sapi_mod_name_len: size_t = strlen(sapi_module.name);
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"|s!s!s!af!\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut alias,
        &raw mut alias_len,
        &raw mut index_php,
        &raw mut index_php_len,
        &raw mut f404,
        &raw mut f404_len,
        &raw mut mimeoverride,
        &raw mut rewrite_fci,
        &raw mut rewrite_fcc,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    phar_request_initialize();
    if phar_open_executed_filename(alias, alias_len, &raw mut error)
        as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int
    {
        if php_zend_type_core::ptr_is_present(error.is_null()) {
            zend_throw_exception_ex(
                phar_ce_PharException,
                0 as zend_long,
                b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                error,
            );
            _efree(error as *mut ::core::ffi::c_void);
        }
        return;
    }
    if !(php_zend_type_core::ptr_is_present(sapi_globals.request_info.request_method.is_null())
        && php_zend_type_core::ptr_is_present(sapi_globals.request_info.request_uri.is_null())
        && (strcmp(
            sapi_globals.request_info.request_method,
            b"GET\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0
            || strcmp(
                sapi_globals.request_info.request_method,
                b"POST\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0
            || strcmp(
                sapi_globals.request_info.request_method,
                b"DELETE\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0
            || strcmp(
                sapi_globals.request_info.request_method,
                b"HEAD\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0
            || strcmp(
                sapi_globals.request_info.request_method,
                b"OPTIONS\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0
            || strcmp(
                sapi_globals.request_info.request_method,
                b"PATCH\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0
            || strcmp(
                sapi_globals.request_info.request_method,
                b"PUT\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0))
    {
        return;
    }
    let mut zend_file_name: *mut zend_string = zend_get_executed_filename_ex();
    if php_zend_type_core::ptr_is_absent(zend_file_name.is_null()) {
        return;
    }
    fname = &raw mut (*zend_file_name).val as *mut ::core::ffi::c_char;
    fname_len = (*zend_file_name).len;
    basename = zend_memrchr(fname as *const ::core::ffi::c_void, '/' as i32, fname_len)
        as *const ::core::ffi::c_char;
    if php_zend_type_core::ptr_is_absent(basename.is_null()) {
        basename = fname;
    } else {
        basename = basename.offset(1);
    }
    if sapi_mod_name_len
        == (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as usize)
            .wrapping_sub(1 as usize)
        && strncmp(
            sapi_module.name,
            b"cgi-fcgi\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) == 0
        || sapi_mod_name_len
            == (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as usize)
                .wrapping_sub(1 as usize)
            && strncmp(
                sapi_module.name,
                b"fpm-fcgi\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) == 0
        || sapi_mod_name_len
            == (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as usize)
                .wrapping_sub(1 as usize)
            && strncmp(
                sapi_module.name,
                b"cgi\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) == 0
        || sapi_mod_name_len
            == (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                .wrapping_sub(1 as usize)
            && strncmp(
                sapi_module.name,
                b"litespeed\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) == 0
    {
        if zval_get_type(
            (&raw mut core_globals.http_globals as *mut zval)
                .offset(3 as ::core::ffi::c_int as isize) as *mut zval,
        ) as ::core::ffi::c_int != IS_UNDEF
        {
            let mut _server: *mut HashTable = core_globals
                .http_globals[3 as ::core::ffi::c_int as usize]
                .value
                .arr as *mut HashTable;
            let mut z_script_name: *mut zval = ::core::ptr::null_mut::<zval>();
            let mut z_path_info: *mut zval = ::core::ptr::null_mut::<zval>();
            z_script_name = zend_hash_str_find(
                _server,
                b"SCRIPT_NAME\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) as *mut zval;
            if php_zend_type_core::ptr_is_absent(z_script_name.is_null())
                || IS_STRING != zval_get_type(z_script_name) as ::core::ffi::c_int
                || strstr(
                        &raw mut (*(*z_script_name).value.str_0).val
                            as *mut ::core::ffi::c_char,
                        basename,
                    )
                    .is_null()
            {
                current_block = 2942604368452602584;
            } else {
                z_path_info = zend_hash_str_find(
                    _server,
                    b"PATH_INFO\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
                        .wrapping_sub(1 as size_t),
                ) as *mut zval;
                if php_zend_type_core::ptr_is_present(z_path_info.is_null())
                    && IS_STRING == zval_get_type(z_path_info) as ::core::ffi::c_int
                {
                    entry_len = (*(*z_path_info).value.str_0).len;
                    entry = _estrndup(
                        &raw mut (*(*z_path_info).value.str_0).val
                            as *mut ::core::ffi::c_char,
                        entry_len,
                    );
                    path_info = (if false {
                        if (*(*z_script_name).value.str_0)
                            .len
                            .wrapping_add(entry_len)
                            .wrapping_add(1 as size_t) <= 8 as size_t
                        {
                            _emalloc_8()
                        } else if (*(*z_script_name).value.str_0)
                            .len
                            .wrapping_add(entry_len)
                            .wrapping_add(1 as size_t) <= 16 as size_t
                        {
                            _emalloc_16()
                        } else if (*(*z_script_name).value.str_0)
                            .len
                            .wrapping_add(entry_len)
                            .wrapping_add(1 as size_t) <= 24 as size_t
                        {
                            _emalloc_24()
                        } else if (*(*z_script_name).value.str_0)
                            .len
                            .wrapping_add(entry_len)
                            .wrapping_add(1 as size_t) <= 32 as size_t
                        {
                            _emalloc_32()
                        } else if (*(*z_script_name).value.str_0)
                            .len
                            .wrapping_add(entry_len)
                            .wrapping_add(1 as size_t) <= 40 as size_t
                        {
                            _emalloc_40()
                        } else if (*(*z_script_name).value.str_0)
                            .len
                            .wrapping_add(entry_len)
                            .wrapping_add(1 as size_t) <= 48 as size_t
                        {
                            _emalloc_48()
                        } else if (*(*z_script_name).value.str_0)
                            .len
                            .wrapping_add(entry_len)
                            .wrapping_add(1 as size_t) <= 56 as size_t
                        {
                            _emalloc_56()
                        } else if (*(*z_script_name).value.str_0)
                            .len
                            .wrapping_add(entry_len)
                            .wrapping_add(1 as size_t) <= 64 as size_t
                        {
                            _emalloc_64()
                        } else if (*(*z_script_name).value.str_0)
                            .len
                            .wrapping_add(entry_len)
                            .wrapping_add(1 as size_t) <= 80 as size_t
                        {
                            _emalloc_80()
                        } else if (*(*z_script_name).value.str_0)
                            .len
                            .wrapping_add(entry_len)
                            .wrapping_add(1 as size_t) <= 96 as size_t
                        {
                            _emalloc_96()
                        } else if (*(*z_script_name).value.str_0)
                            .len
                            .wrapping_add(entry_len)
                            .wrapping_add(1 as size_t) <= 112 as size_t
                        {
                            _emalloc_112()
                        } else if (*(*z_script_name).value.str_0)
                            .len
                            .wrapping_add(entry_len)
                            .wrapping_add(1 as size_t) <= 128 as size_t
                        {
                            _emalloc_128()
                        } else if (*(*z_script_name).value.str_0)
                            .len
                            .wrapping_add(entry_len)
                            .wrapping_add(1 as size_t) <= 160 as size_t
                        {
                            _emalloc_160()
                        } else if (*(*z_script_name).value.str_0)
                            .len
                            .wrapping_add(entry_len)
                            .wrapping_add(1 as size_t) <= 192 as size_t
                        {
                            _emalloc_192()
                        } else if (*(*z_script_name).value.str_0)
                            .len
                            .wrapping_add(entry_len)
                            .wrapping_add(1 as size_t) <= 224 as size_t
                        {
                            _emalloc_224()
                        } else if (*(*z_script_name).value.str_0)
                            .len
                            .wrapping_add(entry_len)
                            .wrapping_add(1 as size_t) <= 256 as size_t
                        {
                            _emalloc_256()
                        } else if (*(*z_script_name).value.str_0)
                            .len
                            .wrapping_add(entry_len)
                            .wrapping_add(1 as size_t) <= 320 as size_t
                        {
                            _emalloc_320()
                        } else if (*(*z_script_name).value.str_0)
                            .len
                            .wrapping_add(entry_len)
                            .wrapping_add(1 as size_t) <= 384 as size_t
                        {
                            _emalloc_384()
                        } else if (*(*z_script_name).value.str_0)
                            .len
                            .wrapping_add(entry_len)
                            .wrapping_add(1 as size_t) <= 448 as size_t
                        {
                            _emalloc_448()
                        } else if (*(*z_script_name).value.str_0)
                            .len
                            .wrapping_add(entry_len)
                            .wrapping_add(1 as size_t) <= 512 as size_t
                        {
                            _emalloc_512()
                        } else if (*(*z_script_name).value.str_0)
                            .len
                            .wrapping_add(entry_len)
                            .wrapping_add(1 as size_t) <= 640 as size_t
                        {
                            _emalloc_640()
                        } else if (*(*z_script_name).value.str_0)
                            .len
                            .wrapping_add(entry_len)
                            .wrapping_add(1 as size_t) <= 768 as size_t
                        {
                            _emalloc_768()
                        } else if (*(*z_script_name).value.str_0)
                            .len
                            .wrapping_add(entry_len)
                            .wrapping_add(1 as size_t) <= 896 as size_t
                        {
                            _emalloc_896()
                        } else if (*(*z_script_name).value.str_0)
                            .len
                            .wrapping_add(entry_len)
                            .wrapping_add(1 as size_t) <= 1024 as size_t
                        {
                            _emalloc_1024()
                        } else if (*(*z_script_name).value.str_0)
                            .len
                            .wrapping_add(entry_len)
                            .wrapping_add(1 as size_t) <= 1280 as size_t
                        {
                            _emalloc_1280()
                        } else if (*(*z_script_name).value.str_0)
                            .len
                            .wrapping_add(entry_len)
                            .wrapping_add(1 as size_t) <= 1536 as size_t
                        {
                            _emalloc_1536()
                        } else if (*(*z_script_name).value.str_0)
                            .len
                            .wrapping_add(entry_len)
                            .wrapping_add(1 as size_t) <= 1792 as size_t
                        {
                            _emalloc_1792()
                        } else if (*(*z_script_name).value.str_0)
                            .len
                            .wrapping_add(entry_len)
                            .wrapping_add(1 as size_t) <= 2048 as size_t
                        {
                            _emalloc_2048()
                        } else if (*(*z_script_name).value.str_0)
                            .len
                            .wrapping_add(entry_len)
                            .wrapping_add(1 as size_t) <= 2560 as size_t
                        {
                            _emalloc_2560()
                        } else if (*(*z_script_name).value.str_0)
                            .len
                            .wrapping_add(entry_len)
                            .wrapping_add(1 as size_t) <= 3072 as size_t
                        {
                            _emalloc_3072()
                        } else if (*(*z_script_name).value.str_0)
                            .len
                            .wrapping_add(entry_len)
                            .wrapping_add(1 as size_t) <= ZEND_MM_MAX_LARGE_SIZE
                        {
                            _emalloc_large(
                                (*(*z_script_name).value.str_0)
                                    .len
                                    .wrapping_add(entry_len)
                                    .wrapping_add(1 as size_t),
                            )
                        } else {
                            _emalloc_huge(
                                (*(*z_script_name).value.str_0)
                                    .len
                                    .wrapping_add(entry_len)
                                    .wrapping_add(1 as size_t),
                            )
                        }
                    } else {
                        _emalloc(
                            (*(*z_script_name).value.str_0)
                                .len
                                .wrapping_add(entry_len)
                                .wrapping_add(1 as size_t),
                        )
                    }) as *mut ::core::ffi::c_char;
                    memcpy(
                        path_info as *mut ::core::ffi::c_void,
                        &raw mut (*(*z_script_name).value.str_0).val
                            as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
                        (*(*z_script_name).value.str_0).len,
                    );
                    memcpy(
                        path_info.offset((*(*z_script_name).value.str_0).len as isize)
                            as *mut ::core::ffi::c_void,
                        entry as *const ::core::ffi::c_void,
                        entry_len.wrapping_add(1 as size_t),
                    );
                    free_pathinfo = 1 as size_t;
                } else {
                    entry_len = 0 as size_t;
                    entry = _estrndup(
                        b"\0" as *const u8 as *const ::core::ffi::c_char,
                        0 as size_t,
                    );
                    path_info = &raw mut (*(*z_script_name).value.str_0).val
                        as *mut ::core::ffi::c_char;
                }
                pt = _estrndup(
                    &raw mut (*(*z_script_name).value.str_0).val
                        as *mut ::core::ffi::c_char,
                    (*(*z_script_name).value.str_0).len,
                );
                current_block = 17747245473264231573;
            }
        } else {
            let mut testit: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                ::core::ffi::c_char,
            >();
            testit = sapi_getenv(
                b"SCRIPT_NAME\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
                    .wrapping_sub(1 as size_t),
            );
            if php_zend_type_core::ptr_is_absent(testit.is_null()) {
                current_block = 2942604368452602584;
            } else {
                pt = strstr(testit, basename);
                if php_zend_type_core::ptr_is_absent(pt.is_null()) {
                    _efree(testit as *mut ::core::ffi::c_void);
                    current_block = 2942604368452602584;
                } else {
                    path_info = sapi_getenv(
                        b"PATH_INFO\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    );
                    if php_zend_type_core::ptr_is_present(path_info.is_null()) {
                        entry = path_info;
                        entry_len = strlen(entry);
                        zend_spprintf(
                            &raw mut path_info,
                            0 as size_t,
                            b"%s%s\0" as *const u8 as *const ::core::ffi::c_char,
                            testit,
                            path_info,
                        );
                        free_pathinfo = 1 as size_t;
                    } else {
                        path_info = testit;
                        free_pathinfo = 1 as size_t;
                        entry = _estrndup(
                            b"\0" as *const u8 as *const ::core::ffi::c_char,
                            0 as size_t,
                        );
                        entry_len = 0 as size_t;
                    }
                    pt = _estrndup(
                        testit,
                        (pt.offset_from(testit) as ::core::ffi::c_long as size_t)
                            .wrapping_add(
                                fname_len
                                    .wrapping_sub(
                                        basename.offset_from(fname) as ::core::ffi::c_long as size_t,
                                    ),
                            ),
                    );
                    current_block = 17747245473264231573;
                }
            }
        }
        match current_block {
            2942604368452602584 => {}
            _ => {
                not_cgi = 0 as ::core::ffi::c_int;
                current_block = 13303144130133872306;
            }
        }
    } else {
        path_info = sapi_globals.request_info.request_uri;
        pt = strstr(path_info, basename);
        if php_zend_type_core::ptr_is_absent(pt.is_null()) {
            current_block = 2942604368452602584;
        } else {
            entry_len = strlen(path_info);
            entry_len = entry_len
                .wrapping_sub(
                    (pt.offset_from(path_info) as ::core::ffi::c_long as size_t)
                        .wrapping_add(
                            fname_len
                                .wrapping_sub(
                                    basename.offset_from(fname) as ::core::ffi::c_long as size_t,
                                ),
                        ),
                );
            entry = _estrndup(
                pt
                    .offset(
                        fname_len
                            .wrapping_sub(
                                basename.offset_from(fname) as ::core::ffi::c_long as size_t,
                            ) as isize,
                    ),
                entry_len,
            );
            pt = _estrndup(
                path_info,
                (pt.offset_from(path_info) as ::core::ffi::c_long as size_t)
                    .wrapping_add(
                        fname_len
                            .wrapping_sub(
                                basename.offset_from(fname) as ::core::ffi::c_long as size_t,
                            ),
                    ),
            );
            not_cgi = 1 as ::core::ffi::c_int;
            current_block = 13303144130133872306;
        }
    }
    match current_block {
        13303144130133872306 => {
            if php_zend_type_core::value_is_nonzero(rewrite_fci.size) {
                let mut params: zval = _zval_struct {
                    value: _zend_value { lval: 0 },
                    u1: C2RustUnnamed_0 { type_info: 0 },
                    u2: C2RustUnnamed { next: 0 },
                };
                let mut retval: zval = _zval_struct {
                    value: _zend_value { lval: 0 },
                    u1: C2RustUnnamed_0 { type_info: 0 },
                    u2: C2RustUnnamed { next: 0 },
                };
                let mut __z: *mut zval = &raw mut params;
                let mut __s: *mut zend_string = zend_string_init(
                    entry,
                    entry_len,
                    false,
                ) as *mut zend_string;
                (*__z).value.str_0 = __s as *mut zend_string;
                (*__z).u1.type_info = IS_STRING_EX as uint32_t;
                rewrite_fci.param_count = 1 as uint32_t;
                rewrite_fci.params = &raw mut params;
                rewrite_fci.retval = &raw mut retval;
                if FAILURE as ::core::ffi::c_int
                    == zend_call_function(&raw mut rewrite_fci, &raw mut rewrite_fcc)
                        as ::core::ffi::c_int
                {
                    zval_ptr_dtor_str(&raw mut params);
                    if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                        zend_throw_exception_ex(
                            phar_ce_PharException,
                            0 as zend_long,
                            b"phar error: failed to call rewrite callback\0" as *const u8
                                as *const ::core::ffi::c_char,
                        );
                    }
                    current_block = 9870336413946308284;
                } else {
                    zval_ptr_dtor_str(&raw mut params);
                    if zval_get_type(rewrite_fci.retval) as ::core::ffi::c_int
                        == IS_UNDEF
                        || zval_get_type(&raw mut retval) as ::core::ffi::c_int
                            == IS_UNDEF
                    {
                        zend_throw_exception_ex(
                            phar_ce_PharException,
                            0 as zend_long,
                            b"phar error: rewrite callback must return a string or false\0"
                                as *const u8 as *const ::core::ffi::c_char,
                        );
                        current_block = 9870336413946308284;
                    } else {
                        match zval_get_type(&raw mut retval) as ::core::ffi::c_int {
                            IS_STRING => {
                                _efree(entry as *mut ::core::ffi::c_void);
                                entry = _estrndup(
                                    &raw mut (*(*rewrite_fci.retval).value.str_0).val
                                        as *mut ::core::ffi::c_char,
                                    (*(*rewrite_fci.retval).value.str_0).len,
                                );
                                entry_len = (*(*rewrite_fci.retval).value.str_0).len;
                                current_block = 5023038348526654800;
                            }
                            IS_TRUE | IS_FALSE => {
                                phar_do_403(entry, entry_len);
                                if php_zend_type_core::value_is_nonzero(free_pathinfo) {
                                    _efree(path_info as *mut ::core::ffi::c_void);
                                }
                                _efree(pt as *mut ::core::ffi::c_void);
                                _zend_bailout(
                                    b"/home/hatch/workspace/php-src/ext/phar/phar_object.c\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    732 as uint32_t,
                                );
                            }
                            _ => {
                                zend_throw_exception_ex(
                                    phar_ce_PharException,
                                    0 as zend_long,
                                    b"phar error: rewrite callback must return a string or false\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                );
                                current_block = 9870336413946308284;
                            }
                        }
                    }
                }
                match current_block {
                    5023038348526654800 => {}
                    _ => {
                        if php_zend_type_core::value_is_nonzero(free_pathinfo) {
                            _efree(path_info as *mut ::core::ffi::c_void);
                        }
                        _efree(entry as *mut ::core::ffi::c_void);
                        _efree(pt as *mut ::core::ffi::c_void);
                        return;
                    }
                }
            }
            if php_zend_type_core::value_is_nonzero(entry_len) {
                phar_postprocess_ru_web(
                    fname,
                    fname_len,
                    &raw mut entry,
                    &raw mut entry_len,
                    &raw mut ru,
                    &raw mut ru_len,
                );
            }
            if php_zend_type_core::value_is_zero(entry_len)
                || php_zend_type_core::value_is_one(entry_len)
                    && *entry.offset(0 as ::core::ffi::c_int as isize)
                        as ::core::ffi::c_int == '/' as i32
            {
                _efree(entry as *mut ::core::ffi::c_void);
                if php_zend_type_core::value_is_nonzero(index_php_len) {
                    entry = index_php;
                    entry_len = index_php_len;
                    if *entry.offset(0 as ::core::ffi::c_int as isize)
                        as ::core::ffi::c_int != '/' as i32
                    {
                        zend_spprintf(
                            &raw mut entry,
                            0 as size_t,
                            b"/%s\0" as *const u8 as *const ::core::ffi::c_char,
                            index_php,
                        );
                        entry_len = entry_len.wrapping_add(1);
                    }
                } else {
                    entry = _estrndup(
                        b"/index.php\0" as *const u8 as *const ::core::ffi::c_char,
                        ::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t,
                    );
                    entry_len = (::core::mem::size_of::<[::core::ffi::c_char; 11]>()
                        as usize)
                        .wrapping_sub(1 as usize) as size_t;
                }
                if FAILURE as ::core::ffi::c_int
                    == phar_get_archive(
                        &raw mut phar,
                        fname,
                        fname_len,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                        0 as size_t,
                        ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
                    ) as ::core::ffi::c_int
                    || {
                        info = phar_get_entry_info(
                            phar,
                            entry,
                            entry_len,
                            ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
                            0 as ::core::ffi::c_int,
                        );
                        php_zend_type_core::ptr_is_absent(info.is_null())
                    }
                {
                    phar_do_404(
                        phar,
                        fname,
                        fname_len,
                        f404,
                        f404_len,
                        entry,
                        entry_len,
                    );
                    if php_zend_type_core::value_is_nonzero(free_pathinfo) {
                        _efree(path_info as *mut ::core::ffi::c_void);
                    }
                    _zend_bailout(
                        b"/home/hatch/workspace/php-src/ext/phar/phar_object.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        777 as uint32_t,
                    );
                } else {
                    let mut tmp: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                        ::core::ffi::c_char,
                    >();
                    let mut sa: ::core::ffi::c_char = '\0' as i32 as ::core::ffi::c_char;
                    let mut ctr: sapi_header_line = sapi_header_line {
                        line: ::core::ptr::null::<::core::ffi::c_char>(),
                        line_len: 0,
                        c2rust_unnamed: C2RustUnnamed_21 {
                            response_code: 0,
                        },
                    };
                    ctr.c2rust_unnamed.response_code = 301 as zend_long;
                    ctr.line_len = (::core::mem::size_of::<[::core::ffi::c_char; 31]>()
                        as usize)
                        .wrapping_sub(1 as usize) as size_t;
                    ctr.line = b"HTTP/1.1 301 Moved Permanently\0" as *const u8
                        as *const ::core::ffi::c_char;
                    sapi_header_op(
                        SAPI_HEADER_REPLACE,
                        &raw mut ctr as *mut ::core::ffi::c_void,
                    );
                    if php_zend_type_core::value_is_nonzero(not_cgi) {
                        tmp = strstr(path_info, basename)
                            .offset(
                                fname_len
                                    .wrapping_sub(
                                        basename.offset_from(fname) as ::core::ffi::c_long as size_t,
                                    ) as isize,
                            );
                        sa = *tmp;
                        *tmp = '\0' as i32 as ::core::ffi::c_char;
                    }
                    ctr.c2rust_unnamed.response_code = 0 as zend_long;
                    if *path_info
                        .offset(strlen(path_info).wrapping_sub(1 as size_t) as isize)
                        as ::core::ffi::c_int == '/' as i32
                    {
                        ctr.line_len = zend_spprintf(
                            &raw mut ctr.line as *mut *mut ::core::ffi::c_char,
                            4096 as size_t,
                            b"Location: %s%s\0" as *const u8
                                as *const ::core::ffi::c_char,
                            path_info,
                            entry.offset(1 as ::core::ffi::c_int as isize),
                        );
                    } else {
                        ctr.line_len = zend_spprintf(
                            &raw mut ctr.line as *mut *mut ::core::ffi::c_char,
                            4096 as size_t,
                            b"Location: %s%s\0" as *const u8
                                as *const ::core::ffi::c_char,
                            path_info,
                            entry,
                        );
                    }
                    if php_zend_type_core::value_is_nonzero(not_cgi) {
                        *tmp = sa;
                    }
                    if php_zend_type_core::value_is_nonzero(free_pathinfo) {
                        _efree(path_info as *mut ::core::ffi::c_void);
                    }
                    sapi_header_op(
                        SAPI_HEADER_REPLACE,
                        &raw mut ctr as *mut ::core::ffi::c_void,
                    );
                    sapi_send_headers();
                    _efree(ctr.line as *mut ::core::ffi::c_void);
                    _zend_bailout(
                        b"/home/hatch/workspace/php-src/ext/phar/phar_object.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        811 as uint32_t,
                    );
                }
            }
            if FAILURE as ::core::ffi::c_int
                == phar_get_archive(
                    &raw mut phar,
                    fname,
                    fname_len,
                    ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    0 as size_t,
                    ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
                ) as ::core::ffi::c_int
                || {
                    info = phar_get_entry_info(
                        phar,
                        entry,
                        entry_len,
                        ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
                        0 as ::core::ffi::c_int,
                    );
                    php_zend_type_core::ptr_is_absent(info.is_null())
                }
            {
                phar_do_404(phar, fname, fname_len, f404, f404_len, entry, entry_len);
                _zend_bailout(
                    b"/home/hatch/workspace/php-src/ext/phar/phar_object.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    818 as uint32_t,
                );
            }
            if php_zend_type_core::ptr_is_present(mimeoverride.is_null())
                && zend_hash_num_elements((*mimeoverride).value.arr) != 0
            {
                let mut ext: *const ::core::ffi::c_char = zend_memrchr(
                    entry as *const ::core::ffi::c_void,
                    '.' as i32,
                    entry_len,
                ) as *const ::core::ffi::c_char;
                let mut val: *mut zval = ::core::ptr::null_mut::<zval>();
                if php_zend_type_core::ptr_is_present(ext.is_null()) {
                    ext = ext.offset(1);
                    val = zend_hash_str_find((*mimeoverride).value.arr, ext, strlen(ext))
                        as *mut zval;
                    if php_zend_type_core::ptr_is_present(val.is_null()) {
                        match zval_get_type(val) as ::core::ffi::c_int {
                            IS_LONG => {
                                if (*val).value.lval == PHAR_MIME_PHP as zend_long
                                    || (*val).value.lval == PHAR_MIME_PHPS as zend_long
                                {
                                    mime_type = b"\0" as *const u8 as *const ::core::ffi::c_char
                                        as *mut ::core::ffi::c_char;
                                    code = (*val).value.lval as ::core::ffi::c_int;
                                } else {
                                    zend_throw_exception_ex(
                                        phar_ce_PharException,
                                        0 as zend_long,
                                        b"Unknown mime type specifier used, only Phar::PHP, Phar::PHPS and a mime type string are allowed\0"
                                            as *const u8 as *const ::core::ffi::c_char,
                                    );
                                    if php_zend_type_core::value_is_nonzero(free_pathinfo) {
                                        _efree(path_info as *mut ::core::ffi::c_void);
                                    }
                                    _efree(pt as *mut ::core::ffi::c_void);
                                    _efree(entry as *mut ::core::ffi::c_void);
                                    return;
                                }
                            }
                            IS_STRING => {
                                mime_type = &raw mut (*(*val).value.str_0).val
                                    as *mut ::core::ffi::c_char;
                                code = PHAR_MIME_OTHER;
                            }
                            _ => {
                                zend_throw_exception_ex(
                                    phar_ce_PharException,
                                    0 as zend_long,
                                    b"Unknown mime type specifier used (not a string or int), only Phar::PHP, Phar::PHPS and a mime type string are allowed\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                );
                                if php_zend_type_core::value_is_nonzero(free_pathinfo) {
                                    _efree(path_info as *mut ::core::ffi::c_void);
                                }
                                _efree(pt as *mut ::core::ffi::c_void);
                                _efree(entry as *mut ::core::ffi::c_void);
                                return;
                            }
                        }
                    }
                }
            }
            if php_zend_type_core::ptr_is_absent(mime_type.is_null()) {
                code = phar_file_type(
                    &raw mut phar_globals.mime_types,
                    entry,
                    &raw mut mime_type,
                );
            }
            phar_file_action(
                phar,
                info,
                mime_type,
                code,
                entry,
                entry_len,
                fname,
                pt,
                ru,
                ru_len,
            );
        }
        _ => {}
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_Phar_mungServer(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut mungvalues: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut data: *mut zval = ::core::ptr::null_mut::<zval>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"a\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut mungvalues,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if zend_hash_num_elements((*mungvalues).value.arr) == 0 {
        zend_throw_exception_ex(
            phar_ce_PharException,
            0 as zend_long,
            b"No values passed to Phar::mungServer(), expecting an array of any of these strings: PHP_SELF, REQUEST_URI, SCRIPT_FILENAME, SCRIPT_NAME\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if zend_hash_num_elements((*mungvalues).value.arr) > 4 as uint32_t {
        zend_throw_exception_ex(
            phar_ce_PharException,
            0 as zend_long,
            b"Too many values passed to Phar::mungServer(), expecting an array of any of these strings: PHP_SELF, REQUEST_URI, SCRIPT_FILENAME, SCRIPT_NAME\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    phar_request_initialize();
    let mut __ht: *const HashTable = (*mungvalues).value.arr;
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
        if !((zval_get_type(_z) as ::core::ffi::c_int == 0 as ::core::ffi::c_int))
        {
            data = _z;
            if zval_get_type(data) as ::core::ffi::c_int != IS_STRING {
                zend_throw_exception_ex(
                    phar_ce_PharException,
                    0 as zend_long,
                    b"Non-string value passed to Phar::mungServer(), expecting an array of any of these strings: PHP_SELF, REQUEST_URI, SCRIPT_FILENAME, SCRIPT_NAME\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
                return;
            }
            if zend_string_equals_cstr(
                (*data).value.str_0,
                b"PHP_SELF\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) {
                phar_globals.phar_SERVER_mung_list |= PHAR_MUNG_PHP_SELF;
            } else if zend_string_equals_cstr(
                (*data).value.str_0,
                b"REQUEST_URI\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) {
                phar_globals.phar_SERVER_mung_list |= PHAR_MUNG_REQUEST_URI;
            } else if zend_string_equals_cstr(
                (*data).value.str_0,
                b"SCRIPT_NAME\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) {
                phar_globals.phar_SERVER_mung_list |= PHAR_MUNG_SCRIPT_NAME;
            } else if zend_string_equals_cstr(
                (*data).value.str_0,
                b"SCRIPT_FILENAME\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) {
                phar_globals.phar_SERVER_mung_list |= PHAR_MUNG_SCRIPT_FILENAME;
            }
        }
        _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize) as *mut zval;
        _count = _count.wrapping_sub(1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zim_Phar_interceptFileFuncs(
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
    phar_intercept_functions();
}
#[no_mangle]
pub unsafe extern "C" fn zim_Phar_createDefaultStub(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut index: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut webindex: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut stub: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut index_len: size_t = 0 as size_t;
    let mut webindex_len: size_t = 0 as size_t;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"|p!p!\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut index,
        &raw mut index_len,
        &raw mut webindex,
        &raw mut webindex_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    stub = phar_create_default_stub(index, webindex, &raw mut error);
    if php_zend_type_core::ptr_is_present(error.is_null()) {
        zend_throw_exception_ex(
            phar_ce_PharException,
            0 as zend_long,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            error,
        );
        _efree(error as *mut ::core::ffi::c_void);
        return;
    }
    let mut __z: *mut zval = return_value;
    let mut __s: *mut zend_string = stub;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Phar_mapPhar(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut alias: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut alias_len: size_t = 0 as size_t;
    let mut dataoffset: zend_long = 0 as zend_long;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"|s!l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut alias,
        &raw mut alias_len,
        &raw mut dataoffset,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    phar_request_initialize();
    (*return_value).u1.type_info = (if phar_open_executed_filename(
        alias,
        alias_len,
        &raw mut error,
    ) as ::core::ffi::c_int == SUCCESS as ::core::ffi::c_int
    {
        IS_TRUE
    } else {
        IS_FALSE
    }) as uint32_t;
    if php_zend_type_core::ptr_is_present(error.is_null()) {
        zend_throw_exception_ex(
            phar_ce_PharException,
            0 as zend_long,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            error,
        );
        _efree(error as *mut ::core::ffi::c_void);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zim_Phar_loadPhar(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut fname: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut alias: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut fname_len: size_t = 0;
    let mut alias_len: size_t = 0 as size_t;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"p|s!\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut fname,
        &raw mut fname_len,
        &raw mut alias,
        &raw mut alias_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    phar_request_initialize();
    (*return_value).u1.type_info = (if phar_open_from_filename(
        fname,
        fname_len,
        alias,
        alias_len,
        0x8 as uint32_t,
        ::core::ptr::null_mut::<*mut phar_archive_data>(),
        &raw mut error,
    ) as ::core::ffi::c_int == SUCCESS as ::core::ffi::c_int
    {
        IS_TRUE
    } else {
        IS_FALSE
    }) as uint32_t;
    if php_zend_type_core::ptr_is_present(error.is_null()) {
        zend_throw_exception_ex(
            phar_ce_PharException,
            0 as zend_long,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            error,
        );
        _efree(error as *mut ::core::ffi::c_void);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zim_Phar_apiVersion(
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
    let mut __z: *mut zval = return_value;
    let mut __s: *mut zend_string = zend_string_init(
        b"1.1.1\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
            .wrapping_sub(1 as size_t),
        false,
    ) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Phar_canCompress(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut method: zend_long = 0 as zend_long;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"|l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut method,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    phar_request_initialize();
    match method {
        4096 => {
            if phar_globals.has_zlib {
                (*return_value).u1.type_info = IS_TRUE as uint32_t;
                return;
            } else {
                (*return_value).u1.type_info = IS_FALSE as uint32_t;
                return;
            }
        }
        8192 => {
            if phar_globals.has_bz2 {
                (*return_value).u1.type_info = IS_TRUE as uint32_t;
                return;
            } else {
                (*return_value).u1.type_info = IS_FALSE as uint32_t;
                return;
            }
        }
        _ => {
            if phar_globals.has_zlib as ::core::ffi::c_int != 0
                || phar_globals.has_bz2 as ::core::ffi::c_int != 0
            {
                (*return_value).u1.type_info = IS_TRUE as uint32_t;
                return;
            } else {
                (*return_value).u1.type_info = IS_FALSE as uint32_t;
                return;
            }
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_Phar_canWrite(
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
    (*return_value).u1.type_info = (if !phar_globals.readonly {
        IS_TRUE
    } else {
        IS_FALSE
    }) as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Phar_isValidPharFilename(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut fname: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut ext_str: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut fname_len: size_t = 0;
    let mut ext_len: size_t = 0;
    let mut is_executable: ::core::ffi::c_int = 0;
    let mut executable: bool = true;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"p|b\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut fname,
        &raw mut fname_len,
        &raw mut executable,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    is_executable = executable as ::core::ffi::c_int;
    (*return_value).u1.type_info = (if phar_detect_phar_fname_ext(
        fname,
        fname_len,
        &raw mut ext_str,
        &raw mut ext_len,
        is_executable,
        2 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
    ) as ::core::ffi::c_int == SUCCESS as ::core::ffi::c_int
    {
        IS_TRUE
    } else {
        IS_FALSE
    }) as uint32_t;
}
unsafe extern "C" fn phar_spl_foreign_dtor(mut object: *mut spl_filesystem_object) {
    let mut phar: *mut phar_archive_data = (*object).oth as *mut phar_archive_data;
    if (*phar).is_persistent() == 0 {
        phar_archive_delref(phar);
    }
    (*object).oth = NULL_1;
}
unsafe extern "C" fn phar_spl_foreign_clone(
    mut src: *mut spl_filesystem_object,
    mut dst: *mut spl_filesystem_object,
) {
    let mut phar_data: *mut phar_archive_data = (*dst).oth as *mut phar_archive_data;
    if (*phar_data).is_persistent() == 0 {
        (*phar_data).refcount += 1;
    }
}
static mut phar_spl_foreign_handler: spl_other_handler = {
    _spl_other_handler {
        dtor: Some(
            phar_spl_foreign_dtor
               ,
        ),
        clone: Some(
            phar_spl_foreign_clone
               ,
        ),
    }
};
#[no_mangle]
pub unsafe extern "C" fn zim_Phar___construct(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut fname: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut alias: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut arch: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut entry: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut save_fname: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut fname_len: size_t = 0;
    let mut alias_len: size_t = 0 as size_t;
    let mut arch_len: size_t = 0;
    let mut entry_len: size_t = 0;
    let mut is_data: bool = false;
    let mut flags: zend_long = (SPL_FILE_DIR_SKIPDOTS | SPL_FILE_DIR_UNIXPATHS)
        as zend_long;
    let mut format: zend_long = 0 as zend_long;
    let mut phar_obj: *mut phar_archive_object = ::core::ptr::null_mut::<
        phar_archive_object,
    >();
    let mut phar_data: *mut phar_archive_data = ::core::ptr::null_mut::<
        phar_archive_data,
    >();
    let mut zobj: *mut zval = &raw mut (*execute_data).This;
    let mut arg1: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut arg2: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    phar_obj = ((*zobj).value.obj as *mut ::core::ffi::c_char)
        .offset(-((*(*(*zobj).value.obj).handlers).offset as isize))
        as *mut phar_archive_object;
    is_data = instanceof_function((*(*zobj).value.obj).ce, phar_ce_data);
    if is_data {
        if zend_parse_parameters(
            (*execute_data).This.u2.num_args,
            b"p|ls!l\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut fname,
            &raw mut fname_len,
            &raw mut flags,
            &raw mut alias,
            &raw mut alias_len,
            &raw mut format,
        ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
        {
            return;
        }
    } else if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"p|ls!\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut fname,
        &raw mut fname_len,
        &raw mut flags,
        &raw mut alias,
        &raw mut alias_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return
    }
    if php_zend_type_core::ptr_is_present((*phar_obj).archive.is_null()) {
        zend_throw_exception_ex(
            spl_ce_BadMethodCallException,
            0 as zend_long,
            b"Cannot call constructor twice\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    save_fname = fname;
    if SUCCESS as ::core::ffi::c_int
        == phar_split_fname(
            fname,
            fname_len,
            &raw mut arch,
            &raw mut arch_len,
            &raw mut entry,
            &raw mut entry_len,
            !is_data as ::core::ffi::c_int,
            2 as ::core::ffi::c_int,
        ) as ::core::ffi::c_int
    {
        fname = arch;
        fname_len = arch_len;
    }
    if phar_open_or_create_filename(
        fname,
        fname_len,
        alias,
        alias_len,
        is_data,
        REPORT_ERRORS as uint32_t,
        &raw mut phar_data,
        &raw mut error,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        if fname == arch && fname != save_fname {
            _efree(arch as *mut ::core::ffi::c_void);
            fname = save_fname;
        }
        if php_zend_type_core::ptr_is_present(entry.is_null()) {
            _efree(entry as *mut ::core::ffi::c_void);
        }
        if php_zend_type_core::ptr_is_present(error.is_null()) {
            zend_throw_exception_ex(
                spl_ce_UnexpectedValueException,
                0 as zend_long,
                b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                error,
            );
            _efree(error as *mut ::core::ffi::c_void);
        } else {
            zend_throw_exception_ex(
                spl_ce_UnexpectedValueException,
                0 as zend_long,
                b"Phar creation or opening failed\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
        return;
    }
    if is_data as ::core::ffi::c_int != 0
        && (*phar_data).is_tar() as ::core::ffi::c_int != 0
        && (*phar_data).is_brandnew() as ::core::ffi::c_int != 0
        && format == PHAR_FORMAT_ZIP as zend_long
    {
        (*phar_data).set_is_zip(1 as uint32_t as uint32_t);
        (*phar_data).set_is_tar(0 as uint32_t as uint32_t);
    }
    if fname == arch {
        _efree(arch as *mut ::core::ffi::c_void);
        fname = save_fname;
    }
    if is_data as ::core::ffi::c_int != 0 && (*phar_data).is_data() == 0
        || !is_data && (*phar_data).is_data() as ::core::ffi::c_int != 0
    {
        if is_data {
            zend_throw_exception_ex(
                spl_ce_UnexpectedValueException,
                0 as zend_long,
                b"PharData class can only be used for non-executable tar and zip archives\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        } else {
            zend_throw_exception_ex(
                spl_ce_UnexpectedValueException,
                0 as zend_long,
                b"Phar class can only be used for executable tar and zip archives\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
        _efree(entry as *mut ::core::ffi::c_void);
        return;
    }
    is_data = (*phar_data).is_data() != 0;
    if (*phar_data).is_persistent() == 0 {
        (*phar_data).refcount += 1;
    }
    (*phar_obj).archive = phar_data;
    (*phar_obj).spl.oth_handler = &raw const phar_spl_foreign_handler;
    if php_zend_type_core::ptr_is_present(entry.is_null()) {
        fname_len = zend_spprintf(
            &raw mut fname,
            0 as size_t,
            b"phar://%s%s\0" as *const u8 as *const ::core::ffi::c_char,
            (*phar_data).fname,
            entry,
        );
        _efree(entry as *mut ::core::ffi::c_void);
    } else {
        fname_len = zend_spprintf(
            &raw mut fname,
            0 as size_t,
            b"phar://%s\0" as *const u8 as *const ::core::ffi::c_char,
            (*phar_data).fname,
        );
    }
    let mut __z: *mut zval = &raw mut arg1;
    let mut __s: *mut zend_string = zend_string_init(
        fname,
        fname_len,
        false,
    ) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    let mut __z_0: *mut zval = &raw mut arg2;
    (*__z_0).value.lval = flags;
    (*__z_0).u1.type_info = IS_LONG as uint32_t;
    zend_call_known_instance_method_with_2_params(
        (*spl_ce_RecursiveDirectoryIterator).constructor as *mut zend_function,
        (*zobj).value.obj as *mut zend_object,
        ::core::ptr::null_mut::<zval>(),
        &raw mut arg1,
        &raw mut arg2,
    );
    zval_ptr_dtor(&raw mut arg1);
    if (*phar_data).is_persistent() == 0 {
        (*(*phar_obj).archive).set_is_data(is_data as uint32_t as uint32_t);
    } else if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
        zend_hash_str_add_ptr(
            &raw mut phar_globals.phar_persist_map,
            (*phar_obj).archive as *const ::core::ffi::c_char,
            ::core::mem::size_of::<*mut phar_archive_data>() as size_t,
            phar_obj as *mut ::core::ffi::c_void,
        );
    }
    (*phar_obj).spl.info_class = phar_ce_entry;
    _efree(fname as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn zim_Phar_getSupportedSignatures(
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
    add_next_index_stringl(
        return_value,
        b"MD5\0" as *const u8 as *const ::core::ffi::c_char,
        3 as size_t,
    );
    add_next_index_stringl(
        return_value,
        b"SHA-1\0" as *const u8 as *const ::core::ffi::c_char,
        5 as size_t,
    );
    add_next_index_stringl(
        return_value,
        b"SHA-256\0" as *const u8 as *const ::core::ffi::c_char,
        7 as size_t,
    );
    add_next_index_stringl(
        return_value,
        b"SHA-512\0" as *const u8 as *const ::core::ffi::c_char,
        7 as size_t,
    );
    add_next_index_stringl(
        return_value,
        b"OpenSSL\0" as *const u8 as *const ::core::ffi::c_char,
        7 as size_t,
    );
    add_next_index_stringl(
        return_value,
        b"OpenSSL_SHA256\0" as *const u8 as *const ::core::ffi::c_char,
        14 as size_t,
    );
    add_next_index_stringl(
        return_value,
        b"OpenSSL_SHA512\0" as *const u8 as *const ::core::ffi::c_char,
        14 as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zim_Phar_getSupportedCompression(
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
    phar_request_initialize();
    if phar_globals.has_zlib {
        add_next_index_stringl(
            return_value,
            b"GZ\0" as *const u8 as *const ::core::ffi::c_char,
            2 as size_t,
        );
    }
    if phar_globals.has_bz2 {
        add_next_index_stringl(
            return_value,
            b"BZIP2\0" as *const u8 as *const ::core::ffi::c_char,
            5 as size_t,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn zim_Phar_unlinkArchive(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut fname: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut arch: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut entry: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut fname_len: size_t = 0;
    let mut arch_len: size_t = 0;
    let mut entry_len: size_t = 0;
    let mut phar: *mut phar_archive_data = ::core::ptr::null_mut::<phar_archive_data>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"p\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut fname,
        &raw mut fname_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if php_zend_type_core::value_is_zero(fname_len) {
        zend_throw_exception_ex(
            phar_ce_PharException,
            0 as zend_long,
            b"Unknown phar archive \"\"\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if FAILURE as ::core::ffi::c_int
        == phar_open_from_filename(
            fname,
            fname_len,
            ::core::ptr::null_mut::<::core::ffi::c_char>(),
            0 as size_t,
            REPORT_ERRORS as uint32_t,
            &raw mut phar,
            &raw mut error,
        ) as ::core::ffi::c_int
    {
        if php_zend_type_core::ptr_is_present(error.is_null()) {
            zend_throw_exception_ex(
                phar_ce_PharException,
                0 as zend_long,
                b"Unknown phar archive \"%s\": %s\0" as *const u8
                    as *const ::core::ffi::c_char,
                fname,
                error,
            );
            _efree(error as *mut ::core::ffi::c_void);
        } else {
            zend_throw_exception_ex(
                phar_ce_PharException,
                0 as zend_long,
                b"Unknown phar archive \"%s\"\0" as *const u8
                    as *const ::core::ffi::c_char,
                fname,
            );
        }
        return;
    }
    let mut zend_file_name: *mut zend_string = zend_get_executed_filename_ex();
    if php_zend_type_core::ptr_is_present(zend_file_name.is_null())
        && zend_string_starts_with_cstr_ci(
            zend_file_name,
            b"phar://\0" as *const u8 as *const ::core::ffi::c_char,
            strlen(b"phar://\0" as *const u8 as *const ::core::ffi::c_char),
        ) as ::core::ffi::c_int != 0
        && SUCCESS as ::core::ffi::c_int
            == phar_split_fname(
                &raw mut (*zend_file_name).val as *mut ::core::ffi::c_char,
                (*zend_file_name).len,
                &raw mut arch,
                &raw mut arch_len,
                &raw mut entry,
                &raw mut entry_len,
                2 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            ) as ::core::ffi::c_int
    {
        if arch_len == fname_len
            && memcmp(
                arch as *const ::core::ffi::c_void,
                fname as *const ::core::ffi::c_void,
                arch_len,
            ) == 0
        {
            zend_throw_exception_ex(
                phar_ce_PharException,
                0 as zend_long,
                b"phar archive \"%s\" cannot be unlinked from within itself\0"
                    as *const u8 as *const ::core::ffi::c_char,
                fname,
            );
            _efree(arch as *mut ::core::ffi::c_void);
            _efree(entry as *mut ::core::ffi::c_void);
            return;
        }
        _efree(arch as *mut ::core::ffi::c_void);
        _efree(entry as *mut ::core::ffi::c_void);
    }
    if (*phar).is_persistent() != 0 {
        zend_throw_exception_ex(
            phar_ce_PharException,
            0 as zend_long,
            b"phar archive \"%s\" is in phar.cache_list, cannot unlinkArchive()\0"
                as *const u8 as *const ::core::ffi::c_char,
            fname,
        );
        return;
    }
    if php_zend_type_core::value_is_nonzero((*phar).refcount) {
        zend_throw_exception_ex(
            phar_ce_PharException,
            0 as zend_long,
            b"phar archive \"%s\" has open file handles or objects.  fclose() all file handles, and unset() all objects prior to calling unlinkArchive()\0"
                as *const u8 as *const ::core::ffi::c_char,
            fname,
        );
        return;
    }
    fname = _estrndup((*phar).fname, (*phar).fname_len as size_t);
    phar_globals.last_phar = ::core::ptr::null_mut::<phar_archive_data>();
    phar_globals.last_alias = ::core::ptr::null_mut::<::core::ffi::c_char>();
    phar_globals.last_phar_name = phar_globals.last_alias;
    phar_archive_delref(phar);
    unlink(fname);
    _efree(fname as *mut ::core::ffi::c_void);
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Phar___destruct(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut zobj: *mut zval = &raw mut (*execute_data).This;
    let mut phar_obj: *mut phar_archive_object = ((*zobj).value.obj
        as *mut ::core::ffi::c_char)
        .offset(-((*(*(*zobj).value.obj).handlers).offset as isize))
        as *mut phar_archive_object;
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
    if php_zend_type_core::ptr_is_present((*phar_obj).archive.is_null())
        && (*(*phar_obj).archive).is_persistent() as ::core::ffi::c_int != 0
    {
        zend_hash_str_del(
            &raw mut phar_globals.phar_persist_map,
            (*phar_obj).archive as *const ::core::ffi::c_char,
            ::core::mem::size_of::<*mut phar_archive_data>() as size_t,
        );
    }
}
unsafe extern "C" fn phar_build(
    mut iter: *mut zend_object_iterator,
    mut puser: *mut ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut current_block: u64;
    let mut value: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut close_fp: bool = true;
    let mut p_obj: *mut _phar_t = puser as *mut _phar_t;
    let mut str_key_len: size_t = 0;
    let mut base_len: size_t = if php_zend_type_core::ptr_is_present((*p_obj).base.is_null()) {
        (*(*p_obj).base).len
    } else {
        0 as size_t
    };
    let mut data: *mut phar_entry_data = ::core::ptr::null_mut::<phar_entry_data>();
    let mut fp: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    let mut fname_len: size_t = 0;
    let mut contents_len: size_t = 0;
    let mut fname: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut base: *mut ::core::ffi::c_char = if php_zend_type_core::ptr_is_present((*p_obj).base.is_null()) {
        &raw mut (*(*p_obj).base).val as *mut ::core::ffi::c_char
    } else {
        ::core::ptr::null_mut::<::core::ffi::c_char>()
    };
    let mut save: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut temp: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut opened: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut str_key: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut ce: *mut zend_class_entry = (*p_obj).c;
    let mut phar_obj: *mut phar_archive_object = (*p_obj).p;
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
    let mut ch: ::core::ffi::c_char = 0;
    value = (*(*iter).funcs)
        .get_current_data
        .expect("non-null function pointer")(iter as *mut zend_object_iterator)
        as *mut zval;
    if php_zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
        return ZEND_HASH_APPLY_STOP;
    }
    if php_zend_type_core::ptr_is_absent(value.is_null()) {
        zend_throw_exception_ex(
            spl_ce_UnexpectedValueException,
            0 as zend_long,
            b"Iterator %s returned no value\0" as *const u8
                as *const ::core::ffi::c_char,
            &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
        );
        return ZEND_HASH_APPLY_STOP;
    }
    match zval_get_type(value) as ::core::ffi::c_int {
        IS_STRING => {
            fname = &raw mut (*(*value).value.str_0).val as *mut ::core::ffi::c_char;
            fname_len = (*(*value).value.str_0).len;
            current_block = 3587199344308258139;
        }
        IS_RESOURCE => {
            fp = zend_fetch_resource2_ex(
                value,
                b"stream\0" as *const u8 as *const ::core::ffi::c_char,
                php_file_le_stream(),
                php_file_le_pstream(),
            ) as *mut php_stream;
            if php_zend_type_core::ptr_is_absent(fp.is_null()) {
                zend_throw_exception_ex(
                    spl_ce_BadMethodCallException,
                    0 as zend_long,
                    b"Iterator %s returned an invalid stream handle\0" as *const u8
                        as *const ::core::ffi::c_char,
                    &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
                );
                return ZEND_HASH_APPLY_STOP;
            }
            if (*(*iter).funcs).get_current_key.is_some() {
                let mut key: zval = _zval_struct {
                    value: _zend_value { lval: 0 },
                    u1: C2RustUnnamed_0 { type_info: 0 },
                    u2: C2RustUnnamed { next: 0 },
                };
                (*(*iter).funcs)
                    .get_current_key
                    .expect(
                        "non-null function pointer",
                    )(iter as *mut zend_object_iterator, &raw mut key);
                if php_zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
                    return ZEND_HASH_APPLY_STOP;
                }
                if zval_get_type(&raw mut key) as ::core::ffi::c_int != IS_STRING {
                    zval_ptr_dtor(&raw mut key);
                    zend_throw_exception_ex(
                        spl_ce_UnexpectedValueException,
                        0 as zend_long,
                        b"Iterator %s returned an invalid key (must return a string)\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
                    );
                    return ZEND_HASH_APPLY_STOP;
                }
                str_key_len = (*key.value.str_0).len;
                str_key = _estrndup(
                    &raw mut (*key.value.str_0).val as *mut ::core::ffi::c_char,
                    str_key_len,
                );
                save = str_key;
                zval_ptr_dtor_str(&raw mut key);
            } else {
                zend_throw_exception_ex(
                    spl_ce_UnexpectedValueException,
                    0 as zend_long,
                    b"Iterator %s returned an invalid key (must return a string)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
                );
                return ZEND_HASH_APPLY_STOP;
            }
            close_fp = false;
            opened = zend_string_init(
                b"[stream]\0" as *const u8 as *const ::core::ffi::c_char,
                strlen(b"[stream]\0" as *const u8 as *const ::core::ffi::c_char),
                false,
            ) as *mut zend_string;
            current_block = 9545749319694579423;
        }
        IS_OBJECT => {
            if instanceof_function((*(*value).value.obj).ce, spl_ce_SplFileInfo) {
                let mut test: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                    ::core::ffi::c_char,
                >();
                let mut intern: *mut spl_filesystem_object = ((*value).value.obj
                    as *mut ::core::ffi::c_char)
                    .offset(-((*(*(*value).value.obj).handlers).offset as isize))
                    as *mut spl_filesystem_object;
                if php_zend_type_core::value_is_zero(base_len) {
                    zend_throw_exception_ex(
                        spl_ce_BadMethodCallException,
                        0 as zend_long,
                        b"Iterator %s returns an SplFileInfo object, so base directory must be specified\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
                    );
                    return ZEND_HASH_APPLY_STOP;
                }
                match (*intern).type_0 as ::core::ffi::c_uint {
                    1 => {
                        current_block = 9853141518545631134;
                        match current_block {
                            3205288925117776855 => {
                                fname = expand_filepath(
                                    &raw mut (*(*intern).file_name).val
                                        as *mut ::core::ffi::c_char,
                                    ::core::ptr::null_mut::<::core::ffi::c_char>(),
                                );
                                if php_zend_type_core::ptr_is_absent(fname.is_null()) {
                                    zend_throw_exception_ex(
                                        spl_ce_UnexpectedValueException,
                                        0 as zend_long,
                                        b"Could not resolve file path\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                    );
                                    return ZEND_HASH_APPLY_STOP;
                                }
                                fname_len = strlen(fname);
                                save = fname;
                            }
                            _ => {
                                let mut test_str: *mut zend_string = spl_filesystem_object_get_path(
                                    intern,
                                );
                                fname_len = zend_spprintf(
                                    &raw mut fname,
                                    0 as size_t,
                                    b"%s%c%s\0" as *const u8 as *const ::core::ffi::c_char,
                                    &raw mut (*test_str).val as *mut ::core::ffi::c_char,
                                    DEFAULT_SLASH,
                                    &raw mut (*intern).u.dir.entry.d_name
                                        as *mut ::core::ffi::c_char,
                                );
                                zend_string_release_ex(
                                    test_str as *mut zend_string,
                                    false_0 != 0,
                                );
                                if _php_stream_stat_path(
                                    fname,
                                    0 as ::core::ffi::c_int,
                                    &raw mut ssb,
                                    ::core::ptr::null_mut::<php_stream_context>(),
                                ) == 0 as ::core::ffi::c_int
                                    && ssb.sb.st_mode & __S_IFMT as __mode_t
                                        == 0o40000 as __mode_t
                                {
                                    _efree(fname as *mut ::core::ffi::c_void);
                                    return ZEND_HASH_APPLY_KEEP;
                                }
                                test = expand_filepath(
                                    fname,
                                    ::core::ptr::null_mut::<::core::ffi::c_char>(),
                                );
                                _efree(fname as *mut ::core::ffi::c_void);
                                if php_zend_type_core::ptr_is_present(test.is_null()) {
                                    fname = test;
                                    fname_len = strlen(fname);
                                } else {
                                    zend_throw_exception_ex(
                                        spl_ce_UnexpectedValueException,
                                        0 as zend_long,
                                        b"Could not resolve file path\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                    );
                                    return ZEND_HASH_APPLY_STOP;
                                }
                                save = fname;
                            }
                        }
                        current_block = 3587199344308258139;
                    }
                    0 | 2 => {
                        current_block = 3205288925117776855;
                        match current_block {
                            3205288925117776855 => {
                                fname = expand_filepath(
                                    &raw mut (*(*intern).file_name).val
                                        as *mut ::core::ffi::c_char,
                                    ::core::ptr::null_mut::<::core::ffi::c_char>(),
                                );
                                if php_zend_type_core::ptr_is_absent(fname.is_null()) {
                                    zend_throw_exception_ex(
                                        spl_ce_UnexpectedValueException,
                                        0 as zend_long,
                                        b"Could not resolve file path\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                    );
                                    return ZEND_HASH_APPLY_STOP;
                                }
                                fname_len = strlen(fname);
                                save = fname;
                            }
                            _ => {
                                let mut test_str: *mut zend_string = spl_filesystem_object_get_path(
                                    intern,
                                );
                                fname_len = zend_spprintf(
                                    &raw mut fname,
                                    0 as size_t,
                                    b"%s%c%s\0" as *const u8 as *const ::core::ffi::c_char,
                                    &raw mut (*test_str).val as *mut ::core::ffi::c_char,
                                    DEFAULT_SLASH,
                                    &raw mut (*intern).u.dir.entry.d_name
                                        as *mut ::core::ffi::c_char,
                                );
                                zend_string_release_ex(
                                    test_str as *mut zend_string,
                                    false_0 != 0,
                                );
                                if _php_stream_stat_path(
                                    fname,
                                    0 as ::core::ffi::c_int,
                                    &raw mut ssb,
                                    ::core::ptr::null_mut::<php_stream_context>(),
                                ) == 0 as ::core::ffi::c_int
                                    && ssb.sb.st_mode & __S_IFMT as __mode_t
                                        == 0o40000 as __mode_t
                                {
                                    _efree(fname as *mut ::core::ffi::c_void);
                                    return ZEND_HASH_APPLY_KEEP;
                                }
                                test = expand_filepath(
                                    fname,
                                    ::core::ptr::null_mut::<::core::ffi::c_char>(),
                                );
                                _efree(fname as *mut ::core::ffi::c_void);
                                if php_zend_type_core::ptr_is_present(test.is_null()) {
                                    fname = test;
                                    fname_len = strlen(fname);
                                } else {
                                    zend_throw_exception_ex(
                                        spl_ce_UnexpectedValueException,
                                        0 as zend_long,
                                        b"Could not resolve file path\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                    );
                                    return ZEND_HASH_APPLY_STOP;
                                }
                                save = fname;
                            }
                        }
                        current_block = 3587199344308258139;
                    }
                    _ => {
                        current_block = 2175206323823670260;
                    }
                }
            } else {
                current_block = 2175206323823670260;
            }
        }
        _ => {
            current_block = 2175206323823670260;
        }
    }
    match current_block {
        2175206323823670260 => {
            zend_throw_exception_ex(
                spl_ce_UnexpectedValueException,
                0 as zend_long,
                b"Iterator %s returned an invalid value (must return a string, a stream, or an SplFileInfo object)\0"
                    as *const u8 as *const ::core::ffi::c_char,
                &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
            );
            return ZEND_HASH_APPLY_STOP;
        }
        3587199344308258139 => {
            if php_zend_type_core::value_is_nonzero(base_len) {
                temp = expand_filepath(
                    base,
                    ::core::ptr::null_mut::<::core::ffi::c_char>(),
                );
                if php_zend_type_core::ptr_is_absent(temp.is_null()) {
                    zend_throw_exception_ex(
                        spl_ce_UnexpectedValueException,
                        0 as zend_long,
                        b"Could not resolve file path\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    if php_zend_type_core::ptr_is_present(save.is_null()) {
                        _efree(save as *mut ::core::ffi::c_void);
                    }
                    return ZEND_HASH_APPLY_STOP;
                }
                base = temp;
                base_len = strlen(base);
                if fname_len >= base_len
                    && strncmp(fname, base, base_len) == 0 as ::core::ffi::c_int
                    && {
                        ch = *fname
                            .offset(
                                base_len
                                    .wrapping_sub(
                                        (*base.offset(base_len.wrapping_sub(1 as size_t) as isize)
                                            as ::core::ffi::c_int == '/' as i32) as ::core::ffi::c_int
                                            as size_t,
                                    ) as isize,
                            );
                        ch as ::core::ffi::c_int == '\0' as i32
                            || ch as ::core::ffi::c_int == '/' as i32
                    }
                {
                    str_key_len = fname_len.wrapping_sub(base_len);
                    if php_zend_type_core::value_is_nonpositive(str_key_len) {
                        if php_zend_type_core::ptr_is_present(save.is_null()) {
                            _efree(save as *mut ::core::ffi::c_void);
                            _efree(temp as *mut ::core::ffi::c_void);
                        }
                        return ZEND_HASH_APPLY_KEEP;
                    }
                    str_key = fname.offset(base_len as isize);
                    if *str_key as ::core::ffi::c_int == '/' as i32
                        || *str_key as ::core::ffi::c_int == '\\' as i32
                    {
                        str_key = str_key.offset(1);
                        str_key_len = str_key_len.wrapping_sub(1);
                    }
                } else {
                    zend_throw_exception_ex(
                        spl_ce_UnexpectedValueException,
                        0 as zend_long,
                        b"Iterator %s returned a path \"%s\" that is not in the base directory \"%s\"\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
                        fname,
                        base,
                    );
                    if php_zend_type_core::ptr_is_present(save.is_null()) {
                        _efree(save as *mut ::core::ffi::c_void);
                        _efree(temp as *mut ::core::ffi::c_void);
                    }
                    return ZEND_HASH_APPLY_STOP;
                }
            } else if (*(*iter).funcs).get_current_key.is_some() {
                let mut key_0: zval = _zval_struct {
                    value: _zend_value { lval: 0 },
                    u1: C2RustUnnamed_0 { type_info: 0 },
                    u2: C2RustUnnamed { next: 0 },
                };
                (*(*iter).funcs)
                    .get_current_key
                    .expect(
                        "non-null function pointer",
                    )(iter as *mut zend_object_iterator, &raw mut key_0);
                if php_zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
                    return ZEND_HASH_APPLY_STOP;
                }
                if zval_get_type(&raw mut key_0) as ::core::ffi::c_int != IS_STRING {
                    zval_ptr_dtor(&raw mut key_0);
                    zend_throw_exception_ex(
                        spl_ce_UnexpectedValueException,
                        0 as zend_long,
                        b"Iterator %s returned an invalid key (must return a string)\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
                    );
                    return ZEND_HASH_APPLY_STOP;
                }
                str_key_len = (*key_0.value.str_0).len;
                str_key = _estrndup(
                    &raw mut (*key_0.value.str_0).val as *mut ::core::ffi::c_char,
                    str_key_len,
                );
                save = str_key;
                zval_ptr_dtor_str(&raw mut key_0);
            } else {
                zend_throw_exception_ex(
                    spl_ce_UnexpectedValueException,
                    0 as zend_long,
                    b"Iterator %s returned an invalid key (must return a string)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
                );
                return ZEND_HASH_APPLY_STOP;
            }
            if php_check_open_basedir(fname) != 0 {
                zend_throw_exception_ex(
                    spl_ce_UnexpectedValueException,
                    0 as zend_long,
                    b"Iterator %s returned a path \"%s\" that open_basedir prevents opening\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
                    fname,
                );
                if php_zend_type_core::ptr_is_present(save.is_null()) {
                    _efree(save as *mut ::core::ffi::c_void);
                }
                if php_zend_type_core::ptr_is_present(temp.is_null()) {
                    _efree(temp as *mut ::core::ffi::c_void);
                }
                return ZEND_HASH_APPLY_STOP;
            }
            fp = _php_stream_open_wrapper_ex(
                fname,
                b"rb\0" as *const u8 as *const ::core::ffi::c_char,
                0x10 as ::core::ffi::c_int | 0 as ::core::ffi::c_int,
                &raw mut opened,
                ::core::ptr::null_mut::<php_stream_context>(),
            );
            if php_zend_type_core::ptr_is_absent(fp.is_null()) {
                zend_throw_exception_ex(
                    spl_ce_UnexpectedValueException,
                    0 as zend_long,
                    b"Iterator %s returned a file that could not be opened \"%s\"\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
                    fname,
                );
                if php_zend_type_core::ptr_is_present(save.is_null()) {
                    _efree(save as *mut ::core::ffi::c_void);
                }
                if php_zend_type_core::ptr_is_present(temp.is_null()) {
                    _efree(temp as *mut ::core::ffi::c_void);
                }
                return ZEND_HASH_APPLY_STOP;
            }
        }
        _ => {}
    }
    if phar_path_is_magic_phar_ex(str_key, str_key_len) {
        if php_zend_type_core::ptr_is_present(save.is_null()) {
            _efree(save as *mut ::core::ffi::c_void);
        }
        if php_zend_type_core::ptr_is_present(temp.is_null()) {
            _efree(temp as *mut ::core::ffi::c_void);
        }
        if php_zend_type_core::ptr_is_present(opened.is_null()) {
            zend_string_release_ex(
                opened as *mut zend_string,
                false,
            );
        }
        if close_fp {
            _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
        }
        return ZEND_HASH_APPLY_KEEP;
    }
    data = phar_get_or_create_entry_data(
        (*(*phar_obj).archive).fname,
        (*(*phar_obj).archive).fname_len as size_t,
        str_key,
        str_key_len,
        b"w+b\0" as *const u8 as *const ::core::ffi::c_char,
        0 as ::core::ffi::c_char,
        &raw mut error,
        1 as ::core::ffi::c_int,
    );
    if php_zend_type_core::ptr_is_absent(data.is_null()) {
        zend_throw_exception_ex(
            spl_ce_BadMethodCallException,
            0 as zend_long,
            b"Entry %s cannot be created: %s\0" as *const u8
                as *const ::core::ffi::c_char,
            str_key,
            error,
        );
        _efree(error as *mut ::core::ffi::c_void);
        if php_zend_type_core::ptr_is_present(save.is_null()) {
            _efree(save as *mut ::core::ffi::c_void);
        }
        if php_zend_type_core::ptr_is_present(opened.is_null()) {
            zend_string_release_ex(
                opened as *mut zend_string,
                false,
            );
        }
        if php_zend_type_core::ptr_is_present(temp.is_null()) {
            _efree(temp as *mut ::core::ffi::c_void);
        }
        if close_fp {
            _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
        }
        return ZEND_HASH_APPLY_STOP;
    } else {
        if php_zend_type_core::ptr_is_present(error.is_null()) {
            _efree(error as *mut ::core::ffi::c_void);
        }
        if (*(*data).internal_file).fp_type as ::core::ffi::c_uint
            == PHAR_MOD as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            _php_stream_free((*(*data).internal_file).fp, PHP_STREAM_FREE_CLOSE);
        }
        (*(*data).internal_file).fp = ::core::ptr::null_mut::<php_stream>();
        (*(*data).internal_file).fp_type = PHAR_UFP;
        (*(*data).internal_file).offset = _php_stream_tell((*p_obj).fp) as zend_long;
        (*(*data).internal_file).offset_abs = (*(*data).internal_file).offset;
        (*data).fp = ::core::ptr::null_mut::<php_stream>();
        _php_stream_copy_to_stream_ex(
            fp,
            (*p_obj).fp,
            -(1 as ::core::ffi::c_int) as size_t,
            &raw mut contents_len,
        );
        (*(*data).internal_file).compressed_filesize = (_php_stream_tell((*p_obj).fp)
            - (*(*data).internal_file).offset as zend_off_t) as uint32_t;
        (*(*data).internal_file).uncompressed_filesize = (*(*data).internal_file)
            .compressed_filesize;
        if _php_stream_stat(fp, &raw mut ssb) != -(1 as ::core::ffi::c_int) {
            (*(*data).internal_file).flags = (ssb.sb.st_mode
                & PHAR_ENT_PERM_MASK as __mode_t) as uint32_t;
        } else {
            let mut mask: mode_t = 0;
            mask = umask(0 as __mode_t) as mode_t;
            umask(mask as __mode_t);
            (*(*data).internal_file).flags = ((*(*data).internal_file).flags
                as ::core::ffi::c_uint & !mask as ::core::ffi::c_uint) as uint32_t;
        }
    }
    if close_fp {
        _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
    }
    add_assoc_str((*p_obj).ret, str_key, opened);
    if php_zend_type_core::ptr_is_present(save.is_null()) {
        _efree(save as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present(temp.is_null()) {
        _efree(temp as *mut ::core::ffi::c_void);
    }
    (*(*data).internal_file).uncompressed_filesize = contents_len as uint32_t;
    (*(*data).internal_file).compressed_filesize = (*(*data).internal_file)
        .uncompressed_filesize;
    phar_entry_delref(data);
    return ZEND_HASH_APPLY_KEEP;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Phar_buildFromDirectory(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut apply_reg: bool = false;
    let mut arg: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut arg2: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut iter: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut iteriter: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut regexiter: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut pass: _phar_t = _phar_t {
        p: ::core::ptr::null_mut::<phar_archive_object>(),
        c: ::core::ptr::null_mut::<zend_class_entry>(),
        base: ::core::ptr::null_mut::<zend_string>(),
        ret: ::core::ptr::null_mut::<zval>(),
        fp: ::core::ptr::null_mut::<php_stream>(),
        count: 0,
    };
    let mut dir: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut regex: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"P|S\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut dir,
        &raw mut regex,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut zobj: *mut zval = &raw mut (*execute_data).This;
    let mut phar_obj: *mut phar_archive_object = ((*zobj).value.obj
        as *mut ::core::ffi::c_char)
        .offset(-((*(*(*zobj).value.obj).handlers).offset as isize))
        as *mut phar_archive_object;
    if php_zend_type_core::ptr_is_absent((*phar_obj).archive.is_null()) {
        zend_throw_exception_ex(
            spl_ce_BadMethodCallException,
            0 as zend_long,
            b"Cannot call method on an uninitialized Phar object\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if phar_globals.readonly as ::core::ffi::c_int != 0
        && (*(*phar_obj).archive).is_data() == 0
    {
        zend_throw_exception_ex(
            spl_ce_UnexpectedValueException,
            0 as zend_long,
            b"Cannot write to archive - write operations restricted by INI setting\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if SUCCESS as ::core::ffi::c_int
        != object_init_ex(&raw mut iter, spl_ce_RecursiveDirectoryIterator)
            as ::core::ffi::c_int
    {
        zval_ptr_dtor(&raw mut iter);
        zend_throw_exception_ex(
            spl_ce_BadMethodCallException,
            0 as zend_long,
            b"Unable to instantiate directory iterator for %s\0" as *const u8
                as *const ::core::ffi::c_char,
            (*(*phar_obj).archive).fname,
        );
        return;
    }
    let mut __z: *mut zval = &raw mut arg;
    let mut __s: *mut zend_string = dir;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t)
    {
        IS_INTERNED_STRING_EX
    } else {
        IS_STRING_EX
    }) as uint32_t;
    let mut __z_0: *mut zval = &raw mut arg2;
    (*__z_0).value.lval = (0x1000 as ::core::ffi::c_int | 0x2000 as ::core::ffi::c_int)
        as zend_long;
    (*__z_0).u1.type_info = IS_LONG as uint32_t;
    zend_call_known_instance_method_with_2_params(
        (*spl_ce_RecursiveDirectoryIterator).constructor as *mut zend_function,
        iter.value.obj as *mut zend_object,
        ::core::ptr::null_mut::<zval>(),
        &raw mut arg,
        &raw mut arg2,
    );
    if php_zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
        zval_ptr_dtor(&raw mut iter);
        return;
    }
    if SUCCESS as ::core::ffi::c_int
        != object_init_ex(&raw mut iteriter, spl_ce_RecursiveIteratorIterator)
            as ::core::ffi::c_int
    {
        zval_ptr_dtor(&raw mut iter);
        zval_ptr_dtor(&raw mut iteriter);
        zend_throw_exception_ex(
            spl_ce_BadMethodCallException,
            0 as zend_long,
            b"Unable to instantiate directory iterator for %s\0" as *const u8
                as *const ::core::ffi::c_char,
            (*(*phar_obj).archive).fname,
        );
        return;
    }
    zend_call_known_instance_method_with_1_params(
        (*spl_ce_RecursiveIteratorIterator).constructor as *mut zend_function,
        iteriter.value.obj as *mut zend_object,
        ::core::ptr::null_mut::<zval>(),
        &raw mut iter,
    );
    if php_zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
        zval_ptr_dtor(&raw mut iter);
        zval_ptr_dtor(&raw mut iteriter);
        return;
    }
    zval_ptr_dtor(&raw mut iter);
    if php_zend_type_core::ptr_is_present(regex.is_null()) && php_zend_type_core::value_is_positive((*regex).len) {
        apply_reg = true;
        if SUCCESS as ::core::ffi::c_int
            != object_init_ex(&raw mut regexiter, spl_ce_RegexIterator)
                as ::core::ffi::c_int
        {
            zval_ptr_dtor(&raw mut iteriter);
            zval_ptr_dtor(&raw mut regexiter);
            zend_throw_exception_ex(
                spl_ce_BadMethodCallException,
                0 as zend_long,
                b"Unable to instantiate regex iterator for %s\0" as *const u8
                    as *const ::core::ffi::c_char,
                (*(*phar_obj).archive).fname,
            );
            return;
        }
        let mut __z_1: *mut zval = &raw mut arg2;
        let mut __s_0: *mut zend_string = regex;
        (*__z_1).value.str_0 = __s_0 as *mut zend_string;
        (*__z_1).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s_0).gc.u.type_info), IS_STR_INTERNED as uint32_t)
        {
            IS_INTERNED_STRING_EX
        } else {
            IS_STRING_EX
        }) as uint32_t;
        zend_call_known_instance_method_with_2_params(
            (*spl_ce_RegexIterator).constructor as *mut zend_function,
            regexiter.value.obj as *mut zend_object,
            ::core::ptr::null_mut::<zval>(),
            &raw mut iteriter,
            &raw mut arg2,
        );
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
    let mut __z_2: *mut zval = return_value;
    (*__z_2).value.arr = __arr as *mut zend_array;
    (*__z_2).u1.type_info = IS_ARRAY_EX as uint32_t;
    pass.c = (if apply_reg as ::core::ffi::c_int != 0 {
        (*regexiter.value.obj).ce
    } else {
        (*iteriter.value.obj).ce
    }) as *mut zend_class_entry;
    pass.p = phar_obj;
    pass.base = dir;
    pass.count = 0 as ::core::ffi::c_int;
    pass.ret = return_value;
    pass.fp = _php_stream_fopen_tmpfile(0 as ::core::ffi::c_int);
    if php_zend_type_core::ptr_is_absent(pass.fp.is_null()) {
        zval_ptr_dtor(&raw mut iteriter);
        if apply_reg {
            zval_ptr_dtor(&raw mut regexiter);
        }
        zend_throw_exception_ex(
            phar_ce_PharException,
            0 as zend_long,
            b"phar \"%s\" unable to create temporary file\0" as *const u8
                as *const ::core::ffi::c_char,
            (*(*phar_obj).archive).fname,
        );
        return;
    }
    if (*(*phar_obj).archive).is_persistent() as ::core::ffi::c_int != 0
        && FAILURE as ::core::ffi::c_int
            == phar_copy_on_write(&raw mut (*phar_obj).archive) as ::core::ffi::c_int
    {
        zval_ptr_dtor(&raw mut iteriter);
        if apply_reg {
            zval_ptr_dtor(&raw mut regexiter);
        }
        _php_stream_free(pass.fp, PHP_STREAM_FREE_CLOSE);
        zend_throw_exception_ex(
            phar_ce_PharException,
            0 as zend_long,
            b"phar \"%s\" is persistent, unable to copy on write\0" as *const u8
                as *const ::core::ffi::c_char,
            (*(*phar_obj).archive).fname,
        );
        return;
    }
    if SUCCESS as ::core::ffi::c_int
        == spl_iterator_apply(
            (if apply_reg as ::core::ffi::c_int != 0 {
                &raw mut regexiter
            } else {
                &raw mut iteriter
            }),
            ::core::mem::transmute::<
                php_zend_layout::OptExternFn2<*mut zend_object_iterator, *mut ::core::ffi::c_void, ::core::ffi::c_int>,
                spl_iterator_apply_func_t,
            >(
                Some(
                    phar_build
                       ,
                ),
            ),
            &raw mut pass as *mut ::core::ffi::c_void,
        ) as ::core::ffi::c_int
    {
        zval_ptr_dtor(&raw mut iteriter);
        if apply_reg {
            zval_ptr_dtor(&raw mut regexiter);
        }
        (*(*phar_obj).archive).ufp = pass.fp;
        phar_flush((*phar_obj).archive, &raw mut error);
        if php_zend_type_core::ptr_is_present(error.is_null()) {
            zend_throw_exception_ex(
                phar_ce_PharException,
                0 as zend_long,
                b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                error,
            );
            _efree(error as *mut ::core::ffi::c_void);
        }
    } else {
        zval_ptr_dtor(&raw mut iteriter);
        if apply_reg {
            zval_ptr_dtor(&raw mut regexiter);
        }
        _php_stream_free(pass.fp, PHP_STREAM_FREE_CLOSE);
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_Phar_buildFromIterator(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut obj: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut base: *mut zend_string = zend_empty_string as *mut zend_string;
    let mut pass: _phar_t = _phar_t {
        p: ::core::ptr::null_mut::<phar_archive_object>(),
        c: ::core::ptr::null_mut::<zend_class_entry>(),
        base: ::core::ptr::null_mut::<zend_string>(),
        ret: ::core::ptr::null_mut::<zval>(),
        fp: ::core::ptr::null_mut::<php_stream>(),
        count: 0,
    };
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"O|S!\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut obj,
        zend_ce_traversable,
        &raw mut base,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut zobj: *mut zval = &raw mut (*execute_data).This;
    let mut phar_obj: *mut phar_archive_object = ((*zobj).value.obj
        as *mut ::core::ffi::c_char)
        .offset(-((*(*(*zobj).value.obj).handlers).offset as isize))
        as *mut phar_archive_object;
    if php_zend_type_core::ptr_is_absent((*phar_obj).archive.is_null()) {
        zend_throw_exception_ex(
            spl_ce_BadMethodCallException,
            0 as zend_long,
            b"Cannot call method on an uninitialized Phar object\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if phar_globals.readonly as ::core::ffi::c_int != 0
        && (*(*phar_obj).archive).is_data() == 0
    {
        zend_throw_exception_ex(
            spl_ce_UnexpectedValueException,
            0 as zend_long,
            b"Cannot write out phar archive, phar is read-only\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if (*(*phar_obj).archive).is_persistent() as ::core::ffi::c_int != 0
        && FAILURE as ::core::ffi::c_int
            == phar_copy_on_write(&raw mut (*phar_obj).archive) as ::core::ffi::c_int
    {
        zend_throw_exception_ex(
            phar_ce_PharException,
            0 as zend_long,
            b"phar \"%s\" is persistent, unable to copy on write\0" as *const u8
                as *const ::core::ffi::c_char,
            (*(*phar_obj).archive).fname,
        );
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
    pass.c = (*(*obj).value.obj).ce as *mut zend_class_entry;
    pass.p = phar_obj;
    pass.base = base;
    pass.ret = return_value;
    pass.count = 0 as ::core::ffi::c_int;
    pass.fp = _php_stream_fopen_tmpfile(0 as ::core::ffi::c_int);
    if php_zend_type_core::ptr_is_absent(pass.fp.is_null()) {
        zend_throw_exception_ex(
            phar_ce_PharException,
            0 as zend_long,
            b"phar \"%s\": unable to create temporary file\0" as *const u8
                as *const ::core::ffi::c_char,
            (*(*phar_obj).archive).fname,
        );
        return;
    }
    if SUCCESS as ::core::ffi::c_int
        == spl_iterator_apply(
            obj,
            ::core::mem::transmute::<
                php_zend_layout::OptExternFn2<*mut zend_object_iterator, *mut ::core::ffi::c_void, ::core::ffi::c_int>,
                spl_iterator_apply_func_t,
            >(
                Some(
                    phar_build
                       ,
                ),
            ),
            &raw mut pass as *mut ::core::ffi::c_void,
        ) as ::core::ffi::c_int
    {
        (*(*phar_obj).archive).ufp = pass.fp;
        phar_flush((*phar_obj).archive, &raw mut error);
        if php_zend_type_core::ptr_is_present(error.is_null()) {
            zend_throw_exception_ex(
                phar_ce_PharException,
                0 as zend_long,
                b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                error,
            );
            _efree(error as *mut ::core::ffi::c_void);
        }
    } else {
        _php_stream_free(pass.fp, PHP_STREAM_FREE_CLOSE);
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_Phar_count(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut mode: zend_long = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"|l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut mode,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut zobj: *mut zval = &raw mut (*execute_data).This;
    let mut phar_obj: *mut phar_archive_object = ((*zobj).value.obj
        as *mut ::core::ffi::c_char)
        .offset(-((*(*(*zobj).value.obj).handlers).offset as isize))
        as *mut phar_archive_object;
    if php_zend_type_core::ptr_is_absent((*phar_obj).archive.is_null()) {
        zend_throw_exception_ex(
            spl_ce_BadMethodCallException,
            0 as zend_long,
            b"Cannot call method on an uninitialized Phar object\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = zend_hash_num_elements(&raw mut (*(*phar_obj).archive).manifest)
        as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Phar_isFileFormat(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut type_0: zend_long = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut type_0,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut zobj: *mut zval = &raw mut (*execute_data).This;
    let mut phar_obj: *mut phar_archive_object = ((*zobj).value.obj
        as *mut ::core::ffi::c_char)
        .offset(-((*(*(*zobj).value.obj).handlers).offset as isize))
        as *mut phar_archive_object;
    if php_zend_type_core::ptr_is_absent((*phar_obj).archive.is_null()) {
        zend_throw_exception_ex(
            spl_ce_BadMethodCallException,
            0 as zend_long,
            b"Cannot call method on an uninitialized Phar object\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    match type_0 {
        2 => {
            (*return_value).u1.type_info = (if (*(*phar_obj).archive).is_tar()
                as ::core::ffi::c_int != 0
            {
                IS_TRUE
            } else {
                IS_FALSE
            }) as uint32_t;
            return;
        }
        3 => {
            (*return_value).u1.type_info = (if (*(*phar_obj).archive).is_zip()
                as ::core::ffi::c_int != 0
            {
                IS_TRUE
            } else {
                IS_FALSE
            }) as uint32_t;
            return;
        }
        1 => {
            (*return_value).u1.type_info = (if (*(*phar_obj).archive).is_tar() == 0
                && (*(*phar_obj).archive).is_zip() == 0
            {
                IS_TRUE
            } else {
                IS_FALSE
            }) as uint32_t;
            return;
        }
        _ => {
            zend_throw_exception_ex(
                phar_ce_PharException,
                0 as zend_long,
                b"Unknown file format specified\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
}
unsafe fn phar_copy_file_contents(
    mut entry: *mut phar_entry_info,
    mut fp: *mut php_stream,
) -> zend_result {
    let mut error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut offset: zend_off_t = 0;
    if FAILURE as ::core::ffi::c_int
        == phar_open_entry_fp(entry, &raw mut error, 1 as ::core::ffi::c_int)
            as ::core::ffi::c_int
    {
        if php_zend_type_core::ptr_is_present(error.is_null()) {
            zend_throw_exception_ex(
                spl_ce_UnexpectedValueException,
                0 as zend_long,
                b"Cannot convert phar archive \"%s\", unable to open entry \"%s\" contents: %s\0"
                    as *const u8 as *const ::core::ffi::c_char,
                (*(*entry).phar).fname,
                &raw mut (*(*entry).filename).val as *mut ::core::ffi::c_char,
                error,
            );
            _efree(error as *mut ::core::ffi::c_void);
        } else {
            zend_throw_exception_ex(
                spl_ce_UnexpectedValueException,
                0 as zend_long,
                b"Cannot convert phar archive \"%s\", unable to open entry \"%s\" contents\0"
                    as *const u8 as *const ::core::ffi::c_char,
                (*(*entry).phar).fname,
                &raw mut (*(*entry).filename).val as *mut ::core::ffi::c_char,
            );
        }
        return FAILURE;
    }
    phar_seek_efp(
        entry,
        0 as zend_off_t,
        SEEK_SET,
        0 as zend_off_t,
        0 as ::core::ffi::c_int,
    );
    offset = _php_stream_tell(fp);
    if SUCCESS as ::core::ffi::c_int
        != _php_stream_copy_to_stream_ex(
            phar_get_efp(entry, 0 as ::core::ffi::c_int),
            fp,
            (*entry).uncompressed_filesize as size_t,
            ::core::ptr::null_mut::<size_t>(),
        ) as ::core::ffi::c_int
    {
        zend_throw_exception_ex(
            spl_ce_UnexpectedValueException,
            0 as zend_long,
            b"Cannot convert phar archive \"%s\", unable to copy entry \"%s\" contents\0"
                as *const u8 as *const ::core::ffi::c_char,
            (*(*entry).phar).fname,
            &raw mut (*(*entry).filename).val as *mut ::core::ffi::c_char,
        );
        return FAILURE;
    }
    (*entry).fp_type = PHAR_FP;
    (*entry).offset = offset as zend_long;
    return SUCCESS;
}
unsafe fn phar_rename_archive(
    mut sphar: *mut *mut phar_archive_data,
    mut ext: *mut ::core::ffi::c_char,
) -> *mut zend_object {
    let mut current_block: u64;
    let mut oldname: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut phar: *mut phar_archive_data = *sphar;
    let mut oldpath: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut basename: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut basepath: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut newname: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut newpath: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut ret: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut arg1: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut ce: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
    let mut error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut pcr_error: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut ext_len: size_t = if php_zend_type_core::ptr_is_present(ext.is_null()) { strlen(ext) } else { 0 as size_t };
    let mut new_len: size_t = 0;
    let mut oldname_len: size_t = 0;
    let mut phar_ext_len: size_t = 0;
    let mut pphar: *mut phar_archive_data = ::core::ptr::null_mut::<phar_archive_data>();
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
    let mut phar_ext_list_len: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut ext_pos: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    static mut phar_ext_list: [*const ::core::ffi::c_char; 12] = [
        b".phar.tar.bz2\0" as *const u8 as *const ::core::ffi::c_char,
        b".phar.tar.gz\0" as *const u8 as *const ::core::ffi::c_char,
        b".phar.php\0" as *const u8 as *const ::core::ffi::c_char,
        b".phar.bz2\0" as *const u8 as *const ::core::ffi::c_char,
        b".phar.zip\0" as *const u8 as *const ::core::ffi::c_char,
        b".phar.tar\0" as *const u8 as *const ::core::ffi::c_char,
        b".phar.gz\0" as *const u8 as *const ::core::ffi::c_char,
        b".tar.bz2\0" as *const u8 as *const ::core::ffi::c_char,
        b".tar.gz\0" as *const u8 as *const ::core::ffi::c_char,
        b".phar\0" as *const u8 as *const ::core::ffi::c_char,
        b".tar\0" as *const u8 as *const ::core::ffi::c_char,
        b".zip\0" as *const u8 as *const ::core::ffi::c_char,
    ];
    if php_zend_type_core::ptr_is_absent(ext.is_null()) {
        if (*phar).is_zip() != 0 {
            if (*phar).is_data() != 0 {
                ext = b"zip\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char;
            } else {
                ext = b"phar.zip\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char;
            }
        } else if (*phar).is_tar() != 0 {
            match (*phar).flags {
                1048576 => {
                    if (*phar).is_data() != 0 {
                        ext = b"tar.gz\0" as *const u8 as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char;
                    } else {
                        ext = b"phar.tar.gz\0" as *const u8 as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char;
                    }
                }
                2097152 => {
                    if (*phar).is_data() != 0 {
                        ext = b"tar.bz2\0" as *const u8 as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char;
                    } else {
                        ext = b"phar.tar.bz2\0" as *const u8
                            as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
                    }
                }
                _ => {
                    if (*phar).is_data() != 0 {
                        ext = b"tar\0" as *const u8 as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char;
                    } else {
                        ext = b"phar.tar\0" as *const u8 as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char;
                    }
                }
            }
        } else {
            match (*phar).flags {
                1048576 => {
                    ext = b"phar.gz\0" as *const u8 as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char;
                }
                2097152 => {
                    ext = b"phar.bz2\0" as *const u8 as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char;
                }
                _ => {
                    ext = b"phar\0" as *const u8 as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char;
                }
            }
        }
    } else if phar_path_check(&raw mut ext, &raw mut ext_len, &raw mut pcr_error)
        as ::core::ffi::c_uint > pcr_is_ok as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if (*phar).is_data() != 0 {
            zend_throw_exception_ex(
                spl_ce_BadMethodCallException,
                0 as zend_long,
                b"data phar converted from \"%s\" has invalid extension %s\0"
                    as *const u8 as *const ::core::ffi::c_char,
                (*phar).fname,
                ext,
            );
        } else {
            zend_throw_exception_ex(
                spl_ce_BadMethodCallException,
                0 as zend_long,
                b"phar converted from \"%s\" has invalid extension %s\0" as *const u8
                    as *const ::core::ffi::c_char,
                (*phar).fname,
                ext,
            );
        }
        return ::core::ptr::null_mut::<zend_object>();
    }
    oldpath = _estrndup((*phar).fname, (*phar).fname_len as size_t);
    oldname = zend_memrchr(
        (*phar).fname as *const ::core::ffi::c_void,
        '/' as i32,
        (*phar).fname_len as size_t,
    ) as *const ::core::ffi::c_char;
    if php_zend_type_core::ptr_is_present(oldname.is_null()) {
        oldname = oldname.offset(1);
    } else {
        oldname = (*phar).fname;
    }
    oldname_len = strlen(oldname);
    basename = _estrndup(oldname, oldname_len);
    phar_ext_list_len = (::core::mem::size_of::<[*const ::core::ffi::c_char; 12]>()
        as usize)
        .wrapping_div(::core::mem::size_of::<*const ::core::ffi::c_char>() as usize)
        as ::core::ffi::c_int;
    i = 0 as ::core::ffi::c_int;
    while i < phar_ext_list_len {
        phar_ext_len = strlen(phar_ext_list[i as usize]);
        if php_zend_type_core::value_is_nonzero(phar_ext_len) && oldname_len > phar_ext_len {
            if memcmp(
                phar_ext_list[i as usize] as *const ::core::ffi::c_void,
                basename.offset(oldname_len.wrapping_sub(phar_ext_len) as isize)
                    as *const ::core::ffi::c_void,
                phar_ext_len,
            ) == 0 as ::core::ffi::c_int
            {
                ext_pos = basename
                    .offset(oldname_len.wrapping_sub(phar_ext_len) as isize);
                *ext_pos.offset(0 as ::core::ffi::c_int as isize) = '\0' as i32
                    as ::core::ffi::c_char;
                break;
            }
        }
        ext_pos = ::core::ptr::null_mut::<::core::ffi::c_char>();
        i += 1;
    }
    if php_zend_type_core::ptr_is_absent(ext_pos.is_null()) {
        ext_pos = strrchr(basename, '.' as i32);
        if php_zend_type_core::ptr_is_present(ext_pos.is_null()) {
            *ext_pos.offset(0 as ::core::ffi::c_int as isize) = '\0' as i32
                as ::core::ffi::c_char;
        }
    }
    ext_pos = ::core::ptr::null_mut::<::core::ffi::c_char>();
    if *ext.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int == '.' as i32
    {
        ext = ext.offset(1);
    }
    zend_spprintf(
        &raw mut newname,
        0 as size_t,
        b"%s.%s\0" as *const u8 as *const ::core::ffi::c_char,
        basename,
        ext,
    );
    _efree(basename as *mut ::core::ffi::c_void);
    basepath = _estrndup(oldpath, strlen(oldpath).wrapping_sub(oldname_len));
    new_len = zend_spprintf(
        &raw mut newpath,
        0 as size_t,
        b"%s%s\0" as *const u8 as *const ::core::ffi::c_char,
        basepath,
        newname,
    );
    (*phar).fname_len = new_len as uint32_t;
    (*phar).fname = newpath;
    (*phar).ext = newpath
        .offset((*phar).fname_len as isize)
        .offset(-(strlen(ext) as isize))
        .offset(-(1 as ::core::ffi::c_int as isize));
    _efree(basepath as *mut ::core::ffi::c_void);
    _efree(newname as *mut ::core::ffi::c_void);
    if phar_globals.manifest_cached as ::core::ffi::c_int != 0
        && {
            pphar = zend_hash_str_find_ptr(
                &raw mut cached_phars,
                newpath,
                (*phar).fname_len as size_t,
            ) as *mut phar_archive_data;
            php_zend_type_core::ptr_is_present(pphar.is_null())
        }
    {
        zend_throw_exception_ex(
            spl_ce_BadMethodCallException,
            0 as zend_long,
            b"Unable to add newly converted phar \"%s\" to the list of phars, new phar name is in phar.cache_list\0"
                as *const u8 as *const ::core::ffi::c_char,
            (*phar).fname,
        );
    } else {
        pphar = zend_hash_str_find_ptr(
            &raw mut phar_globals.phar_fname_map,
            newpath,
            (*phar).fname_len as size_t,
        ) as *mut phar_archive_data;
        if php_zend_type_core::ptr_is_present(pphar.is_null()) {
            if (*pphar).fname_len == (*phar).fname_len
                && memcmp(
                    (*pphar).fname as *const ::core::ffi::c_void,
                    (*phar).fname as *const ::core::ffi::c_void,
                    (*phar).fname_len as size_t,
                ) == 0
            {
                if zend_hash_num_elements(&raw mut (*phar).manifest) == 0 {
                    (*pphar).set_is_tar((*phar).is_tar() as uint32_t);
                    (*pphar).set_is_zip((*phar).is_zip() as uint32_t);
                    (*pphar).set_is_data((*phar).is_data() as uint32_t);
                    (*pphar).flags = (*phar).flags;
                    (*pphar).fp = (*phar).fp;
                    (*phar).fp = ::core::ptr::null_mut::<php_stream>();
                    (*phar).alias = ::core::ptr::null_mut::<::core::ffi::c_char>();
                    phar_destroy_phar_data(phar);
                    *sphar = ::core::ptr::null_mut::<phar_archive_data>();
                    phar = pphar;
                    (*phar).refcount += 1;
                    newpath = oldpath;
                    current_block = 1420115656732134564;
                } else {
                    current_block = 14294131666767243020;
                }
            } else {
                current_block = 14294131666767243020;
            }
            match current_block {
                1420115656732134564 => {}
                _ => {
                    zend_throw_exception_ex(
                        spl_ce_BadMethodCallException,
                        0 as zend_long,
                        b"Unable to add newly converted phar \"%s\" to the list of phars, a phar with that name already exists\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        (*phar).fname,
                    );
                    current_block = 14705272414035167008;
                }
            }
        } else {
            current_block = 1420115656732134564;
        }
        match current_block {
            14705272414035167008 => {}
            _ => {
                if SUCCESS as ::core::ffi::c_int
                    == _php_stream_stat_path(
                        newpath,
                        0 as ::core::ffi::c_int,
                        &raw mut ssb,
                        ::core::ptr::null_mut::<php_stream_context>(),
                    )
                {
                    zend_throw_exception_ex(
                        spl_ce_BadMethodCallException,
                        0 as zend_long,
                        b"phar \"%s\" exists and must be unlinked prior to conversion\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        newpath,
                    );
                    current_block = 4555302086301319834;
                } else {
                    if (*phar).is_data() == 0 {
                        if SUCCESS as ::core::ffi::c_int
                            != phar_detect_phar_fname_ext(
                                newpath,
                                (*phar).fname_len as size_t,
                                &raw mut (*phar).ext as *mut *const ::core::ffi::c_char,
                                &raw mut ext_len,
                                1 as ::core::ffi::c_int,
                                1 as ::core::ffi::c_int,
                                1 as ::core::ffi::c_int,
                            ) as ::core::ffi::c_int
                        {
                            zend_throw_exception_ex(
                                spl_ce_BadMethodCallException,
                                0 as zend_long,
                                b"phar \"%s\" has invalid extension %s\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                (*phar).fname,
                                ext,
                            );
                            current_block = 4555302086301319834;
                        } else {
                            (*phar).ext_len = ext_len as uint32_t;
                            if php_zend_type_core::ptr_is_present((*phar).alias.is_null()) && phar != pphar {
                                if (*phar).is_temporary_alias() != 0 {
                                    (*phar).alias = ::core::ptr::null_mut::<
                                        ::core::ffi::c_char,
                                    >();
                                    (*phar).alias_len = 0 as uint32_t;
                                } else {
                                    (*phar).alias = if (*phar).is_persistent()
                                        as ::core::ffi::c_int != 0
                                    {
                                        zend_strndup(newpath, strlen(newpath))
                                    } else {
                                        _estrndup(newpath, strlen(newpath))
                                    };
                                    (*phar).alias_len = strlen(newpath) as uint32_t;
                                    (*phar).set_is_temporary_alias(1 as uint32_t as uint32_t);
                                    zend_hash_str_update_ptr(
                                        &raw mut phar_globals.phar_alias_map,
                                        newpath,
                                        (*phar).fname_len as size_t,
                                        phar as *mut ::core::ffi::c_void,
                                    );
                                }
                            }
                            current_block = 15586796709793571329;
                        }
                    } else if SUCCESS as ::core::ffi::c_int
                        != phar_detect_phar_fname_ext(
                            newpath,
                            (*phar).fname_len as size_t,
                            &raw mut (*phar).ext as *mut *const ::core::ffi::c_char,
                            &raw mut ext_len,
                            0 as ::core::ffi::c_int,
                            1 as ::core::ffi::c_int,
                            1 as ::core::ffi::c_int,
                        ) as ::core::ffi::c_int
                    {
                        zend_throw_exception_ex(
                            spl_ce_BadMethodCallException,
                            0 as zend_long,
                            b"data phar \"%s\" has invalid extension %s\0" as *const u8
                                as *const ::core::ffi::c_char,
                            (*phar).fname,
                            ext,
                        );
                        current_block = 4555302086301319834;
                    } else {
                        (*phar).ext_len = ext_len as uint32_t;
                        if phar != pphar {
                            (*phar).alias = ::core::ptr::null_mut::<
                                ::core::ffi::c_char,
                            >();
                            (*phar).alias_len = 0 as uint32_t;
                        }
                        current_block = 15586796709793571329;
                    }
                    match current_block {
                        4555302086301319834 => {}
                        _ => {
                            if (php_zend_type_core::ptr_is_absent(pphar.is_null()) || phar == pphar)
                                && zend_hash_str_update_ptr(
                                        &raw mut phar_globals.phar_fname_map,
                                        newpath,
                                        (*phar).fname_len as size_t,
                                        phar as *mut ::core::ffi::c_void,
                                    )
                                    .is_null()
                            {
                                zend_throw_exception_ex(
                                    spl_ce_BadMethodCallException,
                                    0 as zend_long,
                                    b"Unable to add newly converted phar \"%s\" to the list of phars\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    (*phar).fname,
                                );
                            } else {
                                phar_flush_ex(
                                    phar,
                                    ::core::ptr::null_mut::<zend_string>(),
                                    true,
                                    &raw mut error,
                                );
                                if php_zend_type_core::ptr_is_present(error.is_null()) {
                                    zend_hash_str_del(
                                        &raw mut phar_globals.phar_fname_map,
                                        newpath,
                                        (*phar).fname_len as size_t,
                                    );
                                    *sphar = ::core::ptr::null_mut::<phar_archive_data>();
                                    zend_throw_exception_ex(
                                        spl_ce_BadMethodCallException,
                                        0 as zend_long,
                                        b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                                        error,
                                    );
                                    _efree(error as *mut ::core::ffi::c_void);
                                } else {
                                    _efree(oldpath as *mut ::core::ffi::c_void);
                                    if (*phar).is_data() != 0 {
                                        ce = phar_ce_data;
                                    } else {
                                        ce = phar_ce_archive;
                                    }
                                    ret.u1.type_info = IS_NULL as uint32_t;
                                    if SUCCESS as ::core::ffi::c_int
                                        != object_init_ex(&raw mut ret, ce) as ::core::ffi::c_int
                                    {
                                        zval_ptr_dtor(&raw mut ret);
                                        zend_throw_exception_ex(
                                            spl_ce_BadMethodCallException,
                                            0 as zend_long,
                                            b"Unable to instantiate phar object when converting archive \"%s\"\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                            (*phar).fname,
                                        );
                                        return ::core::ptr::null_mut::<zend_object>();
                                    }
                                    let mut __z: *mut zval = &raw mut arg1;
                                    let mut __s: *mut zend_string = zend_string_init(
                                        (*phar).fname,
                                        (*phar).fname_len as size_t,
                                        false,
                                    ) as *mut zend_string;
                                    (*__z).value.str_0 = __s as *mut zend_string;
                                    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
                                    zend_call_known_instance_method_with_1_params(
                                        (*ce).constructor as *mut zend_function,
                                        ret.value.obj as *mut zend_object,
                                        ::core::ptr::null_mut::<zval>(),
                                        &raw mut arg1,
                                    );
                                    zval_ptr_dtor(&raw mut arg1);
                                    return ret.value.obj as *mut zend_object;
                                }
                            }
                            current_block = 14705272414035167008;
                        }
                    }
                }
                match current_block {
                    14705272414035167008 => {}
                    _ => {
                        if pphar == phar {
                            (*phar).refcount -= 1;
                        }
                    }
                }
            }
        }
    }
    _efree(oldpath as *mut ::core::ffi::c_void);
    return ::core::ptr::null_mut::<zend_object>();
}
unsafe fn phar_convert_to_other(
    mut source: *mut phar_archive_data,
    mut convert: ::core::ffi::c_int,
    mut ext: *mut ::core::ffi::c_char,
    mut flags: uint32_t,
) -> *mut zend_object {
    let mut phar: *mut phar_archive_data = ::core::ptr::null_mut::<phar_archive_data>();
    let mut entry: *mut phar_entry_info = ::core::ptr::null_mut::<phar_entry_info>();
    let mut newentry: phar_entry_info = _phar_entry_info {
        uncompressed_filesize: 0,
        timestamp: 0,
        compressed_filesize: 0,
        crc32: 0,
        flags: 0,
        old_flags: 0,
        metadata_tracker: _phar_metadata_tracker {
            val: _zval_struct {
                value: _zend_value { lval: 0 },
                u1: C2RustUnnamed_0 { type_info: 0 },
                u2: C2RustUnnamed { next: 0 },
            },
            str_0: ::core::ptr::null_mut::<zend_string>(),
        },
        filename: ::core::ptr::null_mut::<zend_string>(),
        fp_type: PHAR_FP,
        offset_abs: 0,
        offset: 0,
        header_offset: 0,
        fp: ::core::ptr::null_mut::<php_stream>(),
        cfp: ::core::ptr::null_mut::<php_stream>(),
        fp_refcount: 0,
        fileinfo_lock_count: 0,
        tmp: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        phar: ::core::ptr::null_mut::<phar_archive_data>(),
        link: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        tar_type: 0,
        manifest_pos: 0,
        inode: 0,
        is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent: [0; 2],
        c2rust_padding: [0; 4],
    };
    let mut ret: *mut zend_object = ::core::ptr::null_mut::<zend_object>();
    phar_globals.last_phar = ::core::ptr::null_mut::<phar_archive_data>();
    phar_globals.last_alias = ::core::ptr::null_mut::<::core::ffi::c_char>();
    phar_globals.last_phar_name = phar_globals.last_alias;
    let mut tmp_fp: *mut php_stream = _php_stream_fopen_tmpfile(0 as ::core::ffi::c_int);
    if php_zend_type_core::ptr_is_absent(tmp_fp.is_null()) {
        zend_throw_exception_ex(
            phar_ce_PharException,
            0 as zend_long,
            b"unable to create temporary file\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return ::core::ptr::null_mut::<zend_object>();
    }
    phar = _ecalloc(1 as size_t, ::core::mem::size_of::<phar_archive_data>() as size_t)
        as *mut phar_archive_data;
    (*phar).flags = flags;
    (*phar).set_is_data((*source).is_data() as uint32_t);
    match convert {
        PHAR_FORMAT_TAR => {
            (*phar).set_is_tar(1 as uint32_t as uint32_t);
        }
        PHAR_FORMAT_ZIP => {
            (*phar).set_is_zip(1 as uint32_t as uint32_t);
        }
        _ => {
            (*phar).set_is_data(0 as uint32_t as uint32_t);
        }
    }
    _zend_hash_init(
        &raw mut (*phar).manifest,
        ::core::mem::size_of::<phar_entry_info>() as uint32_t,
        Some(destroy_phar_manifest_entry),
        false,
    );
    _zend_hash_init(
        &raw mut (*phar).mounted_dirs,
        ::core::mem::size_of::<*mut ::core::ffi::c_char>() as uint32_t,
        None,
        false,
    );
    _zend_hash_init(
        &raw mut (*phar).virtual_dirs,
        ::core::mem::size_of::<*mut ::core::ffi::c_char>() as uint32_t,
        None,
        false,
    );
    (*phar).fp = tmp_fp;
    (*phar).fname = (*source).fname;
    (*phar).fname_len = (*source).fname_len;
    (*phar).set_is_temporary_alias((*source).is_temporary_alias() as uint32_t);
    (*phar).alias = (*source).alias;
    phar_metadata_tracker_copy(
        &raw mut (*phar).metadata_tracker,
        &raw mut (*source).metadata_tracker,
        (*phar).is_persistent() != 0,
    );
    let mut __ht: *const HashTable = &raw mut (*source).manifest;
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
        if !((zval_get_type(_z) as ::core::ffi::c_int == 0 as ::core::ffi::c_int))
        {
            entry = (*_z).value.ptr as *mut phar_entry_info;
            newentry = *entry;
            if php_zend_type_core::ptr_is_present(newentry.link.is_null()) {
                newentry.link = _estrdup(newentry.link);
            } else if php_zend_type_core::ptr_is_present(newentry.tmp.is_null()) {
                newentry.tmp = _estrdup(newentry.tmp);
            } else if FAILURE as ::core::ffi::c_int
                == phar_copy_file_contents(&raw mut newentry, (*phar).fp)
                    as ::core::ffi::c_int
            {
                phar_metadata_tracker_free(
                    &raw mut (*phar).metadata_tracker,
                    (*phar).is_persistent() != 0,
                );
                zend_hash_destroy(&raw mut (*phar).manifest);
                _php_stream_free((*phar).fp, PHP_STREAM_FREE_CLOSE);
                _efree(phar as *mut ::core::ffi::c_void);
                return ::core::ptr::null_mut::<zend_object>();
            }
            newentry.fp = ::core::ptr::null_mut::<php_stream>();
            newentry.cfp = ::core::ptr::null_mut::<php_stream>();
            newentry.filename = zend_string_copy(newentry.filename as *mut zend_string)
                as *mut zend_string;
            phar_metadata_tracker_clone(&raw mut newentry.metadata_tracker);
            newentry.set_is_zip((*phar).is_zip() as uint32_t);
            newentry.set_is_tar((*phar).is_tar() as uint32_t);
            if newentry.is_tar() != 0 {
                newentry.tar_type = (if (*entry).is_dir() as ::core::ffi::c_int != 0 {
                    TAR_DIR
                } else {
                    TAR_FILE
                }) as ::core::ffi::c_char;
            }
            newentry.header_offset = 0 as zend_long;
            newentry.set_is_modified(1 as uint32_t as uint32_t);
            newentry.phar = phar;
            newentry.old_flags = newentry.flags & !PHAR_ENT_COMPRESSION_MASK as uint32_t;
            phar_set_inode(&raw mut newentry);
            zend_hash_add_mem(
                &raw mut (*phar).manifest,
                newentry.filename as *mut zend_string,
                &raw mut newentry as *mut ::core::ffi::c_void,
                ::core::mem::size_of::<phar_entry_info>() as size_t,
            );
            phar_add_virtual_dirs(
                phar,
                &raw mut (*newentry.filename).val as *mut ::core::ffi::c_char,
                (*newentry.filename).len,
            );
        }
        _p = _p.offset(1);
    }
    ret = phar_rename_archive(&raw mut phar, ext);
    if php_zend_type_core::ptr_is_present(ret.is_null()) {
        return ret
    } else {
        if php_zend_type_core::ptr_is_present(phar.is_null()) {
            phar_metadata_tracker_free(
                &raw mut (*phar).metadata_tracker,
                (*phar).is_persistent() != 0,
            );
            zend_hash_destroy(&raw mut (*phar).manifest);
            zend_hash_destroy(&raw mut (*phar).mounted_dirs);
            zend_hash_destroy(&raw mut (*phar).virtual_dirs);
            if php_zend_type_core::ptr_is_present((*phar).fp.is_null()) {
                _php_stream_free((*phar).fp, PHP_STREAM_FREE_CLOSE);
            }
            if (*phar).fname != (*source).fname {
                _efree((*phar).fname as *mut ::core::ffi::c_void);
            }
            _efree(phar as *mut ::core::ffi::c_void);
        }
        return ::core::ptr::null_mut::<zend_object>();
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_Phar_convertToExecutable(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut ext: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut is_data: ::core::ffi::c_int = 0;
    let mut ext_len: size_t = 0 as size_t;
    let mut flags: uint32_t = 0;
    let mut ret: *mut zend_object = ::core::ptr::null_mut::<zend_object>();
    let mut format: zend_long = 0;
    let mut method: zend_long = 0;
    let mut format_is_null: bool = true;
    let mut method_is_null: bool = true;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"|l!l!s!\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut format,
        &raw mut format_is_null,
        &raw mut method,
        &raw mut method_is_null,
        &raw mut ext,
        &raw mut ext_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut zobj: *mut zval = &raw mut (*execute_data).This;
    let mut phar_obj: *mut phar_archive_object = ((*zobj).value.obj
        as *mut ::core::ffi::c_char)
        .offset(-((*(*(*zobj).value.obj).handlers).offset as isize))
        as *mut phar_archive_object;
    if php_zend_type_core::ptr_is_absent((*phar_obj).archive.is_null()) {
        zend_throw_exception_ex(
            spl_ce_BadMethodCallException,
            0 as zend_long,
            b"Cannot call method on an uninitialized Phar object\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if phar_globals.readonly {
        zend_throw_exception_ex(
            spl_ce_UnexpectedValueException,
            0 as zend_long,
            b"Cannot write out executable phar archive, phar is read-only\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if format_is_null {
        format = PHAR_FORMAT_SAME as zend_long;
    }
    match format {
        9021976 | 0 => {
            if (*(*phar_obj).archive).is_tar() != 0 {
                format = PHAR_FORMAT_TAR as zend_long;
            } else if (*(*phar_obj).archive).is_zip() != 0 {
                format = PHAR_FORMAT_ZIP as zend_long;
            } else {
                format = PHAR_FORMAT_PHAR as zend_long;
            }
        }
        1 | 2 | 3 => {}
        _ => {
            zend_throw_exception_ex(
                spl_ce_BadMethodCallException,
                0 as zend_long,
                b"Unknown file format specified, please pass one of Phar::PHAR, Phar::TAR or Phar::ZIP\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            return;
        }
    }
    if method_is_null {
        flags = (*(*phar_obj).archive).flags & PHAR_FILE_COMPRESSION_MASK as uint32_t;
    } else {
        match method {
            9021976 => {
                flags = (*(*phar_obj).archive).flags
                    & PHAR_FILE_COMPRESSION_MASK as uint32_t;
            }
            0 => {
                flags = PHAR_FILE_COMPRESSED_NONE as uint32_t;
            }
            4096 => {
                if format == PHAR_FORMAT_ZIP as zend_long {
                    zend_throw_exception_ex(
                        spl_ce_BadMethodCallException,
                        0 as zend_long,
                        b"Cannot compress entire archive with gzip, zip archives do not support whole-archive compression\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    return;
                }
                if !phar_globals.has_zlib {
                    zend_throw_exception_ex(
                        spl_ce_BadMethodCallException,
                        0 as zend_long,
                        b"Cannot compress entire archive with gzip, enable ext/zlib in php.ini\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    return;
                }
                flags = PHAR_FILE_COMPRESSED_GZ as uint32_t;
            }
            8192 => {
                if format == PHAR_FORMAT_ZIP as zend_long {
                    zend_throw_exception_ex(
                        spl_ce_BadMethodCallException,
                        0 as zend_long,
                        b"Cannot compress entire archive with bz2, zip archives do not support whole-archive compression\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    return;
                }
                if !phar_globals.has_bz2 {
                    zend_throw_exception_ex(
                        spl_ce_BadMethodCallException,
                        0 as zend_long,
                        b"Cannot compress entire archive with bz2, enable ext/bz2 in php.ini\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    return;
                }
                flags = PHAR_FILE_COMPRESSED_BZ2 as uint32_t;
            }
            _ => {
                zend_throw_exception_ex(
                    spl_ce_BadMethodCallException,
                    0 as zend_long,
                    b"Unknown compression specified, please pass one of Phar::GZ or Phar::BZ2\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
                return;
            }
        }
    }
    is_data = (*(*phar_obj).archive).is_data() as ::core::ffi::c_int;
    (*(*phar_obj).archive).set_is_data(0 as uint32_t as uint32_t);
    ret = phar_convert_to_other(
        (*phar_obj).archive,
        format as ::core::ffi::c_int,
        ext,
        flags,
    );
    (*(*phar_obj).archive).set_is_data(is_data as uint32_t as uint32_t);
    if php_zend_type_core::ptr_is_present(ret.is_null()) {
        let mut __z: *mut zval = return_value;
        (*__z).value.obj = ret as *mut zend_object;
        (*__z).u1.type_info = IS_OBJECT_EX as uint32_t;
        return;
    } else {
        (*return_value).u1.type_info = IS_NULL as uint32_t;
        return;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_Phar_convertToData(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut ext: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut is_data: ::core::ffi::c_int = 0;
    let mut ext_len: size_t = 0 as size_t;
    let mut flags: uint32_t = 0;
    let mut ret: *mut zend_object = ::core::ptr::null_mut::<zend_object>();
    let mut format: zend_long = 0;
    let mut method: zend_long = 0;
    let mut format_is_null: bool = true;
    let mut method_is_null: bool = true;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"|l!l!s!\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut format,
        &raw mut format_is_null,
        &raw mut method,
        &raw mut method_is_null,
        &raw mut ext,
        &raw mut ext_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut zobj: *mut zval = &raw mut (*execute_data).This;
    let mut phar_obj: *mut phar_archive_object = ((*zobj).value.obj
        as *mut ::core::ffi::c_char)
        .offset(-((*(*(*zobj).value.obj).handlers).offset as isize))
        as *mut phar_archive_object;
    if php_zend_type_core::ptr_is_absent((*phar_obj).archive.is_null()) {
        zend_throw_exception_ex(
            spl_ce_BadMethodCallException,
            0 as zend_long,
            b"Cannot call method on an uninitialized Phar object\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if format_is_null {
        format = PHAR_FORMAT_SAME as zend_long;
    }
    match format {
        9021976 | 0 => {
            if (*(*phar_obj).archive).is_tar() != 0 {
                format = PHAR_FORMAT_TAR as zend_long;
            } else if (*(*phar_obj).archive).is_zip() != 0 {
                format = PHAR_FORMAT_ZIP as zend_long;
            } else {
                zend_throw_exception_ex(
                    spl_ce_UnexpectedValueException,
                    0 as zend_long,
                    b"Cannot write out data phar archive, use Phar::TAR or Phar::ZIP\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
                return;
            }
        }
        1 => {
            zend_throw_exception_ex(
                spl_ce_UnexpectedValueException,
                0 as zend_long,
                b"Cannot write out data phar archive, use Phar::TAR or Phar::ZIP\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            return;
        }
        2 | 3 => {}
        _ => {
            zend_throw_exception_ex(
                spl_ce_BadMethodCallException,
                0 as zend_long,
                b"Unknown file format specified, please pass one of Phar::TAR or Phar::ZIP\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            return;
        }
    }
    if method_is_null {
        flags = (*(*phar_obj).archive).flags & PHAR_FILE_COMPRESSION_MASK as uint32_t;
    } else {
        match method {
            9021976 => {
                flags = (*(*phar_obj).archive).flags
                    & PHAR_FILE_COMPRESSION_MASK as uint32_t;
            }
            0 => {
                flags = PHAR_FILE_COMPRESSED_NONE as uint32_t;
            }
            4096 => {
                if format == PHAR_FORMAT_ZIP as zend_long {
                    zend_throw_exception_ex(
                        spl_ce_BadMethodCallException,
                        0 as zend_long,
                        b"Cannot compress entire archive with gzip, zip archives do not support whole-archive compression\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    return;
                }
                if !phar_globals.has_zlib {
                    zend_throw_exception_ex(
                        spl_ce_BadMethodCallException,
                        0 as zend_long,
                        b"Cannot compress entire archive with gzip, enable ext/zlib in php.ini\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    return;
                }
                flags = PHAR_FILE_COMPRESSED_GZ as uint32_t;
            }
            8192 => {
                if format == PHAR_FORMAT_ZIP as zend_long {
                    zend_throw_exception_ex(
                        spl_ce_BadMethodCallException,
                        0 as zend_long,
                        b"Cannot compress entire archive with bz2, zip archives do not support whole-archive compression\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    return;
                }
                if !phar_globals.has_bz2 {
                    zend_throw_exception_ex(
                        spl_ce_BadMethodCallException,
                        0 as zend_long,
                        b"Cannot compress entire archive with bz2, enable ext/bz2 in php.ini\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    return;
                }
                flags = PHAR_FILE_COMPRESSED_BZ2 as uint32_t;
            }
            _ => {
                zend_throw_exception_ex(
                    spl_ce_BadMethodCallException,
                    0 as zend_long,
                    b"Unknown compression specified, please pass one of Phar::GZ or Phar::BZ2\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
                return;
            }
        }
    }
    is_data = (*(*phar_obj).archive).is_data() as ::core::ffi::c_int;
    (*(*phar_obj).archive).set_is_data(1 as uint32_t as uint32_t);
    ret = phar_convert_to_other(
        (*phar_obj).archive,
        format as ::core::ffi::c_int,
        ext,
        flags,
    );
    (*(*phar_obj).archive).set_is_data(is_data as uint32_t as uint32_t);
    if php_zend_type_core::ptr_is_present(ret.is_null()) {
        let mut __z: *mut zval = return_value;
        (*__z).value.obj = ret as *mut zend_object;
        (*__z).u1.type_info = IS_OBJECT_EX as uint32_t;
        return;
    } else {
        (*return_value).u1.type_info = IS_NULL as uint32_t;
        return;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_Phar_isCompressed(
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
    let mut zobj: *mut zval = &raw mut (*execute_data).This;
    let mut phar_obj: *mut phar_archive_object = ((*zobj).value.obj
        as *mut ::core::ffi::c_char)
        .offset(-((*(*(*zobj).value.obj).handlers).offset as isize))
        as *mut phar_archive_object;
    if php_zend_type_core::ptr_is_absent((*phar_obj).archive.is_null()) {
        zend_throw_exception_ex(
            spl_ce_BadMethodCallException,
            0 as zend_long,
            b"Cannot call method on an uninitialized Phar object\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::flags_any_set((*(*phar_obj).archive).flags, PHAR_FILE_COMPRESSED_GZ as uint32_t) {
        let mut __z: *mut zval = return_value;
        (*__z).value.lval = 0x1000 as zend_long;
        (*__z).u1.type_info = IS_LONG as uint32_t;
        return;
    }
    if php_zend_type_core::flags_any_set((*(*phar_obj).archive).flags, PHAR_FILE_COMPRESSED_BZ2 as uint32_t) {
        let mut __z_0: *mut zval = return_value;
        (*__z_0).value.lval = 0x2000 as zend_long;
        (*__z_0).u1.type_info = IS_LONG as uint32_t;
        return;
    }
    (*return_value).u1.type_info = IS_FALSE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Phar_isWritable(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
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
    let mut zobj: *mut zval = &raw mut (*execute_data).This;
    let mut phar_obj: *mut phar_archive_object = ((*zobj).value.obj
        as *mut ::core::ffi::c_char)
        .offset(-((*(*(*zobj).value.obj).handlers).offset as isize))
        as *mut phar_archive_object;
    if php_zend_type_core::ptr_is_absent((*phar_obj).archive.is_null()) {
        zend_throw_exception_ex(
            spl_ce_BadMethodCallException,
            0 as zend_long,
            b"Cannot call method on an uninitialized Phar object\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if (*(*phar_obj).archive).is_writeable() == 0 {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if SUCCESS as ::core::ffi::c_int
        != _php_stream_stat_path(
            (*(*phar_obj).archive).fname,
            0 as ::core::ffi::c_int,
            &raw mut ssb,
            ::core::ptr::null_mut::<php_stream_context>(),
        )
    {
        if (*(*phar_obj).archive).is_brandnew() != 0 {
            (*return_value).u1.type_info = IS_TRUE as uint32_t;
            return;
        }
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*return_value).u1.type_info = (if ssb.sb.st_mode
        & (0o200 as ::core::ffi::c_int >> 3 as ::core::ffi::c_int
            >> 3 as ::core::ffi::c_int
            | 0o200 as ::core::ffi::c_int >> 3 as ::core::ffi::c_int
            | 0o200 as ::core::ffi::c_int) as __mode_t != 0 as __mode_t
    {
        IS_TRUE
    } else {
        IS_FALSE
    }) as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Phar_delete(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut file_name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut entry: *mut phar_entry_info = ::core::ptr::null_mut::<phar_entry_info>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"P\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut file_name,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut zobj: *mut zval = &raw mut (*execute_data).This;
    let mut phar_obj: *mut phar_archive_object = ((*zobj).value.obj
        as *mut ::core::ffi::c_char)
        .offset(-((*(*(*zobj).value.obj).handlers).offset as isize))
        as *mut phar_archive_object;
    if php_zend_type_core::ptr_is_absent((*phar_obj).archive.is_null()) {
        zend_throw_exception_ex(
            spl_ce_BadMethodCallException,
            0 as zend_long,
            b"Cannot call method on an uninitialized Phar object\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if phar_globals.readonly as ::core::ffi::c_int != 0
        && (*(*phar_obj).archive).is_data() == 0
    {
        zend_throw_exception_ex(
            spl_ce_UnexpectedValueException,
            0 as zend_long,
            b"Cannot write out phar archive, phar is read-only\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if (*(*phar_obj).archive).is_persistent() as ::core::ffi::c_int != 0
        && FAILURE as ::core::ffi::c_int
            == phar_copy_on_write(&raw mut (*phar_obj).archive) as ::core::ffi::c_int
    {
        zend_throw_exception_ex(
            phar_ce_PharException,
            0 as zend_long,
            b"phar \"%s\" is persistent, unable to copy on write\0" as *const u8
                as *const ::core::ffi::c_char,
            (*(*phar_obj).archive).fname,
        );
        return;
    }
    entry = zend_hash_find_ptr(
        &raw mut (*(*phar_obj).archive).manifest,
        file_name as *mut zend_string,
    ) as *mut phar_entry_info;
    if php_zend_type_core::ptr_is_present(entry.is_null()) {
        if (*entry).is_deleted() != 0 {
            (*return_value).u1.type_info = IS_TRUE as uint32_t;
            return;
        } else {
            (*entry).set_is_deleted(1 as uint32_t as uint32_t);
            (*entry).set_is_modified(1 as uint32_t as uint32_t);
            (*(*phar_obj).archive).set_is_modified(1 as uint32_t as uint32_t);
        }
    } else {
        zend_throw_exception_ex(
            spl_ce_BadMethodCallException,
            0 as zend_long,
            b"Entry %s does not exist and cannot be deleted\0" as *const u8
                as *const ::core::ffi::c_char,
            &raw mut (*file_name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    phar_flush((*phar_obj).archive, &raw mut error);
    if php_zend_type_core::ptr_is_present(error.is_null()) {
        zend_throw_exception_ex(
            phar_ce_PharException,
            0 as zend_long,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            error,
        );
        _efree(error as *mut ::core::ffi::c_void);
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Phar_getAlias(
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
    let mut zobj: *mut zval = &raw mut (*execute_data).This;
    let mut phar_obj: *mut phar_archive_object = ((*zobj).value.obj
        as *mut ::core::ffi::c_char)
        .offset(-((*(*(*zobj).value.obj).handlers).offset as isize))
        as *mut phar_archive_object;
    if php_zend_type_core::ptr_is_absent((*phar_obj).archive.is_null()) {
        zend_throw_exception_ex(
            spl_ce_BadMethodCallException,
            0 as zend_long,
            b"Cannot call method on an uninitialized Phar object\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if !(*(*phar_obj).archive).alias.is_null()
        && (*(*phar_obj).archive).alias != (*(*phar_obj).archive).fname
    {
        let mut __z: *mut zval = return_value;
        let mut __s: *mut zend_string = zend_string_init(
            (*(*phar_obj).archive).alias,
            (*(*phar_obj).archive).alias_len as size_t,
            false,
        ) as *mut zend_string;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = IS_STRING_EX as uint32_t;
        return;
    }
}
#[no_mangle]
pub unsafe extern "C" fn zim_Phar_getPath(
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
    let mut zobj: *mut zval = &raw mut (*execute_data).This;
    let mut phar_obj: *mut phar_archive_object = ((*zobj).value.obj
        as *mut ::core::ffi::c_char)
        .offset(-((*(*(*zobj).value.obj).handlers).offset as isize))
        as *mut phar_archive_object;
    if php_zend_type_core::ptr_is_absent((*phar_obj).archive.is_null()) {
        zend_throw_exception_ex(
            spl_ce_BadMethodCallException,
            0 as zend_long,
            b"Cannot call method on an uninitialized Phar object\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    let mut __z: *mut zval = return_value;
    let mut __s: *mut zend_string = zend_string_init(
        (*(*phar_obj).archive).fname,
        (*(*phar_obj).archive).fname_len as size_t,
        false,
    ) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Phar_setAlias(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut new_alias: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut oldalias: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut fd_ptr: *mut phar_archive_data = ::core::ptr::null_mut::<
        phar_archive_data,
    >();
    let mut oldalias_len: size_t = 0;
    let mut old_temp: ::core::ffi::c_int = 0;
    let mut readd: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"S\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut new_alias,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut zobj: *mut zval = &raw mut (*execute_data).This;
    let mut phar_obj: *mut phar_archive_object = ((*zobj).value.obj
        as *mut ::core::ffi::c_char)
        .offset(-((*(*(*zobj).value.obj).handlers).offset as isize))
        as *mut phar_archive_object;
    if php_zend_type_core::ptr_is_absent((*phar_obj).archive.is_null()) {
        zend_throw_exception_ex(
            spl_ce_BadMethodCallException,
            0 as zend_long,
            b"Cannot call method on an uninitialized Phar object\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if phar_globals.readonly as ::core::ffi::c_int != 0
        && (*(*phar_obj).archive).is_data() == 0
    {
        zend_throw_exception_ex(
            spl_ce_UnexpectedValueException,
            0 as zend_long,
            b"Cannot write out phar archive, phar is read-only\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    phar_globals.last_phar = ::core::ptr::null_mut::<phar_archive_data>();
    phar_globals.last_alias = ::core::ptr::null_mut::<::core::ffi::c_char>();
    phar_globals.last_phar_name = phar_globals.last_alias;
    if (*(*phar_obj).archive).is_data() != 0 {
        if (*(*phar_obj).archive).is_tar() != 0 {
            zend_throw_exception_ex(
                spl_ce_UnexpectedValueException,
                0 as zend_long,
                b"A Phar alias cannot be set in a plain tar archive\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        } else {
            zend_throw_exception_ex(
                spl_ce_UnexpectedValueException,
                0 as zend_long,
                b"A Phar alias cannot be set in a plain zip archive\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
        return;
    }
    if zend_string_equals_cstr(
        new_alias,
        (*(*phar_obj).archive).alias,
        (*(*phar_obj).archive).alias_len as size_t,
    ) {
        (*return_value).u1.type_info = IS_TRUE as uint32_t;
        return;
    }
    fd_ptr = zend_hash_find_ptr(
        &raw mut phar_globals.phar_alias_map,
        new_alias as *mut zend_string,
    ) as *mut phar_archive_data;
    if php_zend_type_core::ptr_is_present(fd_ptr.is_null()) {
        zend_spprintf(
            &raw mut error,
            0 as size_t,
            b"alias \"%s\" is already used for archive \"%s\" and cannot be used for other archives\0"
                as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*new_alias).val as *mut ::core::ffi::c_char,
            (*fd_ptr).fname,
        );
        if SUCCESS as ::core::ffi::c_int
            == phar_free_alias(
                fd_ptr,
                &raw mut (*new_alias).val as *mut ::core::ffi::c_char,
                (*new_alias).len,
            ) as ::core::ffi::c_int
        {
            _efree(error as *mut ::core::ffi::c_void);
        } else {
            zend_throw_exception_ex(
                phar_ce_PharException,
                0 as zend_long,
                b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                error,
            );
            _efree(error as *mut ::core::ffi::c_void);
            return;
        }
    } else if !phar_validate_alias(
        &raw mut (*new_alias).val as *mut ::core::ffi::c_char,
        (*new_alias).len,
    ) {
        zend_throw_exception_ex(
            spl_ce_UnexpectedValueException,
            0 as zend_long,
            b"Invalid alias \"%s\" specified for phar \"%s\"\0" as *const u8
                as *const ::core::ffi::c_char,
            &raw mut (*new_alias).val as *mut ::core::ffi::c_char,
            (*(*phar_obj).archive).fname,
        );
        return;
    }
    if (*(*phar_obj).archive).is_persistent() as ::core::ffi::c_int != 0
        && FAILURE as ::core::ffi::c_int
            == phar_copy_on_write(&raw mut (*phar_obj).archive) as ::core::ffi::c_int
    {
        zend_throw_exception_ex(
            phar_ce_PharException,
            0 as zend_long,
            b"phar \"%s\" is persistent, unable to copy on write\0" as *const u8
                as *const ::core::ffi::c_char,
            (*(*phar_obj).archive).fname,
        );
        return;
    }
    if (*(*phar_obj).archive).alias_len != 0
        && {
            fd_ptr = zend_hash_str_find_ptr(
                &raw mut phar_globals.phar_alias_map,
                (*(*phar_obj).archive).alias,
                (*(*phar_obj).archive).alias_len as size_t,
            ) as *mut phar_archive_data;
            php_zend_type_core::ptr_is_present(fd_ptr.is_null())
        }
    {
        zend_hash_str_del(
            &raw mut phar_globals.phar_alias_map,
            (*(*phar_obj).archive).alias,
            (*(*phar_obj).archive).alias_len as size_t,
        );
        readd = 1 as ::core::ffi::c_int;
    }
    oldalias = (*(*phar_obj).archive).alias;
    oldalias_len = (*(*phar_obj).archive).alias_len as size_t;
    old_temp = (*(*phar_obj).archive).is_temporary_alias() as ::core::ffi::c_int;
    (*(*phar_obj).archive).alias_len = (*new_alias).len as uint32_t;
    if (*(*phar_obj).archive).alias_len != 0 {
        (*(*phar_obj).archive).alias = if (*(*phar_obj).archive).is_persistent()
            as ::core::ffi::c_int != 0
        {
            zend_strndup(
                &raw mut (*new_alias).val as *mut ::core::ffi::c_char,
                (*new_alias).len,
            )
        } else {
            _estrndup(
                &raw mut (*new_alias).val as *mut ::core::ffi::c_char,
                (*new_alias).len,
            )
        };
    } else {
        (*(*phar_obj).archive).alias = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    (*(*phar_obj).archive).set_is_temporary_alias(0 as uint32_t as uint32_t);
    phar_flush((*phar_obj).archive, &raw mut error);
    if php_zend_type_core::ptr_is_present(error.is_null()) {
        if (*(*phar_obj).archive).is_persistent() as ::core::ffi::c_int != 0 {
            free((*(*phar_obj).archive).alias as *mut ::core::ffi::c_void);
        } else {
            _efree((*(*phar_obj).archive).alias as *mut ::core::ffi::c_void);
        };
        (*(*phar_obj).archive).alias = oldalias;
        (*(*phar_obj).archive).alias_len = oldalias_len as uint32_t;
        (*(*phar_obj).archive).set_is_temporary_alias(old_temp as uint32_t as uint32_t);
        zend_throw_exception_ex(
            phar_ce_PharException,
            0 as zend_long,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            error,
        );
        if php_zend_type_core::value_is_nonzero(readd) {
            zend_hash_str_add_ptr(
                &raw mut phar_globals.phar_alias_map,
                oldalias,
                oldalias_len,
                (*phar_obj).archive as *mut ::core::ffi::c_void,
            );
        }
        _efree(error as *mut ::core::ffi::c_void);
        return;
    }
    zend_hash_add_ptr(
        &raw mut phar_globals.phar_alias_map,
        new_alias as *mut zend_string,
        (*phar_obj).archive as *mut ::core::ffi::c_void,
    );
    if php_zend_type_core::ptr_is_present(oldalias.is_null()) {
        _efree(oldalias as *mut ::core::ffi::c_void);
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Phar_getVersion(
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
    let mut zobj: *mut zval = &raw mut (*execute_data).This;
    let mut phar_obj: *mut phar_archive_object = ((*zobj).value.obj
        as *mut ::core::ffi::c_char)
        .offset(-((*(*(*zobj).value.obj).handlers).offset as isize))
        as *mut phar_archive_object;
    if php_zend_type_core::ptr_is_absent((*phar_obj).archive.is_null()) {
        zend_throw_exception_ex(
            spl_ce_BadMethodCallException,
            0 as zend_long,
            b"Cannot call method on an uninitialized Phar object\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    let mut _s: *const ::core::ffi::c_char = &raw mut (*(*phar_obj).archive).version
        as *mut ::core::ffi::c_char;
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
pub unsafe extern "C" fn zim_Phar_startBuffering(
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
    let mut zobj: *mut zval = &raw mut (*execute_data).This;
    let mut phar_obj: *mut phar_archive_object = ((*zobj).value.obj
        as *mut ::core::ffi::c_char)
        .offset(-((*(*(*zobj).value.obj).handlers).offset as isize))
        as *mut phar_archive_object;
    if php_zend_type_core::ptr_is_absent((*phar_obj).archive.is_null()) {
        zend_throw_exception_ex(
            spl_ce_BadMethodCallException,
            0 as zend_long,
            b"Cannot call method on an uninitialized Phar object\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    (*(*phar_obj).archive).set_donotflush(1 as uint32_t as uint32_t);
}
#[no_mangle]
pub unsafe extern "C" fn zim_Phar_isBuffering(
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
    let mut zobj: *mut zval = &raw mut (*execute_data).This;
    let mut phar_obj: *mut phar_archive_object = ((*zobj).value.obj
        as *mut ::core::ffi::c_char)
        .offset(-((*(*(*zobj).value.obj).handlers).offset as isize))
        as *mut phar_archive_object;
    if php_zend_type_core::ptr_is_absent((*phar_obj).archive.is_null()) {
        zend_throw_exception_ex(
            spl_ce_BadMethodCallException,
            0 as zend_long,
            b"Cannot call method on an uninitialized Phar object\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = (if (*(*phar_obj).archive).donotflush()
        as ::core::ffi::c_int != 0
    {
        IS_TRUE
    } else {
        IS_FALSE
    }) as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Phar_stopBuffering(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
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
    let mut zobj: *mut zval = &raw mut (*execute_data).This;
    let mut phar_obj: *mut phar_archive_object = ((*zobj).value.obj
        as *mut ::core::ffi::c_char)
        .offset(-((*(*(*zobj).value.obj).handlers).offset as isize))
        as *mut phar_archive_object;
    if php_zend_type_core::ptr_is_absent((*phar_obj).archive.is_null()) {
        zend_throw_exception_ex(
            spl_ce_BadMethodCallException,
            0 as zend_long,
            b"Cannot call method on an uninitialized Phar object\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if phar_globals.readonly as ::core::ffi::c_int != 0
        && (*(*phar_obj).archive).is_data() == 0
    {
        zend_throw_exception_ex(
            spl_ce_UnexpectedValueException,
            0 as zend_long,
            b"Cannot write out phar archive, phar is read-only\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    (*(*phar_obj).archive).set_donotflush(0 as uint32_t as uint32_t);
    phar_flush((*phar_obj).archive, &raw mut error);
    if php_zend_type_core::ptr_is_present(error.is_null()) {
        zend_throw_exception_ex(
            phar_ce_PharException,
            0 as zend_long,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            error,
        );
        _efree(error as *mut ::core::ffi::c_void);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zim_Phar_setStub(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut stub: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut zstub: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut len: zend_long = -(1 as ::core::ffi::c_int) as zend_long;
    let mut stream: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    let mut zobj: *mut zval = &raw mut (*execute_data).This;
    let mut phar_obj: *mut phar_archive_object = ((*zobj).value.obj
        as *mut ::core::ffi::c_char)
        .offset(-((*(*(*zobj).value.obj).handlers).offset as isize))
        as *mut phar_archive_object;
    if php_zend_type_core::ptr_is_absent((*phar_obj).archive.is_null()) {
        zend_throw_exception_ex(
            spl_ce_BadMethodCallException,
            0 as zend_long,
            b"Cannot call method on an uninitialized Phar object\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if phar_globals.readonly as ::core::ffi::c_int != 0
        && (*(*phar_obj).archive).is_data() == 0
    {
        zend_throw_exception_ex(
            spl_ce_UnexpectedValueException,
            0 as zend_long,
            b"Cannot change stub, phar is read-only\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if (*(*phar_obj).archive).is_data() != 0 {
        if (*(*phar_obj).archive).is_tar() != 0 {
            zend_throw_exception_ex(
                spl_ce_UnexpectedValueException,
                0 as zend_long,
                b"A Phar stub cannot be set in a plain tar archive\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        } else {
            zend_throw_exception_ex(
                spl_ce_UnexpectedValueException,
                0 as zend_long,
                b"A Phar stub cannot be set in a plain zip archive\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
        return;
    }
    if zend_parse_parameters_ex(
        ZEND_PARSE_PARAMS_QUIET,
        (*execute_data).This.u2.num_args,
        b"r|l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut zstub,
        &raw mut len,
    ) as ::core::ffi::c_int == SUCCESS as ::core::ffi::c_int
    {
        let mut method_name: *mut zend_string = get_active_function_or_method_name();
        zend_error(
            E_DEPRECATED,
            b"Calling %s(resource $stub, int $length) is deprecated\0" as *const u8
                as *const ::core::ffi::c_char,
            &raw mut (*method_name).val as *mut ::core::ffi::c_char,
        );
        zend_string_release(method_name as *mut zend_string);
        if php_zend_type_core::ptr_is_present(executor_globals.exception.is_null()) as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
        {
            return;
        }
        stream = zend_fetch_resource2_ex(
            zstub,
            b"stream\0" as *const u8 as *const ::core::ffi::c_char,
            php_file_le_stream(),
            php_file_le_pstream(),
        ) as *mut php_stream;
        if php_zend_type_core::ptr_is_present(stream.is_null()) {
            if (*(*phar_obj).archive).is_persistent() as ::core::ffi::c_int != 0
                && FAILURE as ::core::ffi::c_int
                    == phar_copy_on_write(&raw mut (*phar_obj).archive)
                        as ::core::ffi::c_int
            {
                zend_throw_exception_ex(
                    phar_ce_PharException,
                    0 as zend_long,
                    b"phar \"%s\" is persistent, unable to copy on write\0" as *const u8
                        as *const ::core::ffi::c_char,
                    (*(*phar_obj).archive).fname,
                );
                return;
            }
            let mut stub_file_content: *mut zend_string = ::core::ptr::null_mut::<
                zend_string,
            >();
            if php_zend_type_core::value_is_positive(len) {
                stub_file_content = _php_stream_copy_to_mem(
                    stream,
                    len as size_t,
                    false,
                );
            } else {
                stub_file_content = _php_stream_copy_to_mem(
                    stream,
                    -(1 as ::core::ffi::c_int) as size_t,
                    false,
                );
            }
            if php_zend_type_core::ptr_is_absent(stub_file_content.is_null()) {
                zend_throw_exception_ex(
                    phar_ce_PharException,
                    0 as zend_long,
                    b"unable to read resource to copy stub to new phar \"%s\"\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    (*(*phar_obj).archive).fname,
                );
                return;
            }
            phar_flush_ex(
                (*phar_obj).archive,
                stub_file_content,
                false_0 != 0,
                &raw mut error,
            );
            zend_string_release_ex(stub_file_content as *mut zend_string, false_0 != 0);
            if php_zend_type_core::ptr_is_present(error.is_null()) {
                zend_throw_exception_ex(
                    phar_ce_PharException,
                    0 as zend_long,
                    b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                    error,
                );
                _efree(error as *mut ::core::ffi::c_void);
            }
            (*return_value).u1.type_info = IS_TRUE as uint32_t;
            return;
        } else {
            zend_throw_exception_ex(
                spl_ce_UnexpectedValueException,
                0 as zend_long,
                b"Cannot change stub, unable to read from input stream\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    } else if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"S\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut stub,
    ) as ::core::ffi::c_int == SUCCESS as ::core::ffi::c_int
    {
        if (*(*phar_obj).archive).is_persistent() as ::core::ffi::c_int != 0
            && FAILURE as ::core::ffi::c_int
                == phar_copy_on_write(&raw mut (*phar_obj).archive) as ::core::ffi::c_int
        {
            zend_throw_exception_ex(
                phar_ce_PharException,
                0 as zend_long,
                b"phar \"%s\" is persistent, unable to copy on write\0" as *const u8
                    as *const ::core::ffi::c_char,
                (*(*phar_obj).archive).fname,
            );
            return;
        }
        phar_flush_ex((*phar_obj).archive, stub, false_0 != 0, &raw mut error);
        if php_zend_type_core::ptr_is_present(error.is_null()) {
            zend_throw_exception_ex(
                phar_ce_PharException,
                0 as zend_long,
                b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                error,
            );
            _efree(error as *mut ::core::ffi::c_void);
            return;
        }
        (*return_value).u1.type_info = IS_TRUE as uint32_t;
        return;
    }
}
#[no_mangle]
pub unsafe extern "C" fn zim_Phar_setDefaultStub(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut index: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut webindex: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut stub: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut index_len: size_t = 0 as size_t;
    let mut webindex_len: size_t = 0 as size_t;
    let mut created_stub: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"|s!s!\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut index,
        &raw mut index_len,
        &raw mut webindex,
        &raw mut webindex_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut zobj: *mut zval = &raw mut (*execute_data).This;
    let mut phar_obj: *mut phar_archive_object = ((*zobj).value.obj
        as *mut ::core::ffi::c_char)
        .offset(-((*(*(*zobj).value.obj).handlers).offset as isize))
        as *mut phar_archive_object;
    if php_zend_type_core::ptr_is_absent((*phar_obj).archive.is_null()) {
        zend_throw_exception_ex(
            spl_ce_BadMethodCallException,
            0 as zend_long,
            b"Cannot call method on an uninitialized Phar object\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if (*(*phar_obj).archive).is_data() != 0 {
        if (*(*phar_obj).archive).is_tar() != 0 {
            zend_throw_exception_ex(
                spl_ce_UnexpectedValueException,
                0 as zend_long,
                b"A Phar stub cannot be set in a plain tar archive\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        } else {
            zend_throw_exception_ex(
                spl_ce_UnexpectedValueException,
                0 as zend_long,
                b"A Phar stub cannot be set in a plain zip archive\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
        return;
    }
    if (php_zend_type_core::ptr_is_present(index.is_null()) || php_zend_type_core::ptr_is_present(webindex.is_null()))
        && ((*(*phar_obj).archive).is_tar() as ::core::ffi::c_int != 0
            || (*(*phar_obj).archive).is_zip() as ::core::ffi::c_int != 0)
    {
        zend_argument_value_error(
            (if php_zend_type_core::ptr_is_present(index.is_null()) {
                1 as ::core::ffi::c_int
            } else {
                2 as ::core::ffi::c_int
            }) as uint32_t,
            b"must be null for a tar- or zip-based phar stub, string given\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if phar_globals.readonly {
        zend_throw_exception_ex(
            spl_ce_UnexpectedValueException,
            0 as zend_long,
            b"Cannot change stub: phar.readonly=1\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if (*(*phar_obj).archive).is_tar() == 0 && (*(*phar_obj).archive).is_zip() == 0 {
        stub = phar_create_default_stub(index, webindex, &raw mut error);
        if php_zend_type_core::ptr_is_present(error.is_null()) {
            zend_throw_exception_ex(
                spl_ce_UnexpectedValueException,
                0 as zend_long,
                b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                error,
            );
            _efree(error as *mut ::core::ffi::c_void);
            if php_zend_type_core::ptr_is_present(stub.is_null()) {
                zend_string_free(stub as *mut zend_string);
            }
            return;
        }
        created_stub = 1 as ::core::ffi::c_int;
    }
    if (*(*phar_obj).archive).is_persistent() as ::core::ffi::c_int != 0
        && FAILURE as ::core::ffi::c_int
            == phar_copy_on_write(&raw mut (*phar_obj).archive) as ::core::ffi::c_int
    {
        zend_throw_exception_ex(
            phar_ce_PharException,
            0 as zend_long,
            b"phar \"%s\" is persistent, unable to copy on write\0" as *const u8
                as *const ::core::ffi::c_char,
            (*(*phar_obj).archive).fname,
        );
        return;
    }
    phar_flush_ex((*phar_obj).archive, stub, true_0 != 0, &raw mut error);
    if php_zend_type_core::value_is_nonzero(created_stub) {
        zend_string_free(stub as *mut zend_string);
    }
    if php_zend_type_core::ptr_is_present(error.is_null()) {
        zend_throw_exception_ex(
            phar_ce_PharException,
            0 as zend_long,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            error,
        );
        _efree(error as *mut ::core::ffi::c_void);
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Phar_setSignatureAlgorithm(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut algo: zend_long = 0;
    let mut error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"l|S!\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut algo,
        &raw mut key,
    ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int
    {
        return;
    }
    let mut zobj: *mut zval = &raw mut (*execute_data).This;
    let mut phar_obj: *mut phar_archive_object = ((*zobj).value.obj
        as *mut ::core::ffi::c_char)
        .offset(-((*(*(*zobj).value.obj).handlers).offset as isize))
        as *mut phar_archive_object;
    if php_zend_type_core::ptr_is_absent((*phar_obj).archive.is_null()) {
        zend_throw_exception_ex(
            spl_ce_BadMethodCallException,
            0 as zend_long,
            b"Cannot call method on an uninitialized Phar object\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if phar_globals.readonly as ::core::ffi::c_int != 0
        && (*(*phar_obj).archive).is_data() == 0
    {
        zend_throw_exception_ex(
            spl_ce_UnexpectedValueException,
            0 as zend_long,
            b"Cannot set signature algorithm, phar is read-only\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    match algo {
        3 | 4 | 1 | 2 | 16 | 17 | 18 => {
            if (*(*phar_obj).archive).is_persistent() as ::core::ffi::c_int != 0
                && FAILURE as ::core::ffi::c_int
                    == phar_copy_on_write(&raw mut (*phar_obj).archive)
                        as ::core::ffi::c_int
            {
                zend_throw_exception_ex(
                    phar_ce_PharException,
                    0 as zend_long,
                    b"phar \"%s\" is persistent, unable to copy on write\0" as *const u8
                        as *const ::core::ffi::c_char,
                    (*(*phar_obj).archive).fname,
                );
                return;
            }
            (*(*phar_obj).archive).sig_flags = algo as uint32_t;
            (*(*phar_obj).archive).set_is_modified(1 as uint32_t as uint32_t);
            if php_zend_type_core::ptr_is_present(phar_globals.openssl_privatekey.is_null()) {
                zend_string_release(phar_globals.openssl_privatekey as *mut zend_string);
            }
            phar_globals.openssl_privatekey = (if php_zend_type_core::ptr_is_present(key.is_null()) {
                zend_string_copy(key as *mut zend_string)
            } else {
                ::core::ptr::null_mut::<zend_string>()
            }) as *mut zend_string;
            phar_flush((*phar_obj).archive, &raw mut error);
            if php_zend_type_core::ptr_is_present(error.is_null()) {
                zend_throw_exception_ex(
                    phar_ce_PharException,
                    0 as zend_long,
                    b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                    error,
                );
                _efree(error as *mut ::core::ffi::c_void);
            }
        }
        _ => {
            zend_throw_exception_ex(
                spl_ce_UnexpectedValueException,
                0 as zend_long,
                b"Unknown signature algorithm specified\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_Phar_getSignature(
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
    let mut zobj: *mut zval = &raw mut (*execute_data).This;
    let mut phar_obj: *mut phar_archive_object = ((*zobj).value.obj
        as *mut ::core::ffi::c_char)
        .offset(-((*(*(*zobj).value.obj).handlers).offset as isize))
        as *mut phar_archive_object;
    if php_zend_type_core::ptr_is_absent((*phar_obj).archive.is_null()) {
        zend_throw_exception_ex(
            spl_ce_BadMethodCallException,
            0 as zend_long,
            b"Cannot call method on an uninitialized Phar object\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if !(*(*phar_obj).archive).signature.is_null() {
        let mut unknown: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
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
        add_assoc_stringl(
            return_value,
            b"hash\0" as *const u8 as *const ::core::ffi::c_char,
            (*(*phar_obj).archive).signature,
            (*(*phar_obj).archive).sig_len as size_t,
        );
        match (*(*phar_obj).archive).sig_flags {
            1 => {
                add_assoc_string(
                    return_value,
                    b"hash_type\0" as *const u8 as *const ::core::ffi::c_char,
                    b"MD5\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            2 => {
                add_assoc_string(
                    return_value,
                    b"hash_type\0" as *const u8 as *const ::core::ffi::c_char,
                    b"SHA-1\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            3 => {
                add_assoc_string(
                    return_value,
                    b"hash_type\0" as *const u8 as *const ::core::ffi::c_char,
                    b"SHA-256\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            4 => {
                add_assoc_string(
                    return_value,
                    b"hash_type\0" as *const u8 as *const ::core::ffi::c_char,
                    b"SHA-512\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            16 => {
                add_assoc_string(
                    return_value,
                    b"hash_type\0" as *const u8 as *const ::core::ffi::c_char,
                    b"OpenSSL\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            17 => {
                add_assoc_string(
                    return_value,
                    b"hash_type\0" as *const u8 as *const ::core::ffi::c_char,
                    b"OpenSSL_SHA256\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            18 => {
                add_assoc_string(
                    return_value,
                    b"hash_type\0" as *const u8 as *const ::core::ffi::c_char,
                    b"OpenSSL_SHA512\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            _ => {
                unknown = zend_strpprintf(
                    0 as size_t,
                    b"Unknown (%u)\0" as *const u8 as *const ::core::ffi::c_char,
                    (*(*phar_obj).archive).sig_flags,
                );
                add_assoc_str(
                    return_value,
                    b"hash_type\0" as *const u8 as *const ::core::ffi::c_char,
                    unknown,
                );
            }
        }
    } else {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_Phar_getModified(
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
    let mut zobj: *mut zval = &raw mut (*execute_data).This;
    let mut phar_obj: *mut phar_archive_object = ((*zobj).value.obj
        as *mut ::core::ffi::c_char)
        .offset(-((*(*(*zobj).value.obj).handlers).offset as isize))
        as *mut phar_archive_object;
    if php_zend_type_core::ptr_is_absent((*phar_obj).archive.is_null()) {
        zend_throw_exception_ex(
            spl_ce_BadMethodCallException,
            0 as zend_long,
            b"Cannot call method on an uninitialized Phar object\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = (if (*(*phar_obj).archive).is_modified()
        as ::core::ffi::c_int != 0
    {
        IS_TRUE
    } else {
        IS_FALSE
    }) as uint32_t;
}
unsafe extern "C" fn phar_set_compression(
    mut zv: *mut zval,
    mut argument: *mut ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut entry: *mut phar_entry_info = (*zv).value.ptr as *mut phar_entry_info;
    let mut compress: uint32_t = *(argument as *mut uint32_t);
    if (*entry).is_deleted() as ::core::ffi::c_int != 0
        || (*entry).flags & PHAR_ENT_COMPRESSION_MASK as uint32_t == compress
    {
        return ZEND_HASH_APPLY_KEEP;
    }
    (*entry).old_flags = (*entry).flags;
    (*entry).flags &= !PHAR_ENT_COMPRESSION_MASK as uint32_t;
    (*entry).flags |= compress;
    (*entry).set_is_modified(1 as uint32_t as uint32_t);
    return ZEND_HASH_APPLY_KEEP;
}
unsafe extern "C" fn phar_decompress_for_compression_change(
    mut zv: *mut zval,
    mut argument: *mut ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut entry: *mut phar_entry_info = (*zv).value.ptr as *mut phar_entry_info;
    let mut args: *mut phar_compression_args = argument as *mut phar_compression_args;
    let mut current: uint32_t = (*entry).flags & PHAR_ENT_COMPRESSION_MASK as uint32_t;
    if (*entry).is_deleted() as ::core::ffi::c_int != 0
        || (*entry).is_dir() as ::core::ffi::c_int != 0 || php_zend_type_core::value_is_zero(current)
        || current == (*args).compress
    {
        return ZEND_HASH_APPLY_KEEP;
    }
    if FAILURE as ::core::ffi::c_int
        == phar_open_entry_fp(entry, &raw mut (*args).error, 0 as ::core::ffi::c_int)
            as ::core::ffi::c_int
    {
        return ZEND_HASH_APPLY_STOP;
    }
    return ZEND_HASH_APPLY_KEEP;
}
unsafe extern "C" fn phar_test_compression(
    mut zv: *mut zval,
    mut argument: *mut ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut entry: *mut phar_entry_info = (*zv).value.ptr as *mut phar_entry_info;
    if (*entry).is_deleted() != 0 {
        return ZEND_HASH_APPLY_KEEP;
    }
    if !phar_globals.has_bz2 {
        if (*entry).flags & 0x2000 as uint32_t != 0 {
            *(argument as *mut ::core::ffi::c_int) = 0 as ::core::ffi::c_int;
        }
    }
    if !phar_globals.has_zlib {
        if (*entry).flags & 0x1000 as uint32_t != 0 {
            *(argument as *mut ::core::ffi::c_int) = 0 as ::core::ffi::c_int;
        }
    }
    return ZEND_HASH_APPLY_KEEP;
}
unsafe fn pharobj_set_compression(
    mut manifest: *mut HashTable,
    mut compress: uint32_t,
    mut error: *mut *mut ::core::ffi::c_char,
) -> zend_result {
    let mut args: phar_compression_args = phar_compression_args {
        compress: compress,
        error: ::core::ptr::null_mut::<::core::ffi::c_char>(),
    };
    zend_hash_apply_with_argument(
        manifest,
        Some(
            phar_decompress_for_compression_change
               ,
        ),
        &raw mut args as *mut ::core::ffi::c_void,
    );
    if php_zend_type_core::ptr_is_present(args.error.is_null()) {
        *error = args.error;
        return FAILURE;
    }
    zend_hash_apply_with_argument(
        manifest,
        Some(
            phar_set_compression
               ,
        ),
        &raw mut compress as *mut ::core::ffi::c_void,
    );
    return SUCCESS;
}
unsafe fn pharobj_cancompress(
    mut manifest: *mut HashTable,
) -> ::core::ffi::c_int {
    let mut test: ::core::ffi::c_int = 0;
    test = 1 as ::core::ffi::c_int;
    zend_hash_apply_with_argument(
        manifest,
        Some(
            phar_test_compression
               ,
        ),
        &raw mut test as *mut ::core::ffi::c_void,
    );
    return test;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Phar_compress(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut method: zend_long = 0;
    let mut ext: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut ext_len: size_t = 0 as size_t;
    let mut flags: uint32_t = 0;
    let mut ret: *mut zend_object = ::core::ptr::null_mut::<zend_object>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"l|s!\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut method,
        &raw mut ext,
        &raw mut ext_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut zobj: *mut zval = &raw mut (*execute_data).This;
    let mut phar_obj: *mut phar_archive_object = ((*zobj).value.obj
        as *mut ::core::ffi::c_char)
        .offset(-((*(*(*zobj).value.obj).handlers).offset as isize))
        as *mut phar_archive_object;
    if php_zend_type_core::ptr_is_absent((*phar_obj).archive.is_null()) {
        zend_throw_exception_ex(
            spl_ce_BadMethodCallException,
            0 as zend_long,
            b"Cannot call method on an uninitialized Phar object\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if phar_globals.readonly as ::core::ffi::c_int != 0
        && (*(*phar_obj).archive).is_data() == 0
    {
        zend_throw_exception_ex(
            spl_ce_UnexpectedValueException,
            0 as zend_long,
            b"Cannot compress phar archive, phar is read-only\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if (*(*phar_obj).archive).is_zip() != 0 {
        zend_throw_exception_ex(
            spl_ce_UnexpectedValueException,
            0 as zend_long,
            b"Cannot compress zip-based archives with whole-archive compression\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    match method {
        0 => {
            flags = PHAR_FILE_COMPRESSED_NONE as uint32_t;
        }
        4096 => {
            if !phar_globals.has_zlib {
                zend_throw_exception_ex(
                    spl_ce_BadMethodCallException,
                    0 as zend_long,
                    b"Cannot compress entire archive with gzip, enable ext/zlib in php.ini\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
                return;
            }
            flags = PHAR_FILE_COMPRESSED_GZ as uint32_t;
        }
        8192 => {
            if !phar_globals.has_bz2 {
                zend_throw_exception_ex(
                    spl_ce_BadMethodCallException,
                    0 as zend_long,
                    b"Cannot compress entire archive with bz2, enable ext/bz2 in php.ini\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
                return;
            }
            flags = PHAR_FILE_COMPRESSED_BZ2 as uint32_t;
        }
        _ => {
            zend_throw_exception_ex(
                spl_ce_BadMethodCallException,
                0 as zend_long,
                b"Unknown compression specified, please pass one of Phar::GZ or Phar::BZ2\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            return;
        }
    }
    if (*(*phar_obj).archive).is_tar() != 0 {
        ret = phar_convert_to_other((*phar_obj).archive, PHAR_FORMAT_TAR, ext, flags);
    } else {
        ret = phar_convert_to_other((*phar_obj).archive, PHAR_FORMAT_PHAR, ext, flags);
    }
    if php_zend_type_core::ptr_is_present(ret.is_null()) {
        let mut __z: *mut zval = return_value;
        (*__z).value.obj = ret as *mut zend_object;
        (*__z).u1.type_info = IS_OBJECT_EX as uint32_t;
        return;
    } else {
        (*return_value).u1.type_info = IS_NULL as uint32_t;
        return;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_Phar_decompress(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut ext: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut ext_len: size_t = 0 as size_t;
    let mut ret: *mut zend_object = ::core::ptr::null_mut::<zend_object>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"|s!\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut ext,
        &raw mut ext_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut zobj: *mut zval = &raw mut (*execute_data).This;
    let mut phar_obj: *mut phar_archive_object = ((*zobj).value.obj
        as *mut ::core::ffi::c_char)
        .offset(-((*(*(*zobj).value.obj).handlers).offset as isize))
        as *mut phar_archive_object;
    if php_zend_type_core::ptr_is_absent((*phar_obj).archive.is_null()) {
        zend_throw_exception_ex(
            spl_ce_BadMethodCallException,
            0 as zend_long,
            b"Cannot call method on an uninitialized Phar object\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if phar_globals.readonly as ::core::ffi::c_int != 0
        && (*(*phar_obj).archive).is_data() == 0
    {
        zend_throw_exception_ex(
            spl_ce_UnexpectedValueException,
            0 as zend_long,
            b"Cannot decompress phar archive, phar is read-only\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if (*(*phar_obj).archive).is_zip() != 0 {
        zend_throw_exception_ex(
            spl_ce_UnexpectedValueException,
            0 as zend_long,
            b"Cannot decompress zip-based archives with whole-archive compression\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if (*(*phar_obj).archive).is_tar() != 0 {
        ret = phar_convert_to_other(
            (*phar_obj).archive,
            PHAR_FORMAT_TAR,
            ext,
            PHAR_FILE_COMPRESSED_NONE as uint32_t,
        );
    } else {
        ret = phar_convert_to_other(
            (*phar_obj).archive,
            PHAR_FORMAT_PHAR,
            ext,
            PHAR_FILE_COMPRESSED_NONE as uint32_t,
        );
    }
    if php_zend_type_core::ptr_is_present(ret.is_null()) {
        let mut __z: *mut zval = return_value;
        (*__z).value.obj = ret as *mut zend_object;
        (*__z).u1.type_info = IS_OBJECT_EX as uint32_t;
        return;
    } else {
        (*return_value).u1.type_info = IS_NULL as uint32_t;
        return;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_Phar_compressFiles(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut flags: uint32_t = 0;
    let mut method: zend_long = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut method,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut zobj: *mut zval = &raw mut (*execute_data).This;
    let mut phar_obj: *mut phar_archive_object = ((*zobj).value.obj
        as *mut ::core::ffi::c_char)
        .offset(-((*(*(*zobj).value.obj).handlers).offset as isize))
        as *mut phar_archive_object;
    if php_zend_type_core::ptr_is_absent((*phar_obj).archive.is_null()) {
        zend_throw_exception_ex(
            spl_ce_BadMethodCallException,
            0 as zend_long,
            b"Cannot call method on an uninitialized Phar object\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if phar_globals.readonly as ::core::ffi::c_int != 0
        && (*(*phar_obj).archive).is_data() == 0
    {
        zend_throw_exception_ex(
            spl_ce_BadMethodCallException,
            0 as zend_long,
            b"Phar is readonly, cannot change compression\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    match method {
        4096 => {
            if !phar_globals.has_zlib {
                zend_throw_exception_ex(
                    spl_ce_BadMethodCallException,
                    0 as zend_long,
                    b"Cannot compress files within archive with gzip, enable ext/zlib in php.ini\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
                return;
            }
            flags = 0x1000 as uint32_t;
        }
        8192 => {
            if !phar_globals.has_bz2 {
                zend_throw_exception_ex(
                    spl_ce_BadMethodCallException,
                    0 as zend_long,
                    b"Cannot compress files within archive with bz2, enable ext/bz2 in php.ini\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
                return;
            }
            flags = 0x2000 as uint32_t;
        }
        _ => {
            zend_throw_exception_ex(
                spl_ce_BadMethodCallException,
                0 as zend_long,
                b"Unknown compression specified, please pass one of Phar::GZ or Phar::BZ2\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            return;
        }
    }
    if (*(*phar_obj).archive).is_tar() != 0 {
        zend_throw_exception_ex(
            spl_ce_BadMethodCallException,
            0 as zend_long,
            b"Cannot compress with Gzip compression, tar archives cannot compress individual files, use compress() to compress the whole archive\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if pharobj_cancompress(&raw mut (*(*phar_obj).archive).manifest) == 0 {
        if flags == 0x1000 as uint32_t {
            zend_throw_exception_ex(
                spl_ce_BadMethodCallException,
                0 as zend_long,
                b"Cannot compress all files as Gzip, some are compressed as bzip2 and cannot be decompressed\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        } else {
            zend_throw_exception_ex(
                spl_ce_BadMethodCallException,
                0 as zend_long,
                b"Cannot compress all files as Bzip2, some are compressed as gzip and cannot be decompressed\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
        return;
    }
    if (*(*phar_obj).archive).is_persistent() as ::core::ffi::c_int != 0
        && FAILURE as ::core::ffi::c_int
            == phar_copy_on_write(&raw mut (*phar_obj).archive) as ::core::ffi::c_int
    {
        zend_throw_exception_ex(
            phar_ce_PharException,
            0 as zend_long,
            b"phar \"%s\" is persistent, unable to copy on write\0" as *const u8
                as *const ::core::ffi::c_char,
            (*(*phar_obj).archive).fname,
        );
        return;
    }
    if FAILURE as ::core::ffi::c_int
        == pharobj_set_compression(
            &raw mut (*(*phar_obj).archive).manifest,
            flags,
            &raw mut error,
        ) as ::core::ffi::c_int
    {
        zend_throw_exception_ex(
            spl_ce_BadMethodCallException,
            0 as zend_long,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            error,
        );
        _efree(error as *mut ::core::ffi::c_void);
        return;
    }
    (*(*phar_obj).archive).set_is_modified(1 as uint32_t as uint32_t);
    phar_flush((*phar_obj).archive, &raw mut error);
    if php_zend_type_core::ptr_is_present(error.is_null()) {
        zend_throw_exception_ex(
            spl_ce_BadMethodCallException,
            0 as zend_long,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            error,
        );
        _efree(error as *mut ::core::ffi::c_void);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zim_Phar_decompressFiles(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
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
    let mut zobj: *mut zval = &raw mut (*execute_data).This;
    let mut phar_obj: *mut phar_archive_object = ((*zobj).value.obj
        as *mut ::core::ffi::c_char)
        .offset(-((*(*(*zobj).value.obj).handlers).offset as isize))
        as *mut phar_archive_object;
    if php_zend_type_core::ptr_is_absent((*phar_obj).archive.is_null()) {
        zend_throw_exception_ex(
            spl_ce_BadMethodCallException,
            0 as zend_long,
            b"Cannot call method on an uninitialized Phar object\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if phar_globals.readonly as ::core::ffi::c_int != 0
        && (*(*phar_obj).archive).is_data() == 0
    {
        zend_throw_exception_ex(
            spl_ce_BadMethodCallException,
            0 as zend_long,
            b"Phar is readonly, cannot change compression\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if pharobj_cancompress(&raw mut (*(*phar_obj).archive).manifest) == 0 {
        zend_throw_exception_ex(
            spl_ce_BadMethodCallException,
            0 as zend_long,
            b"Cannot decompress all files, some are compressed as bzip2 or gzip and cannot be decompressed\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if (*(*phar_obj).archive).is_tar() != 0 {
        (*return_value).u1.type_info = IS_TRUE as uint32_t;
        return;
    } else {
        if (*(*phar_obj).archive).is_persistent() as ::core::ffi::c_int != 0
            && FAILURE as ::core::ffi::c_int
                == phar_copy_on_write(&raw mut (*phar_obj).archive) as ::core::ffi::c_int
        {
            zend_throw_exception_ex(
                phar_ce_PharException,
                0 as zend_long,
                b"phar \"%s\" is persistent, unable to copy on write\0" as *const u8
                    as *const ::core::ffi::c_char,
                (*(*phar_obj).archive).fname,
            );
            return;
        }
        if FAILURE as ::core::ffi::c_int
            == pharobj_set_compression(
                &raw mut (*(*phar_obj).archive).manifest,
                PHAR_ENT_COMPRESSED_NONE as uint32_t,
                &raw mut error,
            ) as ::core::ffi::c_int
        {
            zend_throw_exception_ex(
                spl_ce_BadMethodCallException,
                0 as zend_long,
                b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                error,
            );
            _efree(error as *mut ::core::ffi::c_void);
            return;
        }
    }
    (*(*phar_obj).archive).set_is_modified(1 as uint32_t as uint32_t);
    phar_flush((*phar_obj).archive, &raw mut error);
    if php_zend_type_core::ptr_is_present(error.is_null()) {
        zend_throw_exception_ex(
            spl_ce_BadMethodCallException,
            0 as zend_long,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            error,
        );
        _efree(error as *mut ::core::ffi::c_void);
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Phar_copy(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut pcr_error: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut oldentry: *mut phar_entry_info = ::core::ptr::null_mut::<phar_entry_info>();
    let mut newentry: phar_entry_info = {
        let mut init = _phar_entry_info {
            is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent: [0; 2],
            c2rust_padding: [0; 4],
            uncompressed_filesize: 0 as uint32_t,
            timestamp: 0,
            compressed_filesize: 0,
            crc32: 0,
            flags: 0,
            old_flags: 0,
            metadata_tracker: _phar_metadata_tracker {
                val: _zval_struct {
                    value: _zend_value { lval: 0 },
                    u1: C2RustUnnamed_0 { type_info: 0 },
                    u2: C2RustUnnamed { next: 0 },
                },
                str_0: ::core::ptr::null_mut::<zend_string>(),
            },
            filename: ::core::ptr::null_mut::<zend_string>(),
            fp_type: PHAR_FP,
            offset_abs: 0,
            offset: 0,
            header_offset: 0,
            fp: ::core::ptr::null_mut::<php_stream>(),
            cfp: ::core::ptr::null_mut::<php_stream>(),
            fp_refcount: 0,
            fileinfo_lock_count: 0,
            tmp: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            phar: ::core::ptr::null_mut::<phar_archive_data>(),
            link: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            tar_type: 0,
            manifest_pos: 0,
            inode: 0,
        };
        init.set_is_crc_checked(0);
        init.set_is_modified(0);
        init.set_is_deleted(0);
        init.set_is_dir(0);
        init.set_is_mounted(0);
        init.set_is_temp_dir(0);
        init.set_is_tar(0);
        init.set_is_zip(0);
        init.set_is_persistent(0);
        init
    };
    let mut temp: *mut phar_entry_info = ::core::ptr::null_mut::<phar_entry_info>();
    let mut new_file: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut old_file: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"PP\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut old_file,
        &raw mut new_file,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut zobj: *mut zval = &raw mut (*execute_data).This;
    let mut phar_obj: *mut phar_archive_object = ((*zobj).value.obj
        as *mut ::core::ffi::c_char)
        .offset(-((*(*(*zobj).value.obj).handlers).offset as isize))
        as *mut phar_archive_object;
    if php_zend_type_core::ptr_is_absent((*phar_obj).archive.is_null()) {
        zend_throw_exception_ex(
            spl_ce_BadMethodCallException,
            0 as zend_long,
            b"Cannot call method on an uninitialized Phar object\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if phar_globals.readonly as ::core::ffi::c_int != 0
        && (*(*phar_obj).archive).is_data() == 0
    {
        zend_throw_exception_ex(
            spl_ce_UnexpectedValueException,
            0 as zend_long,
            b"Cannot copy \"%s\" to \"%s\", phar is read-only\0" as *const u8
                as *const ::core::ffi::c_char,
            &raw mut (*old_file).val as *mut ::core::ffi::c_char,
            &raw mut (*new_file).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    if phar_is_magic_phar(old_file) {
        zend_throw_exception_ex(
            spl_ce_UnexpectedValueException,
            0 as zend_long,
            b"file \"%s\" cannot be copied to file \"%s\", cannot copy Phar meta-file in %s\0"
                as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*old_file).val as *mut ::core::ffi::c_char,
            &raw mut (*new_file).val as *mut ::core::ffi::c_char,
            (*(*phar_obj).archive).fname,
        );
        return;
    }
    if phar_is_magic_phar(new_file) {
        zend_throw_exception_ex(
            spl_ce_UnexpectedValueException,
            0 as zend_long,
            b"file \"%s\" cannot be copied to file \"%s\", cannot copy to Phar meta-file in %s\0"
                as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*old_file).val as *mut ::core::ffi::c_char,
            &raw mut (*new_file).val as *mut ::core::ffi::c_char,
            (*(*phar_obj).archive).fname,
        );
        return;
    }
    oldentry = zend_hash_find_ptr(
        &raw mut (*(*phar_obj).archive).manifest,
        old_file as *mut zend_string,
    ) as *mut phar_entry_info;
    if php_zend_type_core::ptr_is_absent(oldentry.is_null()) || (*oldentry).is_deleted() as ::core::ffi::c_int != 0 {
        zend_throw_exception_ex(
            spl_ce_UnexpectedValueException,
            0 as zend_long,
            b"file \"%s\" cannot be copied to file \"%s\", file does not exist in %s\0"
                as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*old_file).val as *mut ::core::ffi::c_char,
            &raw mut (*new_file).val as *mut ::core::ffi::c_char,
            (*(*phar_obj).archive).fname,
        );
        return;
    }
    temp = zend_hash_find_ptr(
        &raw mut (*(*phar_obj).archive).manifest,
        new_file as *mut zend_string,
    ) as *mut phar_entry_info;
    if php_zend_type_core::ptr_is_present(temp.is_null()) && (*temp).is_deleted() == 0 {
        zend_throw_exception_ex(
            spl_ce_UnexpectedValueException,
            0 as zend_long,
            b"file \"%s\" cannot be copied to file \"%s\", file must not already exist in phar %s\0"
                as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*old_file).val as *mut ::core::ffi::c_char,
            &raw mut (*new_file).val as *mut ::core::ffi::c_char,
            (*(*phar_obj).archive).fname,
        );
        return;
    }
    let mut tmp_len: size_t = (*new_file).len;
    let mut tmp_new_file: *mut ::core::ffi::c_char = &raw mut (*new_file).val
        as *mut ::core::ffi::c_char;
    if phar_path_check(&raw mut tmp_new_file, &raw mut tmp_len, &raw mut pcr_error)
        as ::core::ffi::c_uint > pcr_is_ok as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        zend_throw_exception_ex(
            spl_ce_UnexpectedValueException,
            0 as zend_long,
            b"file \"%s\" contains invalid characters %s, cannot be copied from \"%s\" in phar %s\0"
                as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*new_file).val as *mut ::core::ffi::c_char,
            pcr_error,
            &raw mut (*old_file).val as *mut ::core::ffi::c_char,
            (*(*phar_obj).archive).fname,
        );
        return;
    }
    if (*(*phar_obj).archive).is_persistent() != 0 {
        if FAILURE as ::core::ffi::c_int
            == phar_copy_on_write(&raw mut (*phar_obj).archive) as ::core::ffi::c_int
        {
            zend_throw_exception_ex(
                phar_ce_PharException,
                0 as zend_long,
                b"phar \"%s\" is persistent, unable to copy on write\0" as *const u8
                    as *const ::core::ffi::c_char,
                (*(*phar_obj).archive).fname,
            );
            return;
        }
        oldentry = zend_hash_find_ptr(
            &raw mut (*(*phar_obj).archive).manifest,
            old_file as *mut zend_string,
        ) as *mut phar_entry_info;
    }
    memcpy(
        &raw mut newentry as *mut ::core::ffi::c_void,
        oldentry as *const ::core::ffi::c_void,
        ::core::mem::size_of::<phar_entry_info>() as size_t,
    );
    phar_metadata_tracker_clone(&raw mut newentry.metadata_tracker);
    newentry.filename = zend_string_copy(new_file as *mut zend_string)
        as *mut zend_string;
    newentry.fp_refcount = 0 as ::core::ffi::c_int;
    if php_zend_type_core::ptr_is_present(newentry.link.is_null()) {
        newentry.link = _estrdup(newentry.link);
    }
    if php_zend_type_core::ptr_is_present(newentry.tmp.is_null()) {
        newentry.tmp = _estrdup(newentry.tmp);
    }
    if (*oldentry).fp_type as ::core::ffi::c_uint
        != PHAR_FP as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if FAILURE as ::core::ffi::c_int
            == phar_copy_entry_fp(oldentry, &raw mut newentry, &raw mut error)
                as ::core::ffi::c_int
        {
            zend_string_release(newentry.filename as *mut zend_string);
            if php_zend_type_core::ptr_is_present(newentry.link.is_null()) {
                _efree(newentry.link as *mut ::core::ffi::c_void);
            }
            if php_zend_type_core::ptr_is_present(newentry.tmp.is_null()) {
                _efree(newentry.tmp as *mut ::core::ffi::c_void);
            }
            _php_stream_free(newentry.fp, PHP_STREAM_FREE_CLOSE);
            zend_throw_exception_ex(
                phar_ce_PharException,
                0 as zend_long,
                b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                error,
            );
            _efree(error as *mut ::core::ffi::c_void);
            return;
        }
    }
    zend_hash_add_mem(
        &raw mut (*(*oldentry).phar).manifest,
        newentry.filename as *mut zend_string,
        &raw mut newentry as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<phar_entry_info>() as size_t,
    );
    (*(*phar_obj).archive).set_is_modified(1 as uint32_t as uint32_t);
    phar_flush((*phar_obj).archive, &raw mut error);
    if php_zend_type_core::ptr_is_present(error.is_null()) {
        zend_throw_exception_ex(
            phar_ce_PharException,
            0 as zend_long,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            error,
        );
        _efree(error as *mut ::core::ffi::c_void);
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Phar_offsetExists(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut file_name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut entry: *mut phar_entry_info = ::core::ptr::null_mut::<phar_entry_info>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"P\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut file_name,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut zobj: *mut zval = &raw mut (*execute_data).This;
    let mut phar_obj: *mut phar_archive_object = ((*zobj).value.obj
        as *mut ::core::ffi::c_char)
        .offset(-((*(*(*zobj).value.obj).handlers).offset as isize))
        as *mut phar_archive_object;
    if php_zend_type_core::ptr_is_absent((*phar_obj).archive.is_null()) {
        zend_throw_exception_ex(
            spl_ce_BadMethodCallException,
            0 as zend_long,
            b"Cannot call method on an uninitialized Phar object\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if zend_hash_exists(
        &raw mut (*(*phar_obj).archive).manifest,
        file_name as *mut zend_string,
    ) {
        entry = zend_hash_find_ptr(
            &raw mut (*(*phar_obj).archive).manifest,
            file_name as *mut zend_string,
        ) as *mut phar_entry_info;
        if php_zend_type_core::ptr_is_present(entry.is_null()) {
            if (*entry).is_deleted() != 0 {
                (*return_value).u1.type_info = IS_FALSE as uint32_t;
                return;
            }
        }
        (*return_value).u1.type_info = (if !phar_is_magic_phar(file_name) {
            IS_TRUE
        } else {
            IS_FALSE
        }) as uint32_t;
        return;
    } else {
        if !instanceof_function((*phar_obj).spl.info_class, phar_ce_entry)
        {
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        }
        (*return_value).u1.type_info = (if zend_hash_exists(
            &raw mut (*(*phar_obj).archive).virtual_dirs,
            file_name as *mut zend_string,
        ) as ::core::ffi::c_int != 0
        {
            IS_TRUE
        } else {
            IS_FALSE
        }) as uint32_t;
        return;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_Phar_offsetGet(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut entry: *mut phar_entry_info = ::core::ptr::null_mut::<phar_entry_info>();
    let mut file_name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"P\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut file_name,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut zobj: *mut zval = &raw mut (*execute_data).This;
    let mut phar_obj: *mut phar_archive_object = ((*zobj).value.obj
        as *mut ::core::ffi::c_char)
        .offset(-((*(*(*zobj).value.obj).handlers).offset as isize))
        as *mut phar_archive_object;
    if php_zend_type_core::ptr_is_absent((*phar_obj).archive.is_null()) {
        zend_throw_exception_ex(
            spl_ce_BadMethodCallException,
            0 as zend_long,
            b"Cannot call method on an uninitialized Phar object\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    entry = phar_get_entry_info_dir(
        (*phar_obj).archive,
        &raw mut (*file_name).val as *mut ::core::ffi::c_char,
        (*file_name).len,
        1 as ::core::ffi::c_char,
        &raw mut error,
        0 as ::core::ffi::c_int,
    );
    if php_zend_type_core::ptr_is_absent(entry.is_null()) {
        zend_throw_exception_ex(
            spl_ce_BadMethodCallException,
            0 as zend_long,
            b"Entry %s does not exist%s%s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*file_name).val as *mut ::core::ffi::c_char,
            if php_zend_type_core::ptr_is_present(error.is_null()) {
                b", \0" as *const u8 as *const ::core::ffi::c_char
            } else {
                b"\0" as *const u8 as *const ::core::ffi::c_char
            },
            if php_zend_type_core::ptr_is_present(error.is_null()) {
                error as *const ::core::ffi::c_char
            } else {
                b"\0" as *const u8 as *const ::core::ffi::c_char
            },
        );
    } else {
        if (*entry).is_temp_dir() != 0 {
            zend_string_efree((*entry).filename as *mut zend_string);
            _efree(entry as *mut ::core::ffi::c_void);
        }
        if zend_string_equals_cstr(
            file_name,
            b".phar/stub.php\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) {
            zend_throw_exception_ex(
                spl_ce_BadMethodCallException,
                0 as zend_long,
                b"Cannot get stub \".phar/stub.php\" directly in phar \"%s\", use getStub\0"
                    as *const u8 as *const ::core::ffi::c_char,
                (*(*phar_obj).archive).fname,
            );
            return;
        }
        if zend_string_equals_cstr(
            file_name,
            b".phar/alias.txt\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) {
            zend_throw_exception_ex(
                spl_ce_BadMethodCallException,
                0 as zend_long,
                b"Cannot get alias \".phar/alias.txt\" directly in phar \"%s\", use getAlias\0"
                    as *const u8 as *const ::core::ffi::c_char,
                (*(*phar_obj).archive).fname,
            );
            return;
        }
        if phar_is_magic_phar(file_name) {
            zend_throw_exception_ex(
                spl_ce_BadMethodCallException,
                0 as zend_long,
                b"Cannot directly get any files or directories in magic \".phar\" directory\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            return;
        }
        let mut sfname: *mut zend_string = zend_strpprintf(
            0 as size_t,
            b"phar://%s/%s\0" as *const u8 as *const ::core::ffi::c_char,
            (*(*phar_obj).archive).fname,
            &raw mut (*file_name).val as *mut ::core::ffi::c_char,
        );
        let mut zfname: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        let mut __z: *mut zval = &raw mut zfname;
        let mut __s: *mut zend_string = sfname;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = IS_STRING_EX as uint32_t;
        let mut is_initialized: zend_result = object_init_with_constructor(
            return_value,
            (*phar_obj).spl.info_class,
            1 as uint32_t,
            &raw mut zfname,
            ::core::ptr::null_mut::<HashTable>(),
        );
        zend_string_release_ex(sfname as *mut zend_string, false_0 != 0);
        if is_initialized as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int {
            return;
        }
    };
}
unsafe fn phar_add_file(
    mut pphar: *mut *mut phar_archive_data,
    mut file_name: *mut zend_string,
    mut content: *const zend_string,
    mut zresource: *mut zval,
) {
    let mut current_block: u64;
    let mut error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut data: *mut phar_entry_data = ::core::ptr::null_mut::<phar_entry_data>();
    let mut contents_file: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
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
    if phar_is_magic_phar(file_name) {
        zend_throw_exception_ex(
            spl_ce_BadMethodCallException,
            0 as zend_long,
            b"Cannot create any files in magic \".phar\" directory\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    let mut filename: *mut ::core::ffi::c_char = &raw mut (*file_name).val
        as *mut ::core::ffi::c_char;
    let mut filename_len: size_t = (*file_name).len;
    data = phar_get_or_create_entry_data(
        (**pphar).fname,
        (**pphar).fname_len as size_t,
        filename,
        filename_len,
        b"w+b\0" as *const u8 as *const ::core::ffi::c_char,
        0 as ::core::ffi::c_char,
        &raw mut error,
        1 as ::core::ffi::c_int,
    );
    if php_zend_type_core::ptr_is_absent(data.is_null()) {
        if php_zend_type_core::ptr_is_present(error.is_null()) {
            zend_throw_exception_ex(
                spl_ce_BadMethodCallException,
                0 as zend_long,
                b"Entry %s does not exist and cannot be created: %s\0" as *const u8
                    as *const ::core::ffi::c_char,
                filename,
                error,
            );
            _efree(error as *mut ::core::ffi::c_void);
        } else {
            zend_throw_exception_ex(
                spl_ce_BadMethodCallException,
                0 as zend_long,
                b"Entry %s does not exist and cannot be created\0" as *const u8
                    as *const ::core::ffi::c_char,
                filename,
            );
        }
    } else {
        if php_zend_type_core::ptr_is_present(error.is_null()) {
            _efree(error as *mut ::core::ffi::c_void);
        }
        if (*(*data).internal_file).is_dir() == 0 {
            let mut contents_len: size_t = 0 as size_t;
            if php_zend_type_core::ptr_is_present(content.is_null()) {
                contents_len = (*content).len;
                let mut written_len: size_t = _php_stream_write(
                    (*data).fp,
                    &raw const (*content).val as *const ::core::ffi::c_char,
                    (*content).len,
                ) as size_t;
                if written_len != contents_len {
                    zend_throw_exception_ex(
                        spl_ce_BadMethodCallException,
                        0 as zend_long,
                        b"Entry %s could not be written to\0" as *const u8
                            as *const ::core::ffi::c_char,
                        filename,
                    );
                    phar_entry_delref(data);
                    current_block = 3123434771885419771;
                } else {
                    current_block = 5634871135123216486;
                }
            } else {
                contents_file = zend_fetch_resource2_ex(
                    zresource,
                    b"stream\0" as *const u8 as *const ::core::ffi::c_char,
                    php_file_le_stream(),
                    php_file_le_pstream(),
                ) as *mut php_stream;
                if php_zend_type_core::ptr_is_absent(contents_file.is_null()) {
                    zend_throw_exception_ex(
                        spl_ce_BadMethodCallException,
                        0 as zend_long,
                        b"Entry %s could not be written to\0" as *const u8
                            as *const ::core::ffi::c_char,
                        filename,
                    );
                    phar_entry_delref(data);
                    current_block = 3123434771885419771;
                } else {
                    _php_stream_copy_to_stream_ex(
                        contents_file,
                        (*data).fp,
                        -(1 as ::core::ffi::c_int) as size_t,
                        &raw mut contents_len,
                    );
                    current_block = 5634871135123216486;
                }
            }
            match current_block {
                3123434771885419771 => {}
                _ => {
                    (*(*data).internal_file).uncompressed_filesize = contents_len
                        as uint32_t;
                    (*(*data).internal_file).compressed_filesize = (*(*data)
                        .internal_file)
                        .uncompressed_filesize;
                    current_block = 17478428563724192186;
                }
            }
        } else {
            current_block = 17478428563724192186;
        }
        match current_block {
            3123434771885419771 => {}
            _ => {
                if php_zend_type_core::ptr_is_present(contents_file.is_null())
                    && _php_stream_stat(contents_file, &raw mut ssb)
                        != -(1 as ::core::ffi::c_int)
                {
                    (*(*data).internal_file).flags = (ssb.sb.st_mode
                        & PHAR_ENT_PERM_MASK as __mode_t) as uint32_t;
                } else {
                    let mut mask: mode_t = 0;
                    mask = umask(0 as __mode_t) as mode_t;
                    umask(mask as __mode_t);
                    (*(*data).internal_file).flags = ((*(*data).internal_file).flags
                        as ::core::ffi::c_uint & !mask as ::core::ffi::c_uint)
                        as uint32_t;
                }
                if *pphar.offset(0 as ::core::ffi::c_int as isize) != (*data).phar {
                    *pphar = (*data).phar;
                }
                phar_entry_delref(data);
                phar_flush(*pphar, &raw mut error);
                if php_zend_type_core::ptr_is_present(error.is_null()) {
                    zend_throw_exception_ex(
                        phar_ce_PharException,
                        0 as zend_long,
                        b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                        error,
                    );
                    _efree(error as *mut ::core::ffi::c_void);
                }
            }
        }
    };
}
unsafe fn phar_mkdir(
    mut pphar: *mut *mut phar_archive_data,
    mut dir_name: *mut zend_string,
) {
    let mut error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut data: *mut phar_entry_data = ::core::ptr::null_mut::<phar_entry_data>();
    data = phar_get_or_create_entry_data(
        (**pphar).fname,
        (**pphar).fname_len as size_t,
        &raw mut (*dir_name).val as *mut ::core::ffi::c_char,
        (*dir_name).len,
        b"w+b\0" as *const u8 as *const ::core::ffi::c_char,
        2 as ::core::ffi::c_char,
        &raw mut error,
        1 as ::core::ffi::c_int,
    );
    if php_zend_type_core::ptr_is_absent(data.is_null()) {
        if php_zend_type_core::ptr_is_present(error.is_null()) {
            zend_throw_exception_ex(
                spl_ce_BadMethodCallException,
                0 as zend_long,
                b"Directory %s does not exist and cannot be created: %s\0" as *const u8
                    as *const ::core::ffi::c_char,
                &raw mut (*dir_name).val as *mut ::core::ffi::c_char,
                error,
            );
            _efree(error as *mut ::core::ffi::c_void);
        } else {
            zend_throw_exception_ex(
                spl_ce_BadMethodCallException,
                0 as zend_long,
                b"Directory %s does not exist and cannot be created\0" as *const u8
                    as *const ::core::ffi::c_char,
                &raw mut (*dir_name).val as *mut ::core::ffi::c_char,
            );
        }
        return;
    } else {
        if php_zend_type_core::ptr_is_present(error.is_null()) {
            _efree(error as *mut ::core::ffi::c_void);
        }
        if (*data).phar != *pphar {
            *pphar = (*data).phar;
        }
        phar_entry_delref(data);
        phar_flush(*pphar, &raw mut error);
        if php_zend_type_core::ptr_is_present(error.is_null()) {
            zend_throw_exception_ex(
                phar_ce_PharException,
                0 as zend_long,
                b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                error,
            );
            _efree(error as *mut ::core::ffi::c_void);
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_Phar_offsetSet(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut zresource: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut file_name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut file_content: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if zend_parse_parameters_ex(
        ZEND_PARSE_PARAMS_QUIET,
        (*execute_data).This.u2.num_args,
        b"Pr\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut file_name,
        &raw mut zresource,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
        && zend_parse_parameters(
            (*execute_data).This.u2.num_args,
            b"PS\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut file_name,
            &raw mut file_content,
        ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut zobj: *mut zval = &raw mut (*execute_data).This;
    let mut phar_obj: *mut phar_archive_object = ((*zobj).value.obj
        as *mut ::core::ffi::c_char)
        .offset(-((*(*(*zobj).value.obj).handlers).offset as isize))
        as *mut phar_archive_object;
    if php_zend_type_core::ptr_is_absent((*phar_obj).archive.is_null()) {
        zend_throw_exception_ex(
            spl_ce_BadMethodCallException,
            0 as zend_long,
            b"Cannot call method on an uninitialized Phar object\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if phar_globals.readonly as ::core::ffi::c_int != 0
        && (*(*phar_obj).archive).is_data() == 0
    {
        zend_throw_exception_ex(
            spl_ce_BadMethodCallException,
            0 as zend_long,
            b"Write operations disabled by the php.ini setting phar.readonly\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if zend_string_equals_cstr(
        file_name,
        b".phar/stub.php\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) {
        zend_throw_exception_ex(
            spl_ce_BadMethodCallException,
            0 as zend_long,
            b"Cannot set stub \".phar/stub.php\" directly in phar \"%s\", use setStub\0"
                as *const u8 as *const ::core::ffi::c_char,
            (*(*phar_obj).archive).fname,
        );
        return;
    }
    if zend_string_equals_cstr(
        file_name,
        b".phar/alias.txt\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) {
        zend_throw_exception_ex(
            spl_ce_BadMethodCallException,
            0 as zend_long,
            b"Cannot set alias \".phar/alias.txt\" directly in phar \"%s\", use setAlias\0"
                as *const u8 as *const ::core::ffi::c_char,
            (*(*phar_obj).archive).fname,
        );
        return;
    }
    if phar_is_magic_phar(file_name) {
        zend_throw_exception_ex(
            spl_ce_BadMethodCallException,
            0 as zend_long,
            b"Cannot set any files or directories in magic \".phar\" directory\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    phar_add_file(&raw mut (*phar_obj).archive, file_name, file_content, zresource);
}
#[no_mangle]
pub unsafe extern "C" fn zim_Phar_offsetUnset(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut file_name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut entry: *mut phar_entry_info = ::core::ptr::null_mut::<phar_entry_info>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"P\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut file_name,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut zobj: *mut zval = &raw mut (*execute_data).This;
    let mut phar_obj: *mut phar_archive_object = ((*zobj).value.obj
        as *mut ::core::ffi::c_char)
        .offset(-((*(*(*zobj).value.obj).handlers).offset as isize))
        as *mut phar_archive_object;
    if php_zend_type_core::ptr_is_absent((*phar_obj).archive.is_null()) {
        zend_throw_exception_ex(
            spl_ce_BadMethodCallException,
            0 as zend_long,
            b"Cannot call method on an uninitialized Phar object\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if phar_globals.readonly as ::core::ffi::c_int != 0
        && (*(*phar_obj).archive).is_data() == 0
    {
        zend_throw_exception_ex(
            spl_ce_BadMethodCallException,
            0 as zend_long,
            b"Write operations disabled by the php.ini setting phar.readonly\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if zend_hash_exists(
        &raw mut (*(*phar_obj).archive).manifest,
        file_name as *mut zend_string,
    ) {
        entry = zend_hash_find_ptr(
            &raw mut (*(*phar_obj).archive).manifest,
            file_name as *mut zend_string,
        ) as *mut phar_entry_info;
        if php_zend_type_core::ptr_is_present(entry.is_null()) {
            if (*entry).is_deleted() != 0 {
                return;
            }
            if (*(*phar_obj).archive).is_persistent() != 0 {
                if FAILURE as ::core::ffi::c_int
                    == phar_copy_on_write(&raw mut (*phar_obj).archive)
                        as ::core::ffi::c_int
                {
                    zend_throw_exception_ex(
                        phar_ce_PharException,
                        0 as zend_long,
                        b"phar \"%s\" is persistent, unable to copy on write\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        (*(*phar_obj).archive).fname,
                    );
                    return;
                }
                entry = zend_hash_find_ptr(
                    &raw mut (*(*phar_obj).archive).manifest,
                    file_name as *mut zend_string,
                ) as *mut phar_entry_info;
            }
            (*entry).set_is_modified(0 as uint32_t as uint32_t);
            (*entry).set_is_deleted(1 as uint32_t as uint32_t);
            phar_flush((*phar_obj).archive, &raw mut error);
            if php_zend_type_core::ptr_is_present(error.is_null()) {
                zend_throw_exception_ex(
                    phar_ce_PharException,
                    0 as zend_long,
                    b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                    error,
                );
                _efree(error as *mut ::core::ffi::c_void);
            }
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn zim_Phar_addEmptyDir(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut dir_name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"P\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut dir_name,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut zobj: *mut zval = &raw mut (*execute_data).This;
    let mut phar_obj: *mut phar_archive_object = ((*zobj).value.obj
        as *mut ::core::ffi::c_char)
        .offset(-((*(*(*zobj).value.obj).handlers).offset as isize))
        as *mut phar_archive_object;
    if php_zend_type_core::ptr_is_absent((*phar_obj).archive.is_null()) {
        zend_throw_exception_ex(
            spl_ce_BadMethodCallException,
            0 as zend_long,
            b"Cannot call method on an uninitialized Phar object\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if phar_is_magic_phar(dir_name) {
        zend_throw_exception_ex(
            spl_ce_BadMethodCallException,
            0 as zend_long,
            b"Cannot create a directory in magic \".phar\" directory\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    phar_mkdir(&raw mut (*phar_obj).archive, dir_name);
}
#[no_mangle]
pub unsafe extern "C" fn zim_Phar_addFile(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut file_name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut local_name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut resource: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    let mut zresource: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"P|S!\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut file_name,
        &raw mut local_name,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut zobj: *mut zval = &raw mut (*execute_data).This;
    let mut phar_obj: *mut phar_archive_object = ((*zobj).value.obj
        as *mut ::core::ffi::c_char)
        .offset(-((*(*(*zobj).value.obj).handlers).offset as isize))
        as *mut phar_archive_object;
    if php_zend_type_core::ptr_is_absent((*phar_obj).archive.is_null()) {
        zend_throw_exception_ex(
            spl_ce_BadMethodCallException,
            0 as zend_long,
            b"Cannot call method on an uninitialized Phar object\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if strstr(
            &raw mut (*file_name).val as *mut ::core::ffi::c_char,
            b"://\0" as *const u8 as *const ::core::ffi::c_char,
        )
        .is_null()
        && php_check_open_basedir(&raw mut (*file_name).val as *mut ::core::ffi::c_char)
            != 0
    {
        zend_throw_exception_ex(
            spl_ce_RuntimeException,
            0 as zend_long,
            b"phar error: unable to open file \"%s\" to add to phar archive, open_basedir restrictions prevent this\0"
                as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*file_name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    resource = _php_stream_open_wrapper_ex(
        &raw mut (*file_name).val as *mut ::core::ffi::c_char,
        b"rb\0" as *const u8 as *const ::core::ffi::c_char,
        0 as ::core::ffi::c_int,
        ::core::ptr::null_mut::<*mut zend_string>(),
        ::core::ptr::null_mut::<php_stream_context>(),
    );
    if php_zend_type_core::ptr_is_absent(resource.is_null()) {
        zend_throw_exception_ex(
            spl_ce_RuntimeException,
            0 as zend_long,
            b"phar error: unable to open file \"%s\" to add to phar archive\0"
                as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*file_name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::ptr_is_present(local_name.is_null()) {
        file_name = local_name;
    }
    let mut __z: *mut zval = &raw mut zresource;
    (*__z).value.res = (*resource).res;
    (*__z).u1.type_info = IS_RESOURCE_EX as uint32_t;
    (*resource).set___exposed(1 as uint16_t as uint16_t);
    phar_add_file(
        &raw mut (*phar_obj).archive,
        file_name,
        ::core::ptr::null::<zend_string>(),
        &raw mut zresource,
    );
    zval_ptr_dtor(&raw mut zresource);
}
#[no_mangle]
pub unsafe extern "C" fn zim_Phar_addFromString(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut local_name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut file_content: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"PS\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut local_name,
        &raw mut file_content,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut zobj: *mut zval = &raw mut (*execute_data).This;
    let mut phar_obj: *mut phar_archive_object = ((*zobj).value.obj
        as *mut ::core::ffi::c_char)
        .offset(-((*(*(*zobj).value.obj).handlers).offset as isize))
        as *mut phar_archive_object;
    if php_zend_type_core::ptr_is_absent((*phar_obj).archive.is_null()) {
        zend_throw_exception_ex(
            spl_ce_BadMethodCallException,
            0 as zend_long,
            b"Cannot call method on an uninitialized Phar object\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    phar_add_file(
        &raw mut (*phar_obj).archive,
        local_name,
        file_content,
        ::core::ptr::null_mut::<zval>(),
    );
}
#[no_mangle]
pub unsafe extern "C" fn zim_Phar_getStub(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut len: size_t = 0;
    let mut buf: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut fp: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    let mut filter: *mut php_stream_filter = ::core::ptr::null_mut::<
        php_stream_filter,
    >();
    let mut stub: *mut phar_entry_info = ::core::ptr::null_mut::<phar_entry_info>();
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
    let mut zobj: *mut zval = &raw mut (*execute_data).This;
    let mut phar_obj: *mut phar_archive_object = ((*zobj).value.obj
        as *mut ::core::ffi::c_char)
        .offset(-((*(*(*zobj).value.obj).handlers).offset as isize))
        as *mut phar_archive_object;
    if php_zend_type_core::ptr_is_absent((*phar_obj).archive.is_null()) {
        zend_throw_exception_ex(
            spl_ce_BadMethodCallException,
            0 as zend_long,
            b"Cannot call method on an uninitialized Phar object\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if (*(*phar_obj).archive).is_tar() as ::core::ffi::c_int != 0
        || (*(*phar_obj).archive).is_zip() as ::core::ffi::c_int != 0
    {
        stub = zend_hash_str_find_ptr(
            &raw mut (*(*phar_obj).archive).manifest,
            b".phar/stub.php\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as *mut phar_entry_info;
        if php_zend_type_core::ptr_is_present(stub.is_null()) {
            if !(*(*phar_obj).archive).fp.is_null()
                && (*(*phar_obj).archive).is_brandnew() == 0
                && php_zend_type_core::flags_are_clear((*stub).flags, PHAR_ENT_COMPRESSION_MASK as uint32_t)
            {
                fp = (*(*phar_obj).archive).fp;
            } else {
                fp = _php_stream_open_wrapper_ex(
                    (*(*phar_obj).archive).fname,
                    b"rb\0" as *const u8 as *const ::core::ffi::c_char,
                    0 as ::core::ffi::c_int,
                    ::core::ptr::null_mut::<*mut zend_string>(),
                    ::core::ptr::null_mut::<php_stream_context>(),
                );
                if php_zend_type_core::ptr_is_absent(fp.is_null()) {
                    zend_throw_exception_ex(
                        spl_ce_UnexpectedValueException,
                        0 as zend_long,
                        b"phar error: unable to open phar \"%s\"\0" as *const u8
                            as *const ::core::ffi::c_char,
                        (*(*phar_obj).archive).fname,
                    );
                    return;
                }
                if php_zend_type_core::flags_any_set((*stub).flags, PHAR_ENT_COMPRESSION_MASK as uint32_t) {
                    let mut filter_name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                        ::core::ffi::c_char,
                    >();
                    filter_name = phar_decompress_filter(stub, 0 as ::core::ffi::c_int);
                    if php_zend_type_core::ptr_is_present(filter_name.is_null()) {
                        filter = php_stream_filter_create(
                            filter_name,
                            ::core::ptr::null_mut::<zval>(),
                            (*fp).is_persistent() as uint8_t,
                        );
                    } else {
                        filter = ::core::ptr::null_mut::<php_stream_filter>();
                    }
                    if php_zend_type_core::ptr_is_absent(filter.is_null()) {
                        zend_throw_exception_ex(
                            spl_ce_UnexpectedValueException,
                            0 as zend_long,
                            b"phar error: unable to read stub of phar \"%s\" (cannot create %s filter)\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            (*(*phar_obj).archive).fname,
                            phar_decompress_filter(stub, 1 as ::core::ffi::c_int),
                        );
                        return;
                    }
                    _php_stream_filter_append(&raw mut (*fp).readfilters, filter);
                }
            }
            if php_zend_type_core::ptr_is_absent(fp.is_null()) {
                zend_throw_exception_ex(
                    spl_ce_RuntimeException,
                    0 as zend_long,
                    b"Unable to read stub\0" as *const u8 as *const ::core::ffi::c_char,
                );
                return;
            }
            _php_stream_seek(
                fp,
                (*stub).offset_abs as zend_off_t,
                0 as ::core::ffi::c_int,
            );
            len = (*stub).uncompressed_filesize as size_t;
        } else {
            let mut __z: *mut zval = return_value;
            let mut __s: *mut zend_string = zend_empty_string as *mut zend_string;
            (*__z).value.str_0 = __s as *mut zend_string;
            (*__z).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
            return;
        }
    } else {
        len = (*(*phar_obj).archive).halt_offset;
        if !(*(*phar_obj).archive).fp.is_null()
            && (*(*phar_obj).archive).is_brandnew() == 0
        {
            fp = (*(*phar_obj).archive).fp;
        } else {
            fp = _php_stream_open_wrapper_ex(
                (*(*phar_obj).archive).fname,
                b"rb\0" as *const u8 as *const ::core::ffi::c_char,
                0 as ::core::ffi::c_int,
                ::core::ptr::null_mut::<*mut zend_string>(),
                ::core::ptr::null_mut::<php_stream_context>(),
            );
        }
        if php_zend_type_core::ptr_is_absent(fp.is_null()) {
            zend_throw_exception_ex(
                spl_ce_RuntimeException,
                0 as zend_long,
                b"Unable to read stub\0" as *const u8 as *const ::core::ffi::c_char,
            );
            return;
        }
        _php_stream_seek(fp, 0 as zend_off_t, SEEK_SET);
    }
    buf = zend_string_alloc(len, false) as *mut zend_string;
    if len
        != _php_stream_read(fp, &raw mut (*buf).val as *mut ::core::ffi::c_char, len)
            as size_t
    {
        if fp != (*(*phar_obj).archive).fp {
            _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
        }
        zend_throw_exception_ex(
            spl_ce_RuntimeException,
            0 as zend_long,
            b"Unable to read stub\0" as *const u8 as *const ::core::ffi::c_char,
        );
        zend_string_release_ex(buf as *mut zend_string, false);
        return;
    }
    if php_zend_type_core::ptr_is_present(filter.is_null()) {
        _php_stream_filter_flush(filter, true);
        php_stream_filter_remove(filter, true);
    }
    if fp != (*(*phar_obj).archive).fp {
        _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
    }
    *(&raw mut (*buf).val as *mut ::core::ffi::c_char).offset(len as isize) = '\0' as i32
        as ::core::ffi::c_char;
    (*buf).len = len;
    let mut __z_0: *mut zval = return_value;
    let mut __s_0: *mut zend_string = buf;
    (*__z_0).value.str_0 = __s_0 as *mut zend_string;
    (*__z_0).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s_0).gc.u.type_info), IS_STR_INTERNED as uint32_t)
    {
        IS_INTERNED_STRING_EX
    } else {
        IS_STRING_EX
    }) as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Phar_hasMetadata(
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
    let mut zobj: *mut zval = &raw mut (*execute_data).This;
    let mut phar_obj: *mut phar_archive_object = ((*zobj).value.obj
        as *mut ::core::ffi::c_char)
        .offset(-((*(*(*zobj).value.obj).handlers).offset as isize))
        as *mut phar_archive_object;
    if php_zend_type_core::ptr_is_absent((*phar_obj).archive.is_null()) {
        zend_throw_exception_ex(
            spl_ce_BadMethodCallException,
            0 as zend_long,
            b"Cannot call method on an uninitialized Phar object\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = (if phar_metadata_tracker_has_data(
        &raw mut (*(*phar_obj).archive).metadata_tracker,
        (*(*phar_obj).archive).is_persistent() != 0,
    ) as ::core::ffi::c_int != 0
    {
        IS_TRUE
    } else {
        IS_FALSE
    }) as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Phar_getMetadata(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut unserialize_options: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut tracker: *mut phar_metadata_tracker = ::core::ptr::null_mut::<
        phar_metadata_tracker,
    >();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 0 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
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
    let mut current_block_42: u64;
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
        _optional = true;
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) {
                current_block_42 = 2122094917359643297;
            } else {
                current_block_42 = 11584701595673473500;
            }
        } else {
            current_block_42 = 11584701595673473500;
        }
        match current_block_42 {
            2122094917359643297 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_array_ht(
                    _arg,
                    &raw mut unserialize_options,
                    false,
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
    let mut zobj: *mut zval = &raw mut (*execute_data).This;
    let mut phar_obj: *mut phar_archive_object = ((*zobj).value.obj
        as *mut ::core::ffi::c_char)
        .offset(-((*(*(*zobj).value.obj).handlers).offset as isize))
        as *mut phar_archive_object;
    if php_zend_type_core::ptr_is_absent((*phar_obj).archive.is_null()) {
        zend_throw_exception_ex(
            spl_ce_BadMethodCallException,
            0 as zend_long,
            b"Cannot call method on an uninitialized Phar object\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    tracker = &raw mut (*(*phar_obj).archive).metadata_tracker;
    if phar_metadata_tracker_has_data(
        tracker,
        (*(*phar_obj).archive).is_persistent() != 0,
    ) {
        phar_metadata_tracker_unserialize_or_copy(
            tracker,
            return_value,
            (*(*phar_obj).archive).is_persistent() != 0,
            unserialize_options,
            b"Phar::getMetadata\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
}
unsafe fn serialize_metadata_or_throw(
    mut tracker: *mut phar_metadata_tracker,
    mut persistent: ::core::ffi::c_int,
    mut metadata: *mut zval,
) -> zend_result {
    let mut metadata_hash: php_serialize_data_t = ::core::ptr::null_mut::<
        php_serialize_data,
    >();
    let mut main_metadata_str: smart_str = smart_str {
        s: ::core::ptr::null_mut::<zend_string>(),
        a: 0,
    };
    metadata_hash = php_var_serialize_init();
    php_var_serialize(&raw mut main_metadata_str, metadata, &raw mut metadata_hash);
    php_var_serialize_destroy(metadata_hash);
    if php_zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
        return FAILURE;
    }
    phar_metadata_tracker_free(tracker, php_zend_type_core::value_is_nonzero(persistent));
    if php_zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
        zend_string_release(main_metadata_str.s as *mut zend_string);
        return FAILURE;
    }
    if php_zend_type_core::ptr_is_present((*tracker).str_0.is_null()) {
        zend_throw_exception_ex(
            phar_ce_PharException,
            0 as zend_long,
            b"Metadata unexpectedly changed during setMetadata()\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        zend_string_release(main_metadata_str.s as *mut zend_string);
        return FAILURE;
    }
    let mut _z1: *mut zval = &raw mut (*tracker).val;
    let mut _z2: *const zval = metadata;
    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
    let mut _t: uint32_t = (*_z2).u1.type_info;
    (*_z1).value.counted = _gc;
    (*_z1).u1.type_info = _t;
    if php_zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
        zend_gc_addref(&raw mut (*_gc).gc);
    }
    (*tracker).str_0 = main_metadata_str.s;
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Phar_setMetadata(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut metadata: *mut zval = ::core::ptr::null_mut::<zval>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"z\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut metadata,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut zobj: *mut zval = &raw mut (*execute_data).This;
    let mut phar_obj: *mut phar_archive_object = ((*zobj).value.obj
        as *mut ::core::ffi::c_char)
        .offset(-((*(*(*zobj).value.obj).handlers).offset as isize))
        as *mut phar_archive_object;
    if php_zend_type_core::ptr_is_absent((*phar_obj).archive.is_null()) {
        zend_throw_exception_ex(
            spl_ce_BadMethodCallException,
            0 as zend_long,
            b"Cannot call method on an uninitialized Phar object\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if phar_globals.readonly as ::core::ffi::c_int != 0
        && (*(*phar_obj).archive).is_data() == 0
    {
        zend_throw_exception_ex(
            spl_ce_BadMethodCallException,
            0 as zend_long,
            b"Write operations disabled by the php.ini setting phar.readonly\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if (*(*phar_obj).archive).is_persistent() as ::core::ffi::c_int != 0
        && FAILURE as ::core::ffi::c_int
            == phar_copy_on_write(&raw mut (*phar_obj).archive) as ::core::ffi::c_int
    {
        zend_throw_exception_ex(
            phar_ce_PharException,
            0 as zend_long,
            b"phar \"%s\" is persistent, unable to copy on write\0" as *const u8
                as *const ::core::ffi::c_char,
            (*(*phar_obj).archive).fname,
        );
        return;
    }
    if serialize_metadata_or_throw(
        &raw mut (*(*phar_obj).archive).metadata_tracker,
        (*(*phar_obj).archive).is_persistent() as ::core::ffi::c_int,
        metadata,
    ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int
    {
        return;
    }
    (*(*phar_obj).archive).set_is_modified(1 as uint32_t as uint32_t);
    phar_flush((*phar_obj).archive, &raw mut error);
    if php_zend_type_core::ptr_is_present(error.is_null()) {
        zend_throw_exception_ex(
            phar_ce_PharException,
            0 as zend_long,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            error,
        );
        _efree(error as *mut ::core::ffi::c_void);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zim_Phar_delMetadata(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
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
    let mut zobj: *mut zval = &raw mut (*execute_data).This;
    let mut phar_obj: *mut phar_archive_object = ((*zobj).value.obj
        as *mut ::core::ffi::c_char)
        .offset(-((*(*(*zobj).value.obj).handlers).offset as isize))
        as *mut phar_archive_object;
    if php_zend_type_core::ptr_is_absent((*phar_obj).archive.is_null()) {
        zend_throw_exception_ex(
            spl_ce_BadMethodCallException,
            0 as zend_long,
            b"Cannot call method on an uninitialized Phar object\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if phar_globals.readonly as ::core::ffi::c_int != 0
        && (*(*phar_obj).archive).is_data() == 0
    {
        zend_throw_exception_ex(
            spl_ce_BadMethodCallException,
            0 as zend_long,
            b"Write operations disabled by the php.ini setting phar.readonly\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if !phar_metadata_tracker_has_data(
        &raw mut (*(*phar_obj).archive).metadata_tracker,
        (*(*phar_obj).archive).is_persistent() != 0,
    ) {
        (*return_value).u1.type_info = IS_TRUE as uint32_t;
        return;
    }
    phar_metadata_tracker_free(
        &raw mut (*(*phar_obj).archive).metadata_tracker,
        (*(*phar_obj).archive).is_persistent() != 0,
    );
    (*(*phar_obj).archive).set_is_modified(1 as uint32_t as uint32_t);
    phar_flush((*phar_obj).archive, &raw mut error);
    if php_zend_type_core::ptr_is_present(error.is_null()) {
        zend_throw_exception_ex(
            phar_ce_PharException,
            0 as zend_long,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            error,
        );
        _efree(error as *mut ::core::ffi::c_void);
        return;
    } else {
        (*return_value).u1.type_info = IS_TRUE as uint32_t;
        return;
    };
}
unsafe fn phar_extract_file(
    mut overwrite: bool,
    mut entry: *mut phar_entry_info,
    mut dest: *mut ::core::ffi::c_char,
    mut dest_len: size_t,
    mut error: *mut *mut ::core::ffi::c_char,
) -> zend_result {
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
    let mut len: size_t = 0;
    let mut fp: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    let mut fullpath: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut slash: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut mode: mode_t = 0;
    let mut new_state: cwd_state = _cwd_state {
        cwd: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        cwd_length: 0,
    };
    let mut filename: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut filename_len: size_t = 0;
    if (*entry).is_mounted() != 0 {
        return SUCCESS;
    }
    if phar_is_magic_phar((*entry).filename) {
        return SUCCESS;
    }
    new_state.cwd = (if false {
        if 2 as ::core::ffi::c_int <= 8 as ::core::ffi::c_int {
            _emalloc_8()
        } else if 2 as ::core::ffi::c_int <= 16 as ::core::ffi::c_int {
            _emalloc_16()
        } else if 2 as ::core::ffi::c_int <= 24 as ::core::ffi::c_int {
            _emalloc_24()
        } else if 2 as ::core::ffi::c_int <= 32 as ::core::ffi::c_int {
            _emalloc_32()
        } else if 2 as ::core::ffi::c_int <= 40 as ::core::ffi::c_int {
            _emalloc_40()
        } else if 2 as ::core::ffi::c_int <= 48 as ::core::ffi::c_int {
            _emalloc_48()
        } else if 2 as ::core::ffi::c_int <= 56 as ::core::ffi::c_int {
            _emalloc_56()
        } else if 2 as ::core::ffi::c_int <= 64 as ::core::ffi::c_int {
            _emalloc_64()
        } else if 2 as ::core::ffi::c_int <= 80 as ::core::ffi::c_int {
            _emalloc_80()
        } else if 2 as ::core::ffi::c_int <= 96 as ::core::ffi::c_int {
            _emalloc_96()
        } else if 2 as ::core::ffi::c_int <= 112 as ::core::ffi::c_int {
            _emalloc_112()
        } else if 2 as ::core::ffi::c_int <= 128 as ::core::ffi::c_int {
            _emalloc_128()
        } else if 2 as ::core::ffi::c_int <= 160 as ::core::ffi::c_int {
            _emalloc_160()
        } else if 2 as ::core::ffi::c_int <= 192 as ::core::ffi::c_int {
            _emalloc_192()
        } else if 2 as ::core::ffi::c_int <= 224 as ::core::ffi::c_int {
            _emalloc_224()
        } else if 2 as ::core::ffi::c_int <= 256 as ::core::ffi::c_int {
            _emalloc_256()
        } else if 2 as ::core::ffi::c_int <= 320 as ::core::ffi::c_int {
            _emalloc_320()
        } else if 2 as ::core::ffi::c_int <= 384 as ::core::ffi::c_int {
            _emalloc_384()
        } else if 2 as ::core::ffi::c_int <= 448 as ::core::ffi::c_int {
            _emalloc_448()
        } else if 2 as ::core::ffi::c_int <= 512 as ::core::ffi::c_int {
            _emalloc_512()
        } else if 2 as ::core::ffi::c_int <= 640 as ::core::ffi::c_int {
            _emalloc_640()
        } else if 2 as ::core::ffi::c_int <= 768 as ::core::ffi::c_int {
            _emalloc_768()
        } else if 2 as ::core::ffi::c_int <= 896 as ::core::ffi::c_int {
            _emalloc_896()
        } else if 2 as ::core::ffi::c_int <= 1024 as ::core::ffi::c_int {
            _emalloc_1024()
        } else if 2 as ::core::ffi::c_int <= 1280 as ::core::ffi::c_int {
            _emalloc_1280()
        } else if 2 as ::core::ffi::c_int <= 1536 as ::core::ffi::c_int {
            _emalloc_1536()
        } else if 2 as ::core::ffi::c_int <= 1792 as ::core::ffi::c_int {
            _emalloc_1792()
        } else if 2 as ::core::ffi::c_int <= 2048 as ::core::ffi::c_int {
            _emalloc_2048()
        } else if 2 as ::core::ffi::c_int <= 2560 as ::core::ffi::c_int {
            _emalloc_2560()
        } else if 2 as ::core::ffi::c_int <= 3072 as ::core::ffi::c_int {
            _emalloc_3072()
        } else if 2 as size_t <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large(2 as size_t)
        } else {
            _emalloc_huge(2 as size_t)
        }
    } else {
        _emalloc(2 as size_t)
    }) as *mut ::core::ffi::c_char;
    *new_state.cwd.offset(0 as ::core::ffi::c_int as isize) = DEFAULT_SLASH
        as ::core::ffi::c_char;
    *new_state.cwd.offset(1 as ::core::ffi::c_int as isize) = '\0' as i32
        as ::core::ffi::c_char;
    new_state.cwd_length = 1 as size_t;
    if virtual_file_ex(
        &raw mut new_state,
        &raw mut (*(*entry).filename).val as *mut ::core::ffi::c_char,
        None,
        CWD_EXPAND,
    ) != 0 as ::core::ffi::c_int || new_state.cwd_length <= 1 as size_t
    {
        if EINVAL == *__errno_location() && (*(*entry).filename).len > 50 as size_t {
            zend_spprintf(
                error,
                4096 as size_t,
                b"Cannot extract \"%.50s...\" to \"%s...\", extracted filename is too long for filesystem\0"
                    as *const u8 as *const ::core::ffi::c_char,
                &raw mut (*(*entry).filename).val as *mut ::core::ffi::c_char,
                dest,
            );
        } else {
            zend_spprintf(
                error,
                4096 as size_t,
                b"Cannot extract \"%s\", internal error\0" as *const u8
                    as *const ::core::ffi::c_char,
                &raw mut (*(*entry).filename).val as *mut ::core::ffi::c_char,
            );
        }
        _efree(new_state.cwd as *mut ::core::ffi::c_void);
        return FAILURE;
    }
    filename = new_state.cwd.offset(1 as ::core::ffi::c_int as isize);
    filename_len = new_state.cwd_length.wrapping_sub(1 as size_t);
    len = zend_spprintf(
        &raw mut fullpath,
        0 as size_t,
        b"%s/%s\0" as *const u8 as *const ::core::ffi::c_char,
        dest,
        filename,
    );
    if len >= MAXPATHLEN as size_t {
        *fullpath.offset(50 as ::core::ffi::c_int as isize) = '\0' as i32
            as ::core::ffi::c_char;
        if (*(*entry).filename).len > 50 as size_t {
            zend_spprintf(
                error,
                4096 as size_t,
                b"Cannot extract \"%.50s...\" to \"%s...\", extracted filename is too long for filesystem\0"
                    as *const u8 as *const ::core::ffi::c_char,
                &raw mut (*(*entry).filename).val as *mut ::core::ffi::c_char,
                fullpath,
            );
        } else {
            zend_spprintf(
                error,
                4096 as size_t,
                b"Cannot extract \"%s\" to \"%s...\", extracted filename is too long for filesystem\0"
                    as *const u8 as *const ::core::ffi::c_char,
                &raw mut (*(*entry).filename).val as *mut ::core::ffi::c_char,
                fullpath,
            );
        }
        _efree(fullpath as *mut ::core::ffi::c_void);
        _efree(new_state.cwd as *mut ::core::ffi::c_void);
        return FAILURE;
    }
    if php_zend_type_core::value_is_zero(len) {
        zend_spprintf(
            error,
            4096 as size_t,
            b"Cannot extract \"%s\", internal error\0" as *const u8
                as *const ::core::ffi::c_char,
            &raw mut (*(*entry).filename).val as *mut ::core::ffi::c_char,
        );
        _efree(fullpath as *mut ::core::ffi::c_void);
        _efree(new_state.cwd as *mut ::core::ffi::c_void);
        return FAILURE;
    }
    if php_check_open_basedir(fullpath) != 0 {
        zend_spprintf(
            error,
            4096 as size_t,
            b"Cannot extract \"%s\" to \"%s\", openbasedir/safe mode restrictions in effect\0"
                as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*entry).filename).val as *mut ::core::ffi::c_char,
            fullpath,
        );
        _efree(fullpath as *mut ::core::ffi::c_void);
        _efree(new_state.cwd as *mut ::core::ffi::c_void);
        return FAILURE;
    }
    if !overwrite
        && SUCCESS as ::core::ffi::c_int
            == _php_stream_stat_path(
                fullpath,
                0 as ::core::ffi::c_int,
                &raw mut ssb,
                ::core::ptr::null_mut::<php_stream_context>(),
            )
    {
        zend_spprintf(
            error,
            4096 as size_t,
            b"Cannot extract \"%s\" to \"%s\", path already exists\0" as *const u8
                as *const ::core::ffi::c_char,
            &raw mut (*(*entry).filename).val as *mut ::core::ffi::c_char,
            fullpath,
        );
        _efree(fullpath as *mut ::core::ffi::c_void);
        _efree(new_state.cwd as *mut ::core::ffi::c_void);
        return FAILURE;
    }
    slash = zend_memrchr(
        filename as *const ::core::ffi::c_void,
        '/' as i32,
        filename_len,
    ) as *const ::core::ffi::c_char;
    if php_zend_type_core::ptr_is_present(slash.is_null()) {
        *fullpath
            .offset(
                dest_len
                    .wrapping_add(
                        slash.offset_from(filename) as ::core::ffi::c_long as size_t,
                    )
                    .wrapping_add(1 as size_t) as isize,
            ) = '\0' as i32 as ::core::ffi::c_char;
    } else {
        *fullpath.offset(dest_len as isize) = '\0' as i32 as ::core::ffi::c_char;
    }
    if FAILURE as ::core::ffi::c_int
        == _php_stream_stat_path(
            fullpath,
            0 as ::core::ffi::c_int,
            &raw mut ssb,
            ::core::ptr::null_mut::<php_stream_context>(),
        )
    {
        if (*entry).is_dir() != 0 {
            if _php_stream_mkdir(
                fullpath,
                ((*entry).flags & 0x1ff as uint32_t) as ::core::ffi::c_int,
                1 as ::core::ffi::c_int,
                ::core::ptr::null_mut::<php_stream_context>(),
            ) == 0
            {
                zend_spprintf(
                    error,
                    4096 as size_t,
                    b"Cannot extract \"%s\", could not create directory \"%s\"\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    &raw mut (*(*entry).filename).val as *mut ::core::ffi::c_char,
                    fullpath,
                );
                _efree(fullpath as *mut ::core::ffi::c_void);
                _efree(new_state.cwd as *mut ::core::ffi::c_void);
                return FAILURE;
            }
        } else if _php_stream_mkdir(
            fullpath,
            0o777 as ::core::ffi::c_int,
            1 as ::core::ffi::c_int,
            ::core::ptr::null_mut::<php_stream_context>(),
        ) == 0
        {
            zend_spprintf(
                error,
                4096 as size_t,
                b"Cannot extract \"%s\", could not create directory \"%s\"\0"
                    as *const u8 as *const ::core::ffi::c_char,
                &raw mut (*(*entry).filename).val as *mut ::core::ffi::c_char,
                fullpath,
            );
            _efree(fullpath as *mut ::core::ffi::c_void);
            _efree(new_state.cwd as *mut ::core::ffi::c_void);
            return FAILURE;
        }
    }
    if php_zend_type_core::ptr_is_present(slash.is_null()) {
        *fullpath
            .offset(
                dest_len
                    .wrapping_add(
                        slash.offset_from(filename) as ::core::ffi::c_long as size_t,
                    )
                    .wrapping_add(1 as size_t) as isize,
            ) = '/' as i32 as ::core::ffi::c_char;
    } else {
        *fullpath.offset(dest_len as isize) = '/' as i32 as ::core::ffi::c_char;
    }
    filename = ::core::ptr::null_mut::<::core::ffi::c_char>();
    _efree(new_state.cwd as *mut ::core::ffi::c_void);
    if (*entry).is_dir() != 0 {
        _efree(fullpath as *mut ::core::ffi::c_void);
        return SUCCESS;
    }
    fp = _php_stream_open_wrapper_ex(
        fullpath,
        b"w+b\0" as *const u8 as *const ::core::ffi::c_char,
        0x8 as ::core::ffi::c_int,
        ::core::ptr::null_mut::<*mut zend_string>(),
        ::core::ptr::null_mut::<php_stream_context>(),
    );
    if php_zend_type_core::ptr_is_absent(fp.is_null()) {
        zend_spprintf(
            error,
            4096 as size_t,
            b"Cannot extract \"%s\", could not open for writing \"%s\"\0" as *const u8
                as *const ::core::ffi::c_char,
            &raw mut (*(*entry).filename).val as *mut ::core::ffi::c_char,
            fullpath,
        );
        _efree(fullpath as *mut ::core::ffi::c_void);
        return FAILURE;
    }
    if phar_get_fp_type(entry) as ::core::ffi::c_uint
        == PHAR_FP as ::core::ffi::c_int as ::core::ffi::c_uint
        && php_zend_type_core::flags_any_set((*entry).flags, PHAR_ENT_COMPRESSION_MASK as uint32_t)
        || phar_get_efp(entry, 0 as ::core::ffi::c_int).is_null()
    {
        if FAILURE as ::core::ffi::c_int
            == phar_open_entry_fp(entry, error, 1 as ::core::ffi::c_int)
                as ::core::ffi::c_int
        {
            if php_zend_type_core::ptr_is_present(error.is_null()) {
                zend_spprintf(
                    error,
                    4096 as size_t,
                    b"Cannot extract \"%s\" to \"%s\", unable to open internal file pointer: %s\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    &raw mut (*(*entry).filename).val as *mut ::core::ffi::c_char,
                    fullpath,
                    *error,
                );
            } else {
                zend_spprintf(
                    error,
                    4096 as size_t,
                    b"Cannot extract \"%s\" to \"%s\", unable to open internal file pointer\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    &raw mut (*(*entry).filename).val as *mut ::core::ffi::c_char,
                    fullpath,
                );
            }
            _efree(fullpath as *mut ::core::ffi::c_void);
            _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
            return FAILURE;
        }
    }
    if -(1 as ::core::ffi::c_int)
        == phar_seek_efp(
            entry,
            0 as zend_off_t,
            SEEK_SET,
            0 as zend_off_t,
            0 as ::core::ffi::c_int,
        )
    {
        zend_spprintf(
            error,
            4096 as size_t,
            b"Cannot extract \"%s\" to \"%s\", unable to seek internal file pointer\0"
                as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*entry).filename).val as *mut ::core::ffi::c_char,
            fullpath,
        );
        _efree(fullpath as *mut ::core::ffi::c_void);
        _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
        return FAILURE;
    }
    if SUCCESS as ::core::ffi::c_int
        != _php_stream_copy_to_stream_ex(
            phar_get_efp(entry, 0 as ::core::ffi::c_int),
            fp,
            (*entry).uncompressed_filesize as size_t,
            ::core::ptr::null_mut::<size_t>(),
        ) as ::core::ffi::c_int
    {
        zend_spprintf(
            error,
            4096 as size_t,
            b"Cannot extract \"%s\" to \"%s\", copying contents failed\0" as *const u8
                as *const ::core::ffi::c_char,
            &raw mut (*(*entry).filename).val as *mut ::core::ffi::c_char,
            fullpath,
        );
        _efree(fullpath as *mut ::core::ffi::c_void);
        _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
        return FAILURE;
    }
    _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
    mode = (*entry).flags as mode_t & PHAR_ENT_PERM_MASK as mode_t;
    if FAILURE as ::core::ffi::c_int == chmod(fullpath, mode as __mode_t) {
        zend_spprintf(
            error,
            4096 as size_t,
            b"Cannot extract \"%s\" to \"%s\", setting file permissions failed\0"
                as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*entry).filename).val as *mut ::core::ffi::c_char,
            fullpath,
        );
        _efree(fullpath as *mut ::core::ffi::c_void);
        return FAILURE;
    }
    _efree(fullpath as *mut ::core::ffi::c_void);
    return SUCCESS;
}
unsafe fn extract_helper(
    mut archive: *mut phar_archive_data,
    mut search: *mut zend_string,
    mut pathto: *mut ::core::ffi::c_char,
    mut pathto_len: size_t,
    mut overwrite: bool,
    mut error: *mut *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut extracted: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut entry: *mut phar_entry_info = ::core::ptr::null_mut::<phar_entry_info>();
    if php_zend_type_core::ptr_is_absent(search.is_null()) {
        let mut __ht: *const HashTable = &raw mut (*archive).manifest;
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
            if !((zval_get_type(_z) as ::core::ffi::c_int == 0 as ::core::ffi::c_int))
            {
                entry = (*_z).value.ptr as *mut phar_entry_info;
                if FAILURE as ::core::ffi::c_int
                    == phar_extract_file(overwrite, entry, pathto, pathto_len, error)
                        as ::core::ffi::c_int
                {
                    return -(1 as ::core::ffi::c_int);
                }
                extracted += 1;
            }
            _p = _p.offset(1);
        }
    } else if php_zend_type_core::value_is_positive((*search).len)
        && '/' as i32
            == *(&raw mut (*search).val as *mut ::core::ffi::c_char)
                .offset((*search).len.wrapping_sub(1 as size_t) as isize)
                as ::core::ffi::c_int
    {
        let mut __ht_0: *const HashTable = &raw mut (*archive).manifest;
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
            if false
                && zval_get_type(_z_0) as ::core::ffi::c_int == IS_INDIRECT
            {
                _z_0 = (*_z_0).value.zv as *mut zval;
            }
            if !((zval_get_type(_z_0) as ::core::ffi::c_int == 0 as ::core::ffi::c_int))
            {
                entry = (*_z_0).value.ptr as *mut phar_entry_info;
                if zend_string_starts_with((*entry).filename, search) {
                    if FAILURE as ::core::ffi::c_int
                        == phar_extract_file(overwrite, entry, pathto, pathto_len, error)
                            as ::core::ffi::c_int
                    {
                        return -(1 as ::core::ffi::c_int);
                    }
                    extracted += 1;
                }
            }
            _p_0 = _p_0.offset(1);
        }
    } else {
        entry = zend_hash_find_ptr(
            &raw mut (*archive).manifest,
            search as *mut zend_string,
        ) as *mut phar_entry_info;
        if php_zend_type_core::ptr_is_absent(entry.is_null()) {
            return 0 as ::core::ffi::c_int;
        }
        if FAILURE as ::core::ffi::c_int
            == phar_extract_file(overwrite, entry, pathto, pathto_len, error)
                as ::core::ffi::c_int
        {
            return -(1 as ::core::ffi::c_int);
        }
        return 1 as ::core::ffi::c_int;
    }
    return extracted;
}
#[no_mangle]
pub unsafe extern "C" fn zim_Phar_extractTo(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut fp: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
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
    let mut filename: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut pathto_len: size_t = 0;
    let mut ret: ::core::ffi::c_int = 0;
    let mut zval_file: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut files_ht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut overwrite: bool = false;
    let mut error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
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
    let mut _dummy: bool = false;
    let mut _optional: bool = false;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_101: u64;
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
                current_block_101 = 5846959088466685742;
            } else {
                current_block_101 = 5634871135123216486;
            }
        } else {
            current_block_101 = 5634871135123216486;
        }
        match current_block_101 {
            5846959088466685742 => {}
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
                            current_block_101 = 5846959088466685742;
                        } else {
                            current_block_101 = 2516253395664191498;
                        }
                    } else {
                        current_block_101 = 2516253395664191498;
                    }
                    match current_block_101 {
                        5846959088466685742 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_array_ht_or_str(
                                _arg,
                                &raw mut files_ht,
                                &raw mut filename,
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
                            } else {
                                _i = _i.wrapping_add(1);
                                if _optional {
                                    if (_i > _num_args) as ::core::ffi::c_int
                                        as ::core::ffi::c_long != 0
                                    {
                                        current_block_101 = 5846959088466685742;
                                    } else {
                                        current_block_101 = 576355610076403033;
                                    }
                                } else {
                                    current_block_101 = 576355610076403033;
                                }
                                match current_block_101 {
                                    5846959088466685742 => {}
                                    _ => {
                                        _real_arg = _real_arg.offset(1);
                                        _arg = _real_arg;
                                        if !zend_parse_arg_bool(
                                            _arg,
                                            &raw mut overwrite,
                                            &raw mut _dummy,
                                            false,
                                            _i,
                                        )
                                        {
                                            _expected_type = (if false {
                                                Z_EXPECTED_BOOL_OR_NULL as ::core::ffi::c_int
                                            } else {
                                                Z_EXPECTED_BOOL as ::core::ffi::c_int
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
    let mut zobj: *mut zval = &raw mut (*execute_data).This;
    let mut phar_obj: *mut phar_archive_object = ((*zobj).value.obj
        as *mut ::core::ffi::c_char)
        .offset(-((*(*(*zobj).value.obj).handlers).offset as isize))
        as *mut phar_archive_object;
    if php_zend_type_core::ptr_is_absent((*phar_obj).archive.is_null()) {
        zend_throw_exception_ex(
            spl_ce_BadMethodCallException,
            0 as zend_long,
            b"Cannot call method on an uninitialized Phar object\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    fp = _php_stream_open_wrapper_ex(
        (*(*phar_obj).archive).fname,
        b"rb\0" as *const u8 as *const ::core::ffi::c_char,
        0x2 as ::core::ffi::c_int | 0x10 as ::core::ffi::c_int,
        ::core::ptr::null_mut::<*mut zend_string>(),
        ::core::ptr::null_mut::<php_stream_context>(),
    );
    if php_zend_type_core::ptr_is_absent(fp.is_null()) {
        zend_throw_exception_ex(
            spl_ce_InvalidArgumentException,
            0 as zend_long,
            b"Invalid argument, %s cannot be found\0" as *const u8
                as *const ::core::ffi::c_char,
            (*(*phar_obj).archive).fname,
        );
        return;
    }
    _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
    if pathto_len < 1 as size_t {
        zend_throw_exception_ex(
            spl_ce_InvalidArgumentException,
            0 as zend_long,
            b"Invalid argument, extraction path must be non-zero length\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if pathto_len >= MAXPATHLEN as size_t {
        let mut tmp: *mut ::core::ffi::c_char = _estrndup(pathto, 50 as size_t);
        zend_throw_exception_ex(
            spl_ce_InvalidArgumentException,
            0 as zend_long,
            b"Cannot extract to \"%s...\", destination directory is too long for filesystem\0"
                as *const u8 as *const ::core::ffi::c_char,
            tmp,
        );
        _efree(tmp as *mut ::core::ffi::c_void);
        return;
    }
    if _php_stream_stat_path(
        pathto,
        0 as ::core::ffi::c_int,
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
            zend_throw_exception_ex(
                spl_ce_RuntimeException,
                0 as zend_long,
                b"Unable to create path \"%s\" for extraction\0" as *const u8
                    as *const ::core::ffi::c_char,
                pathto,
            );
            return;
        }
    } else if php_zend_type_core::flags_are_clear(ssb.sb.st_mode, S_IFDIR as __mode_t) {
        zend_throw_exception_ex(
            spl_ce_RuntimeException,
            0 as zend_long,
            b"Unable to use path \"%s\" for extraction, it is a file, must be a directory\0"
                as *const u8 as *const ::core::ffi::c_char,
            pathto,
        );
        return;
    }
    if php_zend_type_core::ptr_is_present(files_ht.is_null()) {
        if zend_hash_num_elements(files_ht) == 0 as uint32_t {
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        }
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
            if !((zval_get_type(_z) as ::core::ffi::c_int == 0 as ::core::ffi::c_int))
            {
                zval_file = _z;
                if (zval_get_type(zval_file) as ::core::ffi::c_int
                    == 10 as ::core::ffi::c_int) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
                {
                    zval_file = &raw mut (*(*zval_file).value.ref_0).val as *mut zval;
                }
                if IS_STRING != zval_get_type(zval_file) as ::core::ffi::c_int {
                    zend_throw_exception_ex(
                        spl_ce_InvalidArgumentException,
                        0 as zend_long,
                        b"Invalid argument, array of filenames to extract contains non-string value\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    return;
                }
                match extract_helper(
                    (*phar_obj).archive,
                    (*zval_file).value.str_0 as *mut zend_string,
                    pathto,
                    pathto_len,
                    overwrite,
                    &raw mut error,
                ) {
                    -1 => {
                        zend_throw_exception_ex(
                            phar_ce_PharException,
                            0 as zend_long,
                            b"Extraction from phar \"%s\" failed: %s\0" as *const u8
                                as *const ::core::ffi::c_char,
                            (*(*phar_obj).archive).fname,
                            error,
                        );
                        _efree(error as *mut ::core::ffi::c_void);
                        return;
                    }
                    0 => {
                        zend_throw_exception_ex(
                            phar_ce_PharException,
                            0 as zend_long,
                            b"phar error: attempted to extract non-existent file or directory \"%s\" from phar \"%s\"\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            &raw mut (*(*zval_file).value.str_0).val
                                as *mut ::core::ffi::c_char,
                            (*(*phar_obj).archive).fname,
                        );
                        return;
                    }
                    _ => {}
                }
            }
            _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize) as *mut zval;
            _count = _count.wrapping_sub(1);
        }
        (*return_value).u1.type_info = IS_TRUE as uint32_t;
        return;
    }
    ret = extract_helper(
        (*phar_obj).archive,
        filename,
        pathto,
        pathto_len,
        overwrite,
        &raw mut error,
    );
    if -(1 as ::core::ffi::c_int) == ret {
        zend_throw_exception_ex(
            phar_ce_PharException,
            0 as zend_long,
            b"Extraction from phar \"%s\" failed: %s\0" as *const u8
                as *const ::core::ffi::c_char,
            (*(*phar_obj).archive).fname,
            error,
        );
        _efree(error as *mut ::core::ffi::c_void);
    } else if 0 as ::core::ffi::c_int == ret && php_zend_type_core::ptr_is_present(filename.is_null()) {
        zend_throw_exception_ex(
            phar_ce_PharException,
            0 as zend_long,
            b"phar error: attempted to extract non-existent file or directory \"%s\" from phar \"%s\"\0"
                as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*filename).val as *mut ::core::ffi::c_char,
            (*(*phar_obj).archive).fname,
        );
    } else {
        (*return_value).u1.type_info = IS_TRUE as uint32_t;
        return;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_PharFileInfo___construct(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut fname: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut arch: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut entry: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut fname_len: size_t = 0;
    let mut arch_len: size_t = 0;
    let mut entry_len: size_t = 0;
    let mut entry_obj: *mut phar_entry_object = ::core::ptr::null_mut::<
        phar_entry_object,
    >();
    let mut entry_info: *mut phar_entry_info = ::core::ptr::null_mut::<
        phar_entry_info,
    >();
    let mut phar_data: *mut phar_archive_data = ::core::ptr::null_mut::<
        phar_archive_data,
    >();
    let mut zobj: *mut zval = &raw mut (*execute_data).This;
    let mut arg1: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"p\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut fname,
        &raw mut fname_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    entry_obj = ((*zobj).value.obj as *mut ::core::ffi::c_char)
        .offset(-((*(*(*zobj).value.obj).handlers).offset as isize))
        as *mut phar_entry_object;
    if php_zend_type_core::ptr_is_present((*entry_obj).entry.is_null()) {
        zend_throw_exception_ex(
            spl_ce_BadMethodCallException,
            0 as zend_long,
            b"Cannot call constructor twice\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if fname_len < 7 as size_t
        || memcmp(
            fname as *const ::core::ffi::c_void,
            b"phar://\0" as *const u8 as *const ::core::ffi::c_char
                as *const ::core::ffi::c_void,
            7 as size_t,
        ) != 0
        || phar_split_fname(
            fname,
            fname_len,
            &raw mut arch,
            &raw mut arch_len,
            &raw mut entry,
            &raw mut entry_len,
            2 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        zend_throw_exception_ex(
            spl_ce_RuntimeException,
            0 as zend_long,
            b"'%s' is not a valid phar archive URL (must have at least phar://filename.phar)\0"
                as *const u8 as *const ::core::ffi::c_char,
            fname,
        );
        return;
    }
    if phar_open_from_filename(
        arch,
        arch_len,
        ::core::ptr::null_mut::<::core::ffi::c_char>(),
        0 as size_t,
        REPORT_ERRORS as uint32_t,
        &raw mut phar_data,
        &raw mut error,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        _efree(arch as *mut ::core::ffi::c_void);
        _efree(entry as *mut ::core::ffi::c_void);
        if php_zend_type_core::ptr_is_present(error.is_null()) {
            zend_throw_exception_ex(
                spl_ce_RuntimeException,
                0 as zend_long,
                b"Cannot open phar file '%s': %s\0" as *const u8
                    as *const ::core::ffi::c_char,
                fname,
                error,
            );
            _efree(error as *mut ::core::ffi::c_void);
        } else {
            zend_throw_exception_ex(
                spl_ce_RuntimeException,
                0 as zend_long,
                b"Cannot open phar file '%s'\0" as *const u8
                    as *const ::core::ffi::c_char,
                fname,
            );
        }
        return;
    }
    entry_info = phar_get_entry_info_dir(
        phar_data,
        entry,
        entry_len,
        1 as ::core::ffi::c_char,
        &raw mut error,
        1 as ::core::ffi::c_int,
    );
    if php_zend_type_core::ptr_is_absent(entry_info.is_null()) {
        zend_throw_exception_ex(
            spl_ce_RuntimeException,
            0 as zend_long,
            b"Cannot access phar file entry '%s' in archive '%s'%s%s\0" as *const u8
                as *const ::core::ffi::c_char,
            entry,
            arch,
            if php_zend_type_core::ptr_is_present(error.is_null()) {
                b", \0" as *const u8 as *const ::core::ffi::c_char
            } else {
                b"\0" as *const u8 as *const ::core::ffi::c_char
            },
            if php_zend_type_core::ptr_is_present(error.is_null()) {
                error as *const ::core::ffi::c_char
            } else {
                b"\0" as *const u8 as *const ::core::ffi::c_char
            },
        );
        _efree(arch as *mut ::core::ffi::c_void);
        _efree(entry as *mut ::core::ffi::c_void);
        return;
    }
    _efree(arch as *mut ::core::ffi::c_void);
    _efree(entry as *mut ::core::ffi::c_void);
    (*entry_obj).entry = entry_info;
    if (*entry_info).is_persistent() == 0 && (*entry_info).is_temp_dir() == 0 {
        (*entry_info).fileinfo_lock_count = (*entry_info)
            .fileinfo_lock_count
            .wrapping_add(1);
        (*phar_data).refcount += 1;
    }
    let mut __z: *mut zval = &raw mut arg1;
    let mut __s: *mut zend_string = zend_string_init(
        fname,
        fname_len,
        false,
    ) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    zend_call_known_instance_method_with_1_params(
        (*spl_ce_SplFileInfo).constructor as *mut zend_function,
        (*zobj).value.obj as *mut zend_object,
        ::core::ptr::null_mut::<zval>(),
        &raw mut arg1,
    );
    zval_ptr_dtor(&raw mut arg1);
}
#[no_mangle]
pub unsafe extern "C" fn zim_PharFileInfo___destruct(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut zobj: *mut zval = &raw mut (*execute_data).This;
    let mut entry_obj: *mut phar_entry_object = ((*zobj).value.obj
        as *mut ::core::ffi::c_char)
        .offset(-((*(*(*zobj).value.obj).handlers).offset as isize))
        as *mut phar_entry_object;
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
    let mut entry: *mut phar_entry_info = (*entry_obj).entry;
    if php_zend_type_core::ptr_is_absent(entry.is_null()) {
        return;
    }
    if (*entry).is_temp_dir() != 0 {
        if php_zend_type_core::ptr_is_present((*entry).filename.is_null()) {
            zend_string_release_ex((*entry).filename as *mut zend_string, false_0 != 0);
            (*entry).filename = ::core::ptr::null_mut::<zend_string>();
        }
        _efree(entry as *mut ::core::ffi::c_void);
        (*entry_obj).entry = ::core::ptr::null_mut::<phar_entry_info>();
    } else if (*entry).is_persistent() == 0 {
        (*entry).fileinfo_lock_count = (*entry).fileinfo_lock_count.wrapping_sub(1);
        (*entry_obj).entry = ::core::ptr::null_mut::<phar_entry_info>();
        phar_archive_delref((*entry).phar);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zim_PharFileInfo_getCompressedSize(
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
    let mut zobj: *mut zval = &raw mut (*execute_data).This;
    let mut entry_obj: *mut phar_entry_object = ((*zobj).value.obj
        as *mut ::core::ffi::c_char)
        .offset(-((*(*(*zobj).value.obj).handlers).offset as isize))
        as *mut phar_entry_object;
    if php_zend_type_core::ptr_is_absent((*entry_obj).entry.is_null()) {
        zend_throw_exception_ex(
            spl_ce_BadMethodCallException,
            0 as zend_long,
            b"Cannot call method on an uninitialized PharFileInfo object\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = (*(*entry_obj).entry).compressed_filesize as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_PharFileInfo_isCompressed(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut method: zend_long = 0;
    let mut method_is_null: bool = true;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"|l!\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut method,
        &raw mut method_is_null,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut zobj: *mut zval = &raw mut (*execute_data).This;
    let mut entry_obj: *mut phar_entry_object = ((*zobj).value.obj
        as *mut ::core::ffi::c_char)
        .offset(-((*(*(*zobj).value.obj).handlers).offset as isize))
        as *mut phar_entry_object;
    if php_zend_type_core::ptr_is_absent((*entry_obj).entry.is_null()) {
        zend_throw_exception_ex(
            spl_ce_BadMethodCallException,
            0 as zend_long,
            b"Cannot call method on an uninitialized PharFileInfo object\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if method_is_null {
        (*return_value).u1.type_info = (if (*(*entry_obj).entry).flags
            & 0xf000 as uint32_t != 0
        {
            IS_TRUE
        } else {
            IS_FALSE
        }) as uint32_t;
        return;
    }
    match method {
        9021976 => {
            (*return_value).u1.type_info = (if (*(*entry_obj).entry).flags
                & 0xf000 as uint32_t != 0
            {
                IS_TRUE
            } else {
                IS_FALSE
            }) as uint32_t;
            return;
        }
        4096 => {
            (*return_value).u1.type_info = (if (*(*entry_obj).entry).flags
                & 0x1000 as uint32_t != 0
            {
                IS_TRUE
            } else {
                IS_FALSE
            }) as uint32_t;
            return;
        }
        8192 => {
            (*return_value).u1.type_info = (if (*(*entry_obj).entry).flags
                & 0x2000 as uint32_t != 0
            {
                IS_TRUE
            } else {
                IS_FALSE
            }) as uint32_t;
            return;
        }
        _ => {
            zend_throw_exception_ex(
                spl_ce_BadMethodCallException,
                0 as zend_long,
                b"Unknown compression type specified\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return;
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_PharFileInfo_getCRC32(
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
    let mut zobj: *mut zval = &raw mut (*execute_data).This;
    let mut entry_obj: *mut phar_entry_object = ((*zobj).value.obj
        as *mut ::core::ffi::c_char)
        .offset(-((*(*(*zobj).value.obj).handlers).offset as isize))
        as *mut phar_entry_object;
    if php_zend_type_core::ptr_is_absent((*entry_obj).entry.is_null()) {
        zend_throw_exception_ex(
            spl_ce_BadMethodCallException,
            0 as zend_long,
            b"Cannot call method on an uninitialized PharFileInfo object\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if (*(*entry_obj).entry).is_dir() != 0 {
        zend_throw_exception_ex(
            spl_ce_BadMethodCallException,
            0 as zend_long,
            b"Phar entry is a directory, does not have a CRC\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if (*(*entry_obj).entry).is_crc_checked() != 0 {
        let mut __z: *mut zval = return_value;
        (*__z).value.lval = (*(*entry_obj).entry).crc32 as zend_long;
        (*__z).u1.type_info = IS_LONG as uint32_t;
        return;
    } else {
        zend_throw_exception_ex(
            spl_ce_BadMethodCallException,
            0 as zend_long,
            b"Phar entry was not CRC checked\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_PharFileInfo_isCRCChecked(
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
    let mut zobj: *mut zval = &raw mut (*execute_data).This;
    let mut entry_obj: *mut phar_entry_object = ((*zobj).value.obj
        as *mut ::core::ffi::c_char)
        .offset(-((*(*(*zobj).value.obj).handlers).offset as isize))
        as *mut phar_entry_object;
    if php_zend_type_core::ptr_is_absent((*entry_obj).entry.is_null()) {
        zend_throw_exception_ex(
            spl_ce_BadMethodCallException,
            0 as zend_long,
            b"Cannot call method on an uninitialized PharFileInfo object\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = (if (*(*entry_obj).entry).is_crc_checked()
        as ::core::ffi::c_int != 0
    {
        IS_TRUE
    } else {
        IS_FALSE
    }) as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_PharFileInfo_getPharFlags(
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
    let mut zobj: *mut zval = &raw mut (*execute_data).This;
    let mut entry_obj: *mut phar_entry_object = ((*zobj).value.obj
        as *mut ::core::ffi::c_char)
        .offset(-((*(*(*zobj).value.obj).handlers).offset as isize))
        as *mut phar_entry_object;
    if php_zend_type_core::ptr_is_absent((*entry_obj).entry.is_null()) {
        zend_throw_exception_ex(
            spl_ce_BadMethodCallException,
            0 as zend_long,
            b"Cannot call method on an uninitialized PharFileInfo object\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    let mut __z: *mut zval = return_value;
    (*__z).value.lval = ((*(*entry_obj).entry).flags
        & !(0x1ff as ::core::ffi::c_int | 0xf000 as ::core::ffi::c_int) as uint32_t)
        as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_PharFileInfo_chmod(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut perms: zend_long = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut perms,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut zobj: *mut zval = &raw mut (*execute_data).This;
    let mut entry_obj: *mut phar_entry_object = ((*zobj).value.obj
        as *mut ::core::ffi::c_char)
        .offset(-((*(*(*zobj).value.obj).handlers).offset as isize))
        as *mut phar_entry_object;
    if php_zend_type_core::ptr_is_absent((*entry_obj).entry.is_null()) {
        zend_throw_exception_ex(
            spl_ce_BadMethodCallException,
            0 as zend_long,
            b"Cannot call method on an uninitialized PharFileInfo object\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if (*(*entry_obj).entry).is_temp_dir() != 0 {
        zend_throw_exception_ex(
            spl_ce_BadMethodCallException,
            0 as zend_long,
            b"Phar entry \"%s\" is a temporary directory (not an actual entry in the archive), cannot chmod\0"
                as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*entry_obj).entry).filename).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    if phar_globals.readonly as ::core::ffi::c_int != 0
        && (*(*(*entry_obj).entry).phar).is_data() == 0
    {
        zend_throw_exception_ex(
            phar_ce_PharException,
            0 as zend_long,
            b"Cannot modify permissions for file \"%s\" in phar \"%s\", write operations are prohibited\0"
                as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*entry_obj).entry).filename).val as *mut ::core::ffi::c_char,
            (*(*(*entry_obj).entry).phar).fname,
        );
        return;
    }
    if (*(*entry_obj).entry).is_persistent() != 0 {
        let mut phar: *mut phar_archive_data = (*(*entry_obj).entry).phar;
        if FAILURE as ::core::ffi::c_int
            == phar_copy_on_write(&raw mut phar) as ::core::ffi::c_int
        {
            zend_throw_exception_ex(
                phar_ce_PharException,
                0 as zend_long,
                b"phar \"%s\" is persistent, unable to copy on write\0" as *const u8
                    as *const ::core::ffi::c_char,
                (*phar).fname,
            );
            return;
        }
        (*entry_obj).entry = zend_hash_find_ptr(
            &raw mut (*phar).manifest,
            (*(*entry_obj).entry).filename as *mut zend_string,
        ) as *mut phar_entry_info;
    }
    (*(*entry_obj).entry).flags &= !PHAR_ENT_PERM_MASK as uint32_t;
    perms &= 0o777 as zend_long;
    (*(*entry_obj).entry).flags = ((*(*entry_obj).entry).flags as zend_long | perms)
        as uint32_t;
    (*(*entry_obj).entry).old_flags = (*(*entry_obj).entry).flags;
    (*(*(*entry_obj).entry).phar).set_is_modified(1 as uint32_t as uint32_t);
    (*(*entry_obj).entry).set_is_modified(1 as uint32_t as uint32_t);
    if php_zend_type_core::ptr_is_present(basic_globals.CurrentLStatFile.is_null()) {
        zend_string_release(basic_globals.CurrentLStatFile as *mut zend_string);
    }
    if php_zend_type_core::ptr_is_present(basic_globals.CurrentStatFile.is_null()) {
        zend_string_release(basic_globals.CurrentStatFile as *mut zend_string);
    }
    basic_globals.CurrentLStatFile = ::core::ptr::null_mut::<zend_string>();
    basic_globals.CurrentStatFile = ::core::ptr::null_mut::<zend_string>();
    phar_flush((*(*entry_obj).entry).phar, &raw mut error);
    if php_zend_type_core::ptr_is_present(error.is_null()) {
        zend_throw_exception_ex(
            phar_ce_PharException,
            0 as zend_long,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            error,
        );
        _efree(error as *mut ::core::ffi::c_void);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zim_PharFileInfo_hasMetadata(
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
    let mut zobj: *mut zval = &raw mut (*execute_data).This;
    let mut entry_obj: *mut phar_entry_object = ((*zobj).value.obj
        as *mut ::core::ffi::c_char)
        .offset(-((*(*(*zobj).value.obj).handlers).offset as isize))
        as *mut phar_entry_object;
    if php_zend_type_core::ptr_is_absent((*entry_obj).entry.is_null()) {
        zend_throw_exception_ex(
            spl_ce_BadMethodCallException,
            0 as zend_long,
            b"Cannot call method on an uninitialized PharFileInfo object\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    (*return_value).u1.type_info = (if phar_metadata_tracker_has_data(
        &raw mut (*(*entry_obj).entry).metadata_tracker,
        (*(*entry_obj).entry).is_persistent() != 0,
    ) as ::core::ffi::c_int != 0
    {
        IS_TRUE
    } else {
        IS_FALSE
    }) as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_PharFileInfo_getMetadata(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut unserialize_options: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut tracker: *mut phar_metadata_tracker = ::core::ptr::null_mut::<
        phar_metadata_tracker,
    >();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 0 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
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
    let mut current_block_42: u64;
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
        _optional = true;
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) {
                current_block_42 = 2122094917359643297;
            } else {
                current_block_42 = 11584701595673473500;
            }
        } else {
            current_block_42 = 11584701595673473500;
        }
        match current_block_42 {
            2122094917359643297 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_array_ht(
                    _arg,
                    &raw mut unserialize_options,
                    false,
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
    let mut zobj: *mut zval = &raw mut (*execute_data).This;
    let mut entry_obj: *mut phar_entry_object = ((*zobj).value.obj
        as *mut ::core::ffi::c_char)
        .offset(-((*(*(*zobj).value.obj).handlers).offset as isize))
        as *mut phar_entry_object;
    if php_zend_type_core::ptr_is_absent((*entry_obj).entry.is_null()) {
        zend_throw_exception_ex(
            spl_ce_BadMethodCallException,
            0 as zend_long,
            b"Cannot call method on an uninitialized PharFileInfo object\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    tracker = &raw mut (*(*entry_obj).entry).metadata_tracker;
    if phar_metadata_tracker_has_data(
        tracker,
        (*(*entry_obj).entry).is_persistent() != 0,
    ) {
        phar_metadata_tracker_unserialize_or_copy(
            tracker,
            return_value,
            (*(*entry_obj).entry).is_persistent() != 0,
            unserialize_options,
            b"PharFileInfo::getMetadata\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn zim_PharFileInfo_setMetadata(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut metadata: *mut zval = ::core::ptr::null_mut::<zval>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"z\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut metadata,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut zobj: *mut zval = &raw mut (*execute_data).This;
    let mut entry_obj: *mut phar_entry_object = ((*zobj).value.obj
        as *mut ::core::ffi::c_char)
        .offset(-((*(*(*zobj).value.obj).handlers).offset as isize))
        as *mut phar_entry_object;
    if php_zend_type_core::ptr_is_absent((*entry_obj).entry.is_null()) {
        zend_throw_exception_ex(
            spl_ce_BadMethodCallException,
            0 as zend_long,
            b"Cannot call method on an uninitialized PharFileInfo object\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if phar_globals.readonly as ::core::ffi::c_int != 0
        && (*(*(*entry_obj).entry).phar).is_data() == 0
    {
        zend_throw_exception_ex(
            spl_ce_BadMethodCallException,
            0 as zend_long,
            b"Write operations disabled by the php.ini setting phar.readonly\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if (*(*entry_obj).entry).is_temp_dir() != 0 {
        zend_throw_exception_ex(
            spl_ce_BadMethodCallException,
            0 as zend_long,
            b"Phar entry is a temporary directory (not an actual entry in the archive), cannot set metadata\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if (*(*entry_obj).entry).is_persistent() != 0 {
        let mut phar: *mut phar_archive_data = (*(*entry_obj).entry).phar;
        if FAILURE as ::core::ffi::c_int
            == phar_copy_on_write(&raw mut phar) as ::core::ffi::c_int
        {
            zend_throw_exception_ex(
                phar_ce_PharException,
                0 as zend_long,
                b"phar \"%s\" is persistent, unable to copy on write\0" as *const u8
                    as *const ::core::ffi::c_char,
                (*phar).fname,
            );
            return;
        }
        (*entry_obj).entry = zend_hash_find_ptr(
            &raw mut (*phar).manifest,
            (*(*entry_obj).entry).filename as *mut zend_string,
        ) as *mut phar_entry_info;
    }
    if serialize_metadata_or_throw(
        &raw mut (*(*entry_obj).entry).metadata_tracker,
        (*(*entry_obj).entry).is_persistent() as ::core::ffi::c_int,
        metadata,
    ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int
    {
        return;
    }
    (*(*entry_obj).entry).set_is_modified(1 as uint32_t as uint32_t);
    (*(*(*entry_obj).entry).phar).set_is_modified(1 as uint32_t as uint32_t);
    phar_flush((*(*entry_obj).entry).phar, &raw mut error);
    if php_zend_type_core::ptr_is_present(error.is_null()) {
        zend_throw_exception_ex(
            phar_ce_PharException,
            0 as zend_long,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            error,
        );
        _efree(error as *mut ::core::ffi::c_void);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zim_PharFileInfo_delMetadata(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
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
    let mut zobj: *mut zval = &raw mut (*execute_data).This;
    let mut entry_obj: *mut phar_entry_object = ((*zobj).value.obj
        as *mut ::core::ffi::c_char)
        .offset(-((*(*(*zobj).value.obj).handlers).offset as isize))
        as *mut phar_entry_object;
    if php_zend_type_core::ptr_is_absent((*entry_obj).entry.is_null()) {
        zend_throw_exception_ex(
            spl_ce_BadMethodCallException,
            0 as zend_long,
            b"Cannot call method on an uninitialized PharFileInfo object\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if phar_globals.readonly as ::core::ffi::c_int != 0
        && (*(*(*entry_obj).entry).phar).is_data() == 0
    {
        zend_throw_exception_ex(
            spl_ce_BadMethodCallException,
            0 as zend_long,
            b"Write operations disabled by the php.ini setting phar.readonly\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if (*(*entry_obj).entry).is_temp_dir() != 0 {
        zend_throw_exception_ex(
            spl_ce_BadMethodCallException,
            0 as zend_long,
            b"Phar entry is a temporary directory (not an actual entry in the archive), cannot delete metadata\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if phar_metadata_tracker_has_data(
        &raw mut (*(*entry_obj).entry).metadata_tracker,
        (*(*entry_obj).entry).is_persistent() != 0,
    ) {
        if (*(*entry_obj).entry).is_persistent() != 0 {
            let mut phar: *mut phar_archive_data = (*(*entry_obj).entry).phar;
            if FAILURE as ::core::ffi::c_int
                == phar_copy_on_write(&raw mut phar) as ::core::ffi::c_int
            {
                zend_throw_exception_ex(
                    phar_ce_PharException,
                    0 as zend_long,
                    b"phar \"%s\" is persistent, unable to copy on write\0" as *const u8
                        as *const ::core::ffi::c_char,
                    (*phar).fname,
                );
                return;
            }
            (*entry_obj).entry = zend_hash_find_ptr(
                &raw mut (*phar).manifest,
                (*(*entry_obj).entry).filename as *mut zend_string,
            ) as *mut phar_entry_info;
        }
        phar_metadata_tracker_free(
            &raw mut (*(*entry_obj).entry).metadata_tracker,
            (*(*entry_obj).entry).is_persistent() != 0,
        );
        (*(*entry_obj).entry).set_is_modified(1 as uint32_t as uint32_t);
        (*(*(*entry_obj).entry).phar).set_is_modified(1 as uint32_t as uint32_t);
        phar_flush((*(*entry_obj).entry).phar, &raw mut error);
        if php_zend_type_core::ptr_is_present(error.is_null()) {
            zend_throw_exception_ex(
                phar_ce_PharException,
                0 as zend_long,
                b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                error,
            );
            _efree(error as *mut ::core::ffi::c_void);
            return;
        } else {
            (*return_value).u1.type_info = IS_TRUE as uint32_t;
            return;
        }
    } else {
        (*return_value).u1.type_info = IS_TRUE as uint32_t;
        return;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_PharFileInfo_getContent(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut fp: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    let mut link: *mut phar_entry_info = ::core::ptr::null_mut::<phar_entry_info>();
    let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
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
    let mut zobj: *mut zval = &raw mut (*execute_data).This;
    let mut entry_obj: *mut phar_entry_object = ((*zobj).value.obj
        as *mut ::core::ffi::c_char)
        .offset(-((*(*(*zobj).value.obj).handlers).offset as isize))
        as *mut phar_entry_object;
    if php_zend_type_core::ptr_is_absent((*entry_obj).entry.is_null()) {
        zend_throw_exception_ex(
            spl_ce_BadMethodCallException,
            0 as zend_long,
            b"Cannot call method on an uninitialized PharFileInfo object\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if (*(*entry_obj).entry).is_dir() != 0 {
        zend_throw_exception_ex(
            spl_ce_BadMethodCallException,
            0 as zend_long,
            b"phar error: Cannot retrieve contents, \"%s\" in phar \"%s\" is a directory\0"
                as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*entry_obj).entry).filename).val as *mut ::core::ffi::c_char,
            (*(*(*entry_obj).entry).phar).fname,
        );
        return;
    }
    link = phar_get_link_source((*entry_obj).entry);
    if php_zend_type_core::ptr_is_absent(link.is_null()) {
        link = (*entry_obj).entry;
    }
    if SUCCESS as ::core::ffi::c_int
        != phar_open_entry_fp(link, &raw mut error, 0 as ::core::ffi::c_int)
            as ::core::ffi::c_int
    {
        zend_throw_exception_ex(
            spl_ce_BadMethodCallException,
            0 as zend_long,
            b"phar error: Cannot retrieve contents, \"%s\" in phar \"%s\": %s\0"
                as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*entry_obj).entry).filename).val as *mut ::core::ffi::c_char,
            (*(*(*entry_obj).entry).phar).fname,
            error,
        );
        _efree(error as *mut ::core::ffi::c_void);
        return;
    }
    fp = phar_get_efp(link, 0 as ::core::ffi::c_int);
    if php_zend_type_core::ptr_is_absent(fp.is_null()) {
        zend_throw_exception_ex(
            spl_ce_BadMethodCallException,
            0 as zend_long,
            b"phar error: Cannot retrieve contents of \"%s\" in phar \"%s\"\0"
                as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*(*entry_obj).entry).filename).val as *mut ::core::ffi::c_char,
            (*(*(*entry_obj).entry).phar).fname,
        );
        return;
    }
    phar_seek_efp(
        link,
        0 as zend_off_t,
        SEEK_SET,
        0 as zend_off_t,
        0 as ::core::ffi::c_int,
    );
    str = _php_stream_copy_to_mem(
        fp,
        (*link).uncompressed_filesize as size_t,
        false,
    );
    if php_zend_type_core::ptr_is_present(str.is_null()) {
        let mut __z: *mut zval = return_value;
        let mut __s: *mut zend_string = str;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t)
        {
            IS_INTERNED_STRING_EX
        } else {
            IS_STRING_EX
        }) as uint32_t;
        return;
    } else {
        let mut __z_0: *mut zval = return_value;
        let mut __s_0: *mut zend_string = zend_empty_string as *mut zend_string;
        (*__z_0).value.str_0 = __s_0 as *mut zend_string;
        (*__z_0).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
        return;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_PharFileInfo_compress(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut method: zend_long = 0;
    let mut error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut method,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut zobj: *mut zval = &raw mut (*execute_data).This;
    let mut entry_obj: *mut phar_entry_object = ((*zobj).value.obj
        as *mut ::core::ffi::c_char)
        .offset(-((*(*(*zobj).value.obj).handlers).offset as isize))
        as *mut phar_entry_object;
    if php_zend_type_core::ptr_is_absent((*entry_obj).entry.is_null()) {
        zend_throw_exception_ex(
            spl_ce_BadMethodCallException,
            0 as zend_long,
            b"Cannot call method on an uninitialized PharFileInfo object\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if (*(*entry_obj).entry).is_tar() != 0 {
        zend_throw_exception_ex(
            spl_ce_BadMethodCallException,
            0 as zend_long,
            b"Cannot compress with Gzip compression, not possible with tar-based phar archives\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if (*(*entry_obj).entry).is_dir() != 0 {
        zend_throw_exception_ex(
            spl_ce_BadMethodCallException,
            0 as zend_long,
            b"Phar entry is a directory, cannot set compression\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if phar_globals.readonly as ::core::ffi::c_int != 0
        && (*(*(*entry_obj).entry).phar).is_data() == 0
    {
        zend_throw_exception_ex(
            spl_ce_BadMethodCallException,
            0 as zend_long,
            b"Phar is readonly, cannot change compression\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if (*(*entry_obj).entry).is_deleted() != 0 {
        zend_throw_exception_ex(
            spl_ce_BadMethodCallException,
            0 as zend_long,
            b"Cannot compress deleted file\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if (*(*entry_obj).entry).is_persistent() != 0 {
        let mut phar: *mut phar_archive_data = (*(*entry_obj).entry).phar;
        if FAILURE as ::core::ffi::c_int
            == phar_copy_on_write(&raw mut phar) as ::core::ffi::c_int
        {
            zend_throw_exception_ex(
                phar_ce_PharException,
                0 as zend_long,
                b"phar \"%s\" is persistent, unable to copy on write\0" as *const u8
                    as *const ::core::ffi::c_char,
                (*phar).fname,
            );
            return;
        }
        (*entry_obj).entry = zend_hash_find_ptr(
            &raw mut (*phar).manifest,
            (*(*entry_obj).entry).filename as *mut zend_string,
        ) as *mut phar_entry_info;
    }
    match method {
        4096 => {
            if (*(*entry_obj).entry).flags & 0x1000 as uint32_t != 0 {
                (*return_value).u1.type_info = IS_TRUE as uint32_t;
                return;
            }
            if (*(*entry_obj).entry).flags & 0x2000 as uint32_t != 0 as uint32_t {
                if !phar_globals.has_bz2 {
                    zend_throw_exception_ex(
                        spl_ce_BadMethodCallException,
                        0 as zend_long,
                        b"Cannot compress with gzip compression, file is already compressed with bzip2 compression and bz2 extension is not enabled, cannot decompress\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    return;
                }
                if SUCCESS as ::core::ffi::c_int
                    != phar_open_entry_fp(
                        (*entry_obj).entry,
                        &raw mut error,
                        1 as ::core::ffi::c_int,
                    ) as ::core::ffi::c_int
                {
                    zend_throw_exception_ex(
                        spl_ce_BadMethodCallException,
                        0 as zend_long,
                        b"phar error: Cannot decompress bzip2-compressed file \"%s\" in phar \"%s\" in order to compress with gzip: %s\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        &raw mut (*(*(*entry_obj).entry).filename).val
                            as *mut ::core::ffi::c_char,
                        (*(*(*entry_obj).entry).phar).fname,
                        error,
                    );
                    _efree(error as *mut ::core::ffi::c_void);
                    return;
                }
            }
            if !phar_globals.has_zlib {
                zend_throw_exception_ex(
                    spl_ce_BadMethodCallException,
                    0 as zend_long,
                    b"Cannot compress with gzip compression, zlib extension is not enabled\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
                return;
            }
            (*(*entry_obj).entry).old_flags = (*(*entry_obj).entry).flags;
            (*(*entry_obj).entry).flags &= !PHAR_ENT_COMPRESSION_MASK as uint32_t;
            (*(*entry_obj).entry).flags |= 0x1000 as uint32_t;
        }
        8192 => {
            if (*(*entry_obj).entry).flags & 0x2000 as uint32_t != 0 {
                (*return_value).u1.type_info = IS_TRUE as uint32_t;
                return;
            }
            if (*(*entry_obj).entry).flags & 0x1000 as uint32_t != 0 as uint32_t {
                if !phar_globals.has_zlib {
                    zend_throw_exception_ex(
                        spl_ce_BadMethodCallException,
                        0 as zend_long,
                        b"Cannot compress with bzip2 compression, file is already compressed with gzip compression and zlib extension is not enabled, cannot decompress\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    return;
                }
                if SUCCESS as ::core::ffi::c_int
                    != phar_open_entry_fp(
                        (*entry_obj).entry,
                        &raw mut error,
                        1 as ::core::ffi::c_int,
                    ) as ::core::ffi::c_int
                {
                    zend_throw_exception_ex(
                        spl_ce_BadMethodCallException,
                        0 as zend_long,
                        b"phar error: Cannot decompress gzip-compressed file \"%s\" in phar \"%s\" in order to compress with bzip2: %s\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        &raw mut (*(*(*entry_obj).entry).filename).val
                            as *mut ::core::ffi::c_char,
                        (*(*(*entry_obj).entry).phar).fname,
                        error,
                    );
                    _efree(error as *mut ::core::ffi::c_void);
                    return;
                }
            }
            if !phar_globals.has_bz2 {
                zend_throw_exception_ex(
                    spl_ce_BadMethodCallException,
                    0 as zend_long,
                    b"Cannot compress with bzip2 compression, bz2 extension is not enabled\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
                return;
            }
            (*(*entry_obj).entry).old_flags = (*(*entry_obj).entry).flags;
            (*(*entry_obj).entry).flags &= !PHAR_ENT_COMPRESSION_MASK as uint32_t;
            (*(*entry_obj).entry).flags |= 0x2000 as uint32_t;
        }
        _ => {
            zend_throw_exception_ex(
                spl_ce_BadMethodCallException,
                0 as zend_long,
                b"Unknown compression type specified\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return;
        }
    }
    (*(*(*entry_obj).entry).phar).set_is_modified(1 as uint32_t as uint32_t);
    (*(*entry_obj).entry).set_is_modified(1 as uint32_t as uint32_t);
    phar_flush((*(*entry_obj).entry).phar, &raw mut error);
    if php_zend_type_core::ptr_is_present(error.is_null()) {
        zend_throw_exception_ex(
            phar_ce_PharException,
            0 as zend_long,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            error,
        );
        _efree(error as *mut ::core::ffi::c_void);
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zim_PharFileInfo_decompress(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut compression_type: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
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
    let mut zobj: *mut zval = &raw mut (*execute_data).This;
    let mut entry_obj: *mut phar_entry_object = ((*zobj).value.obj
        as *mut ::core::ffi::c_char)
        .offset(-((*(*(*zobj).value.obj).handlers).offset as isize))
        as *mut phar_entry_object;
    if php_zend_type_core::ptr_is_absent((*entry_obj).entry.is_null()) {
        zend_throw_exception_ex(
            spl_ce_BadMethodCallException,
            0 as zend_long,
            b"Cannot call method on an uninitialized PharFileInfo object\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if (*(*entry_obj).entry).is_dir() != 0 {
        zend_throw_exception_ex(
            spl_ce_BadMethodCallException,
            0 as zend_long,
            b"Phar entry is a directory, cannot set compression\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::flags_are_clear((*(*entry_obj).entry).flags, PHAR_ENT_COMPRESSION_MASK as uint32_t)
    {
        (*return_value).u1.type_info = IS_TRUE as uint32_t;
        return;
    }
    if phar_globals.readonly as ::core::ffi::c_int != 0
        && (*(*(*entry_obj).entry).phar).is_data() == 0
    {
        zend_throw_exception_ex(
            spl_ce_BadMethodCallException,
            0 as zend_long,
            b"Phar is readonly, cannot decompress\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if (*(*entry_obj).entry).is_deleted() != 0 {
        zend_throw_exception_ex(
            spl_ce_BadMethodCallException,
            0 as zend_long,
            b"Cannot compress deleted file\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if (*(*entry_obj).entry).flags & 0x1000 as uint32_t != 0 as uint32_t
        && !phar_globals.has_zlib
    {
        zend_throw_exception_ex(
            spl_ce_BadMethodCallException,
            0 as zend_long,
            b"Cannot decompress Gzip-compressed file, zlib extension is not enabled\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if (*(*entry_obj).entry).flags & 0x2000 as uint32_t != 0 as uint32_t
        && !phar_globals.has_bz2
    {
        zend_throw_exception_ex(
            spl_ce_BadMethodCallException,
            0 as zend_long,
            b"Cannot decompress Bzip2-compressed file, bz2 extension is not enabled\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if (*(*entry_obj).entry).is_persistent() != 0 {
        let mut phar: *mut phar_archive_data = (*(*entry_obj).entry).phar;
        if FAILURE as ::core::ffi::c_int
            == phar_copy_on_write(&raw mut phar) as ::core::ffi::c_int
        {
            zend_throw_exception_ex(
                phar_ce_PharException,
                0 as zend_long,
                b"phar \"%s\" is persistent, unable to copy on write\0" as *const u8
                    as *const ::core::ffi::c_char,
                (*phar).fname,
            );
            return;
        }
        (*entry_obj).entry = zend_hash_find_ptr(
            &raw mut (*phar).manifest,
            (*(*entry_obj).entry).filename as *mut zend_string,
        ) as *mut phar_entry_info;
    }
    match (*(*entry_obj).entry).flags & PHAR_ENT_COMPRESSION_MASK as uint32_t {
        4096 => {
            compression_type = b"gzip\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        8192 => {
            compression_type = b"bz2\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        _ => {
            zend_throw_exception_ex(
                spl_ce_BadMethodCallException,
                0 as zend_long,
                b"Cannot decompress file compressed with unknown compression type\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            return;
        }
    }
    if SUCCESS as ::core::ffi::c_int
        != phar_open_entry_fp(
            (*entry_obj).entry,
            &raw mut error,
            1 as ::core::ffi::c_int,
        ) as ::core::ffi::c_int
    {
        zend_throw_exception_ex(
            spl_ce_BadMethodCallException,
            0 as zend_long,
            b"Phar error: Cannot decompress %s-compressed file \"%s\" in phar \"%s\": %s\0"
                as *const u8 as *const ::core::ffi::c_char,
            compression_type,
            &raw mut (*(*(*entry_obj).entry).filename).val as *mut ::core::ffi::c_char,
            (*(*(*entry_obj).entry).phar).fname,
            error,
        );
        _efree(error as *mut ::core::ffi::c_void);
        return;
    }
    (*(*entry_obj).entry).old_flags = (*(*entry_obj).entry).flags;
    (*(*entry_obj).entry).flags &= !PHAR_ENT_COMPRESSION_MASK as uint32_t;
    (*(*(*entry_obj).entry).phar).set_is_modified(1 as uint32_t as uint32_t);
    (*(*entry_obj).entry).set_is_modified(1 as uint32_t as uint32_t);
    phar_flush((*(*entry_obj).entry).phar, &raw mut error);
    if php_zend_type_core::ptr_is_present(error.is_null()) {
        zend_throw_exception_ex(
            phar_ce_PharException,
            0 as zend_long,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            error,
        );
        _efree(error as *mut ::core::ffi::c_void);
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn phar_object_init() {
    phar_ce_PharException = register_class_PharException(zend_ce_exception);
    phar_ce_archive = register_class_Phar(
        spl_ce_RecursiveDirectoryIterator,
        zend_ce_countable,
        zend_ce_arrayaccess,
    );
    phar_ce_data = register_class_PharData(
        spl_ce_RecursiveDirectoryIterator,
        zend_ce_countable,
        zend_ce_arrayaccess,
    );
    phar_ce_entry = register_class_PharFileInfo(spl_ce_SplFileInfo);
}
static arginfo_class_Phar___construct: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 4]> = php_zend_helpers::SyncStatic([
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
            default_value: b"FilesystemIterator::SKIP_DOTS | FilesystemIterator::UNIX_PATHS\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        _zend_internal_arg_info {
            name: b"alias\0" as *const u8 as *const ::core::ffi::c_char,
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
    ]);
static arginfo_class_Phar___destruct: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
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
    ]);
static arginfo_class_Phar_addEmptyDir: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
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
            name: b"directory\0" as *const u8 as *const ::core::ffi::c_char,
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
    ]);
static arginfo_class_Phar_addFile: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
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
            name: b"localName\0" as *const u8 as *const ::core::ffi::c_char,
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
    ]);
static arginfo_class_Phar_addFromString: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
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
            name: b"localName\0" as *const u8 as *const ::core::ffi::c_char,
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
            name: b"contents\0" as *const u8 as *const ::core::ffi::c_char,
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
    ]);
static arginfo_class_Phar_buildFromDirectory: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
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
            name: b"directory\0" as *const u8 as *const ::core::ffi::c_char,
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
            default_value: b"\"\"\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ]);
static arginfo_class_Phar_buildFromIterator: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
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
            name: b"iterator\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"Traversable\0" as *const u8 as *const ::core::ffi::c_char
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
            name: b"baseDirectory\0" as *const u8 as *const ::core::ffi::c_char,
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
    ]);
static arginfo_class_Phar_compressFiles: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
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
            name: b"compression\0" as *const u8 as *const ::core::ffi::c_char,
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
    ]);
static arginfo_class_Phar_decompressFiles: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 3 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 3 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 3 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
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
    ]);
static arginfo_class_Phar_compress: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"Phar\0" as *const u8 as *const ::core::ffi::c_char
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
            name: b"compression\0" as *const u8 as *const ::core::ffi::c_char,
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
            name: b"extension\0" as *const u8 as *const ::core::ffi::c_char,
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
    ]);
static arginfo_class_Phar_decompress: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: zend_type {
                ptr: b"Phar\0" as *const u8 as *const ::core::ffi::c_char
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
            name: b"extension\0" as *const u8 as *const ::core::ffi::c_char,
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
    ]);
static arginfo_class_Phar_convertToExecutable: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 4]> = php_zend_helpers::SyncStatic([
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: zend_type {
                ptr: b"Phar\0" as *const u8 as *const ::core::ffi::c_char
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
            name: b"format\0" as *const u8 as *const ::core::ffi::c_char,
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
            name: b"compression\0" as *const u8 as *const ::core::ffi::c_char,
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
            name: b"extension\0" as *const u8 as *const ::core::ffi::c_char,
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
    ]);
static arginfo_class_Phar_convertToData: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 4]> = php_zend_helpers::SyncStatic([
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: zend_type {
                ptr: b"PharData\0" as *const u8 as *const ::core::ffi::c_char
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
            name: b"format\0" as *const u8 as *const ::core::ffi::c_char,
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
            name: b"compression\0" as *const u8 as *const ::core::ffi::c_char,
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
            name: b"extension\0" as *const u8 as *const ::core::ffi::c_char,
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
    ]);
static arginfo_class_Phar_copy: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
        _zend_internal_arg_info {
            name: 2 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 3 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 3 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 3 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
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
            name: b"from\0" as *const u8 as *const ::core::ffi::c_char,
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
            name: b"to\0" as *const u8 as *const ::core::ffi::c_char,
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
    ]);
static arginfo_class_Phar_count: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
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
        _zend_internal_arg_info {
            name: b"mode\0" as *const u8 as *const ::core::ffi::c_char,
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
            default_value: b"COUNT_NORMAL\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ]);
static arginfo_class_Phar_delete: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 3 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 3 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 3 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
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
            name: b"localName\0" as *const u8 as *const ::core::ffi::c_char,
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
    ]);
static arginfo_class_Phar_extractTo: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 4]> = php_zend_helpers::SyncStatic([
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
            name: b"directory\0" as *const u8 as *const ::core::ffi::c_char,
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
        _zend_internal_arg_info {
            name: b"overwrite\0" as *const u8 as *const ::core::ffi::c_char,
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
            default_value: b"false\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ]);
static arginfo_class_Phar_getAlias: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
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
                        | (if true {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ]);
static arginfo_class_Phar_getPath: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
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
    ]);
static arginfo_class_Phar_getMetadata: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 16 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 16 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 16 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 16 as ::core::ffi::c_int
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
            name: b"unserializeOptions\0" as *const u8 as *const ::core::ffi::c_char,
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
    ]);
static arginfo_class_Phar_getModified: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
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
    ]);
static arginfo_class_Phar_getSignature: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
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
    ]);
static arginfo_class_Phar_isCompressed: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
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
    ]);
static arginfo_class_Phar_isFileFormat: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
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
            name: b"format\0" as *const u8 as *const ::core::ffi::c_char,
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
    ]);
static arginfo_class_Phar_offsetExists: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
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
            name: b"localName\0" as *const u8 as *const ::core::ffi::c_char,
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
    ]);
static arginfo_class_Phar_offsetGet: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"SplFileInfo\0" as *const u8 as *const ::core::ffi::c_char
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
            name: b"localName\0" as *const u8 as *const ::core::ffi::c_char,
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
    ]);
static arginfo_class_Phar_offsetSet: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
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
            name: b"localName\0" as *const u8 as *const ::core::ffi::c_char,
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
    ]);
static arginfo_class_Phar_offsetUnset: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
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
            name: b"localName\0" as *const u8 as *const ::core::ffi::c_char,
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
    ]);
static arginfo_class_Phar_setAlias: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 3 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 3 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 3 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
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
            name: b"alias\0" as *const u8 as *const ::core::ffi::c_char,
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
    ]);
static arginfo_class_Phar_setDefaultStub: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 3 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 3 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 3 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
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
            name: b"webIndex\0" as *const u8 as *const ::core::ffi::c_char,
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
    ]);
static arginfo_class_Phar_setMetadata: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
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
            name: b"metadata\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 16 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 16 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 16 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 16 as ::core::ffi::c_int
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
    ]);
static arginfo_class_Phar_setSignatureAlgorithm: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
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
            name: b"algo\0" as *const u8 as *const ::core::ffi::c_char,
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
            name: b"privateKey\0" as *const u8 as *const ::core::ffi::c_char,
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
    ]);
static arginfo_class_Phar_setStub: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 3 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 3 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 3 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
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
            name: b"stub\0" as *const u8 as *const ::core::ffi::c_char,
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
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ]);
static arginfo_class_Phar_startBuffering: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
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
                        | (if true {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ]);
static arginfo_class_Phar_apiVersion: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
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
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ]);
static arginfo_class_Phar_canCompress: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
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
            name: b"compression\0" as *const u8 as *const ::core::ffi::c_char,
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
    ]);
static arginfo_class_Phar_canWrite: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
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
                        | (if false {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ]);
static arginfo_class_Phar_createDefaultStub: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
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
            name: b"webIndex\0" as *const u8 as *const ::core::ffi::c_char,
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
    ]);
static arginfo_class_Phar_getSupportedCompression: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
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
    ]);
static arginfo_class_Phar_interceptFileFuncs: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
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
    ]);
static arginfo_class_Phar_isValidPharFilename: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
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
            name: b"executable\0" as *const u8 as *const ::core::ffi::c_char,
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
    ]);
static arginfo_class_Phar_loadPhar: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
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
            name: b"alias\0" as *const u8 as *const ::core::ffi::c_char,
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
    ]);
static arginfo_class_Phar_mapPhar: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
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
            name: b"alias\0" as *const u8 as *const ::core::ffi::c_char,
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
            name: b"offset\0" as *const u8 as *const ::core::ffi::c_char,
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
    ]);
static arginfo_class_Phar_running: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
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
            name: b"returnPhar\0" as *const u8 as *const ::core::ffi::c_char,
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
    ]);
static arginfo_class_Phar_mount: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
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
            name: b"pharPath\0" as *const u8 as *const ::core::ffi::c_char,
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
            name: b"externalPath\0" as *const u8 as *const ::core::ffi::c_char,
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
    ]);
static arginfo_class_Phar_mungServer: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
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
            name: b"variables\0" as *const u8 as *const ::core::ffi::c_char,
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
    ]);
static arginfo_class_Phar_unlinkArchive: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 3 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 3 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 3 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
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
    ]);
static arginfo_class_Phar_webPhar: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 6]> = php_zend_helpers::SyncStatic([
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
        _zend_internal_arg_info {
            name: b"alias\0" as *const u8 as *const ::core::ffi::c_char,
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
            name: b"index\0" as *const u8 as *const ::core::ffi::c_char,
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
            name: b"fileNotFoundScript\0" as *const u8 as *const ::core::ffi::c_char,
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
            name: b"mimeTypes\0" as *const u8 as *const ::core::ffi::c_char,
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
            name: b"rewrite\0" as *const u8 as *const ::core::ffi::c_char,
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
            default_value: b"null\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ]);
static arginfo_class_PharData___construct: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 5]> = php_zend_helpers::SyncStatic([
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
            default_value: b"FilesystemIterator::SKIP_DOTS | FilesystemIterator::UNIX_PATHS\0"
                as *const u8 as *const ::core::ffi::c_char,
        },
        _zend_internal_arg_info {
            name: b"alias\0" as *const u8 as *const ::core::ffi::c_char,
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
            name: b"format\0" as *const u8 as *const ::core::ffi::c_char,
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
    ]);
static arginfo_class_PharData_compress: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"PharData\0" as *const u8 as *const ::core::ffi::c_char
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
            name: b"compression\0" as *const u8 as *const ::core::ffi::c_char,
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
            name: b"extension\0" as *const u8 as *const ::core::ffi::c_char,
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
    ]);
static arginfo_class_PharData_decompress: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: zend_type {
                ptr: b"PharData\0" as *const u8 as *const ::core::ffi::c_char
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
            name: b"extension\0" as *const u8 as *const ::core::ffi::c_char,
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
    ]);
static arginfo_class_PharData_setAlias: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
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
            name: b"alias\0" as *const u8 as *const ::core::ffi::c_char,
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
    ]);
static arginfo_class_PharData_setDefaultStub: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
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
        _zend_internal_arg_info {
            name: b"index\0" as *const u8 as *const ::core::ffi::c_char,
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
            name: b"webIndex\0" as *const u8 as *const ::core::ffi::c_char,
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
    ]);
static arginfo_class_PharData_setStub: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 3 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 3 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 3 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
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
            name: b"stub\0" as *const u8 as *const ::core::ffi::c_char,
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
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ]);
static arginfo_class_PharFileInfo___construct: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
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
    ]);
static arginfo_class_PharFileInfo_chmod: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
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
            name: b"perms\0" as *const u8 as *const ::core::ffi::c_char,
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
    ]);
static arginfo_class_PharFileInfo_compress: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 3 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 3 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 3 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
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
            name: b"compression\0" as *const u8 as *const ::core::ffi::c_char,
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
    ]);
static arginfo_class_PharFileInfo_getCompressedSize: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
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
    ]);
static arginfo_class_PharFileInfo_isCompressed: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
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
        _zend_internal_arg_info {
            name: b"compression\0" as *const u8 as *const ::core::ffi::c_char,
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
    ]);
static mut class_Phar_methods: [zend_function_entry; 57] = [_zend_function_entry {
    fname: ::core::ptr::null::<::core::ffi::c_char>(),
    handler: None,
    arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
    num_args: 0,
    flags: 0,
    frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
    doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
}; 57];
static mut class_PharData_methods: [zend_function_entry; 57] = [_zend_function_entry {
    fname: ::core::ptr::null::<::core::ffi::c_char>(),
    handler: None,
    arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
    num_args: 0,
    flags: 0,
    frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
    doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
}; 57];
static mut class_PharFileInfo_methods: [zend_function_entry; 16] = [_zend_function_entry {
    fname: ::core::ptr::null::<::core::ffi::c_char>(),
    handler: None,
    arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
    num_args: 0,
    flags: 0,
    frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
    doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
}; 16];
unsafe fn register_class_PharException(
    mut class_entry_Exception: *mut zend_class_entry,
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
        b"PharException\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"PharException\0" as *const u8 as *const ::core::ffi::c_char),
        true,
    ) as *mut zend_string;
    ce.default_object_handlers = &raw const std_object_handlers;
    ce.info.internal.builtin_functions = ::core::ptr::null::<_zend_function_entry>();
    class_entry = zend_register_internal_class_with_flags(
        &raw mut ce,
        class_entry_Exception,
        0 as uint32_t,
    );
    return class_entry;
}
unsafe fn register_class_Phar(
    mut class_entry_RecursiveDirectoryIterator: *mut zend_class_entry,
    mut class_entry_Countable: *mut zend_class_entry,
    mut class_entry_ArrayAccess: *mut zend_class_entry,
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
        b"Phar\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"Phar\0" as *const u8 as *const ::core::ffi::c_char),
        true,
    ) as *mut zend_string;
    ce.default_object_handlers = &raw const std_object_handlers;
    ce.info.internal.builtin_functions = &raw const class_Phar_methods
        as *const zend_function_entry as *const _zend_function_entry;
    class_entry = zend_register_internal_class_with_flags(
        &raw mut ce,
        class_entry_RecursiveDirectoryIterator,
        0 as uint32_t,
    );
    zend_class_implements(
        class_entry,
        2 as ::core::ffi::c_int,
        class_entry_Countable,
        class_entry_ArrayAccess,
    );
    let mut const_BZ2_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z: *mut zval = &raw mut const_BZ2_value;
    (*__z).value.lval = 0x2000 as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
    let mut const_BZ2_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"BZ2\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_BZ2_name,
        &raw mut const_BZ2_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_BZ2_name as *mut zend_string);
    let mut const_GZ_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_0: *mut zval = &raw mut const_GZ_value;
    (*__z_0).value.lval = 0x1000 as zend_long;
    (*__z_0).u1.type_info = IS_LONG as uint32_t;
    let mut const_GZ_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"GZ\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_GZ_name,
        &raw mut const_GZ_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_GZ_name as *mut zend_string);
    let mut const_NONE_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_1: *mut zval = &raw mut const_NONE_value;
    (*__z_1).value.lval = 0 as zend_long;
    (*__z_1).u1.type_info = IS_LONG as uint32_t;
    let mut const_NONE_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"NONE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_NONE_name,
        &raw mut const_NONE_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_NONE_name as *mut zend_string);
    let mut const_PHAR_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_2: *mut zval = &raw mut const_PHAR_value;
    (*__z_2).value.lval = 1 as zend_long;
    (*__z_2).u1.type_info = IS_LONG as uint32_t;
    let mut const_PHAR_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"PHAR\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_PHAR_name,
        &raw mut const_PHAR_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_PHAR_name as *mut zend_string);
    let mut const_TAR_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_3: *mut zval = &raw mut const_TAR_value;
    (*__z_3).value.lval = 2 as zend_long;
    (*__z_3).u1.type_info = IS_LONG as uint32_t;
    let mut const_TAR_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"TAR\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_TAR_name,
        &raw mut const_TAR_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_TAR_name as *mut zend_string);
    let mut const_ZIP_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_4: *mut zval = &raw mut const_ZIP_value;
    (*__z_4).value.lval = 3 as zend_long;
    (*__z_4).u1.type_info = IS_LONG as uint32_t;
    let mut const_ZIP_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"ZIP\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_ZIP_name,
        &raw mut const_ZIP_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_ZIP_name as *mut zend_string);
    let mut const_COMPRESSED_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_5: *mut zval = &raw mut const_COMPRESSED_value;
    (*__z_5).value.lval = 0xf000 as zend_long;
    (*__z_5).u1.type_info = IS_LONG as uint32_t;
    let mut const_COMPRESSED_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"COMPRESSED\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_COMPRESSED_name,
        &raw mut const_COMPRESSED_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_COMPRESSED_name as *mut zend_string);
    let mut const_PHP_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_6: *mut zval = &raw mut const_PHP_value;
    (*__z_6).value.lval = '\0' as i32 as zend_long;
    (*__z_6).u1.type_info = IS_LONG as uint32_t;
    let mut const_PHP_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"PHP\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_PHP_name,
        &raw mut const_PHP_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_PHP_name as *mut zend_string);
    let mut const_PHPS_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_7: *mut zval = &raw mut const_PHPS_value;
    (*__z_7).value.lval = '\u{1}' as i32 as zend_long;
    (*__z_7).u1.type_info = IS_LONG as uint32_t;
    let mut const_PHPS_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"PHPS\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_PHPS_name,
        &raw mut const_PHPS_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_PHPS_name as *mut zend_string);
    let mut const_MD5_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_8: *mut zval = &raw mut const_MD5_value;
    (*__z_8).value.lval = 0x1 as zend_long;
    (*__z_8).u1.type_info = IS_LONG as uint32_t;
    let mut const_MD5_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"MD5\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_MD5_name,
        &raw mut const_MD5_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_MD5_name as *mut zend_string);
    let mut const_OPENSSL_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_9: *mut zval = &raw mut const_OPENSSL_value;
    (*__z_9).value.lval = 0x10 as zend_long;
    (*__z_9).u1.type_info = IS_LONG as uint32_t;
    let mut const_OPENSSL_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"OPENSSL\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_OPENSSL_name,
        &raw mut const_OPENSSL_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_OPENSSL_name as *mut zend_string);
    let mut const_OPENSSL_SHA256_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_10: *mut zval = &raw mut const_OPENSSL_SHA256_value;
    (*__z_10).value.lval = 0x11 as zend_long;
    (*__z_10).u1.type_info = IS_LONG as uint32_t;
    let mut const_OPENSSL_SHA256_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"OPENSSL_SHA256\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_OPENSSL_SHA256_name,
        &raw mut const_OPENSSL_SHA256_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_OPENSSL_SHA256_name as *mut zend_string);
    let mut const_OPENSSL_SHA512_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_11: *mut zval = &raw mut const_OPENSSL_SHA512_value;
    (*__z_11).value.lval = 0x12 as zend_long;
    (*__z_11).u1.type_info = IS_LONG as uint32_t;
    let mut const_OPENSSL_SHA512_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"OPENSSL_SHA512\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_OPENSSL_SHA512_name,
        &raw mut const_OPENSSL_SHA512_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_OPENSSL_SHA512_name as *mut zend_string);
    let mut const_SHA1_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_12: *mut zval = &raw mut const_SHA1_value;
    (*__z_12).value.lval = 0x2 as zend_long;
    (*__z_12).u1.type_info = IS_LONG as uint32_t;
    let mut const_SHA1_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"SHA1\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_SHA1_name,
        &raw mut const_SHA1_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_SHA1_name as *mut zend_string);
    let mut const_SHA256_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_13: *mut zval = &raw mut const_SHA256_value;
    (*__z_13).value.lval = 0x3 as zend_long;
    (*__z_13).u1.type_info = IS_LONG as uint32_t;
    let mut const_SHA256_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"SHA256\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_SHA256_name,
        &raw mut const_SHA256_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_SHA256_name as *mut zend_string);
    let mut const_SHA512_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z_14: *mut zval = &raw mut const_SHA512_value;
    (*__z_14).value.lval = 0x4 as zend_long;
    (*__z_14).u1.type_info = IS_LONG as uint32_t;
    let mut const_SHA512_name: *mut zend_string = zend_string_init_interned
        .expect(
            "non-null function pointer",
        )(
        b"SHA512\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
            .wrapping_sub(1 as size_t),
        true,
    ) as *mut zend_string;
    zend_declare_typed_class_constant(
        class_entry,
        const_SHA512_name,
        &raw mut const_SHA512_value,
        ZEND_ACC_PUBLIC,
        ::core::ptr::null_mut::<zend_string>(),
        zend_type {
            ptr: NULL_0,
            type_mask: ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as uint32_t,
        },
    );
    zend_string_release(const_SHA512_name as *mut zend_string);
    return class_entry;
}
unsafe fn register_class_PharData(
    mut class_entry_RecursiveDirectoryIterator: *mut zend_class_entry,
    mut class_entry_Countable: *mut zend_class_entry,
    mut class_entry_ArrayAccess: *mut zend_class_entry,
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
        b"PharData\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"PharData\0" as *const u8 as *const ::core::ffi::c_char),
        true,
    ) as *mut zend_string;
    ce.default_object_handlers = &raw const std_object_handlers;
    ce.info.internal.builtin_functions = &raw const class_PharData_methods
        as *const zend_function_entry as *const _zend_function_entry;
    class_entry = zend_register_internal_class_with_flags(
        &raw mut ce,
        class_entry_RecursiveDirectoryIterator,
        0 as uint32_t,
    );
    zend_class_implements(
        class_entry,
        2 as ::core::ffi::c_int,
        class_entry_Countable,
        class_entry_ArrayAccess,
    );
    return class_entry;
}
unsafe fn register_class_PharFileInfo(
    mut class_entry_SplFileInfo: *mut zend_class_entry,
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
        b"PharFileInfo\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"PharFileInfo\0" as *const u8 as *const ::core::ffi::c_char),
        true,
    ) as *mut zend_string;
    ce.default_object_handlers = &raw const std_object_handlers;
    ce.info.internal.builtin_functions = &raw const class_PharFileInfo_methods
        as *const zend_function_entry as *const _zend_function_entry;
    class_entry = zend_register_internal_class_with_flags(
        &raw mut ce,
        class_entry_SplFileInfo,
        0 as uint32_t,
    );
    return class_entry;
}
use php_zend_helpers::zval_ptr_dtor_str;

pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const NULL_1: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const PATH_MAX: ::core::ffi::c_int = 4096 as ::core::ffi::c_int;
pub const E_DEPRECATED: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 13 as ::core::ffi::c_long;
pub const ZEND_MM_CHUNK_SIZE: size_t = (2 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int = 4 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t = ZEND_MM_CHUNK_SIZE
    .wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
pub const __S_IFMT: ::core::ffi::c_int = 0o170000 as ::core::ffi::c_int;
pub const __S_IFDIR: ::core::ffi::c_int = 0o40000 as ::core::ffi::c_int;
pub const EINVAL: ::core::ffi::c_int = 22 as ::core::ffi::c_int;
pub const MAXPATHLEN: ::core::ffi::c_int = PATH_MAX;
unsafe extern "C" fn run_static_initializers() {
    class_PharFileInfo_methods = [
        _zend_function_entry {
            fname: b"__construct\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_PharFileInfo___construct
                   ,
            ),
            arg_info: &raw const arginfo_class_PharFileInfo___construct.0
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
            fname: b"__destruct\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_PharFileInfo___destruct
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar___destruct.0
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
            fname: b"chmod\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_PharFileInfo_chmod
                   ,
            ),
            arg_info: &raw const arginfo_class_PharFileInfo_chmod.0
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
            fname: b"compress\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_PharFileInfo_compress
                   ,
            ),
            arg_info: &raw const arginfo_class_PharFileInfo_compress.0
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
            fname: b"decompress\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_PharFileInfo_decompress
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_decompressFiles.0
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
            fname: b"delMetadata\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_PharFileInfo_delMetadata
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_decompressFiles.0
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
            fname: b"getCompressedSize\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_PharFileInfo_getCompressedSize
                   ,
            ),
            arg_info: &raw const arginfo_class_PharFileInfo_getCompressedSize.0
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
            fname: b"getCRC32\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_PharFileInfo_getCRC32
                   ,
            ),
            arg_info: &raw const arginfo_class_PharFileInfo_getCompressedSize.0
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
            fname: b"getContent\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_PharFileInfo_getContent
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_getPath.0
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
            fname: b"getMetadata\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_PharFileInfo_getMetadata
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_getMetadata.0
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
            fname: b"getPharFlags\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_PharFileInfo_getPharFlags
                   ,
            ),
            arg_info: &raw const arginfo_class_PharFileInfo_getCompressedSize.0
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
            fname: b"hasMetadata\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_PharFileInfo_hasMetadata
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_getModified.0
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
            fname: b"isCompressed\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_PharFileInfo_isCompressed
                   ,
            ),
            arg_info: &raw const arginfo_class_PharFileInfo_isCompressed.0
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
            fname: b"isCRCChecked\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_PharFileInfo_isCRCChecked
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_getModified.0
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
            fname: b"setMetadata\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_PharFileInfo_setMetadata
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_setMetadata.0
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
    class_PharData_methods = [
        _zend_function_entry {
            fname: b"__construct\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar___construct
                   ,
            ),
            arg_info: &raw const arginfo_class_PharData___construct.0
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
            fname: b"__destruct\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar___destruct
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar___destruct.0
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
                zim_Phar_addEmptyDir
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_addEmptyDir.0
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
            fname: b"addFile\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar_addFile
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_addFile.0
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
                zim_Phar_addFromString
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_addFromString.0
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
            fname: b"buildFromDirectory\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar_buildFromDirectory
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_buildFromDirectory.0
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
            fname: b"buildFromIterator\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar_buildFromIterator
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_buildFromIterator.0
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
            fname: b"compressFiles\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar_compressFiles
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_compressFiles.0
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
            fname: b"decompressFiles\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar_decompressFiles
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_decompressFiles.0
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
            fname: b"compress\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar_compress
                   ,
            ),
            arg_info: &raw const arginfo_class_PharData_compress.0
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
            fname: b"decompress\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar_decompress
                   ,
            ),
            arg_info: &raw const arginfo_class_PharData_decompress.0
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
            fname: b"convertToExecutable\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar_convertToExecutable
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_convertToExecutable.0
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
            fname: b"convertToData\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar_convertToData
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_convertToData.0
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
            fname: b"copy\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar_copy
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_copy.0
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
            fname: b"count\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar_count
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_count.0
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
            fname: b"delete\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar_delete
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_delete.0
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
            fname: b"delMetadata\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar_delMetadata
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_decompressFiles.0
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
            fname: b"extractTo\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar_extractTo
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_extractTo.0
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
            fname: b"getAlias\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar_getAlias
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_getAlias.0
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
            fname: b"getPath\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar_getPath
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_getPath.0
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
            fname: b"getMetadata\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar_getMetadata
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_getMetadata.0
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
            fname: b"getModified\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar_getModified
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_getModified.0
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
            fname: b"getSignature\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar_getSignature
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_getSignature.0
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
            fname: b"getStub\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar_getStub
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_getPath.0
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
            fname: b"getVersion\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar_getVersion
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_getPath.0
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
            fname: b"hasMetadata\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar_hasMetadata
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_getModified.0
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
            fname: b"isBuffering\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar_isBuffering
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_getModified.0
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
            fname: b"isCompressed\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar_isCompressed
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_isCompressed.0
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
            fname: b"isFileFormat\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar_isFileFormat
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_isFileFormat.0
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
            fname: b"isWritable\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar_isWritable
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_getModified.0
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
            fname: b"offsetExists\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar_offsetExists
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_offsetExists.0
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
            fname: b"offsetGet\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar_offsetGet
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_offsetGet.0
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
            fname: b"offsetSet\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar_offsetSet
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_offsetSet.0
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
            fname: b"offsetUnset\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar_offsetUnset
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_offsetUnset.0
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
            fname: b"setAlias\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar_setAlias
                   ,
            ),
            arg_info: &raw const arginfo_class_PharData_setAlias.0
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
            fname: b"setDefaultStub\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar_setDefaultStub
                   ,
            ),
            arg_info: &raw const arginfo_class_PharData_setDefaultStub.0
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
            fname: b"setMetadata\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar_setMetadata
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_setMetadata.0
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
            fname: b"setSignatureAlgorithm\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar_setSignatureAlgorithm
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_setSignatureAlgorithm.0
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
            fname: b"setStub\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar_setStub
                   ,
            ),
            arg_info: &raw const arginfo_class_PharData_setStub.0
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
            fname: b"startBuffering\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar_startBuffering
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_startBuffering.0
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
            fname: b"stopBuffering\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar_stopBuffering
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_startBuffering.0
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
            fname: b"apiVersion\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar_apiVersion
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_apiVersion.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"canCompress\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar_canCompress
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_canCompress.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"canWrite\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar_canWrite
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_canWrite.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"createDefaultStub\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar_createDefaultStub
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_createDefaultStub.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 3]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"getSupportedCompression\0" as *const u8
                as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar_getSupportedCompression
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_getSupportedCompression.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"getSupportedSignatures\0" as *const u8
                as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar_getSupportedSignatures
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_getSupportedCompression.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"interceptFileFuncs\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar_interceptFileFuncs
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_interceptFileFuncs.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"isValidPharFilename\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar_isValidPharFilename
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_isValidPharFilename.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 3]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"loadPhar\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar_loadPhar
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_loadPhar.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 3]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"mapPhar\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar_mapPhar
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_mapPhar.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 3]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"running\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar_running
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_running.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"mount\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar_mount
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_mount.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 3]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"mungServer\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar_mungServer
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_mungServer.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"unlinkArchive\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar_unlinkArchive
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_unlinkArchive.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"webPhar\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar_webPhar
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_webPhar.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 6]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int) as uint32_t,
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
    class_Phar_methods = [
        _zend_function_entry {
            fname: b"__construct\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar___construct
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar___construct.0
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
            fname: b"__destruct\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar___destruct
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar___destruct.0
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
                zim_Phar_addEmptyDir
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_addEmptyDir.0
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
            fname: b"addFile\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar_addFile
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_addFile.0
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
                zim_Phar_addFromString
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_addFromString.0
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
            fname: b"buildFromDirectory\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar_buildFromDirectory
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_buildFromDirectory.0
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
            fname: b"buildFromIterator\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar_buildFromIterator
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_buildFromIterator.0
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
            fname: b"compressFiles\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar_compressFiles
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_compressFiles.0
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
            fname: b"decompressFiles\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar_decompressFiles
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_decompressFiles.0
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
            fname: b"compress\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar_compress
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_compress.0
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
            fname: b"decompress\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar_decompress
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_decompress.0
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
            fname: b"convertToExecutable\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar_convertToExecutable
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_convertToExecutable.0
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
            fname: b"convertToData\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar_convertToData
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_convertToData.0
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
            fname: b"copy\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar_copy
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_copy.0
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
            fname: b"count\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar_count
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_count.0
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
            fname: b"delete\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar_delete
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_delete.0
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
            fname: b"delMetadata\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar_delMetadata
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_decompressFiles.0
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
            fname: b"extractTo\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar_extractTo
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_extractTo.0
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
            fname: b"getAlias\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar_getAlias
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_getAlias.0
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
            fname: b"getPath\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar_getPath
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_getPath.0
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
            fname: b"getMetadata\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar_getMetadata
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_getMetadata.0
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
            fname: b"getModified\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar_getModified
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_getModified.0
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
            fname: b"getSignature\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar_getSignature
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_getSignature.0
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
            fname: b"getStub\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar_getStub
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_getPath.0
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
            fname: b"getVersion\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar_getVersion
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_getPath.0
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
            fname: b"hasMetadata\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar_hasMetadata
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_getModified.0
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
            fname: b"isBuffering\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar_isBuffering
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_getModified.0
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
            fname: b"isCompressed\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar_isCompressed
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_isCompressed.0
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
            fname: b"isFileFormat\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar_isFileFormat
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_isFileFormat.0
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
            fname: b"isWritable\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar_isWritable
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_getModified.0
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
            fname: b"offsetExists\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar_offsetExists
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_offsetExists.0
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
            fname: b"offsetGet\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar_offsetGet
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_offsetGet.0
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
            fname: b"offsetSet\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar_offsetSet
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_offsetSet.0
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
            fname: b"offsetUnset\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar_offsetUnset
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_offsetUnset.0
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
            fname: b"setAlias\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar_setAlias
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_setAlias.0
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
            fname: b"setDefaultStub\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar_setDefaultStub
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_setDefaultStub.0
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
            fname: b"setMetadata\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar_setMetadata
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_setMetadata.0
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
            fname: b"setSignatureAlgorithm\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar_setSignatureAlgorithm
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_setSignatureAlgorithm.0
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
            fname: b"setStub\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar_setStub
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_setStub.0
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
            fname: b"startBuffering\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar_startBuffering
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_startBuffering.0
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
            fname: b"stopBuffering\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar_stopBuffering
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_startBuffering.0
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
            fname: b"apiVersion\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar_apiVersion
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_apiVersion.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"canCompress\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar_canCompress
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_canCompress.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"canWrite\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar_canWrite
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_canWrite.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"createDefaultStub\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar_createDefaultStub
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_createDefaultStub.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 3]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"getSupportedCompression\0" as *const u8
                as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar_getSupportedCompression
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_getSupportedCompression.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"getSupportedSignatures\0" as *const u8
                as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar_getSupportedSignatures
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_getSupportedCompression.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"interceptFileFuncs\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar_interceptFileFuncs
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_interceptFileFuncs.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"isValidPharFilename\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar_isValidPharFilename
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_isValidPharFilename.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 3]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"loadPhar\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar_loadPhar
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_loadPhar.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 3]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"mapPhar\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar_mapPhar
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_mapPhar.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 3]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"running\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar_running
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_running.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"mount\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar_mount
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_mount.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 3]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"mungServer\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar_mungServer
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_mungServer.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"unlinkArchive\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar_unlinkArchive
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_unlinkArchive.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int) as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"webPhar\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zim_Phar_webPhar
                   ,
            ),
            arg_info: &raw const arginfo_class_Phar_webPhar.0
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 6]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int) as uint32_t,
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
}
#[used]
#[cfg_attr(target_os = "linux", link_section = ".init_array")]
#[cfg_attr(target_os = "windows", link_section = ".CRT$XIB")]
#[cfg_attr(target_os = "macos", link_section = "__DATA,__mod_init_func")]
static INIT_ARRAY: [php_zend_layout::ExternFn0<()>; 1] = [run_static_initializers];
