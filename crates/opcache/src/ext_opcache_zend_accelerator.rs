extern "C" {













    fn calloc(__nmemb: size_t, __size: size_t) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn abort() -> !;
    fn exit(__status: ::core::ffi::c_int) -> !;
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
    fn strstr(
        __haystack: *const ::core::ffi::c_char,
        __needle: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn strerror(__errnum: ::core::ffi::c_int) -> *mut ::core::ffi::c_char;
    static mut stdout: *mut FILE;
    fn fclose(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn fflush(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn fopen(
        __filename: *const ::core::ffi::c_char,
        __modes: *const ::core::ffi::c_char,
    ) -> *mut FILE;
    fn fread(
        __ptr: *mut ::core::ffi::c_void,
        __size: size_t,
        __n: size_t,
        __stream: *mut FILE,
    ) -> ::core::ffi::c_ulong;
    fn fwrite(
        __ptr: *const ::core::ffi::c_void,
        __size: size_t,
        __n: size_t,
        __s: *mut FILE,
    ) -> ::core::ffi::c_ulong;
    fn fseek(
        __stream: *mut FILE,
        __off: ::core::ffi::c_long,
        __whence: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn fileno(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn dl_iterate_phdr(
        __callback: Option<
            unsafe extern "C" fn(
                *mut dl_phdr_info,
                size_t,
                *mut ::core::ffi::c_void,
            ) -> ::core::ffi::c_int,
        >,
        __data: *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn _zend_bailout(filename: *const ::core::ffi::c_char, lineno: uint32_t) -> !;
    fn zend_get_page_size() -> size_t;
    fn zend_call_destructors();
    static mut zend_error_cb: Option<
        unsafe extern "C" fn(
            ::core::ffi::c_int,
            *mut zend_string,
            uint32_t,
            *mut zend_string,
        ) -> (),
    >;
    static mut zend_stream_open_function:
        Option<unsafe extern "C" fn(*mut zend_file_handle) -> zend_result>;
    static mut zend_resolve_path:
        Option<unsafe extern "C" fn(*mut zend_string) -> *mut zend_string>;
    static mut zend_post_startup_cb: Option<unsafe extern "C" fn() -> zend_result>;
    static mut zend_post_shutdown_cb: Option<unsafe extern "C" fn() -> ()>;
    static mut zend_accel_schedule_restart_hook:
        Option<unsafe extern "C" fn(::core::ffi::c_int) -> ()>;
    fn zend_error(type_0: ::core::ffi::c_int, format: *const ::core::ffi::c_char, ...);
    fn zend_error_at(
        type_0: ::core::ffi::c_int,
        filename: *mut zend_string,
        lineno: uint32_t,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn zend_message_dispatcher(message: zend_long, data: *const ::core::ffi::c_void);
    fn zend_begin_record_errors();
    fn zend_emit_recorded_errors();
    fn zend_emit_recorded_errors_ex(num_errors: uint32_t, errors: *mut *mut zend_error_info);
    fn zend_free_recorded_errors();
    static mut module_registry: HashTable;
    fn zend_alter_ini_entry_chars(
        name: *mut zend_string,
        value: *const ::core::ffi::c_char,
        value_length: size_t,
        modify_type: ::core::ffi::c_int,
        stage: ::core::ffi::c_int,
    ) -> zend_result;
    fn zend_update_class_constant(
        c: *mut zend_class_constant,
        name: *const zend_string,
        scope: *mut zend_class_entry,
    ) -> zend_result;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_emalloc(nmemb: size_t, size: size_t, offset: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_malloc(nmemb: size_t, size: size_t, offset: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _erealloc(ptr: *mut ::core::ffi::c_void, size: size_t) -> *mut ::core::ffi::c_void;
    fn _estrdup(s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree_2048(_: *mut ::core::ffi::c_void);
    fn _efree_8(_: *mut ::core::ffi::c_void);
    fn _efree_16(_: *mut ::core::ffi::c_void);
    fn _efree_24(_: *mut ::core::ffi::c_void);
    fn _efree_40(_: *mut ::core::ffi::c_void);
    fn _efree_48(_: *mut ::core::ffi::c_void);
    fn _efree_56(_: *mut ::core::ffi::c_void);
    fn _efree_64(_: *mut ::core::ffi::c_void);
    fn _efree_80(_: *mut ::core::ffi::c_void);
    fn _efree_96(_: *mut ::core::ffi::c_void);
    fn _efree_112(_: *mut ::core::ffi::c_void);
    fn _efree_128(_: *mut ::core::ffi::c_void);
    fn _efree_160(_: *mut ::core::ffi::c_void);
    fn _efree_192(_: *mut ::core::ffi::c_void);
    fn _efree_224(_: *mut ::core::ffi::c_void);
    fn _efree_256(_: *mut ::core::ffi::c_void);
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
    fn _efree_2560(_: *mut ::core::ffi::c_void);
    fn _efree_3072(_: *mut ::core::ffi::c_void);
    fn _efree_32(_: *mut ::core::ffi::c_void);
    fn _efree_large(_: *mut ::core::ffi::c_void, size: size_t);
    fn _efree_huge(_: *mut ::core::ffi::c_void, size: size_t);
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_realloc(p: *mut ::core::ffi::c_void, len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_femalloc(nmemb: size_t, size: size_t, offset: size_t) -> *mut ::core::ffi::c_void;
    fn zend_mm_set_max_allocs(max_allocs: uint64_t);
    fn zend_map_ptr_reset();
    fn zend_map_ptr_extend(last: size_t);
    static mut zend_map_ptr_static_last: size_t;
    static mut zend_map_ptr_static_size: size_t;
    fn zend_llist_del_element(
        l: *mut zend_llist,
        element: *mut ::core::ffi::c_void,
        compare: Option<
            unsafe extern "C" fn(
                *mut ::core::ffi::c_void,
                *mut ::core::ffi::c_void,
            ) -> ::core::ffi::c_int,
        >,
    );
    fn access(__name: *const ::core::ffi::c_char, __type: ::core::ffi::c_int)
        -> ::core::ffi::c_int;
    fn usleep(__useconds: __useconds_t) -> ::core::ffi::c_int;
    fn getcwd(__buf: *mut ::core::ffi::c_char, __size: size_t) -> *mut ::core::ffi::c_char;
    fn getpid() -> __pid_t;
    fn geteuid() -> __uid_t;
    fn setuid(__uid: __uid_t) -> ::core::ffi::c_int;
    fn setgid(__gid: __gid_t) -> ::core::ffi::c_int;
    fn fork() -> __pid_t;
    fn zend_string_hash_func(str: *mut zend_string) -> zend_ulong;
    fn zend_interned_strings_set_request_storage_handlers(
        handler: zend_new_interned_string_func_t,
        init_handler: zend_string_init_interned_func_t,
        init_existing_handler: zend_string_init_existing_interned_func_t,
    );
    fn zend_interned_strings_switch_storage(request: bool);
    static mut zend_empty_string: *mut zend_string;
    static mut zend_one_char_string: [*mut zend_string; 256];
    static mut zend_known_strings: *mut *mut zend_string;
    fn zend_string_equal_val(s1: *const zend_string, s2: *const zend_string) -> bool;
    fn _zend_hash_init(
        ht: *mut HashTable,
        nSize: uint32_t,
        pDestructor: dtor_func_t,
        persistent: bool,
    );
    fn zend_hash_destroy(ht: *mut HashTable);
    fn zend_hash_extend(ht: *mut HashTable, nSize: uint32_t, packed: bool);
    fn zend_hash_update(ht: *mut HashTable, key: *mut zend_string, pData: *mut zval) -> *mut zval;
    fn zend_hash_add(ht: *mut HashTable, key: *mut zend_string, pData: *mut zval) -> *mut zval;
    fn zend_hash_add_empty_element(ht: *mut HashTable, key: *mut zend_string) -> *mut zval;
    fn zend_hash_set_bucket_key(
        ht: *mut HashTable,
        p: *mut Bucket,
        key: *mut zend_string,
    ) -> *mut zval;
    fn zend_hash_del(ht: *mut HashTable, key: *mut zend_string) -> zend_result;
    fn zend_hash_index_del(ht: *mut HashTable, h: zend_ulong) -> zend_result;
    fn zend_hash_del_bucket(ht: *mut HashTable, p: *mut Bucket);
    fn zend_hash_find(ht: *const HashTable, key: *mut zend_string) -> *mut zval;
    fn zend_hash_str_find(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
    ) -> *mut zval;
    fn zend_hash_sort_ex(
        ht: *mut HashTable,
        sort_func: sort_func_t,
        compare_func: bucket_compare_func_t,
        renumber: bool,
    );
    fn stat(__file: *const ::core::ffi::c_char, __buf: *mut stat) -> ::core::ffi::c_int;
    fn fstat(__fd: ::core::ffi::c_int, __buf: *mut stat) -> ::core::ffi::c_int;
    fn zval_ptr_dtor(zval_ptr: *mut zval);
    fn gc_enable(enable: bool) -> bool;
    fn kill(__pid: __pid_t, __sig: ::core::ffi::c_int) -> ::core::ffi::c_int;
    static mut zend_signal_globals: zend_signal_globals_t;
    fn zend_signal_handler_unblock();
    fn __errno_location() -> *mut ::core::ffi::c_int;
    fn zend_stream_init_filename(
        handle: *mut zend_file_handle,
        filename: *const ::core::ffi::c_char,
    );
    fn zend_stream_init_filename_ex(handle: *mut zend_file_handle, filename: *mut zend_string);
    fn zend_destroy_file_handle(file_handle: *mut zend_file_handle);
    fn zend_string_tolower_ex(str: *mut zend_string, persistent: bool) -> *mut zend_string;
    fn __sigsetjmp(__env: *mut __jmp_buf_tag, __savemask: ::core::ffi::c_int)
        -> ::core::ffi::c_int;
    static mut compiler_globals: _zend_compiler_globals;
    static mut executor_globals: zend_executor_globals;
    fn zend_shutdown_executor_values(fast_shutdown: bool);
    fn zend_execute(op_array: *mut zend_op_array, return_value: *mut zval);
    fn zend_lookup_class_ex(
        name: *mut zend_string,
        lcname: *mut zend_string,
        flags: uint32_t,
    ) -> *mut zend_class_entry;
    fn zval_update_constant_ex(pp: *mut zval, scope: *mut zend_class_entry) -> zend_result;
    fn zend_get_executed_filename_ex() -> *mut zend_string;
    fn zend_get_constant_str(name: *const ::core::ffi::c_char, name_len: size_t) -> *mut zval;
    fn getpwnam(__name: *const ::core::ffi::c_char) -> *mut passwd;
    fn php_output_set_status(status: ::core::ffi::c_int);
    fn php_output_end_all();
    fn php_stream_xport_get_hash() -> *mut HashTable;
    fn realpath_cache_clean();
    static mut zend_extensions: zend_llist;
    fn zend_internal_run_time_cache_reserved_size() -> size_t;
    fn zend_register_extension(
        new_extension: *mut zend_extension,
        handle: *mut ::core::ffi::c_void,
    );
    fn zend_optimize_script(
        script: *mut zend_script,
        optimization_level: zend_long,
        debug_level: zend_long,
    );
    fn zend_accel_hash_init(accel_hash: *mut zend_accel_hash, hash_size: uint32_t);
    fn zend_accel_hash_clean(accel_hash: *mut zend_accel_hash);
    fn zend_accel_hash_update(
        accel_hash: *mut zend_accel_hash,
        key: *mut zend_string,
        indirect: bool,
        data: *mut ::core::ffi::c_void,
    ) -> *mut zend_accel_hash_entry;
    fn zend_accel_hash_find(
        accel_hash: *mut zend_accel_hash,
        key: *mut zend_string,
    ) -> *mut ::core::ffi::c_void;
    fn zend_accel_hash_find_entry(
        accel_hash: *mut zend_accel_hash,
        key: *mut zend_string,
    ) -> *mut zend_accel_hash_entry;
    fn zend_accel_error(type_0: ::core::ffi::c_int, format: *const ::core::ffi::c_char, ...);
    fn zend_accel_error_noreturn(
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    ) -> !;
    static mut core_globals: _php_core_globals;
    static mut lock_file: ::core::ffi::c_int;
    fn zend_accel_pending_ce_cache_begin();
    fn zend_accel_pending_ce_cache_commit();
    fn zend_accel_pending_ce_cache_discard();
    fn time(__timer: *mut time_t) -> time_t;
    fn zend_accel_script_persist_calc(
        script: *mut zend_persistent_script,
        for_shm: ::core::ffi::c_int,
    ) -> uint32_t;
    fn zend_accel_script_persist(
        script: *mut zend_persistent_script,
        for_shm: ::core::ffi::c_int,
    ) -> *mut zend_persistent_script;
    fn zend_persist_class_entry_calc(ce: *mut zend_class_entry);
    fn zend_persist_class_entry(ce: *mut zend_class_entry) -> *mut zend_class_entry;
    fn zend_update_parent_ce(ce: *mut zend_class_entry);
    fn zend_persist_warnings_calc(num_warnings: uint32_t, warnings: *mut *mut zend_error_info);
    fn zend_persist_warnings(
        num_warnings: uint32_t,
        warnings: *mut *mut zend_error_info,
    ) -> *mut *mut zend_error_info;
    static mut smm_shared_globals: *mut zend_smm_shared_globals;
    fn zend_shared_alloc_startup(
        requested_size: size_t,
        reserved_size: size_t,
    ) -> ::core::ffi::c_int;
    fn zend_shared_alloc_shutdown();
    fn zend_shared_alloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn zend_accel_in_shm(ptr: *mut ::core::ffi::c_void) -> bool;
    fn zend_shared_alloc_lock();
    fn zend_shared_alloc_unlock();
    fn zend_shared_alloc_safe_unlock();
    fn zend_shared_alloc_init_xlat_table();
    fn zend_shared_alloc_destroy_xlat_table();
    fn zend_shared_alloc_clear_xlat_table();
    fn zend_shared_alloc_checkpoint_xlat_table() -> uint32_t;
    fn zend_shared_alloc_restore_xlat_table(checkpoint: uint32_t);
    fn zend_shared_alloc_register_xlat_entry(
        key: *const ::core::ffi::c_void,
        value: *const ::core::ffi::c_void,
    );
    fn zend_shared_alloc_get_xlat_entry(
        key: *const ::core::ffi::c_void,
    ) -> *mut ::core::ffi::c_void;
    fn zend_shared_alloc_save_state();
    fn zend_shared_alloc_restore_state();
    fn zend_accel_shared_protect(protected: bool);
    fn zend_accel_register_ini_entries();
    fn zend_accel_override_file_functions();
    static mut accel_blacklist: zend_blacklist;
    fn zend_accel_blacklist_init(blacklist: *mut zend_blacklist);
    fn zend_accel_blacklist_shutdown(blacklist: *mut zend_blacklist);
    fn zend_accel_blacklist_load(
        blacklist: *mut zend_blacklist,
        filename: *mut ::core::ffi::c_char,
    );
    fn zend_accel_blacklist_is_blacklisted(
        blacklist: *mut zend_blacklist,
        verify_path: *mut ::core::ffi::c_char,
        verify_path_len: size_t,
    ) -> bool;
    fn zend_do_link_class(
        ce: *mut zend_class_entry,
        lc_parent_name: *mut zend_string,
        key: *const zend_string,
    ) -> *mut zend_class_entry;
    static mut zend_inheritance_cache_get: Option<
        unsafe extern "C" fn(
            *mut zend_class_entry,
            *mut zend_class_entry,
            *mut *mut zend_class_entry,
        ) -> *mut zend_class_entry,
    >;
    static mut zend_inheritance_cache_add: Option<
        unsafe extern "C" fn(
            *mut zend_class_entry,
            *mut zend_class_entry,
            *mut zend_class_entry,
            *mut *mut zend_class_entry,
            *mut HashTable,
        ) -> *mut zend_class_entry,
    >;
    fn zend_vm_set_opcode_handler(opcode: *mut zend_op);
    fn zend_exception_restore();
    fn zend_exception_error(
        exception: *mut zend_object,
        severity: ::core::ffi::c_int,
    ) -> zend_result;
    fn prctl(__option: ::core::ffi::c_int, ...) -> ::core::ffi::c_int;
    static mut zend_observer_fcall_op_array_extension: ::core::ffi::c_int;
    static mut sapi_module: sapi_module_struct;
    static mut sapi_globals: sapi_globals_struct;
    fn sapi_activate();
    fn sapi_get_request_time() -> ::core::ffi::c_double;
    fn php_child_init();
    fn php_request_startup() -> zend_result;
    fn php_request_shutdown(dummy: *mut ::core::ffi::c_void);
    fn create_persistent_script() -> *mut zend_persistent_script;
    fn free_persistent_script(
        persistent_script: *mut zend_persistent_script,
        destroy_elements: ::core::ffi::c_int,
    );
    fn zend_accel_move_user_functions(
        str: *mut HashTable,
        count: uint32_t,
        script: *mut zend_script,
    );
    fn zend_accel_move_user_classes(str: *mut HashTable, count: uint32_t, script: *mut zend_script);
    fn zend_accel_build_delayed_early_binding_list(persistent_script: *mut zend_persistent_script);
    fn zend_accel_finalize_delayed_early_binding_list(
        persistent_script: *mut zend_persistent_script,
    );
    fn zend_accel_free_delayed_early_binding_list(persistent_script: *mut zend_persistent_script);
    fn zend_accel_load_script(
        persistent_script: *mut zend_persistent_script,
        from_shared_memory: ::core::ffi::c_int,
    ) -> *mut zend_op_array;
    static mut zend_system_id: [::core::ffi::c_char; 32];
    static mut pcre_globals: zend_pcre_globals;
    fn _php_stream_stat_path(
        path: *const ::core::ffi::c_char,
        flags: ::core::ffi::c_int,
        ssb: *mut php_stream_statbuf,
        context: *mut php_stream_context,
    ) -> ::core::ffi::c_int;
    fn php_stream_locate_url_wrapper(
        path: *const ::core::ffi::c_char,
        path_for_open: *mut *const ::core::ffi::c_char,
        options: ::core::ffi::c_int,
    ) -> *mut php_stream_wrapper;
    fn php_stream_get_url_stream_wrappers_hash_global() -> *mut HashTable;
    fn php_get_stream_filters_hash_global() -> *mut HashTable;
    fn php_call_shutdown_functions();
    fn php_free_shutdown_functions();
    static mut zend_jit_startup_ok: bool;
    static mut jit_globals: zend_jit_globals;
    fn zend_jit_init();
    fn zend_jit_check_support() -> ::core::ffi::c_int;
    fn zend_jit_startup(jit_buffer: *mut ::core::ffi::c_void, size: size_t, reattached: bool);
    fn zend_jit_shutdown();
    fn zend_jit_activate();
    fn zend_jit_deactivate();
    fn zend_jit_restart();
    fn zend_jit_save_restart_point();
    static mut zend_func_info_rid: ::core::ffi::c_int;
    fn fcntl(__fd: ::core::ffi::c_int, __cmd: ::core::ffi::c_int, ...) -> ::core::ffi::c_int;
    fn waitpid(
        __pid: __pid_t,
        __stat_loc: *mut ::core::ffi::c_int,
        __options: ::core::ffi::c_int,
    ) -> __pid_t;
    fn initgroups(__user: *const ::core::ffi::c_char, __group: __gid_t) -> ::core::ffi::c_int;
    fn mmap(
        __addr: *mut ::core::ffi::c_void,
        __len: size_t,
        __prot: ::core::ffi::c_int,
        __flags: ::core::ffi::c_int,
        __fd: ::core::ffi::c_int,
        __offset: __off_t,
    ) -> *mut ::core::ffi::c_void;
    fn munmap(__addr: *mut ::core::ffi::c_void, __len: size_t) -> ::core::ffi::c_int;
    fn mprotect(
        __addr: *mut ::core::ffi::c_void,
        __len: size_t,
        __prot: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn madvise(
        __addr: *mut ::core::ffi::c_void,
        __len: size_t,
        __advice: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    static mut zend_compile_file: Option<
        unsafe extern "C" fn(*mut zend_file_handle, ::core::ffi::c_int) -> *mut zend_op_array,
    >;
    fn init_op_array(
        op_array: *mut zend_op_array,
        type_0: uint8_t,
        initial_ops_size: ::core::ffi::c_int,
    );
    fn destroy_op_array(op_array: *mut zend_op_array);
    fn zend_user_exception_handler();
    fn zend_is_auto_global(name: *mut zend_string) -> bool;
    fn zend_file_cache_script_store(
        script: *mut zend_persistent_script,
        in_shm: bool,
    ) -> ::core::ffi::c_int;
    fn zend_file_cache_script_load(
        file_handle: *mut zend_file_handle,
    ) -> *mut zend_persistent_script;
    fn zend_file_cache_invalidate(full_path: *mut zend_string);
}
pub type size_t = usize;
pub type __uint8_t = u8;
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
pub type __pid_t = ::core::ffi::c_int;
pub type __clock_t = ::core::ffi::c_long;
pub type __time_t = ::core::ffi::c_long;
pub type __useconds_t = ::core::ffi::c_uint;
pub type __blksize_t = ::core::ffi::c_long;
pub type __blkcnt_t = ::core::ffi::c_long;
pub type __syscall_slong_t = ::core::ffi::c_long;
pub type gid_t = __gid_t;
pub type uid_t = __uid_t;
pub type pid_t = __pid_t;
pub type ssize_t = isize;
pub type time_t = __time_t;
pub type int32_t = __int32_t;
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
pub type uintptr_t = usize;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _IO_FILE {
    pub _flags: ::core::ffi::c_int,
    pub _IO_read_ptr: *mut ::core::ffi::c_char,
    pub _IO_read_end: *mut ::core::ffi::c_char,
    pub _IO_read_base: *mut ::core::ffi::c_char,
    pub _IO_write_base: *mut ::core::ffi::c_char,
    pub _IO_write_ptr: *mut ::core::ffi::c_char,
    pub _IO_write_end: *mut ::core::ffi::c_char,
    pub _IO_buf_base: *mut ::core::ffi::c_char,
    pub _IO_buf_end: *mut ::core::ffi::c_char,
    pub _IO_save_base: *mut ::core::ffi::c_char,
    pub _IO_backup_base: *mut ::core::ffi::c_char,
    pub _IO_save_end: *mut ::core::ffi::c_char,
    pub _markers: *mut _IO_marker,
    pub _chain: *mut _IO_FILE,
    pub _fileno: ::core::ffi::c_int,
    pub _flags2: ::core::ffi::c_int,
    pub _old_offset: __off_t,
    pub _cur_column: ::core::ffi::c_ushort,
    pub _vtable_offset: ::core::ffi::c_schar,
    pub _shortbuf: [::core::ffi::c_char; 1],
    pub _lock: *mut ::core::ffi::c_void,
    pub _offset: __off64_t,
    pub _codecvt: *mut _IO_codecvt,
    pub _wide_data: *mut _IO_wide_data,
    pub _freeres_list: *mut _IO_FILE,
    pub _freeres_buf: *mut ::core::ffi::c_void,
    pub __pad5: size_t,
    pub _mode: ::core::ffi::c_int,
    pub _unused2: [::core::ffi::c_char; 20],
}
pub type _IO_lock_t = ();
pub type FILE = _IO_FILE;
pub type Elf64_Addr = uint64_t;
pub type Elf64_Xword = uint64_t;
pub type zend_long = int64_t;
pub type zend_ulong = uint64_t;
pub type zend_off_t = int64_t;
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
pub type __sigval_t = sigval;
#[derive(Copy, Clone)]
#[repr(C)]
pub union sigval {
    pub sival_int: ::core::ffi::c_int,
    pub sival_ptr: *mut ::core::ffi::c_void,
}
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
pub type zend_string_init_existing_interned_func_t =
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
pub type bucket_compare_func_t =
    Option<unsafe extern "C" fn(*mut Bucket, *mut Bucket) -> ::core::ffi::c_int>;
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
pub type zend_stream_fsizer_t = Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> size_t>;
pub type zend_stream_reader_t = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_char, size_t) -> ssize_t,
>;
pub type zend_stream_closer_t = Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>;
pub type C2RustUnnamed_15 = ::core::ffi::c_uint;
pub const ZEND_HANDLE_STREAM: C2RustUnnamed_15 = 2;
pub const ZEND_HANDLE_FP: C2RustUnnamed_15 = 1;
pub const ZEND_HANDLE_FILENAME: C2RustUnnamed_15 = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_stream {
    pub handle: *mut ::core::ffi::c_void,
    pub isatty: ::core::ffi::c_int,
    pub reader: zend_stream_reader_t,
    pub fsizer: zend_stream_fsizer_t,
    pub closer: zend_stream_closer_t,
}
pub type zend_stream = _zend_stream;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_file_handle {
    pub handle: C2RustUnnamed_16,
    pub filename: *mut zend_string,
    pub opened_path: *mut zend_string,
    pub type_0: uint8_t,
    pub primary_script: bool,
    pub in_list: bool,
    pub buf: *mut ::core::ffi::c_char,
    pub len: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_16 {
    pub fp: *mut FILE,
    pub stream: zend_stream,
}
pub type zend_file_handle = _zend_file_handle;
pub type zend_stat_t = stat;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct siginfo_t {
    pub si_signo: ::core::ffi::c_int,
    pub si_errno: ::core::ffi::c_int,
    pub si_code: ::core::ffi::c_int,
    pub __pad0: ::core::ffi::c_int,
    pub _sifields: C2RustUnnamed_17,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_17 {
    pub _pad: [::core::ffi::c_int; 28],
    pub _kill: C2RustUnnamed_26,
    pub _timer: C2RustUnnamed_25,
    pub _rt: C2RustUnnamed_24,
    pub _sigchld: C2RustUnnamed_23,
    pub _sigfault: C2RustUnnamed_20,
    pub _sigpoll: C2RustUnnamed_19,
    pub _sigsys: C2RustUnnamed_18,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_18 {
    pub _call_addr: *mut ::core::ffi::c_void,
    pub _syscall: ::core::ffi::c_int,
    pub _arch: ::core::ffi::c_uint,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_19 {
    pub si_band: ::core::ffi::c_long,
    pub si_fd: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_20 {
    pub si_addr: *mut ::core::ffi::c_void,
    pub si_addr_lsb: ::core::ffi::c_short,
    pub _bounds: C2RustUnnamed_21,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_21 {
    pub _addr_bnd: C2RustUnnamed_22,
    pub _pkey: __uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_22 {
    pub _lower: *mut ::core::ffi::c_void,
    pub _upper: *mut ::core::ffi::c_void,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_23 {
    pub si_pid: __pid_t,
    pub si_uid: __uid_t,
    pub si_status: ::core::ffi::c_int,
    pub si_utime: __clock_t,
    pub si_stime: __clock_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_24 {
    pub si_pid: __pid_t,
    pub si_uid: __uid_t,
    pub si_sigval: __sigval_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_25 {
    pub si_tid: ::core::ffi::c_int,
    pub si_overrun: ::core::ffi::c_int,
    pub si_sigval: __sigval_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_26 {
    pub si_pid: __pid_t,
    pub si_uid: __uid_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_signal_entry_t {
    pub flags: ::core::ffi::c_int,
    pub handler: *mut ::core::ffi::c_void,
}
pub type zend_signal_entry_t = _zend_signal_entry_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_signal_t {
    pub signo: ::core::ffi::c_int,
    pub siginfo: *mut siginfo_t,
    pub context: *mut ::core::ffi::c_void,
}
pub type zend_signal_t = _zend_signal_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_signal_queue_t {
    pub zend_signal: zend_signal_t,
    pub next: *mut _zend_signal_queue_t,
}
pub type zend_signal_queue_t = _zend_signal_queue_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_signal_globals_t {
    pub depth: ::core::ffi::c_int,
    pub blocked: ::core::ffi::c_int,
    pub running: ::core::ffi::c_int,
    pub active: ::core::ffi::c_int,
    pub check: bool,
    pub reset: bool,
    pub handlers: [zend_signal_entry_t; 65],
    pub pstorage: [zend_signal_queue_t; 64],
    pub phead: *mut zend_signal_queue_t,
    pub ptail: *mut zend_signal_queue_t,
    pub pavail: *mut zend_signal_queue_t,
}
pub type zend_signal_globals_t = _zend_signal_globals_t;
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
pub type zend_objects_store = _zend_objects_store;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_objects_store {
    pub object_buckets: *mut *mut zend_object,
    pub top: uint32_t,
    pub size: uint32_t,
    pub free_list_head: ::core::ffi::c_int,
}
pub type zend_executor_globals = _zend_executor_globals;
pub type zend_auto_global_callback = Option<unsafe extern "C" fn(*mut zend_string) -> bool>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_auto_global {
    pub name: *mut zend_string,
    pub auto_global_callback: zend_auto_global_callback,
    pub jit: bool,
    pub armed: bool,
}
pub type zend_auto_global = _zend_auto_global;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct passwd {
    pub pw_name: *mut ::core::ffi::c_char,
    pub pw_passwd: *mut ::core::ffi::c_char,
    pub pw_uid: __uid_t,
    pub pw_gid: __gid_t,
    pub pw_gecos: *mut ::core::ffi::c_char,
    pub pw_dir: *mut ::core::ffi::c_char,
    pub pw_shell: *mut ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream {
    pub ops: *const php_stream_ops,
    pub abstract_0: *mut ::core::ffi::c_void,
    pub readfilters: php_stream_filter_chain,
    pub writefilters: php_stream_filter_chain,
    pub wrapper: *mut php_stream_wrapper,
    pub wrapperthis: *mut ::core::ffi::c_void,
    pub wrapperdata: zval,
                                    pub is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error:
        [u8; 2],
    pub mode: [::core::ffi::c_char; 16],
    pub flags: uint32_t,
    pub res: *mut zend_resource,
    pub stdiocast: *mut FILE,
    pub orig_path: *mut ::core::ffi::c_char,
    pub ctx: *mut zend_resource,
    pub position: zend_off_t,
    pub readbuf: *mut ::core::ffi::c_uchar,
    pub readbuflen: size_t,
    pub readpos: zend_off_t,
    pub writepos: zend_off_t,
    pub chunk_size: size_t,
    pub enclosing_stream: *mut _php_stream,
}
pub type php_stream_wrapper = _php_stream_wrapper;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_wrapper {
    pub wops: *const php_stream_wrapper_ops,
    pub abstract_0: *mut ::core::ffi::c_void,
    pub is_url: ::core::ffi::c_int,
}
pub type php_stream_wrapper_ops = _php_stream_wrapper_ops;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_wrapper_ops {
    pub stream_opener: Option<
        unsafe extern "C" fn(
            *mut php_stream_wrapper,
            *const ::core::ffi::c_char,
            *const ::core::ffi::c_char,
            ::core::ffi::c_int,
            *mut *mut zend_string,
            *mut php_stream_context,
        ) -> *mut php_stream,
    >,
    pub stream_closer: Option<
        unsafe extern "C" fn(*mut php_stream_wrapper, *mut php_stream) -> ::core::ffi::c_int,
    >,
    pub stream_stat: Option<
        unsafe extern "C" fn(
            *mut php_stream_wrapper,
            *mut php_stream,
            *mut php_stream_statbuf,
        ) -> ::core::ffi::c_int,
    >,
    pub url_stat: Option<
        unsafe extern "C" fn(
            *mut php_stream_wrapper,
            *const ::core::ffi::c_char,
            ::core::ffi::c_int,
            *mut php_stream_statbuf,
            *mut php_stream_context,
        ) -> ::core::ffi::c_int,
    >,
    pub dir_opener: Option<
        unsafe extern "C" fn(
            *mut php_stream_wrapper,
            *const ::core::ffi::c_char,
            *const ::core::ffi::c_char,
            ::core::ffi::c_int,
            *mut *mut zend_string,
            *mut php_stream_context,
        ) -> *mut php_stream,
    >,
    pub label: *const ::core::ffi::c_char,
    pub unlink: Option<
        unsafe extern "C" fn(
            *mut php_stream_wrapper,
            *const ::core::ffi::c_char,
            ::core::ffi::c_int,
            *mut php_stream_context,
        ) -> ::core::ffi::c_int,
    >,
    pub rename: Option<
        unsafe extern "C" fn(
            *mut php_stream_wrapper,
            *const ::core::ffi::c_char,
            *const ::core::ffi::c_char,
            ::core::ffi::c_int,
            *mut php_stream_context,
        ) -> ::core::ffi::c_int,
    >,
    pub stream_mkdir: Option<
        unsafe extern "C" fn(
            *mut php_stream_wrapper,
            *const ::core::ffi::c_char,
            ::core::ffi::c_int,
            ::core::ffi::c_int,
            *mut php_stream_context,
        ) -> ::core::ffi::c_int,
    >,
    pub stream_rmdir: Option<
        unsafe extern "C" fn(
            *mut php_stream_wrapper,
            *const ::core::ffi::c_char,
            ::core::ffi::c_int,
            *mut php_stream_context,
        ) -> ::core::ffi::c_int,
    >,
    pub stream_metadata: Option<
        unsafe extern "C" fn(
            *mut php_stream_wrapper,
            *const ::core::ffi::c_char,
            ::core::ffi::c_int,
            *mut ::core::ffi::c_void,
            *mut php_stream_context,
        ) -> ::core::ffi::c_int,
    >,
}
pub type php_stream_context = _php_stream_context;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_context {
    pub notifier: *mut php_stream_notifier,
    pub options: zval,
    pub res: *mut zend_resource,
}
pub type php_stream_notifier = _php_stream_notifier;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_notifier {
    pub func: php_stream_notification_func,
    pub dtor: Option<unsafe extern "C" fn(*mut php_stream_notifier) -> ()>,
    pub ptr: *mut ::core::ffi::c_void,
    pub mask: ::core::ffi::c_int,
    pub progress: size_t,
    pub progress_max: size_t,
}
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_statbuf {
    pub sb: zend_stat_t,
}
pub type php_stream_filter_chain = _php_stream_filter_chain;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_filter_chain {
    pub head: *mut php_stream_filter,
    pub tail: *mut php_stream_filter,
    pub stream: *mut php_stream,
}
pub type php_stream_filter = _php_stream_filter;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_filter {
    pub fops: *const php_stream_filter_ops,
    pub abstract_0: zval,
    pub next: *mut php_stream_filter,
    pub prev: *mut php_stream_filter,
    pub is_persistent: ::core::ffi::c_int,
    pub chain: *mut php_stream_filter_chain,
    pub buffer: php_stream_bucket_brigade,
    pub res: *mut zend_resource,
}
pub type php_stream_bucket_brigade = _php_stream_bucket_brigade;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_bucket_brigade {
    pub head: *mut php_stream_bucket,
    pub tail: *mut php_stream_bucket,
}
pub type php_stream_bucket = _php_stream_bucket;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_bucket {
    pub next: *mut php_stream_bucket,
    pub prev: *mut php_stream_bucket,
    pub brigade: *mut php_stream_bucket_brigade,
    pub buf: *mut ::core::ffi::c_char,
    pub buflen: size_t,
    pub own_buf: bool,
    pub is_persistent: bool,
    pub refcount: ::core::ffi::c_int,
}
pub type php_stream_filter_ops = _php_stream_filter_ops;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_filter_ops {
    pub filter: Option<
        unsafe extern "C" fn(
            *mut php_stream,
            *mut php_stream_filter,
            *mut php_stream_bucket_brigade,
            *mut php_stream_bucket_brigade,
            *mut size_t,
            ::core::ffi::c_int,
        ) -> php_stream_filter_status_t,
    >,
    pub dtor: Option<unsafe extern "C" fn(*mut php_stream_filter) -> ()>,
    pub label: *const ::core::ffi::c_char,
}
pub type php_stream_filter_status_t = ::core::ffi::c_uint;
pub const PSFS_PASS_ON: php_stream_filter_status_t = 2;
pub const PSFS_FEED_ME: php_stream_filter_status_t = 1;
pub const PSFS_ERR_FATAL: php_stream_filter_status_t = 0;
pub type php_stream_ops = _php_stream_ops;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_ops {
    pub write: Option<
        unsafe extern "C" fn(*mut php_stream, *const ::core::ffi::c_char, size_t) -> ssize_t,
    >,
    pub read:
        Option<unsafe extern "C" fn(*mut php_stream, *mut ::core::ffi::c_char, size_t) -> ssize_t>,
    pub close:
        Option<unsafe extern "C" fn(*mut php_stream, ::core::ffi::c_int) -> ::core::ffi::c_int>,
    pub flush: Option<unsafe extern "C" fn(*mut php_stream) -> ::core::ffi::c_int>,
    pub label: *const ::core::ffi::c_char,
    pub seek: Option<
        unsafe extern "C" fn(
            *mut php_stream,
            zend_off_t,
            ::core::ffi::c_int,
            *mut zend_off_t,
        ) -> ::core::ffi::c_int,
    >,
    pub cast: Option<
        unsafe extern "C" fn(
            *mut php_stream,
            ::core::ffi::c_int,
            *mut *mut ::core::ffi::c_void,
        ) -> ::core::ffi::c_int,
    >,
    pub stat: Option<
        unsafe extern "C" fn(*mut php_stream, *mut php_stream_statbuf) -> ::core::ffi::c_int,
    >,
    pub set_option: Option<
        unsafe extern "C" fn(
            *mut php_stream,
            ::core::ffi::c_int,
            ::core::ffi::c_int,
            *mut ::core::ffi::c_void,
        ) -> ::core::ffi::c_int,
    >,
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
pub type zend_extension = _zend_extension;
pub type startup_func_t = Option<unsafe extern "C" fn(*mut zend_extension) -> ::core::ffi::c_int>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_script {
    pub filename: *mut zend_string,
    pub main_op_array: zend_op_array,
    pub function_table: HashTable,
    pub class_table: HashTable,
}
pub type zend_script = _zend_script;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_accel_hash_entry {
    pub hash_value: zend_ulong,
    pub key: *mut zend_string,
    pub next: *mut zend_accel_hash_entry,
    /* Tagged pointer: bit 0 (ZEND_ACCEL_HASH_INDIRECT) selects an
     * indirect entry; otherwise a script. Published/consumed with
     * atomic release/acquire (zend_accelerator_hash.h, gh24319). */
    pub data: uintptr_t,
}
pub type zend_accel_hash_entry = _zend_accel_hash_entry;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_accel_hash {
    /* Bucket heads are untagged entry addresses. */
    pub hash_table: *mut uintptr_t,
    pub hash_entries: *mut zend_accel_hash_entry,
    pub num_entries: uint32_t,
    pub max_num_entries: uint32_t,
    pub num_direct_entries: uint32_t,
}
pub type zend_accel_hash = _zend_accel_hash;
// zend_accelerator_hash.h (gh24319): entry.data is a tagged
// uintptr_t; bit 0 set means indirect (points at another entry,
// tag cleared), clear means a direct script pointer. Readers do
// not take the writer lock, so the pointer and its kind are
// published together with atomic release/acquire on the slot.
// Slots are 8-byte aligned (hash_table from zend_shared_alloc;
// entry is 32 bytes with data at offset 24), as AtomicUsize
// requires. Static-inline helpers are copied per translation
// unit, as upstream.
pub const ZEND_ACCEL_HASH_INDIRECT: uintptr_t = 1;
#[inline(always)]
unsafe extern "C" fn zend_atomic_load_acquire_uintptr(
    mut ptr: *const uintptr_t,
) -> uintptr_t {
    return ::core::sync::atomic::AtomicUsize::from_ptr(ptr as *mut usize)
        .load(::core::sync::atomic::Ordering::Acquire);
}
#[inline(always)]
unsafe extern "C" fn zend_accel_hash_load_data(
    mut entry: *const zend_accel_hash_entry,
) -> uintptr_t {
    return zend_atomic_load_acquire_uintptr(&raw const (*entry).data);
}
#[inline(always)]
unsafe extern "C" fn zend_accel_hash_indirect_target(
    mut data: uintptr_t,
) -> *mut zend_accel_hash_entry {
    debug_assert!(php_zend_type_core::flags_any_set(data, ZEND_ACCEL_HASH_INDIRECT));
    return (data & !ZEND_ACCEL_HASH_INDIRECT) as *mut zend_accel_hash_entry;
}
/* An entry returned by find_entry() can become indirect before
 * the caller uses it. Resolve each atomically loaded value,
 * including newly formed chains. */
#[inline(always)]
unsafe extern "C" fn zend_accel_hash_entry_data(
    mut entry: *const zend_accel_hash_entry,
) -> *mut ::core::ffi::c_void {
    loop {
        let data: uintptr_t = zend_accel_hash_load_data(entry);
        if php_zend_type_core::flags_are_clear(data, ZEND_ACCEL_HASH_INDIRECT) {
            return data as *mut ::core::ffi::c_void;
        }
        entry = zend_accel_hash_indirect_target(data);
    }
}
pub type accel_time_t = time_t;
pub type _zend_accel_restart_reason = ::core::ffi::c_uint;
pub const ACCEL_RESTART_USER: _zend_accel_restart_reason = 2;
pub const ACCEL_RESTART_HASH: _zend_accel_restart_reason = 1;
pub const ACCEL_RESTART_OOM: _zend_accel_restart_reason = 0;
pub type zend_accel_restart_reason = _zend_accel_restart_reason;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_early_binding {
    pub lcname: *mut zend_string,
    pub rtd_key: *mut zend_string,
    pub lc_parent_name: *mut zend_string,
    pub cache_slot: uint32_t,
}
pub type zend_early_binding = _zend_early_binding;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_persistent_script {
    pub script: zend_script,
    pub compiler_halt_offset: zend_long,
    pub ping_auto_globals_mask: ::core::ffi::c_int,
    pub timestamp: accel_time_t,
    pub corrupted: bool,
    pub is_phar: bool,
    pub empty: bool,
    pub num_warnings: uint32_t,
    pub num_early_bindings: uint32_t,
    pub warnings: *mut *mut zend_error_info,
    pub early_bindings: *mut zend_early_binding,
    pub mem: *mut ::core::ffi::c_void,
    pub size: size_t,
    pub dynamic_members: zend_persistent_script_dynamic_members,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct zend_persistent_script_dynamic_members {
    pub last_used: time_t,
    pub hits: zend_ulong,
    pub memory_consumption: ::core::ffi::c_uint,
    pub revalidate: time_t,
}
pub type zend_persistent_script = _zend_persistent_script;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_accel_directives {
    pub memory_consumption: zend_long,
    pub max_accelerated_files: zend_long,
    pub max_wasted_percentage: ::core::ffi::c_double,
    pub user_blacklist_filename: *mut ::core::ffi::c_char,
    pub force_restart_timeout: zend_long,
    pub use_cwd: bool,
    pub ignore_dups: bool,
    pub validate_timestamps: bool,
    pub revalidate_path: bool,
    pub save_comments: bool,
    pub record_warnings: bool,
    pub protect_memory: bool,
    pub file_override_enabled: bool,
    pub enable_cli: bool,
    pub validate_permission: bool,
    pub validate_root: bool,
    pub revalidate_freq: zend_ulong,
    pub file_update_protection: zend_ulong,
    pub error_log: *mut ::core::ffi::c_char,
    pub memory_model: *mut ::core::ffi::c_char,
    pub log_verbosity_level: zend_long,
    pub optimization_level: zend_long,
    pub opt_debug_level: zend_long,
    pub max_file_size: zend_long,
    pub interned_strings_buffer: zend_long,
    pub restrict_api: *mut ::core::ffi::c_char,
    pub lockfile_path: *mut ::core::ffi::c_char,
    pub file_cache: *mut ::core::ffi::c_char,
    pub file_cache_read_only: bool,
    pub file_cache_only: bool,
    pub file_cache_consistency_checks: bool,
    pub huge_code_pages: bool,
    pub preload: *mut ::core::ffi::c_char,
    pub preload_user: *mut ::core::ffi::c_char,
}
pub type zend_accel_directives = _zend_accel_directives;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_accel_globals {
    pub counted: bool,
    pub enabled: bool,
    pub locked: bool,
    pub accelerator_enabled: bool,
    pub pcre_reseted: bool,
    pub accel_directives: zend_accel_directives,
    pub cwd: *mut zend_string,
    pub include_path: *mut zend_string,
    pub include_path_key: [::core::ffi::c_char; 32],
    pub cwd_key: [::core::ffi::c_char; 32],
    pub include_path_key_len: ::core::ffi::c_int,
    pub include_path_check: bool,
    pub cwd_key_len: ::core::ffi::c_int,
    pub cwd_check: bool,
    pub auto_globals_mask: ::core::ffi::c_int,
    pub request_time: time_t,
    pub last_restart_time: time_t,
    pub xlat_table: HashTable,
    pub root_hash: zend_ulong,
    pub preloaded_internal_run_time_cache: *mut ::core::ffi::c_void,
    pub preloaded_internal_run_time_cache_size: size_t,
    pub preloading: bool,
    pub mem: *mut ::core::ffi::c_void,
    pub current_persistent_script: *mut zend_persistent_script,
    pub cache_opline: *const zend_op,
    pub cache_persistent_script: *mut zend_persistent_script,
    pub key: *mut zend_string,
    pub pending_ce_cache: *mut HashTable,
}
pub type zend_accel_globals = _zend_accel_globals;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_string_table {
    pub nTableMask: uint32_t,
    pub nNumOfElements: uint32_t,
    pub start: *mut zend_string,
    pub top: *mut zend_string,
    pub end: *mut zend_string,
    pub saved_top: *mut zend_string,
}
pub type zend_string_table = _zend_string_table;
pub type zend_string_table_pos_t = uint32_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_accel_shared_globals {
    pub hits: zend_ulong,
    pub misses: zend_ulong,
    pub blacklist_misses: zend_ulong,
    pub oom_restarts: zend_ulong,
    pub hash_restarts: zend_ulong,
    pub manual_restarts: zend_ulong,
    pub hash: zend_accel_hash,
    pub map_ptr_last: size_t,
    pub map_ptr_static_last: size_t,
    pub start_time: time_t,
    pub last_restart_time: time_t,
    pub force_restart_time: time_t,
    pub accelerator_enabled: bool,
    pub restart_pending: bool,
    pub restart_reason: zend_accel_restart_reason,
    pub cache_status_before_restart: bool,
    pub restart_in_progress: bool,
    pub jit_counters_stopped: bool,
    pub preload_script: *mut zend_persistent_script,
    pub saved_scripts: *mut *mut zend_persistent_script,
    pub uninitialized_bucket: [uint32_t; 2],
    pub jit_dirty_func_infos: *mut ::core::ffi::c_void,
    pub jit_traces: *mut ::core::ffi::c_void,
    pub jit_exit_groups: *mut *const ::core::ffi::c_void,
    pub interned_strings: zend_string_table,
}
pub type zend_accel_shared_globals = _zend_accel_shared_globals;
pub type zend_jit_globals = _zend_jit_globals;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_jit_globals {
    pub enabled: bool,
    pub on: bool,
    pub trigger: uint8_t,
    pub opt_level: uint8_t,
    pub opt_flags: uint32_t,
    pub options: *const ::core::ffi::c_char,
    pub buffer_size: zend_long,
    pub debug: zend_long,
    pub bisect_limit: zend_long,
    pub prof_threshold: ::core::ffi::c_double,
    pub max_root_traces: zend_long,
    pub max_side_traces: zend_long,
    pub max_exit_counters: zend_long,
    pub hot_loop: zend_long,
    pub hot_func: zend_long,
    pub hot_return: zend_long,
    pub hot_side_exit: zend_long,
    pub blacklist_root_trace: zend_long,
    pub blacklist_side_trace: zend_long,
    pub max_loop_unrolls: zend_long,
    pub max_recursive_calls: zend_long,
    pub max_recursive_returns: zend_long,
    pub max_polymorphic_calls: zend_long,
    pub max_trace_length: zend_long,
    pub symbols: *mut zend_sym_node,
    pub tracing: bool,
    pub current_trace: *mut zend_jit_trace_rec,
    pub current_frame: *mut zend_jit_trace_stack_frame,
    pub bad_root_cache_opline: [*const zend_op; 64],
    pub bad_root_cache_count: [uint8_t; 64],
    pub bad_root_cache_stop: [uint8_t; 64],
    pub bad_root_slot: uint32_t,
    pub exit_counters: *mut uint8_t,
}
pub type zend_jit_trace_stack_frame = _zend_jit_trace_stack_frame;
pub type zend_jit_trace_rec = _zend_jit_trace_rec;
pub type zend_sym_node = _sym_node;
pub type align_test = _align_test;
#[derive(Copy, Clone)]
#[repr(C)]
pub union _align_test {
    pub ptr: *mut ::core::ffi::c_void,
    pub dbl: ::core::ffi::c_double,
    pub lng: zend_long,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct flock {
    pub l_type: ::core::ffi::c_short,
    pub l_whence: ::core::ffi::c_short,
    pub l_start: __off_t,
    pub l_len: __off_t,
    pub l_pid: __pid_t,
}
pub type sapi_module_struct = _sapi_module_struct;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _sapi_module_struct {
    pub name: *mut ::core::ffi::c_char,
    pub pretty_name: *mut ::core::ffi::c_char,
    pub startup: Option<unsafe extern "C" fn(*mut _sapi_module_struct) -> ::core::ffi::c_int>,
    pub shutdown: Option<unsafe extern "C" fn(*mut _sapi_module_struct) -> ::core::ffi::c_int>,
    pub activate: Option<unsafe extern "C" fn() -> ::core::ffi::c_int>,
    pub deactivate: Option<unsafe extern "C" fn() -> ::core::ffi::c_int>,
    pub ub_write: Option<unsafe extern "C" fn(*const ::core::ffi::c_char, size_t) -> size_t>,
    pub flush: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
    pub get_stat: Option<unsafe extern "C" fn() -> *mut zend_stat_t>,
    pub getenv: Option<
        unsafe extern "C" fn(*const ::core::ffi::c_char, size_t) -> *mut ::core::ffi::c_char,
    >,
    pub sapi_error:
        Option<unsafe extern "C" fn(::core::ffi::c_int, *const ::core::ffi::c_char, ...) -> ()>,
    pub header_handler: Option<
        unsafe extern "C" fn(
            *mut sapi_header_struct,
            sapi_header_op_enum,
            *mut sapi_headers_struct,
        ) -> ::core::ffi::c_int,
    >,
    pub send_headers: Option<unsafe extern "C" fn(*mut sapi_headers_struct) -> ::core::ffi::c_int>,
    pub send_header:
        Option<unsafe extern "C" fn(*mut sapi_header_struct, *mut ::core::ffi::c_void) -> ()>,
    pub read_post: Option<unsafe extern "C" fn(*mut ::core::ffi::c_char, size_t) -> size_t>,
    pub read_cookies: Option<unsafe extern "C" fn() -> *mut ::core::ffi::c_char>,
    pub register_server_variables: Option<unsafe extern "C" fn(*mut zval) -> ()>,
    pub log_message:
        Option<unsafe extern "C" fn(*const ::core::ffi::c_char, ::core::ffi::c_int) -> ()>,
    pub get_request_time: Option<unsafe extern "C" fn(*mut ::core::ffi::c_double) -> zend_result>,
    pub terminate_process: Option<unsafe extern "C" fn() -> ()>,
    pub php_ini_path_override: *mut ::core::ffi::c_char,
    pub default_post_reader: Option<unsafe extern "C" fn() -> ()>,
    pub treat_data:
        Option<unsafe extern "C" fn(::core::ffi::c_int, *mut ::core::ffi::c_char, *mut zval) -> ()>,
    pub executable_location: *mut ::core::ffi::c_char,
    pub php_ini_ignore: ::core::ffi::c_int,
    pub php_ini_ignore_cwd: ::core::ffi::c_int,
    pub get_fd: Option<unsafe extern "C" fn(*mut ::core::ffi::c_int) -> ::core::ffi::c_int>,
    pub force_http_10: Option<unsafe extern "C" fn() -> ::core::ffi::c_int>,
    pub get_target_uid: Option<unsafe extern "C" fn(*mut uid_t) -> ::core::ffi::c_int>,
    pub get_target_gid: Option<unsafe extern "C" fn(*mut gid_t) -> ::core::ffi::c_int>,
    pub input_filter: Option<
        unsafe extern "C" fn(
            ::core::ffi::c_int,
            *const ::core::ffi::c_char,
            *mut *mut ::core::ffi::c_char,
            size_t,
            *mut size_t,
        ) -> ::core::ffi::c_uint,
    >,
    pub ini_defaults: Option<unsafe extern "C" fn(*mut HashTable) -> ()>,
    pub phpinfo_as_text: ::core::ffi::c_int,
    pub ini_entries: *const ::core::ffi::c_char,
    pub additional_functions: *const zend_function_entry,
    pub input_filter_init: Option<unsafe extern "C" fn() -> ::core::ffi::c_uint>,
    pub pre_request_init: Option<unsafe extern "C" fn() -> ::core::ffi::c_int>,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sapi_header_struct {
    pub header: *mut ::core::ffi::c_char,
    pub header_len: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sapi_headers_struct {
    pub headers: zend_llist,
    pub http_response_code: ::core::ffi::c_int,
    pub send_default_content_type: ::core::ffi::c_uchar,
    pub mimetype: *mut ::core::ffi::c_char,
    pub http_status_line: *mut ::core::ffi::c_char,
}
pub type sapi_header_op_enum = ::core::ffi::c_uint;
pub const SAPI_HEADER_SET_STATUS: sapi_header_op_enum = 5;
pub const SAPI_HEADER_DELETE_ALL: sapi_header_op_enum = 4;
pub const SAPI_HEADER_DELETE_PREFIX: sapi_header_op_enum = 3;
pub const SAPI_HEADER_DELETE: sapi_header_op_enum = 2;
pub const SAPI_HEADER_ADD: sapi_header_op_enum = 1;
pub const SAPI_HEADER_REPLACE: sapi_header_op_enum = 0;
pub type zend_call_info = _zend_call_info;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_call_info {
    pub caller_op_array: *mut zend_op_array,
    pub caller_init_opline: *mut zend_op,
    pub caller_call_opline: *mut zend_op,
    pub callee_func: *mut zend_function,
    pub next_caller: *mut zend_call_info,
    pub next_callee: *mut zend_call_info,
    pub recursive: bool,
    pub send_unpack: bool,
    pub named_args: bool,
    pub is_prototype: bool,
    pub is_frameless: bool,
    pub num_args: ::core::ffi::c_int,
    pub arg_info: [zend_send_arg_info; 1],
}
pub type zend_send_arg_info = _zend_send_arg_info;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_send_arg_info {
    pub opline: *mut zend_op,
}
pub type zend_func_info = _zend_func_info;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_func_info {
    pub num: ::core::ffi::c_int,
    pub flags: uint32_t,
    pub ssa: zend_ssa,
    pub caller_info: *mut zend_call_info,
    pub callee_info: *mut zend_call_info,
    pub call_map: *mut *mut zend_call_info,
    pub return_info: zend_ssa_var_info,
}
pub type zend_ssa_var_info = _zend_ssa_var_info;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_ssa_var_info {
    pub type_0: uint32_t,
                                    pub has_range_is_instanceof_recursive_use_as_double_delayed_fetch_this_avoid_refcounting_guarded_reference_indirect_reference:
        [u8; 1],
        pub c2rust_padding: [u8; 3],
    pub range: zend_ssa_range,
    pub ce: *mut zend_class_entry,
}
pub type zend_ssa_range = _zend_ssa_range;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_ssa_range {
    pub min: zend_long,
    pub max: zend_long,
    pub underflow: bool,
    pub overflow: bool,
}
pub type zend_ssa = _zend_ssa;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_ssa {
    pub cfg: zend_cfg,
    pub vars_count: ::core::ffi::c_int,
    pub sccs: ::core::ffi::c_int,
    pub blocks: *mut zend_ssa_block,
    pub ops: *mut zend_ssa_op,
    pub vars: *mut zend_ssa_var,
    pub var_info: *mut zend_ssa_var_info,
}
pub type zend_ssa_var = _zend_ssa_var;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_ssa_var {
    pub var: ::core::ffi::c_int,
    pub scc: ::core::ffi::c_int,
    pub definition: ::core::ffi::c_int,
    pub use_chain: ::core::ffi::c_int,
    pub definition_phi: *mut zend_ssa_phi,
    pub phi_use_chain: *mut zend_ssa_phi,
    pub sym_use_chain: *mut zend_ssa_phi,
                    pub no_val_scc_entry_alias_escape_state: [u8; 1],
        pub c2rust_padding: [u8; 7],
}
pub type zend_ssa_phi = _zend_ssa_phi;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_ssa_phi {
    pub next: *mut zend_ssa_phi,
    pub pi: ::core::ffi::c_int,
    pub constraint: zend_ssa_pi_constraint,
    pub var: ::core::ffi::c_int,
    pub ssa_var: ::core::ffi::c_int,
    pub block: ::core::ffi::c_int,
    pub has_range_constraint: bool,
    pub use_chains: *mut *mut zend_ssa_phi,
    pub sym_use_chain: *mut zend_ssa_phi,
    pub sources: *mut ::core::ffi::c_int,
}
pub type zend_ssa_pi_constraint = _zend_ssa_pi_constraint;
#[derive(Copy, Clone)]
#[repr(C)]
pub union _zend_ssa_pi_constraint {
    pub range: zend_ssa_range_constraint,
    pub type_0: zend_ssa_type_constraint,
}
pub type zend_ssa_type_constraint = _zend_ssa_type_constraint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_ssa_type_constraint {
    pub type_mask: uint32_t,
    pub ce: *mut zend_class_entry,
}
pub type zend_ssa_range_constraint = _zend_ssa_range_constraint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_ssa_range_constraint {
    pub range: zend_ssa_range,
    pub min_var: ::core::ffi::c_int,
    pub max_var: ::core::ffi::c_int,
    pub min_ssa_var: ::core::ffi::c_int,
    pub max_ssa_var: ::core::ffi::c_int,
    pub negative: zend_ssa_negative_lat,
}
pub type zend_ssa_negative_lat = _zend_ssa_negative_lat;
pub type _zend_ssa_negative_lat = ::core::ffi::c_uint;
pub const NEG_UNKNOWN: _zend_ssa_negative_lat = 5;
pub const NEG_USE_GT: _zend_ssa_negative_lat = 4;
pub const NEG_USE_LT: _zend_ssa_negative_lat = 3;
pub const NEG_INVARIANT: _zend_ssa_negative_lat = 2;
pub const NEG_INIT: _zend_ssa_negative_lat = 1;
pub const NEG_NONE: _zend_ssa_negative_lat = 0;
pub type zend_ssa_op = _zend_ssa_op;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_ssa_op {
    pub op1_use: ::core::ffi::c_int,
    pub op2_use: ::core::ffi::c_int,
    pub result_use: ::core::ffi::c_int,
    pub op1_def: ::core::ffi::c_int,
    pub op2_def: ::core::ffi::c_int,
    pub result_def: ::core::ffi::c_int,
    pub op1_use_chain: ::core::ffi::c_int,
    pub op2_use_chain: ::core::ffi::c_int,
    pub res_use_chain: ::core::ffi::c_int,
}
pub type zend_ssa_block = _zend_ssa_block;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_ssa_block {
    pub phis: *mut zend_ssa_phi,
}
pub type zend_cfg = _zend_cfg;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_cfg {
    pub blocks_count: ::core::ffi::c_int,
    pub edges_count: ::core::ffi::c_int,
    pub blocks: *mut zend_basic_block,
    pub predecessors: *mut ::core::ffi::c_int,
    pub map: *mut uint32_t,
    pub flags: uint32_t,
}
pub type zend_basic_block = _zend_basic_block;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_basic_block {
    pub successors: *mut ::core::ffi::c_int,
    pub flags: uint32_t,
    pub start: uint32_t,
    pub len: uint32_t,
    pub successors_count: ::core::ffi::c_int,
    pub predecessors_count: ::core::ffi::c_int,
    pub predecessor_offset: ::core::ffi::c_int,
    pub idom: ::core::ffi::c_int,
    pub loop_header: ::core::ffi::c_int,
    pub level: ::core::ffi::c_int,
    pub children: ::core::ffi::c_int,
    pub next_child: ::core::ffi::c_int,
    pub successors_storage: [::core::ffi::c_int; 2],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct preload_error {
    pub kind: *const ::core::ffi::c_char,
    pub name: *const ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sapi_request_info {
    pub request_method: *const ::core::ffi::c_char,
    pub query_string: *mut ::core::ffi::c_char,
    pub cookie_data: *mut ::core::ffi::c_char,
    pub content_length: zend_long,
    pub path_translated: *mut ::core::ffi::c_char,
    pub request_uri: *mut ::core::ffi::c_char,
    pub request_body: *mut _php_stream,
    pub content_type: *const ::core::ffi::c_char,
    pub headers_only: bool,
    pub no_headers: bool,
    pub headers_read: bool,
    pub post_entry: *mut sapi_post_entry,
    pub content_type_dup: *mut ::core::ffi::c_char,
    pub auth_user: *mut ::core::ffi::c_char,
    pub auth_password: *mut ::core::ffi::c_char,
    pub auth_digest: *mut ::core::ffi::c_char,
    pub argv0: *mut ::core::ffi::c_char,
    pub current_user: *mut ::core::ffi::c_char,
    pub current_user_length: ::core::ffi::c_int,
    pub argc: ::core::ffi::c_int,
    pub argv: *mut *mut ::core::ffi::c_char,
    pub proto_num: ::core::ffi::c_int,
}
pub type sapi_post_entry = _sapi_post_entry;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _sapi_post_entry {
    pub content_type: *mut ::core::ffi::c_char,
    pub content_type_len: uint32_t,
    pub post_reader: Option<unsafe extern "C" fn() -> ()>,
    pub post_handler:
        Option<unsafe extern "C" fn(*mut ::core::ffi::c_char, *mut ::core::ffi::c_void) -> ()>,
}
pub type sapi_globals_struct = _sapi_globals_struct;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _sapi_globals_struct {
    pub server_context: *mut ::core::ffi::c_void,
    pub request_info: sapi_request_info,
    pub sapi_headers: sapi_headers_struct,
    pub read_post_bytes: int64_t,
    pub post_read: ::core::ffi::c_uchar,
    pub headers_sent: ::core::ffi::c_uchar,
    pub global_stat: zend_stat_t,
    pub default_mimetype: *mut ::core::ffi::c_char,
    pub default_charset: *mut ::core::ffi::c_char,
    pub rfc1867_uploaded_files: *mut HashTable,
    pub post_max_size: zend_long,
    pub options: ::core::ffi::c_int,
    pub sapi_started: bool,
    pub global_request_time: ::core::ffi::c_double,
    pub known_post_content_types: HashTable,
    pub callback_func: zval,
    pub fci_cache: zend_fcall_info_cache,
    pub request_parse_body_context: sapi_request_parse_body_context,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sapi_request_parse_body_context {
    pub throw_exceptions: bool,
    pub options_cache: [C2RustUnnamed_27; 5],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_27 {
    pub set: bool,
    pub value: zend_long,
}
pub type zend_blacklist = _zend_blacklist;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_blacklist {
    pub entries: *mut zend_blacklist_entry,
    pub size: ::core::ffi::c_int,
    pub pos: ::core::ffi::c_int,
    pub regexp_list: *mut zend_regexp_list,
}
pub type zend_regexp_list = _zend_regexp_list;
pub type zend_blacklist_entry = _zend_blacklist_entry;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_blacklist_entry {
    pub path: *mut ::core::ffi::c_char,
    pub path_length: ::core::ffi::c_int,
    pub id: ::core::ffi::c_int,
}
pub type zend_smm_shared_globals = _zend_smm_shared_globals;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_smm_shared_globals {
    pub shared_segments: *mut *mut zend_shared_segment,
    pub shared_segments_count: ::core::ffi::c_int,
    pub shared_free: size_t,
    pub wasted_shared_memory: size_t,
    pub memory_exhausted: bool,
    pub shared_memory_state: zend_shared_memory_state,
    pub app_shared_globals: *mut ::core::ffi::c_void,
    pub reserved: *mut ::core::ffi::c_void,
    pub reserved_size: size_t,
}
pub type zend_shared_memory_state = _zend_shared_memory_state;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_shared_memory_state {
    pub positions: *mut size_t,
    pub shared_free: size_t,
}
pub type zend_shared_segment = _zend_shared_segment;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_shared_segment {
    pub size: size_t,
    pub end: size_t,
    pub pos: size_t,
    pub p: *mut ::core::ffi::c_void,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct Elf64_Shdr {
    pub sh_name: Elf64_Word,
    pub sh_type: Elf64_Word,
    pub sh_flags: Elf64_Xword,
    pub sh_addr: Elf64_Addr,
    pub sh_offset: Elf64_Off,
    pub sh_size: Elf64_Xword,
    pub sh_link: Elf64_Word,
    pub sh_info: Elf64_Word,
    pub sh_addralign: Elf64_Xword,
    pub sh_entsize: Elf64_Xword,
}
pub type Elf64_Word = uint32_t;
pub type Elf64_Off = uint64_t;
pub type Elf64_Half = uint16_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct Elf64_Ehdr {
    pub e_ident: [::core::ffi::c_uchar; 16],
    pub e_type: Elf64_Half,
    pub e_machine: Elf64_Half,
    pub e_version: Elf64_Word,
    pub e_entry: Elf64_Addr,
    pub e_phoff: Elf64_Off,
    pub e_shoff: Elf64_Off,
    pub e_flags: Elf64_Word,
    pub e_ehsize: Elf64_Half,
    pub e_phentsize: Elf64_Half,
    pub e_phnum: Elf64_Half,
    pub e_shentsize: Elf64_Half,
    pub e_shnum: Elf64_Half,
    pub e_shstrndx: Elf64_Half,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct dl_phdr_info {
    pub dlpi_addr: Elf64_Addr,
    pub dlpi_name: *const ::core::ffi::c_char,
    pub dlpi_phdr: *const Elf64_Phdr,
    pub dlpi_phnum: Elf64_Half,
    pub dlpi_adds: ::core::ffi::c_ulonglong,
    pub dlpi_subs: ::core::ffi::c_ulonglong,
    pub dlpi_tls_modid: size_t,
    pub dlpi_tls_data: *mut ::core::ffi::c_void,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct Elf64_Phdr {
    pub p_type: Elf64_Word,
    pub p_flags: Elf64_Word,
    pub p_offset: Elf64_Off,
    pub p_vaddr: Elf64_Addr,
    pub p_paddr: Elf64_Addr,
    pub p_filesz: Elf64_Xword,
    pub p_memsz: Elf64_Xword,
    pub p_align: Elf64_Xword,
}
pub type zend_pcre_globals = _zend_pcre_globals;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_pcre_globals {
    pub pcre_cache: HashTable,
    pub backtrack_limit: zend_long,
    pub recursion_limit: zend_long,
    pub jit: bool,
    pub error_code: php_pcre_error_code,
    pub unmatched_null_pair: zval,
    pub unmatched_empty_pair: zval,
    pub gctx_zmm: *mut pcre2_general_context_8,
}
pub type pcre2_general_context_8 = pcre2_real_general_context_8;
pub type php_pcre_error_code = ::core::ffi::c_uint;
pub const PHP_PCRE_JIT_STACKLIMIT_ERROR: php_pcre_error_code = 6;
pub const PHP_PCRE_BAD_UTF8_OFFSET_ERROR: php_pcre_error_code = 5;
pub const PHP_PCRE_BAD_UTF8_ERROR: php_pcre_error_code = 4;
pub const PHP_PCRE_RECURSION_LIMIT_ERROR: php_pcre_error_code = 3;
pub const PHP_PCRE_BACKTRACK_LIMIT_ERROR: php_pcre_error_code = 2;
pub const PHP_PCRE_INTERNAL_ERROR: php_pcre_error_code = 1;
pub const PHP_PCRE_NO_ERROR: php_pcre_error_code = 0;
pub const PROT_READ: ::core::ffi::c_int = 0x1 as ::core::ffi::c_int;
pub const PROT_WRITE: ::core::ffi::c_int = 0x2 as ::core::ffi::c_int;
pub const PROT_EXEC: ::core::ffi::c_int = 0x4 as ::core::ffi::c_int;
pub const MAP_PRIVATE: ::core::ffi::c_int = 0x2 as ::core::ffi::c_int;
pub const MAP_FIXED: ::core::ffi::c_int = 0x10 as ::core::ffi::c_int;
pub const MAP_ANONYMOUS: ::core::ffi::c_int = 0x20 as ::core::ffi::c_int;
pub const MADV_HUGEPAGE: ::core::ffi::c_int = 14 as ::core::ffi::c_int;
pub const MAP_HUGETLB: ::core::ffi::c_int = 0x40000 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_atomic_load_acquire_32(mut ptr: *const uint32_t) -> uint32_t {
    return ::core::sync::atomic::AtomicU32::from_ptr(ptr as *mut u32)
        .load(::core::sync::atomic::Ordering::Acquire);
}
pub const _ZEND_TYPE_NAME_BIT: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 24 as ::core::ffi::c_int;
pub const _ZEND_TYPE_LIST_BIT: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 22 as ::core::ffi::c_int;
pub const HT_INVALID_IDX: uint32_t = -(1 as ::core::ffi::c_int) as uint32_t;
pub const HT_MIN_MASK: uint32_t = -(2 as ::core::ffi::c_int) as uint32_t;
pub const IS_UNDEF: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_CONSTANT_AST: ::core::ffi::c_int = 11 as ::core::ffi::c_int;
pub const IS_INDIRECT: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
pub const IS_PTR: ::core::ffi::c_int = 13 as ::core::ffi::c_int;
pub const IS_ALIAS_PTR: ::core::ffi::c_int = 14 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_get_type(mut pz: *const zval) -> uint8_t {
    return (*pz).u1.v.type_0;
}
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
pub const IS_TYPE_REFCOUNTED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const IS_INTERNED_STRING_EX: ::core::ffi::c_int = IS_STRING;
pub const IS_STRING_EX: ::core::ffi::c_int = IS_STRING | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT;
pub const IS_STR_CLASS_NAME_MAP_PTR: ::core::ffi::c_int = GC_PROTECTED;
pub const IS_STR_INTERNED: ::core::ffi::c_int = GC_IMMUTABLE;
pub const IS_STR_PERSISTENT: ::core::ffi::c_int = GC_PERSISTENT;
pub const IS_STR_PERMANENT: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int;
pub const IS_STR_VALID_UTF8: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int;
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
unsafe extern "C" fn zend_gc_delref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_sub(1);
    return (*p).refcount;
}
pub const ZMSG_FAILED_INCLUDE_FOPEN: ::core::ffi::c_long = 1 as ::core::ffi::c_long;
pub const ZMSG_FAILED_REQUIRE_FOPEN: ::core::ffi::c_long = 2 as ::core::ffi::c_long;
pub const ZEND_NOP: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZEND_RETURN: ::core::ffi::c_int = 62 as ::core::ffi::c_int;
pub const ZEND_INCLUDE_OR_EVAL: ::core::ffi::c_int = 73 as ::core::ffi::c_int;
pub const ZEND_DECLARE_FUNCTION: ::core::ffi::c_int = 141;
pub const ZEND_DECLARE_LAMBDA_FUNCTION: ::core::ffi::c_int = 142;
pub const ZEND_DECLARE_CLASS: ::core::ffi::c_int = 144;
pub const ZEND_DECLARE_CLASS_DELAYED: ::core::ffi::c_int = 145;
pub const ZEND_HANDLE_EXCEPTION: ::core::ffi::c_int = 149 as ::core::ffi::c_int;
pub const ZEND_INI_SYSTEM: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
pub const ZEND_INI_STAGE_RUNTIME: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int;
pub const EG_FLAGS_IN_SHUTDOWN: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const ZEND_MM_ALIGNMENT_MASK: size_t = !ZEND_MM_ALIGNMENT.wrapping_sub(1 as size_t);
pub const R_OK: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const W_OK: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const X_OK: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_string_hash_val(mut s: *mut zend_string) -> zend_ulong {
    return if php_zend_type_core::value_is_nonzero((*s).h) {
        (*s).h
    } else {
        zend_string_hash_func(s)
    };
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
        && php_zend_type_core::ptr_is_absent(ret.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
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
unsafe extern "C" fn zend_string_alloc(mut len: size_t, mut persistent: bool) -> *mut zend_string {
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
    if (if 0 != 0 {
        fallible as ::core::ffi::c_int
    } else {
        1 as ::core::ffi::c_int
    }) != 0
        && php_zend_type_core::ptr_is_absent(ret.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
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
unsafe extern "C" fn zend_string_finit(
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> *mut zend_string {
    let mut ret: *mut zend_string =
        zend_string_safe_falloc(len, 1 as size_t, 0 as size_t, persistent, fallible);
    if (if 0 != 0 {
        fallible as ::core::ffi::c_int
    } else {
        1 as ::core::ffi::c_int
    }) != 0
        && php_zend_type_core::ptr_is_absent(ret.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return ::core::ptr::null_mut::<zend_string>();
    }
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
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        zend_gc_addref(&raw mut (*s).gc);
    }
    return s;
}
#[inline(always)]
unsafe extern "C" fn zend_string_free(mut s: *mut zend_string) {
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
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
#[inline(always)]
unsafe extern "C" fn zend_string_release(mut s: *mut zend_string) {
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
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
    return (*s1).len == (*s2).len && php_zend_type_core::value_is_nonzero(zend_string_equal_val(s1, s2) as ::core::ffi::c_int);
}
#[inline(always)]
unsafe extern "C" fn zend_string_equals(
    mut s1: *const zend_string,
    mut s2: *const zend_string,
) -> bool {
    return s1 == s2 || php_zend_type_core::value_is_nonzero(zend_string_equal_content(s1, s2) as ::core::ffi::c_int);
}
#[inline(always)]
unsafe extern "C" fn zend_string_starts_with_cstr(
    mut str: *const zend_string,
    mut prefix: *const ::core::ffi::c_char,
    mut prefix_length: size_t,
) -> bool {
    return (*str).len >= prefix_length
        && memcmp(
            &raw const (*str).val as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
            prefix as *const ::core::ffi::c_void,
            prefix_length,
        ) == 0;
}
#[inline(always)]
unsafe extern "C" fn zend_inline_hash_func(
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
) -> zend_ulong {
    let mut hash: zend_ulong = 5381 as zend_ulong;
    while len >= 8 as size_t {
        hash = hash
            .wrapping_mul(33 as zend_ulong)
            .wrapping_mul(33 as zend_ulong)
            .wrapping_mul(33 as zend_ulong)
            .wrapping_mul(33 as zend_ulong)
            .wrapping_add(
                ((*str.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    * 33 as ::core::ffi::c_int
                    * 33 as ::core::ffi::c_int) as ::core::ffi::c_long
                    * 33 as ::core::ffi::c_long) as zend_ulong,
            )
            .wrapping_add(
                ((*str.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    * 33 as ::core::ffi::c_int) as ::core::ffi::c_long
                    * 33 as ::core::ffi::c_long) as zend_ulong,
            )
            .wrapping_add(
                (*str.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_long
                    * 33 as ::core::ffi::c_long) as zend_ulong,
            )
            .wrapping_add(*str.offset(3 as ::core::ffi::c_int as isize) as zend_ulong);
        hash = hash
            .wrapping_mul(33 as zend_ulong)
            .wrapping_mul(33 as zend_ulong)
            .wrapping_mul(33 as zend_ulong)
            .wrapping_mul(33 as zend_ulong)
            .wrapping_add(
                ((*str.offset(4 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    * 33 as ::core::ffi::c_int
                    * 33 as ::core::ffi::c_int) as ::core::ffi::c_long
                    * 33 as ::core::ffi::c_long) as zend_ulong,
            )
            .wrapping_add(
                ((*str.offset(5 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    * 33 as ::core::ffi::c_int) as ::core::ffi::c_long
                    * 33 as ::core::ffi::c_long) as zend_ulong,
            )
            .wrapping_add(
                (*str.offset(6 as ::core::ffi::c_int as isize) as ::core::ffi::c_long
                    * 33 as ::core::ffi::c_long) as zend_ulong,
            )
            .wrapping_add(*str.offset(7 as ::core::ffi::c_int as isize) as zend_ulong);
        len = len.wrapping_sub(8 as size_t);
        str = str.offset(8 as ::core::ffi::c_int as isize);
    }
    if len >= 4 as size_t {
        hash = hash
            .wrapping_mul(33 as zend_ulong)
            .wrapping_mul(33 as zend_ulong)
            .wrapping_mul(33 as zend_ulong)
            .wrapping_mul(33 as zend_ulong)
            .wrapping_add(
                ((*str.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    * 33 as ::core::ffi::c_int
                    * 33 as ::core::ffi::c_int) as ::core::ffi::c_long
                    * 33 as ::core::ffi::c_long) as zend_ulong,
            )
            .wrapping_add(
                ((*str.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    * 33 as ::core::ffi::c_int) as ::core::ffi::c_long
                    * 33 as ::core::ffi::c_long) as zend_ulong,
            )
            .wrapping_add(
                (*str.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_long
                    * 33 as ::core::ffi::c_long) as zend_ulong,
            )
            .wrapping_add(*str.offset(3 as ::core::ffi::c_int as isize) as zend_ulong);
        len = len.wrapping_sub(4 as size_t);
        str = str.offset(4 as ::core::ffi::c_int as isize);
    }
    if len >= 2 as size_t {
        if len > 2 as size_t {
            hash = hash
                .wrapping_mul(33 as zend_ulong)
                .wrapping_mul(33 as zend_ulong)
                .wrapping_mul(33 as zend_ulong)
                .wrapping_add(
                    ((*str.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                        * 33 as ::core::ffi::c_int) as ::core::ffi::c_long
                        * 33 as ::core::ffi::c_long) as zend_ulong,
                )
                .wrapping_add(
                    (*str.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_long
                        * 33 as ::core::ffi::c_long) as zend_ulong,
                )
                .wrapping_add(*str.offset(2 as ::core::ffi::c_int as isize) as zend_ulong);
        } else {
            hash = hash
                .wrapping_mul(33 as zend_ulong)
                .wrapping_mul(33 as zend_ulong)
                .wrapping_add(
                    (*str.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_long
                        * 33 as ::core::ffi::c_long) as zend_ulong,
                )
                .wrapping_add(*str.offset(1 as ::core::ffi::c_int as isize) as zend_ulong);
        }
    } else if php_zend_type_core::value_is_nonzero(len) {
        hash = hash
            .wrapping_mul(33 as zend_ulong)
            .wrapping_add(*str as zend_ulong);
    }
    return hash | 0x8000000000000000 as zend_ulong;
}
pub const HASH_FLAG_STATIC_KEYS: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_hash_exists(mut ht: *const HashTable, mut key: *mut zend_string) -> bool {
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
unsafe extern "C" fn zend_hash_next_free_element(mut ht: *const HashTable) -> zend_long {
    return (*ht).nNextFreeElement;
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
    if php_zend_type_core::ptr_is_present(zv.is_null()) {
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
    if php_zend_type_core::ptr_is_present(zv.is_null()) {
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
    if php_zend_type_core::ptr_is_present(zv.is_null()) {
        return (*zv).value.ptr;
    } else {
        return NULL;
    };
}
#[inline(always)]
unsafe extern "C" fn _zend_hash_append_ex(
    mut ht: *mut HashTable,
    mut key: *mut zend_string,
    mut zv: *mut zval,
    mut key_guaranteed_interned: bool,
) -> *mut zval {
    let fresh0 = (*ht).nNumUsed;
    (*ht).nNumUsed = (*ht).nNumUsed.wrapping_add(1);
    let mut idx: uint32_t = fresh0;
    let mut nIndex: uint32_t = 0;
    let mut p: *mut Bucket = (*ht).c2rust_unnamed.arData.offset(idx as isize);
    let mut _z1: *mut zval = &raw mut (*p).val;
    let mut _z2: *const zval = zv;
    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
    let mut _t: uint32_t = (*_z2).u1.type_info;
    (*_z1).value.counted = _gc;
    (*_z1).u1.type_info = _t;
    if !key_guaranteed_interned
        && php_zend_type_core::flags_are_clear(zval_gc_flags((*key).gc.u.type_info), IS_STR_INTERNED as uint32_t)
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
unsafe extern "C" fn _zend_hash_append(
    mut ht: *mut HashTable,
    mut key: *mut zend_string,
    mut zv: *mut zval,
) -> *mut zval {
    return _zend_hash_append_ex(ht, key, zv, 0 as ::core::ffi::c_int != 0);
}
#[inline(always)]
unsafe extern "C" fn _zend_hash_append_ptr_ex(
    mut ht: *mut HashTable,
    mut key: *mut zend_string,
    mut ptr: *mut ::core::ffi::c_void,
    mut key_guaranteed_interned: bool,
) -> *mut zval {
    let fresh1 = (*ht).nNumUsed;
    (*ht).nNumUsed = (*ht).nNumUsed.wrapping_add(1);
    let mut idx: uint32_t = fresh1;
    let mut nIndex: uint32_t = 0;
    let mut p: *mut Bucket = (*ht).c2rust_unnamed.arData.offset(idx as isize);
    (*p).val.value.ptr = ptr;
    (*p).val.u1.type_info = IS_PTR as uint32_t;
    if !key_guaranteed_interned
        && php_zend_type_core::flags_are_clear(zval_gc_flags((*key).gc.u.type_info), IS_STR_INTERNED as uint32_t)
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
unsafe extern "C" fn zend_string_tolower(mut str: *mut zend_string) -> *mut zend_string {
    return zend_string_tolower_ex(str, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn zend_print_ulong_to_buf(
    mut buf: *mut ::core::ffi::c_char,
    mut num: zend_ulong,
) -> *mut ::core::ffi::c_char {
    // pure-Rust line: logic in forbid php-zend-numeric-core.
    let (buf_digits, start) = php_zend_numeric_core::print_ulong_to_buf(num);
    let len = 21 - start;
    let res = buf.offset(-((len - 1) as isize));
    ::core::ptr::copy_nonoverlapping(buf_digits[start..].as_ptr(), res as *mut u8, len);
    return res;
}
#[inline(always)]
unsafe extern "C" fn zend_print_long_to_buf(
    mut buf: *mut ::core::ffi::c_char,
    mut num: zend_long,
) -> *mut ::core::ffi::c_char {
    // pure-Rust line: logic in forbid php-zend-numeric-core.
    let (buf_digits, start) = php_zend_numeric_core::print_long_to_buf(num);
    let len = 21 - start;
    let res = buf.offset(-((len - 1) as isize));
    ::core::ptr::copy_nonoverlapping(buf_digits[start..].as_ptr(), res as *mut u8, len);
    return res;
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
unsafe extern "C" fn zend_arena_checkpoint(mut arena: *mut zend_arena) -> *mut ::core::ffi::c_void {
    return (*arena).ptr as *mut ::core::ffi::c_void;
}
#[inline(always)]
unsafe extern "C" fn zend_arena_release(
    mut arena_ptr: *mut *mut zend_arena,
    mut checkpoint: *mut ::core::ffi::c_void,
) {
    let mut arena: *mut zend_arena = *arena_ptr;
    while (checkpoint as *mut ::core::ffi::c_char > (*arena).end) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
        || (checkpoint as *mut ::core::ffi::c_char <= arena as *mut ::core::ffi::c_char)
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
    {
        let mut prev: *mut zend_arena = (*arena).prev;
        _efree(arena as *mut ::core::ffi::c_void);
        arena = prev;
        *arena_ptr = arena;
    }
    (*arena).ptr = checkpoint as *mut ::core::ffi::c_char;
}
#[inline]
unsafe extern "C" fn zend_accel_hash_is_full(mut accel_hash: *mut zend_accel_hash) -> bool {
    if (*accel_hash).num_entries == (*accel_hash).max_num_entries {
        return 1 as ::core::ffi::c_int != 0;
    } else {
        return 0 as ::core::ffi::c_int != 0;
    };
}
pub const ACCEL_LOG_FATAL: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ACCEL_LOG_ERROR: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ACCEL_LOG_WARNING: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const ACCEL_LOG_INFO: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const ACCEL_LOG_DEBUG: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const ACCELERATOR_PRODUCT_NAME: [::core::ffi::c_char; 13] =
    unsafe { ::core::mem::transmute::<[u8; 13], [::core::ffi::c_char; 13]>(*b"Zend OPcache\0") };
pub const ZEND_STRING_TABLE_POS_ALIGNMENT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
#[no_mangle]
pub static mut accel_globals: zend_accel_globals = _zend_accel_globals {
    counted: false,
    enabled: false,
    locked: false,
    accelerator_enabled: false,
    pcre_reseted: false,
    accel_directives: _zend_accel_directives {
        memory_consumption: 0,
        max_accelerated_files: 0,
        max_wasted_percentage: 0.,
        user_blacklist_filename: ::core::ptr::null::<::core::ffi::c_char>()
            as *mut ::core::ffi::c_char,
        force_restart_timeout: 0,
        use_cwd: false,
        ignore_dups: false,
        validate_timestamps: false,
        revalidate_path: false,
        save_comments: false,
        record_warnings: false,
        protect_memory: false,
        file_override_enabled: false,
        enable_cli: false,
        validate_permission: false,
        validate_root: false,
        revalidate_freq: 0,
        file_update_protection: 0,
        error_log: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
        memory_model: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
        log_verbosity_level: 0,
        optimization_level: 0,
        opt_debug_level: 0,
        max_file_size: 0,
        interned_strings_buffer: 0,
        restrict_api: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
        lockfile_path: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
        file_cache: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
        file_cache_read_only: false,
        file_cache_only: false,
        file_cache_consistency_checks: false,
        huge_code_pages: false,
        preload: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
        preload_user: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
    },
    cwd: ::core::ptr::null::<zend_string>() as *mut zend_string,
    include_path: ::core::ptr::null::<zend_string>() as *mut zend_string,
    include_path_key: [0; 32],
    cwd_key: [0; 32],
    include_path_key_len: 0,
    include_path_check: false,
    cwd_key_len: 0,
    cwd_check: false,
    auto_globals_mask: 0,
    request_time: 0,
    last_restart_time: 0,
    xlat_table: _zend_array {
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
    root_hash: 0,
    preloaded_internal_run_time_cache: ::core::ptr::null::<::core::ffi::c_void>()
        as *mut ::core::ffi::c_void,
    preloaded_internal_run_time_cache_size: 0,
    preloading: false,
    mem: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
    current_persistent_script: ::core::ptr::null::<zend_persistent_script>()
        as *mut zend_persistent_script,
    cache_opline: ::core::ptr::null::<zend_op>(),
    cache_persistent_script: ::core::ptr::null::<zend_persistent_script>()
        as *mut zend_persistent_script,
    key: ::core::ptr::null::<zend_string>() as *mut zend_string,
    pending_ce_cache: ::core::ptr::null::<HashTable>() as *mut HashTable,
};
#[no_mangle]
pub static mut accel_shared_globals: *mut zend_accel_shared_globals =
    ::core::ptr::null::<zend_accel_shared_globals>() as *mut zend_accel_shared_globals;
#[no_mangle]
pub static mut accel_startup_ok: bool = false_0 != 0;
static mut zps_failure_reason: *const ::core::ffi::c_char =
    ::core::ptr::null::<::core::ffi::c_char>();
#[no_mangle]
pub static mut zps_api_failure_reason: *const ::core::ffi::c_char =
    ::core::ptr::null::<::core::ffi::c_char>();
#[no_mangle]
pub static mut file_cache_only: bool = false_0 != 0;
static mut accelerator_orig_compile_file: Option<
    unsafe extern "C" fn(*mut zend_file_handle, ::core::ffi::c_int) -> *mut zend_op_array,
> = None;
static mut accelerator_orig_inheritance_cache_get: Option<
    unsafe extern "C" fn(
        *mut zend_class_entry,
        *mut zend_class_entry,
        *mut *mut zend_class_entry,
    ) -> *mut zend_class_entry,
> = None;
static mut accelerator_orig_inheritance_cache_add: Option<
    unsafe extern "C" fn(
        *mut zend_class_entry,
        *mut zend_class_entry,
        *mut zend_class_entry,
        *mut *mut zend_class_entry,
        *mut HashTable,
    ) -> *mut zend_class_entry,
> = None;
static mut accelerator_orig_zend_stream_open_function: Option<
    unsafe extern "C" fn(*mut zend_file_handle) -> zend_result,
> = None;
static mut accelerator_orig_zend_resolve_path: Option<
    unsafe extern "C" fn(*mut zend_string) -> *mut zend_string,
> = None;
static mut orig_chdir: zif_handler = None;
static mut orig_include_path_on_modify: Option<
    unsafe extern "C" fn(
        *mut zend_ini_entry,
        *mut zend_string,
        *mut ::core::ffi::c_void,
        *mut ::core::ffi::c_void,
        *mut ::core::ffi::c_void,
        ::core::ffi::c_int,
    ) -> ::core::ffi::c_int,
> = None;
static mut orig_post_startup_cb: Option<unsafe extern "C" fn() -> zend_result> = None;
pub const ZCG_KEY_LEN: ::core::ffi::c_int = MAXPATHLEN * 8 as ::core::ffi::c_int;
unsafe extern "C" fn bzero_aligned(mut mem: *mut ::core::ffi::c_void, mut size: size_t) {
    memset(mem, 0 as ::core::ffi::c_int, size);
}
#[inline]
unsafe extern "C" fn is_cacheable_stream_path(mut filename: *const zend_string) -> bool {
    return zend_string_starts_with_cstr(
        filename as *const zend_string,
        b"file://\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"file://\0" as *const u8 as *const ::core::ffi::c_char),
    ) as ::core::ffi::c_int
        != 0
        || zend_string_starts_with_cstr(
            filename as *const zend_string,
            b"phar://\0" as *const u8 as *const ::core::ffi::c_char,
            strlen(b"phar://\0" as *const u8 as *const ::core::ffi::c_char),
        ) as ::core::ffi::c_int
            != 0;
}
unsafe extern "C" fn zif_accel_chdir(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut cwd: [::core::ffi::c_char; 4096] = [0; 4096];
    orig_chdir.expect("non-null function pointer")(
        execute_data as *mut zend_execute_data,
        return_value,
    );
    if !getcwd(&raw mut cwd as *mut ::core::ffi::c_char, 4096 as size_t).is_null() {
        if php_zend_type_core::ptr_is_present(accel_globals.cwd.is_null()) {
            zend_string_release_ex(
                accel_globals.cwd as *mut zend_string,
                0 as ::core::ffi::c_int != 0,
            );
        }
        accel_globals.cwd = zend_string_init(
            &raw mut cwd as *mut ::core::ffi::c_char,
            strlen(&raw mut cwd as *mut ::core::ffi::c_char),
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
    } else if php_zend_type_core::ptr_is_present(accel_globals.cwd.is_null()) {
        zend_string_release_ex(
            accel_globals.cwd as *mut zend_string,
            0 as ::core::ffi::c_int != 0,
        );
        accel_globals.cwd = ::core::ptr::null_mut::<zend_string>();
    }
    accel_globals.cwd_key_len = 0 as ::core::ffi::c_int;
    accel_globals.cwd_check = true_0 != 0;
}
#[inline]
unsafe extern "C" fn accel_getcwd() -> *mut zend_string {
    if php_zend_type_core::ptr_is_present(accel_globals.cwd.is_null()) {
        return accel_globals.cwd;
    } else {
        let mut cwd: [::core::ffi::c_char; 4097] = [0; 4097];
        if getcwd(&raw mut cwd as *mut ::core::ffi::c_char, 4096 as size_t).is_null() {
            return ::core::ptr::null_mut::<zend_string>();
        }
        accel_globals.cwd = zend_string_init(
            &raw mut cwd as *mut ::core::ffi::c_char,
            strlen(&raw mut cwd as *mut ::core::ffi::c_char),
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        accel_globals.cwd_key_len = 0 as ::core::ffi::c_int;
        accel_globals.cwd_check = true_0 != 0;
        return accel_globals.cwd;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zend_accel_schedule_restart_if_necessary(
    mut reason: zend_accel_restart_reason,
) {
    if (*smm_shared_globals).wasted_shared_memory as ::core::ffi::c_double
        / accel_globals.accel_directives.memory_consumption as ::core::ffi::c_double
        >= accel_globals.accel_directives.max_wasted_percentage
    {
        zend_accel_schedule_restart(reason);
    }
}
unsafe extern "C" fn accel_include_path_on_modify(
    mut entry: *mut zend_ini_entry,
    mut new_value: *mut zend_string,
    mut mh_arg1: *mut ::core::ffi::c_void,
    mut mh_arg2: *mut ::core::ffi::c_void,
    mut mh_arg3: *mut ::core::ffi::c_void,
    mut stage: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut ret: ::core::ffi::c_int = orig_include_path_on_modify
        .expect("non-null function pointer")(
        entry, new_value, mh_arg1, mh_arg2, mh_arg3, stage
    );
    if ret == SUCCESS as ::core::ffi::c_int {
        accel_globals.include_path = new_value;
        accel_globals.include_path_key_len = 0 as ::core::ffi::c_int;
        accel_globals.include_path_check = true_0 != 0;
    }
    return ret;
}
#[inline]
unsafe extern "C" fn accel_restart_enter() {
    let mut restart_in_progress: flock = flock {
        l_type: 0,
        l_whence: 0,
        l_start: 0,
        l_len: 0,
        l_pid: 0,
    };
    restart_in_progress.l_type = F_WRLCK as ::core::ffi::c_short;
    restart_in_progress.l_whence = SEEK_SET as ::core::ffi::c_short;
    restart_in_progress.l_start = 2 as __off_t;
    restart_in_progress.l_len = 1 as __off_t;
    if fcntl(lock_file, F_SETLK, &raw mut restart_in_progress) == -(1 as ::core::ffi::c_int) {
        zend_accel_error(
            ACCEL_LOG_DEBUG,
            b"RestartC(+1):  %s (%d)\0" as *const u8 as *const ::core::ffi::c_char,
            strerror(*__errno_location()),
            *__errno_location(),
        );
    }
    (*accel_shared_globals).restart_in_progress = true_0 != 0;
}
#[inline]
unsafe extern "C" fn accel_restart_leave() {
    let mut restart_finished: flock = flock {
        l_type: 0,
        l_whence: 0,
        l_start: 0,
        l_len: 0,
        l_pid: 0,
    };
    restart_finished.l_type = F_UNLCK as ::core::ffi::c_short;
    restart_finished.l_whence = SEEK_SET as ::core::ffi::c_short;
    restart_finished.l_start = 2 as __off_t;
    restart_finished.l_len = 1 as __off_t;
    (*accel_shared_globals).restart_in_progress = false_0 != 0;
    if fcntl(lock_file, F_SETLK, &raw mut restart_finished) == -(1 as ::core::ffi::c_int) {
        zend_accel_error(
            ACCEL_LOG_DEBUG,
            b"RestartC(-1):  %s (%d)\0" as *const u8 as *const ::core::ffi::c_char,
            strerror(*__errno_location()),
            *__errno_location(),
        );
    }
}
#[inline]
unsafe extern "C" fn accel_restart_is_active() -> ::core::ffi::c_int {
    if (*accel_shared_globals).restart_in_progress {
        let mut restart_check: flock = flock {
            l_type: 0,
            l_whence: 0,
            l_start: 0,
            l_len: 0,
            l_pid: 0,
        };
        restart_check.l_type = F_WRLCK as ::core::ffi::c_short;
        restart_check.l_whence = SEEK_SET as ::core::ffi::c_short;
        restart_check.l_start = 2 as __off_t;
        restart_check.l_len = 1 as __off_t;
        if fcntl(lock_file, F_GETLK, &raw mut restart_check) == -(1 as ::core::ffi::c_int) {
            zend_accel_error(
                ACCEL_LOG_DEBUG,
                b"RestartC:  %s (%d)\0" as *const u8 as *const ::core::ffi::c_char,
                strerror(*__errno_location()),
                *__errno_location(),
            );
            return FAILURE as ::core::ffi::c_int;
        }
        if restart_check.l_type as ::core::ffi::c_int == F_UNLCK {
            (*accel_shared_globals).restart_in_progress = false_0 != 0;
            return 0 as ::core::ffi::c_int;
        } else {
            return 1 as ::core::ffi::c_int;
        }
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn accel_lock_reader_byte(
    mut cmd: ::core::ffi::c_int,
    mut type_0: ::core::ffi::c_int,
) -> bool {
    let mut lock: flock = flock {
        l_type: 0,
        l_whence: 0,
        l_start: 0,
        l_len: 0,
        l_pid: 0,
    };
    lock.l_type = type_0 as ::core::ffi::c_short;
    lock.l_whence = SEEK_SET as ::core::ffi::c_short;
    lock.l_start = 1 as __off_t;
    lock.l_len = 1 as __off_t;
    return fcntl(lock_file, cmd, &raw mut lock) != -(1 as ::core::ffi::c_int);
}
unsafe extern "C" fn accel_reader_enter() -> bool {
    if !accel_lock_reader_byte(F_SETLKW, F_RDLCK) {
        zend_accel_error(
            ACCEL_LOG_DEBUG,
            b"UpdateC(+1):  %s (%d)\0" as *const u8 as *const ::core::ffi::c_char,
            strerror(*__errno_location()),
            *__errno_location(),
        );
        return false_0 != 0;
    }
    return true_0 != 0;
}
#[inline]
unsafe extern "C" fn accel_activate_add() -> zend_result {
    return FAILURE;
}
#[inline]
unsafe extern "C" fn accel_deactivate_sub() {
    let mut mem_usage_unlock: flock = flock {
        l_type: 0,
        l_whence: 0,
        l_start: 0,
        l_len: 0,
        l_pid: 0,
    };
    mem_usage_unlock.l_type = F_UNLCK as ::core::ffi::c_short;
    mem_usage_unlock.l_whence = SEEK_SET as ::core::ffi::c_short;
    mem_usage_unlock.l_start = 1 as __off_t;
    mem_usage_unlock.l_len = 1 as __off_t;
    if fcntl(lock_file, F_SETLK, &raw mut mem_usage_unlock) == -(1 as ::core::ffi::c_int) {
        zend_accel_error(
            ACCEL_LOG_DEBUG,
            b"UpdateC(-1):  %s (%d)\0" as *const u8 as *const ::core::ffi::c_char,
            strerror(*__errno_location()),
            *__errno_location(),
        );
    }
}
#[inline]
unsafe extern "C" fn accel_unlock_all() {
    if lock_file == -(1 as ::core::ffi::c_int) {
        return;
    }
    let mut mem_usage_unlock_all: flock = flock {
        l_type: 0,
        l_whence: 0,
        l_start: 0,
        l_len: 0,
        l_pid: 0,
    };
    mem_usage_unlock_all.l_type = F_UNLCK as ::core::ffi::c_short;
    mem_usage_unlock_all.l_whence = SEEK_SET as ::core::ffi::c_short;
    mem_usage_unlock_all.l_start = 0 as __off_t;
    mem_usage_unlock_all.l_len = 0 as __off_t;
    if fcntl(lock_file, F_SETLK, &raw mut mem_usage_unlock_all) == -(1 as ::core::ffi::c_int) {
        zend_accel_error(
            ACCEL_LOG_DEBUG,
            b"UnlockAll:  %s (%d)\0" as *const u8 as *const ::core::ffi::c_char,
            strerror(*__errno_location()),
            *__errno_location(),
        );
    }
}
pub const STRTAB_INVALID_POS: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
unsafe extern "C" fn accel_interned_strings_save_state() {
    (*accel_shared_globals).interned_strings.saved_top =
        (*accel_shared_globals).interned_strings.top;
}
#[inline(always)]
unsafe extern "C" fn accel_find_interned_string(mut str: *mut zend_string) -> *mut zend_string {
    let mut h: zend_ulong = 0;
    let mut pos: zend_string_table_pos_t = 0;
    let mut s: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if str as *mut ::core::ffi::c_char
        >= (*accel_shared_globals).interned_strings.start as *mut ::core::ffi::c_char
        && (str as *mut ::core::ffi::c_char)
            < (*accel_shared_globals).interned_strings.top as *mut ::core::ffi::c_char
    {
        return str;
    }
    if !accel_globals.counted {
        if !accel_globals.accelerator_enabled
            || accel_activate_add() as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
        {
            return ::core::ptr::null_mut::<zend_string>();
        }
        accel_globals.counted = true_0 != 0;
    }
    h = zend_string_hash_val(str as *mut zend_string);
    pos = *((&raw mut (*accel_shared_globals).interned_strings as *mut ::core::ffi::c_char)
        .offset(::core::mem::size_of::<zend_string_table>() as usize as isize)
        .offset((h & (*accel_shared_globals).interned_strings.nTableMask as zend_ulong) as isize)
        as *mut zend_string_table_pos_t);
    if (php_zend_type_core::value_is_nonzero(pos)) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        loop {
            s = (&raw mut (*accel_shared_globals).interned_strings as *mut ::core::ffi::c_char)
                .offset(
                    (pos as uintptr_t).wrapping_mul(ZEND_STRING_TABLE_POS_ALIGNMENT as uintptr_t)
                        as isize,
                ) as *mut zend_string;
            if ((*s).h == h) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                && php_zend_type_core::value_is_nonzero(zend_string_equal_content(s, str) as ::core::ffi::c_int)
            {
                return s;
            }
            pos = *((s as *mut ::core::ffi::c_char)
                .offset(-(::core::mem::size_of::<zend_string_table_pos_t>() as usize as isize))
                as *mut zend_string_table_pos_t);
            if !(pos != STRTAB_INVALID_POS as zend_string_table_pos_t) {
                break;
            }
        }
    }
    return ::core::ptr::null_mut::<zend_string>();
}
unsafe extern "C" fn accel_new_interned_string_for_php(
    mut str: *mut zend_string,
) -> *mut zend_string {
    zend_string_hash_val(str as *mut zend_string);
    if accel_globals.counted {
        let mut ret: *mut zend_string = accel_find_interned_string(str);
        if php_zend_type_core::ptr_is_present(ret.is_null()) {
            zend_string_release(str as *mut zend_string);
            return ret;
        }
    }
    return str;
}
#[inline(always)]
unsafe extern "C" fn accel_find_interned_string_ex(
    mut h: zend_ulong,
    mut str: *const ::core::ffi::c_char,
    mut size: size_t,
) -> *mut zend_string {
    let mut pos: zend_string_table_pos_t = 0;
    let mut s: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    pos = *((&raw mut (*accel_shared_globals).interned_strings as *mut ::core::ffi::c_char)
        .offset(::core::mem::size_of::<zend_string_table>() as usize as isize)
        .offset((h & (*accel_shared_globals).interned_strings.nTableMask as zend_ulong) as isize)
        as *mut zend_string_table_pos_t);
    if (php_zend_type_core::value_is_nonzero(pos)) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        loop {
            s = (&raw mut (*accel_shared_globals).interned_strings as *mut ::core::ffi::c_char)
                .offset(
                    (pos as uintptr_t).wrapping_mul(ZEND_STRING_TABLE_POS_ALIGNMENT as uintptr_t)
                        as isize,
                ) as *mut zend_string;
            if ((*s).h == h) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                && php_zend_type_core::value_is_nonzero(zend_string_equals_cstr(s, str, size) as ::core::ffi::c_int)
            {
                return s;
            }
            pos = *((s as *mut ::core::ffi::c_char)
                .offset(-(::core::mem::size_of::<zend_string_table_pos_t>() as usize as isize))
                as *mut zend_string_table_pos_t);
            if !(pos != STRTAB_INVALID_POS as zend_string_table_pos_t) {
                break;
            }
        }
    }
    return ::core::ptr::null_mut::<zend_string>();
}
unsafe extern "C" fn accel_init_interned_string_for_php(
    mut str: *const ::core::ffi::c_char,
    mut size: size_t,
    mut permanent: bool,
) -> *mut zend_string {
    let mut ret: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if accel_globals.counted {
        let mut h: zend_ulong = zend_inline_hash_func(str, size);
        ret = accel_find_interned_string_ex(h, str, size);
        if php_zend_type_core::ptr_is_present(ret.is_null()) {
            return ret;
        }
        ret = zend_string_finit(
            str,
            size,
            permanent,
            compiler_globals.interned_strings_fallible,
        ) as *mut zend_string;
        if php_zend_type_core::ptr_is_absent(ret.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            return ::core::ptr::null_mut::<zend_string>();
        }
        (*ret).h = h;
    } else {
        ret = zend_string_finit(
            str,
            size,
            permanent,
            compiler_globals.interned_strings_fallible,
        ) as *mut zend_string;
    }
    return ret;
}
#[inline]
unsafe extern "C" fn accel_copy_permanent_list_types(
    mut new_interned_string: zend_new_interned_string_func_t,
    mut type_0: zend_type,
) {
    let mut single_type: *mut zend_type = ::core::ptr::null_mut::<zend_type>();
    let mut _cur: *mut zend_type = ::core::ptr::null_mut::<zend_type>();
    let mut _end: *const zend_type = ::core::ptr::null::<zend_type>();
    if type_0.type_mask & _ZEND_TYPE_LIST_BIT as uint32_t != 0 as uint32_t {
        let mut _list: *mut zend_type_list = type_0.ptr as *mut zend_type_list;
        _cur = &raw mut (*_list).types as *mut zend_type;
        _end = _cur.offset((*_list).num_types as isize);
    } else {
        _cur = &raw mut type_0;
        _end = _cur.offset(1 as ::core::ffi::c_int as isize);
    }
    loop {
        single_type = _cur;
        if (*single_type).type_mask & _ZEND_TYPE_LIST_BIT as uint32_t != 0 as uint32_t {
            accel_copy_permanent_list_types(new_interned_string, *single_type);
        }
        if (*single_type).type_mask & _ZEND_TYPE_NAME_BIT as uint32_t != 0 as uint32_t {
            (*single_type).ptr = new_interned_string.expect("non-null function pointer")(
                (*single_type).ptr as *mut zend_string,
            ) as *mut ::core::ffi::c_void;
        }
        _cur = _cur.offset(1);
        if !(_cur < _end as *mut zend_type) {
            break;
        }
    }
}
unsafe extern "C" fn accel_copy_permanent_strings(
    mut new_interned_string: zend_new_interned_string_func_t,
) {
    let mut j: uint32_t = 0;
    let mut p: *mut Bucket = ::core::ptr::null_mut::<Bucket>();
    let mut q: *mut Bucket = ::core::ptr::null_mut::<Bucket>();
    let mut ht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    zend_empty_string = new_interned_string.expect("non-null function pointer")(zend_empty_string);
    j = 0 as uint32_t;
    while j < 256 as uint32_t {
        zend_one_char_string[j as usize] = new_interned_string.expect("non-null function pointer")(
            zend_one_char_string[j as usize],
        );
        j = j.wrapping_add(1);
    }
    j = 0 as uint32_t;
    while j < ZEND_STR_LAST_KNOWN as ::core::ffi::c_int as uint32_t {
        let ref mut fresh12 = *zend_known_strings.offset(j as isize);
        *fresh12 = new_interned_string.expect("non-null function pointer")(
            *zend_known_strings.offset(j as isize),
        );
        j = j.wrapping_add(1);
    }
    let mut __ht: *const HashTable = compiler_globals.function_table;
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
        if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0)
        {
            p = _p;
            if php_zend_type_core::ptr_is_present((*p).key.is_null()) {
                (*p).key = new_interned_string.expect("non-null function pointer")(
                    (*p).key as *mut zend_string,
                ) as *mut zend_string;
            }
            if !(*(*p).val.value.func).common.function_name.is_null() {
                (*(*p).val.value.func).common.function_name = new_interned_string
                    .expect("non-null function pointer")(
                    (*(*p).val.value.func).common.function_name as *mut zend_string,
                ) as *mut zend_string;
            }
            if !(*(*p).val.value.func).common.arg_info.is_null()
                && (*(*p).val.value.func).common.fn_flags
                    & (ZEND_ACC_HAS_RETURN_TYPE | ZEND_ACC_HAS_TYPE_HINTS) as uint32_t
                    != 0
            {
                let mut i: uint32_t = 0;
                let mut num_args: uint32_t = (*(*p).val.value.func)
                    .common
                    .num_args
                    .wrapping_add(1 as uint32_t);
                let mut arg_info: *mut zend_arg_info = (*(*p).val.value.func)
                    .common
                    .arg_info
                    .offset(-(1 as ::core::ffi::c_int as isize));
                if php_zend_type_core::flags_any_set((*(*p).val.value.func).common.fn_flags, ZEND_ACC_VARIADIC as uint32_t) {
                    num_args = num_args.wrapping_add(1);
                }
                i = 0 as uint32_t;
                while i < num_args {
                    accel_copy_permanent_list_types(
                        new_interned_string,
                        (*arg_info.offset(i as isize)).type_0,
                    );
                    i = i.wrapping_add(1);
                }
            }
        }
        _p = _p.offset(1);
    }
    let mut __ht_0: *const HashTable = compiler_globals.class_table;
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
        if !((php_zend_type_core::value_is_zero(zval_get_type(_z_0) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0)
        {
            p = _p_0;
            let mut ce: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
            ce = (*p).val.value.ptr as *mut zend_class_entry;
            if php_zend_type_core::ptr_is_present((*p).key.is_null()) {
                (*p).key = new_interned_string.expect("non-null function pointer")(
                    (*p).key as *mut zend_string,
                ) as *mut zend_string;
            }
            if php_zend_type_core::ptr_is_present((*ce).name.is_null()) {
                (*ce).name = new_interned_string.expect("non-null function pointer")(
                    (*ce).name as *mut zend_string,
                ) as *mut zend_string;
            }
            let mut __ht_1: *const HashTable = &raw mut (*ce).properties_info;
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
                if 0 as ::core::ffi::c_int != 0
                    && zval_get_type(_z_1) as ::core::ffi::c_int == IS_INDIRECT
                {
                    _z_1 = (*_z_1).value.zv as *mut zval;
                }
                if !((php_zend_type_core::value_is_zero(zval_get_type(_z_1) as ::core::ffi::c_int))
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0)
                {
                    q = _p_1;
                    let mut info: *mut zend_property_info =
                        ::core::ptr::null_mut::<zend_property_info>();
                    info = (*q).val.value.ptr as *mut zend_property_info;
                    if php_zend_type_core::ptr_is_present((*q).key.is_null()) {
                        (*q).key = new_interned_string.expect("non-null function pointer")(
                            (*q).key as *mut zend_string,
                        ) as *mut zend_string;
                    }
                    if php_zend_type_core::ptr_is_present((*info).name.is_null()) {
                        (*info).name = new_interned_string.expect("non-null function pointer")(
                            (*info).name as *mut zend_string,
                        ) as *mut zend_string;
                    }
                }
                _p_1 = _p_1.offset(1);
            }
            let mut __ht_2: *const HashTable = &raw mut (*ce).function_table;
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
                if !((php_zend_type_core::value_is_zero(zval_get_type(_z_2) as ::core::ffi::c_int))
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0)
                {
                    q = _p_2;
                    if php_zend_type_core::ptr_is_present((*q).key.is_null()) {
                        (*q).key = new_interned_string.expect("non-null function pointer")(
                            (*q).key as *mut zend_string,
                        ) as *mut zend_string;
                    }
                    if !(*(*q).val.value.func).common.function_name.is_null() {
                        (*(*q).val.value.func).common.function_name =
                            new_interned_string.expect("non-null function pointer")(
                                (*(*q).val.value.func).common.function_name as *mut zend_string,
                            ) as *mut zend_string;
                    }
                }
                _p_2 = _p_2.offset(1);
            }
            let mut __ht_3: *const HashTable = &raw mut (*ce).constants_table;
            let mut _p_3: *mut Bucket = (*__ht_3)
                .c2rust_unnamed
                .arData
                .offset(0 as ::core::ffi::c_int as isize);
            let mut _end_3: *const Bucket = (*__ht_3)
                .c2rust_unnamed
                .arData
                .offset((*__ht_3).nNumUsed as isize);
            while _p_3 != _end_3 as *mut Bucket {
                let mut _z_3: *mut zval = &raw mut (*_p_3).val;
                if 0 as ::core::ffi::c_int != 0
                    && zval_get_type(_z_3) as ::core::ffi::c_int == IS_INDIRECT
                {
                    _z_3 = (*_z_3).value.zv as *mut zval;
                }
                if !((php_zend_type_core::value_is_zero(zval_get_type(_z_3) as ::core::ffi::c_int))
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0)
                {
                    q = _p_3;
                    let mut c: *mut zend_class_constant =
                        ::core::ptr::null_mut::<zend_class_constant>();
                    if php_zend_type_core::ptr_is_present((*q).key.is_null()) {
                        (*q).key = new_interned_string.expect("non-null function pointer")(
                            (*q).key as *mut zend_string,
                        ) as *mut zend_string;
                    }
                    c = (*q).val.value.ptr as *mut zend_class_constant;
                    if zval_get_type(&raw mut (*c).value) as ::core::ffi::c_int == IS_STRING {
                        let mut __z: *mut zval = &raw mut (*c).value;
                        let mut __s: *mut zend_string =
                            new_interned_string.expect("non-null function pointer")(
                                (*c).value.value.str_0 as *mut zend_string,
                            ) as *mut zend_string;
                        (*__z).value.str_0 = __s as *mut zend_string;
                        (*__z).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t)
                        {
                            IS_INTERNED_STRING_EX
                        } else {
                            IS_STRING_EX
                        }) as uint32_t;
                    }
                }
                _p_3 = _p_3.offset(1);
            }
        }
        _p_0 = _p_0.offset(1);
    }
    let mut __ht_4: *const HashTable = executor_globals.zend_constants;
    let mut _p_4: *mut Bucket = (*__ht_4)
        .c2rust_unnamed
        .arData
        .offset(0 as ::core::ffi::c_int as isize);
    let mut _end_4: *const Bucket = (*__ht_4)
        .c2rust_unnamed
        .arData
        .offset((*__ht_4).nNumUsed as isize);
    while _p_4 != _end_4 as *mut Bucket {
        let mut _z_4: *mut zval = &raw mut (*_p_4).val;
        if 0 as ::core::ffi::c_int != 0 && zval_get_type(_z_4) as ::core::ffi::c_int == IS_INDIRECT
        {
            _z_4 = (*_z_4).value.zv as *mut zval;
        }
        if !((php_zend_type_core::value_is_zero(zval_get_type(_z_4) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0)
        {
            p = _p_4;
            let mut c_0: *mut zend_constant = ::core::ptr::null_mut::<zend_constant>();
            if php_zend_type_core::ptr_is_present((*p).key.is_null()) {
                (*p).key = new_interned_string.expect("non-null function pointer")(
                    (*p).key as *mut zend_string,
                ) as *mut zend_string;
            }
            c_0 = (*p).val.value.ptr as *mut zend_constant;
            if php_zend_type_core::ptr_is_present((*c_0).name.is_null()) {
                (*c_0).name = new_interned_string.expect("non-null function pointer")(
                    (*c_0).name as *mut zend_string,
                ) as *mut zend_string;
            }
            if zval_get_type(&raw mut (*c_0).value) as ::core::ffi::c_int == IS_STRING {
                let mut __z_0: *mut zval = &raw mut (*c_0).value;
                let mut __s_0: *mut zend_string = new_interned_string
                    .expect("non-null function pointer")(
                    (*c_0).value.value.str_0 as *mut zend_string,
                ) as *mut zend_string;
                (*__z_0).value.str_0 = __s_0 as *mut zend_string;
                (*__z_0).u1.type_info =
                    (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s_0).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
                        IS_INTERNED_STRING_EX
                    } else {
                        IS_STRING_EX
                    }) as uint32_t;
            }
        }
        _p_4 = _p_4.offset(1);
    }
    let mut __ht_5: *const HashTable = compiler_globals.auto_globals;
    let mut _p_5: *mut Bucket = (*__ht_5)
        .c2rust_unnamed
        .arData
        .offset(0 as ::core::ffi::c_int as isize);
    let mut _end_5: *const Bucket = (*__ht_5)
        .c2rust_unnamed
        .arData
        .offset((*__ht_5).nNumUsed as isize);
    while _p_5 != _end_5 as *mut Bucket {
        let mut _z_5: *mut zval = &raw mut (*_p_5).val;
        if 0 as ::core::ffi::c_int != 0 && zval_get_type(_z_5) as ::core::ffi::c_int == IS_INDIRECT
        {
            _z_5 = (*_z_5).value.zv as *mut zval;
        }
        if !((php_zend_type_core::value_is_zero(zval_get_type(_z_5) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0)
        {
            p = _p_5;
            let mut auto_global: *mut zend_auto_global =
                ::core::ptr::null_mut::<zend_auto_global>();
            auto_global = (*p).val.value.ptr as *mut zend_auto_global;
            zend_string_addref((*auto_global).name as *mut zend_string);
            (*auto_global).name = new_interned_string.expect("non-null function pointer")(
                (*auto_global).name as *mut zend_string,
            ) as *mut zend_string;
            if php_zend_type_core::ptr_is_present((*p).key.is_null()) {
                (*p).key = new_interned_string.expect("non-null function pointer")(
                    (*p).key as *mut zend_string,
                ) as *mut zend_string;
            }
        }
        _p_5 = _p_5.offset(1);
    }
    let mut __ht_6: *const HashTable = &raw mut module_registry;
    let mut _p_6: *mut Bucket = (*__ht_6)
        .c2rust_unnamed
        .arData
        .offset(0 as ::core::ffi::c_int as isize);
    let mut _end_6: *const Bucket = (*__ht_6)
        .c2rust_unnamed
        .arData
        .offset((*__ht_6).nNumUsed as isize);
    while _p_6 != _end_6 as *mut Bucket {
        let mut _z_6: *mut zval = &raw mut (*_p_6).val;
        if 0 as ::core::ffi::c_int != 0 && zval_get_type(_z_6) as ::core::ffi::c_int == IS_INDIRECT
        {
            _z_6 = (*_z_6).value.zv as *mut zval;
        }
        if !((php_zend_type_core::value_is_zero(zval_get_type(_z_6) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0)
        {
            p = _p_6;
            if php_zend_type_core::ptr_is_present((*p).key.is_null()) {
                (*p).key = new_interned_string.expect("non-null function pointer")(
                    (*p).key as *mut zend_string,
                ) as *mut zend_string;
            }
        }
        _p_6 = _p_6.offset(1);
    }
    let mut __ht_7: *const HashTable = executor_globals.ini_directives;
    let mut _p_7: *mut Bucket = (*__ht_7)
        .c2rust_unnamed
        .arData
        .offset(0 as ::core::ffi::c_int as isize);
    let mut _end_7: *const Bucket = (*__ht_7)
        .c2rust_unnamed
        .arData
        .offset((*__ht_7).nNumUsed as isize);
    while _p_7 != _end_7 as *mut Bucket {
        let mut _z_7: *mut zval = &raw mut (*_p_7).val;
        if 0 as ::core::ffi::c_int != 0 && zval_get_type(_z_7) as ::core::ffi::c_int == IS_INDIRECT
        {
            _z_7 = (*_z_7).value.zv as *mut zval;
        }
        if !((php_zend_type_core::value_is_zero(zval_get_type(_z_7) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0)
        {
            p = _p_7;
            let mut entry: *mut zend_ini_entry = (*p).val.value.ptr as *mut zend_ini_entry;
            if php_zend_type_core::ptr_is_present((*p).key.is_null()) {
                (*p).key = new_interned_string.expect("non-null function pointer")(
                    (*p).key as *mut zend_string,
                ) as *mut zend_string;
            }
            if php_zend_type_core::ptr_is_present((*entry).name.is_null()) {
                (*entry).name = new_interned_string.expect("non-null function pointer")(
                    (*entry).name as *mut zend_string,
                ) as *mut zend_string;
            }
            if php_zend_type_core::ptr_is_present((*entry).value.is_null()) {
                (*entry).value = new_interned_string.expect("non-null function pointer")(
                    (*entry).value as *mut zend_string,
                ) as *mut zend_string;
            }
            if php_zend_type_core::ptr_is_present((*entry).orig_value.is_null()) {
                (*entry).orig_value = new_interned_string.expect("non-null function pointer")(
                    (*entry).orig_value as *mut zend_string,
                ) as *mut zend_string;
            }
        }
        _p_7 = _p_7.offset(1);
    }
    ht = php_get_stream_filters_hash_global();
    let mut __ht_8: *const HashTable = ht;
    let mut _p_8: *mut Bucket = (*__ht_8)
        .c2rust_unnamed
        .arData
        .offset(0 as ::core::ffi::c_int as isize);
    let mut _end_8: *const Bucket = (*__ht_8)
        .c2rust_unnamed
        .arData
        .offset((*__ht_8).nNumUsed as isize);
    while _p_8 != _end_8 as *mut Bucket {
        let mut _z_8: *mut zval = &raw mut (*_p_8).val;
        if 0 as ::core::ffi::c_int != 0 && zval_get_type(_z_8) as ::core::ffi::c_int == IS_INDIRECT
        {
            _z_8 = (*_z_8).value.zv as *mut zval;
        }
        if !((php_zend_type_core::value_is_zero(zval_get_type(_z_8) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0)
        {
            p = _p_8;
            if php_zend_type_core::ptr_is_present((*p).key.is_null()) {
                (*p).key = new_interned_string.expect("non-null function pointer")(
                    (*p).key as *mut zend_string,
                ) as *mut zend_string;
            }
        }
        _p_8 = _p_8.offset(1);
    }
    ht = php_stream_get_url_stream_wrappers_hash_global();
    let mut __ht_9: *const HashTable = ht;
    let mut _p_9: *mut Bucket = (*__ht_9)
        .c2rust_unnamed
        .arData
        .offset(0 as ::core::ffi::c_int as isize);
    let mut _end_9: *const Bucket = (*__ht_9)
        .c2rust_unnamed
        .arData
        .offset((*__ht_9).nNumUsed as isize);
    while _p_9 != _end_9 as *mut Bucket {
        let mut _z_9: *mut zval = &raw mut (*_p_9).val;
        if 0 as ::core::ffi::c_int != 0 && zval_get_type(_z_9) as ::core::ffi::c_int == IS_INDIRECT
        {
            _z_9 = (*_z_9).value.zv as *mut zval;
        }
        if !((php_zend_type_core::value_is_zero(zval_get_type(_z_9) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0)
        {
            p = _p_9;
            if php_zend_type_core::ptr_is_present((*p).key.is_null()) {
                (*p).key = new_interned_string.expect("non-null function pointer")(
                    (*p).key as *mut zend_string,
                ) as *mut zend_string;
            }
        }
        _p_9 = _p_9.offset(1);
    }
    ht = php_stream_xport_get_hash();
    let mut __ht_10: *const HashTable = ht;
    let mut _p_10: *mut Bucket = (*__ht_10)
        .c2rust_unnamed
        .arData
        .offset(0 as ::core::ffi::c_int as isize);
    let mut _end_10: *const Bucket = (*__ht_10)
        .c2rust_unnamed
        .arData
        .offset((*__ht_10).nNumUsed as isize);
    while _p_10 != _end_10 as *mut Bucket {
        let mut _z_10: *mut zval = &raw mut (*_p_10).val;
        if 0 as ::core::ffi::c_int != 0 && zval_get_type(_z_10) as ::core::ffi::c_int == IS_INDIRECT
        {
            _z_10 = (*_z_10).value.zv as *mut zval;
        }
        if !((php_zend_type_core::value_is_zero(zval_get_type(_z_10) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0)
        {
            p = _p_10;
            if php_zend_type_core::ptr_is_present((*p).key.is_null()) {
                (*p).key = new_interned_string.expect("non-null function pointer")(
                    (*p).key as *mut zend_string,
                ) as *mut zend_string;
            }
        }
        _p_10 = _p_10.offset(1);
    }
}
unsafe extern "C" fn accel_replace_string_by_shm_permanent(
    mut str: *mut zend_string,
) -> *mut zend_string {
    let mut ret: *mut zend_string = accel_find_interned_string(str);
    if php_zend_type_core::ptr_is_present(ret.is_null()) {
        zend_string_release(str as *mut zend_string);
        return ret;
    }
    return str;
}
unsafe extern "C" fn accel_use_shm_interned_strings() {
    zend_signal_globals.depth += 1;
    if accel_globals.accel_directives.protect_memory {
        zend_accel_shared_protect(false_0 != 0);
    }
    zend_shared_alloc_lock();
    if php_zend_type_core::ptr_is_absent((*accel_shared_globals).interned_strings.saved_top.is_null()) {
        accel_copy_permanent_strings(Some(
            accel_new_interned_string as unsafe extern "C" fn(*mut zend_string) -> *mut zend_string,
        ));
    } else {
        accel_globals.counted = true_0 != 0;
        accel_copy_permanent_strings(Some(
            accel_replace_string_by_shm_permanent
                as unsafe extern "C" fn(*mut zend_string) -> *mut zend_string,
        ));
        accel_globals.counted = false_0 != 0;
    }
    accel_interned_strings_save_state();
    zend_shared_alloc_unlock();
    if accel_globals.accel_directives.protect_memory {
        zend_accel_shared_protect(true_0 != 0);
    }
    let fresh11 = zend_signal_globals.depth;
    zend_signal_globals.depth = zend_signal_globals.depth - 1;
    if fresh11 == zend_signal_globals.blocked {
        zend_signal_handler_unblock();
    }
}
#[inline]
unsafe extern "C" fn kill_all_lockers(mut mem_usage_check: *mut flock) {
    let mut tries: ::core::ffi::c_int = 0;
    (*accel_shared_globals).force_restart_time = 0 as time_t;
    while (*mem_usage_check).l_pid > 0 as ::core::ffi::c_int {
        let mut signal: ::core::ffi::c_int = SIGTERM;
        *__errno_location() = 0 as ::core::ffi::c_int;
        let mut success: bool = false_0 != 0;
        tries = 10 as ::core::ffi::c_int;
        loop {
            let fresh25 = tries;
            tries = tries - 1;
            if !(php_zend_type_core::value_is_nonzero(fresh25)) {
                break;
            }
            zend_accel_error(
                ACCEL_LOG_WARNING,
                b"Attempting to kill locker %d\0" as *const u8 as *const ::core::ffi::c_char,
                (*mem_usage_check).l_pid,
            );
            if kill((*mem_usage_check).l_pid, signal) != 0 {
                if *__errno_location() == ESRCH {
                    success = true_0 != 0;
                    zend_accel_error(
                        ACCEL_LOG_WARNING,
                        b"Process %d died before SIGKILL was sent\0" as *const u8
                            as *const ::core::ffi::c_char,
                        (*mem_usage_check).l_pid,
                    );
                } else if *__errno_location() != 0 as ::core::ffi::c_int {
                    zend_accel_error(
                        ACCEL_LOG_WARNING,
                        b"Failed to send SIGKILL to locker %d: %s\0" as *const u8
                            as *const ::core::ffi::c_char,
                        (*mem_usage_check).l_pid,
                        strerror(*__errno_location()),
                    );
                }
                break;
            } else {
                usleep(20000 as __useconds_t);
                if kill((*mem_usage_check).l_pid, 0 as ::core::ffi::c_int) != 0 {
                    if *__errno_location() == ESRCH {
                        success = true_0 != 0;
                        zend_accel_error(
                            ACCEL_LOG_WARNING,
                            b"Killed locker %d\0" as *const u8 as *const ::core::ffi::c_char,
                            (*mem_usage_check).l_pid,
                        );
                    } else if *__errno_location() != 0 as ::core::ffi::c_int {
                        zend_accel_error(
                            ACCEL_LOG_WARNING,
                            b"Failed to check locker %d: %s\0" as *const u8
                                as *const ::core::ffi::c_char,
                            (*mem_usage_check).l_pid,
                            strerror(*__errno_location()),
                        );
                    }
                    break;
                } else {
                    usleep(10000 as __useconds_t);
                    signal = SIGKILL;
                }
            }
        }
        if !success {
            (*accel_shared_globals).force_restart_time = time(::core::ptr::null_mut::<time_t>());
            zend_accel_error_noreturn(
                ACCEL_LOG_ERROR,
                b"Cannot kill process %d!\0" as *const u8 as *const ::core::ffi::c_char,
                (*mem_usage_check).l_pid,
            );
        }
        (*mem_usage_check).l_type = F_WRLCK as ::core::ffi::c_short;
        (*mem_usage_check).l_whence = SEEK_SET as ::core::ffi::c_short;
        (*mem_usage_check).l_start = 1 as __off_t;
        (*mem_usage_check).l_len = 1 as __off_t;
        (*mem_usage_check).l_pid = -(1 as ::core::ffi::c_int) as __pid_t;
        if fcntl(lock_file, F_GETLK, mem_usage_check) == -(1 as ::core::ffi::c_int) {
            zend_accel_error(
                ACCEL_LOG_DEBUG,
                b"KLockers:  %s (%d)\0" as *const u8 as *const ::core::ffi::c_char,
                strerror(*__errno_location()),
                *__errno_location(),
            );
            break;
        } else if (*mem_usage_check).l_type as ::core::ffi::c_int == F_UNLCK
            || (*mem_usage_check).l_pid <= 0 as ::core::ffi::c_int
        {
            break;
        }
    }
}
#[inline]
unsafe extern "C" fn accel_is_inactive() -> bool {
    let mut mem_usage_check: flock = flock {
        l_type: 0,
        l_whence: 0,
        l_start: 0,
        l_len: 0,
        l_pid: 0,
    };
    mem_usage_check.l_type = F_WRLCK as ::core::ffi::c_short;
    mem_usage_check.l_whence = SEEK_SET as ::core::ffi::c_short;
    mem_usage_check.l_start = 1 as __off_t;
    mem_usage_check.l_len = 1 as __off_t;
    mem_usage_check.l_pid = -(1 as ::core::ffi::c_int) as __pid_t;
    if fcntl(lock_file, F_GETLK, &raw mut mem_usage_check) == -(1 as ::core::ffi::c_int) {
        zend_accel_error(
            ACCEL_LOG_DEBUG,
            b"UpdateC:  %s (%d)\0" as *const u8 as *const ::core::ffi::c_char,
            strerror(*__errno_location()),
            *__errno_location(),
        );
        return false_0 != 0;
    }
    if mem_usage_check.l_type as ::core::ffi::c_int == F_UNLCK {
        return true_0 != 0;
    }
    if php_zend_type_core::value_is_nonzero(accel_globals.accel_directives.force_restart_timeout)
        && php_zend_type_core::value_is_nonzero((*accel_shared_globals).force_restart_time)
        && time(::core::ptr::null_mut::<time_t>()) >= (*accel_shared_globals).force_restart_time
    {
        zend_accel_error(
            ACCEL_LOG_WARNING,
            b"Forced restart at %ld (after %ld seconds), locked by %d\0" as *const u8
                as *const ::core::ffi::c_char,
            time(::core::ptr::null_mut::<time_t>()),
            accel_globals.accel_directives.force_restart_timeout,
            mem_usage_check.l_pid,
        );
        kill_all_lockers(&raw mut mem_usage_check);
        return false_0 != 0;
    }
    return false_0 != 0;
}
unsafe extern "C" fn accel_restart_begin() -> bool {
    if accel_lock_reader_byte(F_SETLK, F_WRLCK) {
        return true_0 != 0;
    }
    accel_is_inactive();
    return false_0 != 0;
}
unsafe extern "C" fn accel_restart_end() {
    accel_lock_reader_byte(F_SETLK, F_UNLCK);
}
unsafe extern "C" fn zend_get_stream_timestamp(
    mut filename: *const ::core::ffi::c_char,
    mut statbuf: *mut zend_stat_t,
) -> ::core::ffi::c_int {
    let mut wrapper: *mut php_stream_wrapper = ::core::ptr::null_mut::<php_stream_wrapper>();
    let mut stream_statbuf: php_stream_statbuf = _php_stream_statbuf {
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
            st_atim: timespec {
                tv_sec: 0,
                tv_nsec: 0,
            },
            st_mtim: timespec {
                tv_sec: 0,
                tv_nsec: 0,
            },
            st_ctim: timespec {
                tv_sec: 0,
                tv_nsec: 0,
            },
            __glibc_reserved: [0; 3],
        },
    };
    let mut ret: ::core::ffi::c_int = 0;
    let mut er: ::core::ffi::c_int = 0;
    if php_zend_type_core::ptr_is_absent(filename.is_null()) {
        return FAILURE as ::core::ffi::c_int;
    }
    wrapper = php_stream_locate_url_wrapper(
        filename,
        ::core::ptr::null_mut::<*const ::core::ffi::c_char>(),
        STREAM_LOCATE_WRAPPERS_ONLY,
    );
    if php_zend_type_core::ptr_is_absent(wrapper.is_null()) {
        return FAILURE as ::core::ffi::c_int;
    }
    if php_zend_type_core::ptr_is_absent((*wrapper).wops.is_null()) || (*(*wrapper).wops).url_stat.is_none() {
        (*statbuf).st_mtim.tv_sec = 1 as __time_t;
        return SUCCESS as ::core::ffi::c_int;
    }
    er = executor_globals.error_reporting;
    executor_globals.error_reporting = 0 as ::core::ffi::c_int;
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
        ret = (*(*wrapper).wops)
            .url_stat
            .expect("non-null function pointer")(
            wrapper,
            filename as *mut ::core::ffi::c_char,
            PHP_STREAM_URL_STAT_QUIET,
            &raw mut stream_statbuf,
            ::core::ptr::null_mut::<php_stream_context>(),
        );
    } else {
        executor_globals.bailout = __orig_bailout;
        ret = -(1 as ::core::ffi::c_int);
    }
    executor_globals.bailout = __orig_bailout;
    executor_globals.error_reporting = er;
    if ret != 0 as ::core::ffi::c_int {
        return FAILURE as ::core::ffi::c_int;
    }
    *statbuf = stream_statbuf.sb;
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn zend_get_file_handle_timestamp(
    mut file_handle: *mut zend_file_handle,
    mut size: *mut size_t,
) -> accel_time_t {
    let mut statbuf: zend_stat_t = stat {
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
        st_atim: timespec {
            tv_sec: 0,
            tv_nsec: 0,
        },
        st_mtim: timespec {
            tv_sec: 0,
            tv_nsec: 0,
        },
        st_ctim: timespec {
            tv_sec: 0,
            tv_nsec: 0,
        },
        __glibc_reserved: [0; 3],
    };
    if sapi_module.get_stat.is_some()
        && php_zend_type_core::ptr_is_absent(executor_globals.current_execute_data.is_null())
        && php_zend_type_core::value_is_nonzero((*file_handle).primary_script as ::core::ffi::c_int)
    {
        let mut tmpbuf: *mut zend_stat_t =
            sapi_module.get_stat.expect("non-null function pointer")();
        if php_zend_type_core::ptr_is_present(tmpbuf.is_null()) {
            if php_zend_type_core::ptr_is_present(size.is_null()) {
                *size = (*tmpbuf).st_size as size_t;
            }
            return (*tmpbuf).st_mtim.tv_sec as accel_time_t;
        }
    }
    let mut current_block_41: u64;
    match (*file_handle).type_0 as ::core::ffi::c_int {
        1 => {
            if fstat(fileno((*file_handle).handle.fp), &raw mut statbuf)
                == -(1 as ::core::ffi::c_int)
            {
                if zend_get_stream_timestamp(
                    &raw mut (*(*file_handle).filename).val as *mut ::core::ffi::c_char,
                    &raw mut statbuf,
                ) != SUCCESS as ::core::ffi::c_int
                {
                    return 0 as accel_time_t;
                }
            }
        }
        0 => {
            if php_zend_type_core::ptr_is_present((*file_handle).opened_path.is_null()) {
                let mut file_path: *mut ::core::ffi::c_char =
                    &raw mut (*(*file_handle).opened_path).val as *mut ::core::ffi::c_char;
                if php_is_stream_path(file_path) {
                    if zend_get_stream_timestamp(file_path, &raw mut statbuf)
                        == SUCCESS as ::core::ffi::c_int
                    {
                        current_block_41 = 12199444798915819164;
                    } else {
                        current_block_41 = 13056961889198038528;
                    }
                } else {
                    current_block_41 = 13056961889198038528;
                }
                match current_block_41 {
                    12199444798915819164 => {}
                    _ => {
                        if stat(file_path, &raw mut statbuf) != -(1 as ::core::ffi::c_int) {
                            current_block_41 = 12199444798915819164;
                        } else {
                            current_block_41 = 5948590327928692120;
                        }
                    }
                }
            } else {
                current_block_41 = 5948590327928692120;
            }
            match current_block_41 {
                12199444798915819164 => {}
                _ => {
                    if zend_get_stream_timestamp(
                        &raw mut (*(*file_handle).filename).val as *mut ::core::ffi::c_char,
                        &raw mut statbuf,
                    ) != SUCCESS as ::core::ffi::c_int
                    {
                        return 0 as accel_time_t;
                    }
                }
            }
        }
        2 => {
            let mut stream: *mut php_stream =
                (*file_handle).handle.stream.handle as *mut php_stream;
            let mut sb: php_stream_statbuf = _php_stream_statbuf {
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
                    st_atim: timespec {
                        tv_sec: 0,
                        tv_nsec: 0,
                    },
                    st_mtim: timespec {
                        tv_sec: 0,
                        tv_nsec: 0,
                    },
                    st_ctim: timespec {
                        tv_sec: 0,
                        tv_nsec: 0,
                    },
                    __glibc_reserved: [0; 3],
                },
            };
            let mut ret: ::core::ffi::c_int = 0;
            let mut er: ::core::ffi::c_int = 0;
            if php_zend_type_core::ptr_is_absent(stream.is_null()) || php_zend_type_core::ptr_is_absent((*stream).ops.is_null()) || (*(*stream).ops).stat.is_none() {
                return 0 as accel_time_t;
            }
            er = executor_globals.error_reporting;
            executor_globals.error_reporting = 0 as ::core::ffi::c_int;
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
                ret =
                    (*(*stream).ops).stat.expect("non-null function pointer")(stream, &raw mut sb);
            } else {
                executor_globals.bailout = __orig_bailout;
                ret = -(1 as ::core::ffi::c_int);
            }
            executor_globals.bailout = __orig_bailout;
            executor_globals.error_reporting = er;
            if ret != 0 as ::core::ffi::c_int {
                return 0 as accel_time_t;
            }
            statbuf = sb.sb;
        }
        _ => return 0 as accel_time_t,
    }
    if php_zend_type_core::ptr_is_present(size.is_null()) {
        *size = statbuf.st_size as size_t;
    }
    return statbuf.st_mtim.tv_sec as accel_time_t;
}
#[inline]
unsafe extern "C" fn do_validate_timestamps(
    mut persistent_script: *mut zend_persistent_script,
    mut file_handle: *mut zend_file_handle,
) -> ::core::ffi::c_int {
    let mut ps_handle: zend_file_handle = _zend_file_handle {
        handle: C2RustUnnamed_16 {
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
    let mut full_path_ptr: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut ret: ::core::ffi::c_int = 0;
    if php_zend_type_core::ptr_is_present((*file_handle).opened_path.is_null()) {
        if (*persistent_script).script.filename != (*file_handle).opened_path
            && !zend_string_equal_content(
                (*persistent_script).script.filename,
                (*file_handle).opened_path,
            )
        {
            return FAILURE as ::core::ffi::c_int;
        }
    } else {
        full_path_ptr = accelerator_orig_zend_resolve_path.expect("non-null function pointer")(
            (*file_handle).filename as *mut zend_string,
        );
        if php_zend_type_core::ptr_is_present(full_path_ptr.is_null())
            && (*persistent_script).script.filename != full_path_ptr
            && !zend_string_equal_content((*persistent_script).script.filename, full_path_ptr)
        {
            zend_string_release_ex(
                full_path_ptr as *mut zend_string,
                0 as ::core::ffi::c_int != 0,
            );
            return FAILURE as ::core::ffi::c_int;
        }
        (*file_handle).opened_path = full_path_ptr as *mut zend_string;
    }
    if php_zend_type_core::value_is_zero((*persistent_script).timestamp) {
        if php_zend_type_core::ptr_is_present(full_path_ptr.is_null()) {
            zend_string_release_ex(
                full_path_ptr as *mut zend_string,
                0 as ::core::ffi::c_int != 0,
            );
            (*file_handle).opened_path = ::core::ptr::null_mut::<zend_string>();
        }
        return FAILURE as ::core::ffi::c_int;
    }
    if zend_get_file_handle_timestamp(file_handle, ::core::ptr::null_mut::<size_t>())
        == (*persistent_script).timestamp
    {
        if php_zend_type_core::ptr_is_present(full_path_ptr.is_null()) {
            zend_string_release_ex(
                full_path_ptr as *mut zend_string,
                0 as ::core::ffi::c_int != 0,
            );
            (*file_handle).opened_path = ::core::ptr::null_mut::<zend_string>();
        }
        return SUCCESS as ::core::ffi::c_int;
    }
    if php_zend_type_core::ptr_is_present(full_path_ptr.is_null()) {
        zend_string_release_ex(
            full_path_ptr as *mut zend_string,
            0 as ::core::ffi::c_int != 0,
        );
        (*file_handle).opened_path = ::core::ptr::null_mut::<zend_string>();
    }
    zend_stream_init_filename_ex(
        &raw mut ps_handle,
        (*persistent_script).script.filename as *mut zend_string,
    );
    ps_handle.opened_path = (*persistent_script).script.filename as *mut zend_string;
    ret = if zend_get_file_handle_timestamp(&raw mut ps_handle, ::core::ptr::null_mut::<size_t>())
        == (*persistent_script).timestamp
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        FAILURE as ::core::ffi::c_int
    };
    zend_destroy_file_handle(&raw mut ps_handle);
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn validate_timestamp_and_record(
    mut persistent_script: *mut zend_persistent_script,
    mut file_handle: *mut zend_file_handle,
) -> zend_result {
    if php_zend_type_core::value_is_zero((*persistent_script).timestamp) {
        return SUCCESS;
    } else if php_zend_type_core::value_is_nonzero(accel_globals.accel_directives.revalidate_freq)
        && (*persistent_script).dynamic_members.revalidate >= accel_globals.request_time
    {
        return SUCCESS;
    } else if do_validate_timestamps(persistent_script, file_handle)
        == FAILURE as ::core::ffi::c_int
    {
        return FAILURE;
    } else {
        (*persistent_script).dynamic_members.revalidate = (accel_globals.request_time as zend_ulong)
            .wrapping_add(accel_globals.accel_directives.revalidate_freq)
            as time_t;
        return SUCCESS;
    };
}
#[no_mangle]
pub unsafe extern "C" fn validate_timestamp_and_record_ex(
    mut persistent_script: *mut zend_persistent_script,
    mut file_handle: *mut zend_file_handle,
) -> zend_result {
    if accel_globals.accel_directives.protect_memory {
        zend_accel_shared_protect(false_0 != 0);
    }
    let ret: zend_result =
        validate_timestamp_and_record(persistent_script, file_handle) as zend_result;
    if accel_globals.accel_directives.protect_memory {
        zend_accel_shared_protect(true_0 != 0);
    }
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn accel_make_persistent_key(mut str: *mut zend_string) -> *mut zend_string {
    let mut path: *const ::core::ffi::c_char = &raw mut (*str).val as *mut ::core::ffi::c_char;
    let mut path_length: size_t = (*str).len;
    let mut key: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut key_length: ::core::ffi::c_int = 0;
    (*accel_globals.key).len = 0 as size_t;
    if !(*path.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int == '/' as i32) {
        if php_is_stream_path(path) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            if !is_cacheable_stream_path(str) {
                return ::core::ptr::null_mut::<zend_string>();
            }
        } else if !accel_globals.accel_directives.use_cwd as ::core::ffi::c_int
            as ::core::ffi::c_long
            != 0
        {
        } else {
            let mut include_path: *const ::core::ffi::c_char =
                ::core::ptr::null::<::core::ffi::c_char>();
            let mut cwd: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
            let mut include_path_len: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
            let mut cwd_len: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
            let mut parent_script: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
            let mut parent_script_len: size_t = 0 as size_t;
            if (php_zend_type_core::value_is_nonzero(accel_globals.cwd_key_len)) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                cwd = &raw mut accel_globals.cwd_key as *mut ::core::ffi::c_char;
                cwd_len = accel_globals.cwd_key_len;
            } else {
                let mut cwd_str: *mut zend_string = accel_getcwd();
                if php_zend_type_core::ptr_is_absent(cwd_str.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                    zend_accel_error(
                        ACCEL_LOG_INFO,
                        b"getcwd() failed for '%s' (%d), please try to set opcache.use_cwd to 0 in ini file\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        path,
                        *__errno_location(),
                    );
                    return ::core::ptr::null_mut::<zend_string>();
                }
                cwd = &raw mut (*cwd_str).val as *mut ::core::ffi::c_char;
                cwd_len = (*cwd_str).len as ::core::ffi::c_int;
                if accel_globals.cwd_check {
                    accel_globals.cwd_check = false_0 != 0;
                    if accel_globals.accelerator_enabled {
                        let mut str_0: *mut zend_string = accel_find_interned_string(cwd_str);
                        if php_zend_type_core::ptr_is_absent(str_0.is_null()) {
                            zend_signal_globals.depth += 1;
                            if accel_globals.accel_directives.protect_memory {
                                zend_accel_shared_protect(false_0 != 0);
                            }
                            zend_shared_alloc_lock();
                            str_0 = accel_new_interned_string(zend_string_copy(
                                cwd_str as *mut zend_string,
                            )
                                as *mut zend_string);
                            if str_0 == cwd_str {
                                zend_string_release_ex(
                                    str_0 as *mut zend_string,
                                    0 as ::core::ffi::c_int != 0,
                                );
                                str_0 = ::core::ptr::null_mut::<zend_string>();
                            }
                            zend_shared_alloc_unlock();
                            if accel_globals.accel_directives.protect_memory {
                                zend_accel_shared_protect(true_0 != 0);
                            }
                            let fresh15 = zend_signal_globals.depth;
                            zend_signal_globals.depth = zend_signal_globals.depth - 1;
                            if fresh15 == zend_signal_globals.blocked {
                                zend_signal_handler_unblock();
                            }
                        }
                        if php_zend_type_core::ptr_is_present(str_0.is_null()) {
                            let mut buf: [::core::ffi::c_char; 32] = [0; 32];
                            let mut res: *mut ::core::ffi::c_char = zend_print_long_to_buf(
                                (&raw mut buf as *mut ::core::ffi::c_char)
                                    .offset(::core::mem::size_of::<[::core::ffi::c_char; 32]>()
                                        as usize
                                        as isize)
                                    .offset(-(1 as ::core::ffi::c_int as isize)),
                                ((str_0 as *mut ::core::ffi::c_char).offset_from(
                                    &raw mut (*accel_shared_globals).interned_strings
                                        as *mut ::core::ffi::c_char,
                                ) as ::core::ffi::c_long
                                    / ZEND_STRING_TABLE_POS_ALIGNMENT as ::core::ffi::c_long)
                                    as zend_string_table_pos_t
                                    as zend_long,
                            );
                            accel_globals.cwd_key_len = (&raw mut buf as *mut ::core::ffi::c_char)
                                .offset(
                                    ::core::mem::size_of::<[::core::ffi::c_char; 32]>() as usize
                                        as isize,
                                )
                                .offset(-(1 as ::core::ffi::c_int as isize))
                                .offset_from(res)
                                as ::core::ffi::c_long
                                as ::core::ffi::c_int;
                            cwd_len = accel_globals.cwd_key_len;
                            cwd = &raw mut accel_globals.cwd_key as *mut ::core::ffi::c_char;
                            memcpy(
                                &raw mut accel_globals.cwd_key as *mut ::core::ffi::c_char
                                    as *mut ::core::ffi::c_void,
                                res as *const ::core::ffi::c_void,
                                (cwd_len + 1 as ::core::ffi::c_int) as size_t,
                            );
                        } else {
                            return ::core::ptr::null_mut::<zend_string>();
                        }
                    } else {
                        return ::core::ptr::null_mut::<zend_string>();
                    }
                }
            }
            if (php_zend_type_core::value_is_nonzero(accel_globals.include_path_key_len)) as ::core::ffi::c_int
                as ::core::ffi::c_long
                != 0
            {
                include_path = &raw mut accel_globals.include_path_key as *mut ::core::ffi::c_char;
                include_path_len = accel_globals.include_path_key_len;
            } else if php_zend_type_core::ptr_is_absent(accel_globals.include_path.is_null())
                || php_zend_type_core::value_is_zero((*accel_globals.include_path).len)
            {
                include_path = b"\0" as *const u8 as *const ::core::ffi::c_char;
                include_path_len = 0 as ::core::ffi::c_int;
            } else {
                include_path =
                    &raw mut (*accel_globals.include_path).val as *mut ::core::ffi::c_char;
                include_path_len = (*accel_globals.include_path).len as ::core::ffi::c_int;
                if accel_globals.include_path_check {
                    accel_globals.include_path_check = false_0 != 0;
                    if accel_globals.accelerator_enabled {
                        let mut str_1: *mut zend_string =
                            accel_find_interned_string(accel_globals.include_path);
                        if php_zend_type_core::ptr_is_absent(str_1.is_null()) {
                            zend_signal_globals.depth += 1;
                            if accel_globals.accel_directives.protect_memory {
                                zend_accel_shared_protect(false_0 != 0);
                            }
                            zend_shared_alloc_lock();
                            str_1 = accel_new_interned_string(zend_string_copy(
                                accel_globals.include_path as *mut zend_string,
                            )
                                as *mut zend_string);
                            if str_1 == accel_globals.include_path {
                                zend_string_release(str_1 as *mut zend_string);
                                str_1 = ::core::ptr::null_mut::<zend_string>();
                            }
                            zend_shared_alloc_unlock();
                            if accel_globals.accel_directives.protect_memory {
                                zend_accel_shared_protect(true_0 != 0);
                            }
                            let fresh16 = zend_signal_globals.depth;
                            zend_signal_globals.depth = zend_signal_globals.depth - 1;
                            if fresh16 == zend_signal_globals.blocked {
                                zend_signal_handler_unblock();
                            }
                        }
                        if php_zend_type_core::ptr_is_present(str_1.is_null()) {
                            let mut buf_0: [::core::ffi::c_char; 32] = [0; 32];
                            let mut res_0: *mut ::core::ffi::c_char = zend_print_long_to_buf(
                                (&raw mut buf_0 as *mut ::core::ffi::c_char)
                                    .offset(::core::mem::size_of::<[::core::ffi::c_char; 32]>()
                                        as usize
                                        as isize)
                                    .offset(-(1 as ::core::ffi::c_int as isize)),
                                ((str_1 as *mut ::core::ffi::c_char).offset_from(
                                    &raw mut (*accel_shared_globals).interned_strings
                                        as *mut ::core::ffi::c_char,
                                ) as ::core::ffi::c_long
                                    / ZEND_STRING_TABLE_POS_ALIGNMENT as ::core::ffi::c_long)
                                    as zend_string_table_pos_t
                                    as zend_long,
                            );
                            accel_globals.include_path_key_len =
                                (&raw mut buf_0 as *mut ::core::ffi::c_char)
                                    .offset(::core::mem::size_of::<[::core::ffi::c_char; 32]>()
                                        as usize
                                        as isize)
                                    .offset(-(1 as ::core::ffi::c_int as isize))
                                    .offset_from(res_0)
                                    as ::core::ffi::c_long
                                    as ::core::ffi::c_int;
                            include_path_len = accel_globals.include_path_key_len;
                            include_path =
                                &raw mut accel_globals.include_path_key as *mut ::core::ffi::c_char;
                            memcpy(
                                &raw mut accel_globals.include_path_key as *mut ::core::ffi::c_char
                                    as *mut ::core::ffi::c_void,
                                res_0 as *const ::core::ffi::c_void,
                                (include_path_len + 1 as ::core::ffi::c_int) as size_t,
                            );
                        } else {
                            return ::core::ptr::null_mut::<zend_string>();
                        }
                    } else {
                        return ::core::ptr::null_mut::<zend_string>();
                    }
                }
            }
            if ((cwd_len as size_t)
                .wrapping_add(path_length)
                .wrapping_add(include_path_len as size_t)
                .wrapping_add(2 as size_t)
                >= (4096 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as size_t)
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                return ::core::ptr::null_mut::<zend_string>();
            }
            key = &raw mut (*accel_globals.key).val as *mut ::core::ffi::c_char;
            memcpy(
                key as *mut ::core::ffi::c_void,
                path as *const ::core::ffi::c_void,
                path_length,
            );
            *key.offset(path_length as isize) = ':' as i32 as ::core::ffi::c_char;
            key_length = path_length.wrapping_add(1 as size_t) as ::core::ffi::c_int;
            memcpy(
                key.offset(key_length as isize) as *mut ::core::ffi::c_void,
                cwd as *const ::core::ffi::c_void,
                cwd_len as size_t,
            );
            key_length += cwd_len;
            if php_zend_type_core::value_is_nonzero(include_path_len) {
                *key.offset(key_length as isize) = ':' as i32 as ::core::ffi::c_char;
                key_length += 1 as ::core::ffi::c_int;
                memcpy(
                    key.offset(key_length as isize) as *mut ::core::ffi::c_void,
                    include_path as *const ::core::ffi::c_void,
                    include_path_len as size_t,
                );
                key_length += include_path_len;
            }
            if php_zend_type_core::ptr_is_present(executor_globals.current_execute_data.is_null()) as ::core::ffi::c_int
                as ::core::ffi::c_long
                != 0
                && {
                    parent_script = zend_get_executed_filename_ex();
                    php_zend_type_core::ptr_is_present(parent_script.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                }
            {
                parent_script_len = (*parent_script).len;
                while php_zend_type_core::value_is_positive(parent_script_len) {
                    parent_script_len = parent_script_len.wrapping_sub(1);
                    if *(&raw mut (*parent_script).val as *mut ::core::ffi::c_char)
                        .offset(parent_script_len as isize)
                        as ::core::ffi::c_int
                        == '/' as i32
                    {
                        break;
                    }
                }
                if ((key_length as size_t)
                    .wrapping_add(parent_script_len)
                    .wrapping_add(1 as size_t)
                    >= (4096 as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as size_t)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    return ::core::ptr::null_mut::<zend_string>();
                }
                *key.offset(key_length as isize) = ':' as i32 as ::core::ffi::c_char;
                key_length += 1 as ::core::ffi::c_int;
                memcpy(
                    key.offset(key_length as isize) as *mut ::core::ffi::c_void,
                    &raw mut (*parent_script).val as *mut ::core::ffi::c_char
                        as *const ::core::ffi::c_void,
                    parent_script_len,
                );
                key_length = (key_length as size_t).wrapping_add(parent_script_len)
                    as ::core::ffi::c_int as ::core::ffi::c_int;
            }
            *key.offset(key_length as isize) = '\0' as i32 as ::core::ffi::c_char;
            (*accel_globals.key).h = 0 as zend_ulong;
            (*accel_globals.key).len = key_length as size_t;
            return accel_globals.key;
        }
    }
    return str;
}
unsafe extern "C" fn zend_accel_discard_script(mut persistent_script: *mut zend_persistent_script) {
    if (*persistent_script).corrupted {
        return;
    }
    (*persistent_script).corrupted = true_0 != 0;
    (*persistent_script).timestamp = 0 as accel_time_t;
    (*smm_shared_globals).wasted_shared_memory = (*smm_shared_globals)
        .wasted_shared_memory
        .wrapping_add((*persistent_script).dynamic_members.memory_consumption as size_t);
    if (*smm_shared_globals).memory_exhausted {
        let mut reason: zend_accel_restart_reason = (if zend_accel_hash_is_full(
            &raw mut (*accel_shared_globals).hash,
        ) as ::core::ffi::c_int
            != 0
        {
            ACCEL_RESTART_HASH as ::core::ffi::c_int
        } else {
            ACCEL_RESTART_OOM as ::core::ffi::c_int
        }) as zend_accel_restart_reason;
        zend_accel_schedule_restart_if_necessary(reason);
    }
}
unsafe extern "C" fn zend_accel_lock_discard_script(
    mut persistent_script: *mut zend_persistent_script,
) {
    zend_shared_alloc_lock();
    zend_accel_discard_script(persistent_script);
    zend_shared_alloc_unlock();
}
#[no_mangle]
pub unsafe extern "C" fn zend_accel_invalidate(
    mut filename: *mut zend_string,
    mut force: bool,
) -> zend_result {
    let mut realpath: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut persistent_script: *mut zend_persistent_script =
        ::core::ptr::null_mut::<zend_persistent_script>();
    let mut file_found: zend_bool = true_0 != 0;
    if !accel_globals.accelerator_enabled
        || accelerator_shm_read_lock() as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int
    {
        return FAILURE;
    }
    realpath = accelerator_orig_zend_resolve_path.expect("non-null function pointer")(filename);
    if php_zend_type_core::ptr_is_absent(realpath.is_null()) {
        realpath = zend_string_copy(filename as *mut zend_string) as *mut zend_string;
        file_found = false_0 != 0;
    }
    if php_zend_type_core::ptr_is_present(accel_globals.accel_directives.file_cache.is_null()) {
        zend_file_cache_invalidate(realpath);
    }
    persistent_script = zend_accel_hash_find(&raw mut (*accel_shared_globals).hash, realpath)
        as *mut zend_persistent_script;
    if php_zend_type_core::ptr_is_present(persistent_script.is_null()) && !(*persistent_script).corrupted {
        let mut file_handle: zend_file_handle = _zend_file_handle {
            handle: C2RustUnnamed_16 {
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
        zend_stream_init_filename_ex(&raw mut file_handle, realpath as *mut zend_string);
        file_handle.opened_path = realpath as *mut zend_string;
        if php_zend_type_core::value_is_nonzero(force as ::core::ffi::c_int)
            || !accel_globals.accel_directives.validate_timestamps
            || do_validate_timestamps(persistent_script, &raw mut file_handle)
                == FAILURE as ::core::ffi::c_int
        {
            zend_signal_globals.depth += 1;
            if accel_globals.accel_directives.protect_memory {
                zend_accel_shared_protect(false_0 != 0);
            }
            zend_accel_lock_discard_script(persistent_script);
            if accel_globals.accel_directives.protect_memory {
                zend_accel_shared_protect(true_0 != 0);
            }
            let fresh26 = zend_signal_globals.depth;
            zend_signal_globals.depth = zend_signal_globals.depth - 1;
            if fresh26 == zend_signal_globals.blocked {
                zend_signal_handler_unblock();
            }
        }
        file_handle.opened_path = ::core::ptr::null_mut::<zend_string>();
        zend_destroy_file_handle(&raw mut file_handle);
        file_found = true_0 != 0;
    }
    accelerator_shm_read_unlock();
    zend_string_release_ex(realpath as *mut zend_string, 0 as ::core::ffi::c_int != 0);
    return (if php_zend_type_core::value_is_nonzero(file_found as ::core::ffi::c_int) {
        SUCCESS as ::core::ffi::c_int
    } else {
        FAILURE as ::core::ffi::c_int
    }) as zend_result;
}
unsafe extern "C" fn accel_new_interned_key(mut key: *mut zend_string) -> *mut zend_string {
    let mut new_key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if zend_accel_in_shm(key as *mut ::core::ffi::c_void) {
        return key;
    }
    zend_gc_addref(&raw mut (*key).gc);
    new_key = accel_new_interned_string(key);
    if (new_key == key) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_gc_delref(&raw mut (*key).gc);
        new_key = zend_shared_alloc(
            (24 as size_t)
                .wrapping_add((*key).len)
                .wrapping_add(1 as size_t)
                .wrapping_add((8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t,
        ) as *mut zend_string;
        if php_zend_type_core::ptr_is_present(new_key.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            zend_gc_set_refcount(&raw mut (*new_key).gc, 2 as uint32_t);
            (*new_key).gc.u.type_info = (GC_STRING | IS_STR_INTERNED << GC_FLAGS_SHIFT) as uint32_t;
            (*new_key).h = (*key).h;
            (*new_key).len = (*key).len;
            memcpy(
                &raw mut (*new_key).val as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
                &raw mut (*key).val as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
                (*new_key).len.wrapping_add(1 as size_t),
            );
        }
    }
    return new_key;
}
unsafe extern "C" fn zend_accel_add_key(
    mut key: *mut zend_string,
    mut bucket: *mut zend_accel_hash_entry,
) {
    if zend_accel_hash_find(&raw mut (*accel_shared_globals).hash, key).is_null() {
        if zend_accel_hash_is_full(&raw mut (*accel_shared_globals).hash) {
            zend_accel_error(
                ACCEL_LOG_DEBUG,
                b"No more entries in hash table!\0" as *const u8 as *const ::core::ffi::c_char,
            );
            (*smm_shared_globals).memory_exhausted = true_0 != 0;
            zend_accel_schedule_restart_if_necessary(ACCEL_RESTART_HASH);
        } else {
            let mut new_key: *mut zend_string = accel_new_interned_key(key);
            if php_zend_type_core::ptr_is_present(new_key.is_null()) {
                if !zend_accel_hash_update(
                    &raw mut (*accel_shared_globals).hash,
                    new_key,
                    1 as ::core::ffi::c_int != 0,
                    bucket as *mut ::core::ffi::c_void,
                )
                .is_null()
                {
                    zend_accel_error(
                        ACCEL_LOG_INFO,
                        b"Added key '%s'\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut (*new_key).val as *mut ::core::ffi::c_char,
                    );
                }
            } else {
                zend_accel_schedule_restart_if_necessary(ACCEL_RESTART_OOM);
            }
        }
    }
}
#[inline(always)]
unsafe extern "C" fn is_phar_file(mut filename: *mut zend_string) -> bool {
    return php_zend_type_core::ptr_is_present(filename.is_null())
        && !strstr(
            &raw mut (*filename).val as *mut ::core::ffi::c_char,
            b".phar\0" as *const u8 as *const ::core::ffi::c_char,
        )
        .is_null()
        && strstr(
            &raw mut (*filename).val as *mut ::core::ffi::c_char,
            b"://\0" as *const u8 as *const ::core::ffi::c_char,
        )
        .is_null();
}
unsafe extern "C" fn store_script_in_file_cache(
    mut new_persistent_script: *mut zend_persistent_script,
) -> *mut zend_persistent_script {
    let mut memory_used: uint32_t = 0;
    zend_shared_alloc_init_xlat_table();
    memory_used = zend_accel_script_persist_calc(new_persistent_script, 0 as ::core::ffi::c_int);
    accel_globals.mem = zend_arena_alloc(
        &raw mut compiler_globals.arena,
        memory_used.wrapping_add(64 as uint32_t) as size_t,
    );
    accel_globals.mem =
        ((accel_globals.mem as uintptr_t).wrapping_add(63 as ::core::ffi::c_long as uintptr_t)
            & !(63 as ::core::ffi::c_long) as uintptr_t) as *mut ::core::ffi::c_void;
    zend_shared_alloc_clear_xlat_table();
    new_persistent_script =
        zend_accel_script_persist(new_persistent_script, 0 as ::core::ffi::c_int);
    zend_shared_alloc_destroy_xlat_table();
    (*new_persistent_script).is_phar = is_phar_file((*new_persistent_script).script.filename);
    if ((*new_persistent_script).mem as *mut ::core::ffi::c_char)
        .offset((*new_persistent_script).size as isize)
        != accel_globals.mem as *mut ::core::ffi::c_char
    {
        zend_accel_error(
            if ((*new_persistent_script).mem as *mut ::core::ffi::c_char)
                .offset((*new_persistent_script).size as isize)
                < accel_globals.mem as *mut ::core::ffi::c_char
            {
                ACCEL_LOG_ERROR
            } else {
                ACCEL_LOG_WARNING
            },
            b"Internal error: wrong size calculation: %s start=0x%016zx, end=0x%016zx, real=0x%016zx\n\0"
                as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*new_persistent_script).script.filename).val
                as *mut ::core::ffi::c_char,
            (*new_persistent_script).mem as size_t,
            ((*new_persistent_script).mem as *mut ::core::ffi::c_char)
                .offset((*new_persistent_script).size as isize) as size_t,
            accel_globals.mem as size_t,
        );
    }
    zend_file_cache_script_store(new_persistent_script, false_0 != 0);
    return new_persistent_script;
}
unsafe extern "C" fn cache_script_in_file_cache(
    mut new_persistent_script: *mut zend_persistent_script,
    mut from_shared_memory: *mut bool,
) -> *mut zend_persistent_script {
    let mut orig_compiler_options: uint32_t = 0;
    orig_compiler_options = compiler_globals.compiler_options;
    compiler_globals.compiler_options |= ZEND_COMPILE_WITH_FILE_CACHE as uint32_t;
    zend_optimize_script(
        &raw mut (*new_persistent_script).script,
        accel_globals.accel_directives.optimization_level,
        accel_globals.accel_directives.opt_debug_level,
    );
    zend_accel_finalize_delayed_early_binding_list(new_persistent_script);
    compiler_globals.compiler_options = orig_compiler_options;
    *from_shared_memory = true_0 != 0;
    return store_script_in_file_cache(new_persistent_script);
}
unsafe extern "C" fn cache_script_in_shared_memory(
    mut new_persistent_script: *mut zend_persistent_script,
    mut key: *mut zend_string,
    mut from_shared_memory: *mut bool,
) -> *mut zend_persistent_script {
    let mut bucket: *mut zend_accel_hash_entry = ::core::ptr::null_mut::<zend_accel_hash_entry>();
    let mut memory_used: uint32_t = 0;
    let mut orig_compiler_options: uint32_t = 0;
    orig_compiler_options = compiler_globals.compiler_options;
    if php_zend_type_core::ptr_is_present(accel_globals.accel_directives.file_cache.is_null()) {
        compiler_globals.compiler_options |= ZEND_COMPILE_WITH_FILE_CACHE as uint32_t;
    }
    zend_optimize_script(
        &raw mut (*new_persistent_script).script,
        accel_globals.accel_directives.optimization_level,
        accel_globals.accel_directives.opt_debug_level,
    );
    zend_accel_finalize_delayed_early_binding_list(new_persistent_script);
    compiler_globals.compiler_options = orig_compiler_options;
    zend_shared_alloc_lock();
    bucket = zend_accel_hash_find_entry(
        &raw mut (*accel_shared_globals).hash,
        (*new_persistent_script).script.filename,
    );
    if php_zend_type_core::ptr_is_present(bucket.is_null()) {
        let mut existing_persistent_script: *mut zend_persistent_script =
            zend_accel_hash_entry_data(bucket) as *mut zend_persistent_script;
        if !(*existing_persistent_script).corrupted {
            if php_zend_type_core::ptr_is_present(key.is_null())
                && (!accel_globals.accel_directives.validate_timestamps
                    || (*new_persistent_script).timestamp
                        == (*existing_persistent_script).timestamp)
            {
                zend_accel_add_key(key, bucket);
            }
            zend_shared_alloc_unlock();
            free_persistent_script(new_persistent_script, 1 as ::core::ffi::c_int);
            *from_shared_memory = true_0 != 0;
            return existing_persistent_script;
        }
    }
    if zend_accel_hash_is_full(&raw mut (*accel_shared_globals).hash) {
        zend_accel_error(
            ACCEL_LOG_DEBUG,
            b"No more entries in hash table!\0" as *const u8 as *const ::core::ffi::c_char,
        );
        (*smm_shared_globals).memory_exhausted = true_0 != 0;
        zend_accel_schedule_restart_if_necessary(ACCEL_RESTART_HASH);
        zend_shared_alloc_unlock();
        if php_zend_type_core::ptr_is_present(accel_globals.accel_directives.file_cache.is_null()) {
            new_persistent_script = store_script_in_file_cache(new_persistent_script);
            *from_shared_memory = true_0 != 0;
        }
        return new_persistent_script;
    }
    zend_shared_alloc_init_xlat_table();
    memory_used = zend_accel_script_persist_calc(new_persistent_script, 1 as ::core::ffi::c_int);
    accel_globals.mem = zend_shared_alloc_aligned(memory_used as size_t);
    if php_zend_type_core::ptr_is_absent(accel_globals.mem.is_null()) {
        zend_shared_alloc_destroy_xlat_table();
        zend_accel_schedule_restart_if_necessary(ACCEL_RESTART_OOM);
        zend_shared_alloc_unlock();
        if php_zend_type_core::ptr_is_present(accel_globals.accel_directives.file_cache.is_null()) {
            new_persistent_script = store_script_in_file_cache(new_persistent_script);
            *from_shared_memory = true_0 != 0;
        }
        return new_persistent_script;
    }
    bzero_aligned(accel_globals.mem, memory_used as size_t);
    zend_shared_alloc_clear_xlat_table();
    new_persistent_script =
        zend_accel_script_persist(new_persistent_script, 1 as ::core::ffi::c_int);
    zend_shared_alloc_destroy_xlat_table();
    (*new_persistent_script).is_phar = is_phar_file((*new_persistent_script).script.filename);
    if ((*new_persistent_script).mem as *mut ::core::ffi::c_char)
        .offset((*new_persistent_script).size as isize)
        != accel_globals.mem as *mut ::core::ffi::c_char
    {
        zend_accel_error(
            if ((*new_persistent_script).mem as *mut ::core::ffi::c_char)
                .offset((*new_persistent_script).size as isize)
                < accel_globals.mem as *mut ::core::ffi::c_char
            {
                ACCEL_LOG_ERROR
            } else {
                ACCEL_LOG_WARNING
            },
            b"Internal error: wrong size calculation: %s start=0x%016zx, end=0x%016zx, real=0x%016zx\n\0"
                as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*new_persistent_script).script.filename).val
                as *mut ::core::ffi::c_char,
            (*new_persistent_script).mem as size_t,
            ((*new_persistent_script).mem as *mut ::core::ffi::c_char)
                .offset((*new_persistent_script).size as isize) as size_t,
            accel_globals.mem as size_t,
        );
    }
    bucket = zend_accel_hash_update(
        &raw mut (*accel_shared_globals).hash,
        (*new_persistent_script).script.filename,
        0 as ::core::ffi::c_int != 0,
        new_persistent_script as *mut ::core::ffi::c_void,
    );
    if php_zend_type_core::ptr_is_present(bucket.is_null()) {
        zend_accel_error(
            ACCEL_LOG_INFO,
            b"Cached script '%s'\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*new_persistent_script).script.filename).val as *mut ::core::ffi::c_char,
        );
        if php_zend_type_core::ptr_is_present(key.is_null())
            && !zend_string_starts_with_cstr(
                key,
                b"phar://\0" as *const u8 as *const ::core::ffi::c_char,
                strlen(b"phar://\0" as *const u8 as *const ::core::ffi::c_char),
            )
            && !zend_string_equals((*new_persistent_script).script.filename, key)
        {
            let mut new_key: *mut zend_string = accel_new_interned_key(key);
            if php_zend_type_core::ptr_is_present(new_key.is_null()) {
                if !zend_accel_hash_update(
                    &raw mut (*accel_shared_globals).hash,
                    new_key,
                    1 as ::core::ffi::c_int != 0,
                    bucket as *mut ::core::ffi::c_void,
                )
                .is_null()
                {
                    zend_accel_error(
                        ACCEL_LOG_INFO,
                        b"Added key '%s'\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut (*key).val as *mut ::core::ffi::c_char,
                    );
                } else {
                    zend_accel_error(
                        ACCEL_LOG_DEBUG,
                        b"No more entries in hash table!\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    (*smm_shared_globals).memory_exhausted = true_0 != 0;
                    zend_accel_schedule_restart_if_necessary(ACCEL_RESTART_HASH);
                }
            } else {
                zend_accel_schedule_restart_if_necessary(ACCEL_RESTART_OOM);
            }
        }
    }
    (*new_persistent_script).dynamic_members.memory_consumption =
        ((*new_persistent_script).size.wrapping_add(
            (if ::core::mem::align_of::<align_test>() < 8 as usize {
                8 as size_t
            } else {
                ::core::mem::align_of::<align_test>()
            })
            .wrapping_sub(1 as size_t),
        ) & !(if ::core::mem::align_of::<align_test>() < 8 as usize {
            8 as size_t
        } else {
            ::core::mem::align_of::<align_test>()
        })
        .wrapping_sub(1 as size_t)) as ::core::ffi::c_uint;
    zend_shared_alloc_unlock();
    if php_zend_type_core::ptr_is_present(accel_globals.accel_directives.file_cache.is_null()) {
        if accel_globals.accel_directives.protect_memory {
            zend_accel_shared_protect(true_0 != 0);
        }
        zend_file_cache_script_store(new_persistent_script, true_0 != 0);
        if accel_globals.accel_directives.protect_memory {
            zend_accel_shared_protect(false_0 != 0);
        }
    }
    *from_shared_memory = true_0 != 0;
    return new_persistent_script;
}
pub const ZEND_AUTOGLOBAL_MASK_SERVER: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const ZEND_AUTOGLOBAL_MASK_ENV: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const ZEND_AUTOGLOBAL_MASK_REQUEST: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
unsafe extern "C" fn zend_accel_get_auto_globals() -> ::core::ffi::c_int {
    let mut mask: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    if zend_hash_exists(
        &raw mut executor_globals.symbol_table,
        *zend_known_strings.offset(ZEND_STR_AUTOGLOBAL_SERVER as ::core::ffi::c_int as isize),
    ) {
        mask |= ZEND_AUTOGLOBAL_MASK_SERVER;
    }
    if zend_hash_exists(
        &raw mut executor_globals.symbol_table,
        *zend_known_strings.offset(ZEND_STR_AUTOGLOBAL_ENV as ::core::ffi::c_int as isize),
    ) {
        mask |= ZEND_AUTOGLOBAL_MASK_ENV;
    }
    if zend_hash_exists(
        &raw mut executor_globals.symbol_table,
        *zend_known_strings.offset(ZEND_STR_AUTOGLOBAL_REQUEST as ::core::ffi::c_int as isize),
    ) {
        mask |= ZEND_AUTOGLOBAL_MASK_REQUEST;
    }
    return mask;
}
unsafe extern "C" fn zend_accel_set_auto_globals(mut mask: ::core::ffi::c_int) {
    if php_zend_type_core::flags_any_set(mask, ZEND_AUTOGLOBAL_MASK_SERVER) {
        zend_is_auto_global(
            *zend_known_strings.offset(ZEND_STR_AUTOGLOBAL_SERVER as ::core::ffi::c_int as isize)
                as *mut zend_string,
        );
    }
    if php_zend_type_core::flags_any_set(mask, ZEND_AUTOGLOBAL_MASK_ENV) {
        zend_is_auto_global(
            *zend_known_strings.offset(ZEND_STR_AUTOGLOBAL_ENV as ::core::ffi::c_int as isize)
                as *mut zend_string,
        );
    }
    if php_zend_type_core::flags_any_set(mask, ZEND_AUTOGLOBAL_MASK_REQUEST) {
        zend_is_auto_global(
            *zend_known_strings.offset(ZEND_STR_AUTOGLOBAL_REQUEST as ::core::ffi::c_int as isize)
                as *mut zend_string,
        );
    }
    accel_globals.auto_globals_mask |= mask;
}
unsafe extern "C" fn opcache_compile_file(
    mut file_handle: *mut zend_file_handle,
    mut type_0: ::core::ffi::c_int,
    mut op_array_p: *mut *mut zend_op_array,
) -> *mut zend_persistent_script {
    let mut new_persistent_script: *mut zend_persistent_script =
        ::core::ptr::null_mut::<zend_persistent_script>();
    let mut orig_functions_count: uint32_t = 0;
    let mut orig_class_count: uint32_t = 0;
    let mut orig_active_op_array: *mut zend_op_array = ::core::ptr::null_mut::<zend_op_array>();
    let mut op_array: *mut zend_op_array = ::core::ptr::null_mut::<zend_op_array>();
    let mut do_bailout: bool = false_0 != 0;
    let mut timestamp: accel_time_t = 0 as accel_time_t;
    let mut orig_compiler_options: uint32_t = 0 as uint32_t;
    if (*file_handle).type_0 as ::core::ffi::c_int == ZEND_HANDLE_FILENAME as ::core::ffi::c_int {
        if accelerator_orig_zend_stream_open_function.expect("non-null function pointer")(
            file_handle,
        ) as ::core::ffi::c_int
            != SUCCESS as ::core::ffi::c_int
        {
            *op_array_p = ::core::ptr::null_mut::<zend_op_array>();
            if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                if type_0 == ZEND_REQUIRE {
                    zend_message_dispatcher(
                        ZMSG_FAILED_REQUIRE_FOPEN as zend_long,
                        &raw mut (*(*file_handle).filename).val as *mut ::core::ffi::c_char
                            as *const ::core::ffi::c_void,
                    );
                } else {
                    zend_message_dispatcher(
                        ZMSG_FAILED_INCLUDE_FOPEN as zend_long,
                        &raw mut (*(*file_handle).filename).val as *mut ::core::ffi::c_char
                            as *const ::core::ffi::c_void,
                    );
                }
            }
            return ::core::ptr::null_mut::<zend_persistent_script>();
        }
    }
    if php_zend_type_core::ptr_is_present((*file_handle).opened_path.is_null())
        && zend_accel_blacklist_is_blacklisted(
            &raw mut accel_blacklist,
            &raw mut (*(*file_handle).opened_path).val as *mut ::core::ffi::c_char,
            (*(*file_handle).opened_path).len,
        ) as ::core::ffi::c_int
            != 0
    {
        if accel_globals.accel_directives.protect_memory {
            zend_accel_shared_protect(false_0 != 0);
        }
        (*accel_shared_globals).blacklist_misses =
            (*accel_shared_globals).blacklist_misses.wrapping_add(1);
        if accel_globals.accel_directives.protect_memory {
            zend_accel_shared_protect(true_0 != 0);
        }
        *op_array_p =
            accelerator_orig_compile_file.expect("non-null function pointer")(file_handle, type_0);
        return ::core::ptr::null_mut::<zend_persistent_script>();
    }
    if php_zend_type_core::value_is_nonzero(accel_globals.accel_directives.validate_timestamps as ::core::ffi::c_int)
        || php_zend_type_core::value_is_nonzero(accel_globals.accel_directives.file_update_protection)
        || php_zend_type_core::value_is_positive(accel_globals.accel_directives.max_file_size)
    {
        let mut size: size_t = 0 as size_t;
        timestamp = zend_get_file_handle_timestamp(
            file_handle,
            if php_zend_type_core::value_is_positive(accel_globals.accel_directives.max_file_size) {
                &raw mut size
            } else {
                ::core::ptr::null_mut::<size_t>()
            },
        );
        if php_zend_type_core::value_is_zero(timestamp) {
            *op_array_p = accelerator_orig_compile_file.expect("non-null function pointer")(
                file_handle,
                type_0,
            );
            return ::core::ptr::null_mut::<zend_persistent_script>();
        }
        if php_zend_type_core::value_is_nonzero(accel_globals.accel_directives.file_update_protection)
            && ((accel_globals.request_time as zend_ulong)
                .wrapping_sub(accel_globals.accel_directives.file_update_protection)
                as accel_time_t)
                < timestamp
        {
            *op_array_p = accelerator_orig_compile_file.expect("non-null function pointer")(
                file_handle,
                type_0,
            );
            return ::core::ptr::null_mut::<zend_persistent_script>();
        }
        if php_zend_type_core::value_is_positive(accel_globals.accel_directives.max_file_size)
            && size > accel_globals.accel_directives.max_file_size as size_t
        {
            if accel_globals.accel_directives.protect_memory {
                zend_accel_shared_protect(false_0 != 0);
            }
            (*accel_shared_globals).blacklist_misses =
                (*accel_shared_globals).blacklist_misses.wrapping_add(1);
            if accel_globals.accel_directives.protect_memory {
                zend_accel_shared_protect(true_0 != 0);
            }
            *op_array_p = accelerator_orig_compile_file.expect("non-null function pointer")(
                file_handle,
                type_0,
            );
            return ::core::ptr::null_mut::<zend_persistent_script>();
        }
    }
    orig_active_op_array = compiler_globals.active_op_array;
    orig_functions_count = (*executor_globals.function_table).nNumUsed;
    orig_class_count = (*executor_globals.class_table).nNumUsed;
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
        orig_compiler_options = compiler_globals.compiler_options;
        compiler_globals.compiler_options |= ZEND_COMPILE_HANDLE_OP_ARRAY as uint32_t;
        compiler_globals.compiler_options |= ZEND_COMPILE_DELAYED_BINDING as uint32_t;
        compiler_globals.compiler_options |= ZEND_COMPILE_NO_CONSTANT_SUBSTITUTION as uint32_t;
        compiler_globals.compiler_options |= ZEND_COMPILE_IGNORE_OTHER_FILES as uint32_t;
        compiler_globals.compiler_options |= ZEND_COMPILE_IGNORE_OBSERVER as uint32_t;
        if php_zend_type_core::ptr_is_present(accel_globals.accel_directives.file_cache.is_null()) {
            compiler_globals.compiler_options |= ZEND_COMPILE_WITH_FILE_CACHE as uint32_t;
            compiler_globals.compiler_options |= ZEND_COMPILE_IGNORE_INTERNAL_CLASSES as uint32_t;
        }
        *op_array_p =
            accelerator_orig_compile_file.expect("non-null function pointer")(file_handle, type_0);
        op_array = *op_array_p;
        compiler_globals.compiler_options = orig_compiler_options;
    } else {
        executor_globals.bailout = __orig_bailout;
        op_array = ::core::ptr::null_mut::<zend_op_array>();
        do_bailout = true_0 != 0;
        compiler_globals.compiler_options = orig_compiler_options;
    }
    executor_globals.bailout = __orig_bailout;
    compiler_globals.active_op_array = orig_active_op_array;
    if php_zend_type_core::ptr_is_absent(op_array.is_null()) {
        if do_bailout {
            executor_globals.record_errors = false_0 != 0;
            zend_free_recorded_errors();
            _zend_bailout(
                b"/home/hatch/workspace/php-src/ext/opcache/ZendAccelerator.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1999 as uint32_t,
            );
        }
        return ::core::ptr::null_mut::<zend_persistent_script>();
    }
    new_persistent_script = create_persistent_script();
    (*new_persistent_script).script.main_op_array = *op_array;
    zend_accel_move_user_functions(
        compiler_globals.function_table,
        (*compiler_globals.function_table)
            .nNumUsed
            .wrapping_sub(orig_functions_count),
        &raw mut (*new_persistent_script).script,
    );
    zend_accel_move_user_classes(
        compiler_globals.class_table,
        (*compiler_globals.class_table)
            .nNumUsed
            .wrapping_sub(orig_class_count),
        &raw mut (*new_persistent_script).script,
    );
    zend_accel_build_delayed_early_binding_list(new_persistent_script);
    _efree(op_array as *mut ::core::ffi::c_void);
    if core_globals.auto_globals_jit {
        (*new_persistent_script).ping_auto_globals_mask = zend_accel_get_auto_globals();
    }
    if accel_globals.accel_directives.validate_timestamps {
        (*new_persistent_script).timestamp = timestamp;
        (*new_persistent_script).dynamic_members.revalidate =
            (accel_globals.request_time as zend_ulong)
                .wrapping_add(accel_globals.accel_directives.revalidate_freq) as time_t;
    }
    if php_zend_type_core::ptr_is_present((*file_handle).opened_path.is_null()) {
        (*new_persistent_script).script.filename =
            zend_string_copy((*file_handle).opened_path) as *mut zend_string;
    } else {
        (*new_persistent_script).script.filename =
            zend_string_copy((*file_handle).filename) as *mut zend_string;
    }
    zend_string_hash_val((*new_persistent_script).script.filename as *mut zend_string);
    return new_persistent_script;
}
unsafe extern "C" fn file_cache_compile_file(
    mut file_handle: *mut zend_file_handle,
    mut type_0: ::core::ffi::c_int,
) -> *mut zend_op_array {
    let mut persistent_script: *mut zend_persistent_script =
        ::core::ptr::null_mut::<zend_persistent_script>();
    let mut op_array: *mut zend_op_array = ::core::ptr::null_mut::<zend_op_array>();
    let mut from_memory: bool = false;
    if php_is_stream_path(&raw mut (*(*file_handle).filename).val as *mut ::core::ffi::c_char)
        as ::core::ffi::c_int
        != 0
        && !is_cacheable_stream_path((*file_handle).filename)
    {
        return accelerator_orig_compile_file.expect("non-null function pointer")(
            file_handle,
            type_0,
        );
    }
    if php_zend_type_core::ptr_is_absent((*file_handle).opened_path.is_null()) {
        if (*file_handle).type_0 as ::core::ffi::c_int == ZEND_HANDLE_FILENAME as ::core::ffi::c_int
            && accelerator_orig_zend_stream_open_function.expect("non-null function pointer")(
                file_handle,
            ) as ::core::ffi::c_int
                == FAILURE as ::core::ffi::c_int
        {
            if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                if type_0 == ZEND_REQUIRE {
                    zend_message_dispatcher(
                        ZMSG_FAILED_REQUIRE_FOPEN as zend_long,
                        &raw mut (*(*file_handle).filename).val as *mut ::core::ffi::c_char
                            as *const ::core::ffi::c_void,
                    );
                } else {
                    zend_message_dispatcher(
                        ZMSG_FAILED_INCLUDE_FOPEN as zend_long,
                        &raw mut (*(*file_handle).filename).val as *mut ::core::ffi::c_char
                            as *const ::core::ffi::c_void,
                    );
                }
            }
            return ::core::ptr::null_mut::<zend_op_array>();
        }
    }
    zend_signal_globals.depth += 1;
    if accel_globals.accel_directives.protect_memory {
        zend_accel_shared_protect(false_0 != 0);
    }
    persistent_script = zend_file_cache_script_load(file_handle);
    if accel_globals.accel_directives.protect_memory {
        zend_accel_shared_protect(true_0 != 0);
    }
    let fresh23 = zend_signal_globals.depth;
    zend_signal_globals.depth = zend_signal_globals.depth - 1;
    if fresh23 == zend_signal_globals.blocked {
        zend_signal_handler_unblock();
    }
    if php_zend_type_core::ptr_is_present(persistent_script.is_null()) {
        if php_zend_type_core::ptr_is_present((*persistent_script).script.filename.is_null()) {
            if php_zend_type_core::ptr_is_absent(executor_globals.current_execute_data.is_null())
                || php_zend_type_core::ptr_is_absent((*executor_globals.current_execute_data).opline.is_null())
                || php_zend_type_core::ptr_is_absent((*executor_globals.current_execute_data).func.is_null())
                || !((*(*executor_globals.current_execute_data).func)
                    .common
                    .type_0 as ::core::ffi::c_int
                    != ZEND_INTERNAL_FUNCTION)
                || (*(*executor_globals.current_execute_data).opline).opcode as ::core::ffi::c_int
                    != ZEND_INCLUDE_OR_EVAL
                || (*(*executor_globals.current_execute_data).opline).extended_value
                    != ZEND_INCLUDE_ONCE as uint32_t
                    && (*(*executor_globals.current_execute_data).opline).extended_value
                        != ZEND_REQUIRE_ONCE as uint32_t
            {
                if !zend_hash_add_empty_element(
                    &raw mut executor_globals.included_files,
                    (*persistent_script).script.filename as *mut zend_string,
                )
                .is_null()
                {
                    if (*persistent_script).is_phar {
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
                                st_atim: timespec {
                                    tv_sec: 0,
                                    tv_nsec: 0,
                                },
                                st_mtim: timespec {
                                    tv_sec: 0,
                                    tv_nsec: 0,
                                },
                                st_ctim: timespec {
                                    tv_sec: 0,
                                    tv_nsec: 0,
                                },
                                __glibc_reserved: [0; 3],
                            },
                        };
                        let mut fname: *mut ::core::ffi::c_char = (if 0 != 0 {
                            if (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                                .wrapping_add((*(*persistent_script).script.filename).len as usize)
                                <= 8 as usize
                            {
                                _emalloc_8()
                            } else if (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                                .wrapping_add((*(*persistent_script).script.filename).len as usize)
                                <= 16 as usize
                            {
                                _emalloc_16()
                            } else if (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                                .wrapping_add((*(*persistent_script).script.filename).len as usize)
                                <= 24 as usize
                            {
                                _emalloc_24()
                            } else if (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                                .wrapping_add((*(*persistent_script).script.filename).len as usize)
                                <= 32 as usize
                            {
                                _emalloc_32()
                            } else if (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                                .wrapping_add((*(*persistent_script).script.filename).len as usize)
                                <= 40 as usize
                            {
                                _emalloc_40()
                            } else if (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                                .wrapping_add((*(*persistent_script).script.filename).len as usize)
                                <= 48 as usize
                            {
                                _emalloc_48()
                            } else if (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                                .wrapping_add((*(*persistent_script).script.filename).len as usize)
                                <= 56 as usize
                            {
                                _emalloc_56()
                            } else if (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                                .wrapping_add((*(*persistent_script).script.filename).len as usize)
                                <= 64 as usize
                            {
                                _emalloc_64()
                            } else if (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                                .wrapping_add((*(*persistent_script).script.filename).len as usize)
                                <= 80 as usize
                            {
                                _emalloc_80()
                            } else if (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                                .wrapping_add((*(*persistent_script).script.filename).len as usize)
                                <= 96 as usize
                            {
                                _emalloc_96()
                            } else if (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                                .wrapping_add((*(*persistent_script).script.filename).len as usize)
                                <= 112 as usize
                            {
                                _emalloc_112()
                            } else if (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                                .wrapping_add((*(*persistent_script).script.filename).len as usize)
                                <= 128 as usize
                            {
                                _emalloc_128()
                            } else if (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                                .wrapping_add((*(*persistent_script).script.filename).len as usize)
                                <= 160 as usize
                            {
                                _emalloc_160()
                            } else if (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                                .wrapping_add((*(*persistent_script).script.filename).len as usize)
                                <= 192 as usize
                            {
                                _emalloc_192()
                            } else if (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                                .wrapping_add((*(*persistent_script).script.filename).len as usize)
                                <= 224 as usize
                            {
                                _emalloc_224()
                            } else if (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                                .wrapping_add((*(*persistent_script).script.filename).len as usize)
                                <= 256 as usize
                            {
                                _emalloc_256()
                            } else if (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                                .wrapping_add((*(*persistent_script).script.filename).len as usize)
                                <= 320 as usize
                            {
                                _emalloc_320()
                            } else if (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                                .wrapping_add((*(*persistent_script).script.filename).len as usize)
                                <= 384 as usize
                            {
                                _emalloc_384()
                            } else if (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                                .wrapping_add((*(*persistent_script).script.filename).len as usize)
                                <= 448 as usize
                            {
                                _emalloc_448()
                            } else if (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                                .wrapping_add((*(*persistent_script).script.filename).len as usize)
                                <= 512 as usize
                            {
                                _emalloc_512()
                            } else if (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                                .wrapping_add((*(*persistent_script).script.filename).len as usize)
                                <= 640 as usize
                            {
                                _emalloc_640()
                            } else if (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                                .wrapping_add((*(*persistent_script).script.filename).len as usize)
                                <= 768 as usize
                            {
                                _emalloc_768()
                            } else if (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                                .wrapping_add((*(*persistent_script).script.filename).len as usize)
                                <= 896 as usize
                            {
                                _emalloc_896()
                            } else if (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                                .wrapping_add((*(*persistent_script).script.filename).len as usize)
                                <= 1024 as usize
                            {
                                _emalloc_1024()
                            } else if (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                                .wrapping_add((*(*persistent_script).script.filename).len as usize)
                                <= 1280 as usize
                            {
                                _emalloc_1280()
                            } else if (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                                .wrapping_add((*(*persistent_script).script.filename).len as usize)
                                <= 1536 as usize
                            {
                                _emalloc_1536()
                            } else if (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                                .wrapping_add((*(*persistent_script).script.filename).len as usize)
                                <= 1792 as usize
                            {
                                _emalloc_1792()
                            } else if (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                                .wrapping_add((*(*persistent_script).script.filename).len as usize)
                                <= 2048 as usize
                            {
                                _emalloc_2048()
                            } else if (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                                .wrapping_add((*(*persistent_script).script.filename).len as usize)
                                <= 2560 as usize
                            {
                                _emalloc_2560()
                            } else if (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                                .wrapping_add((*(*persistent_script).script.filename).len as usize)
                                <= 3072 as usize
                            {
                                _emalloc_3072()
                            } else if (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                                .wrapping_add((*(*persistent_script).script.filename).len as usize)
                                <= ZEND_MM_MAX_LARGE_SIZE
                            {
                                _emalloc_large(
                                    (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
                                        .wrapping_add((*(*persistent_script).script.filename).len),
                                )
                            } else {
                                _emalloc_huge(
                                    (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
                                        .wrapping_add((*(*persistent_script).script.filename).len),
                                )
                            }
                        } else {
                            _emalloc(
                                (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
                                    .wrapping_add((*(*persistent_script).script.filename).len),
                            )
                        })
                            as *mut ::core::ffi::c_char;
                        memcpy(
                            fname as *mut ::core::ffi::c_void,
                            b"phar://\0" as *const u8 as *const ::core::ffi::c_char
                                as *const ::core::ffi::c_void,
                            (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
                                .wrapping_sub(1 as size_t),
                        );
                        memcpy(
                            fname
                                .offset(::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize
                                    as isize)
                                .offset(-(1 as ::core::ffi::c_int as isize))
                                as *mut ::core::ffi::c_void,
                            &raw mut (*(*persistent_script).script.filename).val
                                as *mut ::core::ffi::c_char
                                as *const ::core::ffi::c_void,
                            (*(*persistent_script).script.filename)
                                .len
                                .wrapping_add(1 as size_t),
                        );
                        _php_stream_stat_path(
                            fname,
                            0 as ::core::ffi::c_int,
                            &raw mut ssb,
                            ::core::ptr::null_mut::<php_stream_context>(),
                        );
                        _efree(fname as *mut ::core::ffi::c_void);
                    }
                }
            }
        }
        zend_emit_recorded_errors_ex(
            (*persistent_script).num_warnings,
            (*persistent_script).warnings,
        );
        if (*persistent_script).ping_auto_globals_mask & !accel_globals.auto_globals_mask != 0 {
            zend_accel_set_auto_globals(
                (*persistent_script).ping_auto_globals_mask & !accel_globals.auto_globals_mask,
            );
        }
        return zend_accel_load_script(persistent_script, 1 as ::core::ffi::c_int);
    }
    zend_begin_record_errors();
    persistent_script = opcache_compile_file(file_handle, type_0, &raw mut op_array);
    if php_zend_type_core::ptr_is_present(persistent_script.is_null()) {
        if accel_globals.accel_directives.record_warnings {
            (*persistent_script).num_warnings = executor_globals.num_errors;
            (*persistent_script).warnings = executor_globals.errors;
        }
        from_memory = false_0 != 0;
        persistent_script = cache_script_in_file_cache(persistent_script, &raw mut from_memory);
        zend_emit_recorded_errors();
        zend_free_recorded_errors();
        return zend_accel_load_script(persistent_script, from_memory as ::core::ffi::c_int);
    }
    zend_emit_recorded_errors();
    zend_free_recorded_errors();
    return op_array;
}
unsafe extern "C" fn check_persistent_script_access(
    mut persistent_script: *mut zend_persistent_script,
) -> ::core::ffi::c_int {
    let mut phar_path: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut ptr: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    if (*(*persistent_script).script.filename).len
        < ::core::mem::size_of::<[::core::ffi::c_char; 13]>() as usize
        || memcmp(
            &raw mut (*(*persistent_script).script.filename).val as *mut ::core::ffi::c_char
                as *const ::core::ffi::c_void,
            b"phar://\0" as *const u8 as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
            (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) != 0
    {
        return (access(
            &raw mut (*(*persistent_script).script.filename).val as *mut ::core::ffi::c_char,
            R_OK,
        ) != 0 as ::core::ffi::c_int) as ::core::ffi::c_int;
    } else {
        phar_path = _estrdup(
            (&raw mut (*(*persistent_script).script.filename).val as *mut ::core::ffi::c_char)
                .offset(::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize as isize)
                .offset(-(1 as ::core::ffi::c_int as isize)),
        );
        ptr = strstr(
            phar_path,
            b".phar/\0" as *const u8 as *const ::core::ffi::c_char,
        );
        if php_zend_type_core::ptr_is_present(ptr.is_null()) {
            *ptr.offset(::core::mem::size_of::<[::core::ffi::c_char; 7]>() as usize as isize)
                .offset(-(2 as ::core::ffi::c_int as isize)) = 0 as ::core::ffi::c_char;
        }
        let mut ret: bool = access(phar_path, R_OK) != 0 as ::core::ffi::c_int;
        _efree(phar_path as *mut ::core::ffi::c_void);
        return ret as ::core::ffi::c_int;
    };
}
#[no_mangle]
pub unsafe extern "C" fn persistent_compile_file(
    mut file_handle: *mut zend_file_handle,
    mut type_0: ::core::ffi::c_int,
) -> *mut zend_op_array {
    let mut persistent_script: *mut zend_persistent_script =
        ::core::ptr::null_mut::<zend_persistent_script>();
    let mut key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut from_shared_memory: bool = false;
    if php_zend_type_core::ptr_is_absent((*file_handle).filename.is_null()) || !accel_globals.accelerator_enabled {
        accel_globals.cache_opline = ::core::ptr::null::<zend_op>();
        accel_globals.cache_persistent_script = ::core::ptr::null_mut::<zend_persistent_script>();
        if php_zend_type_core::ptr_is_present((*file_handle).filename.is_null())
            && php_zend_type_core::ptr_is_present(accel_globals.accel_directives.file_cache.is_null())
            && php_zend_type_core::value_is_nonzero(accel_globals.enabled as ::core::ffi::c_int)
            && php_zend_type_core::value_is_nonzero(accel_startup_ok as ::core::ffi::c_int)
        {
            return file_cache_compile_file(file_handle, type_0);
        }
        return accelerator_orig_compile_file.expect("non-null function pointer")(
            file_handle,
            type_0,
        );
    } else if file_cache_only {
        accel_globals.cache_opline = ::core::ptr::null::<zend_op>();
        accel_globals.cache_persistent_script = ::core::ptr::null_mut::<zend_persistent_script>();
        return file_cache_compile_file(file_handle, type_0);
    } else if php_zend_type_core::value_is_nonzero((*accel_shared_globals).restart_in_progress as ::core::ffi::c_int)
        && php_zend_type_core::value_is_nonzero(accel_restart_is_active())
    {
        if php_zend_type_core::ptr_is_present(accel_globals.accel_directives.file_cache.is_null()) {
            return file_cache_compile_file(file_handle, type_0);
        }
        accel_globals.cache_opline = ::core::ptr::null::<zend_op>();
        accel_globals.cache_persistent_script = ::core::ptr::null_mut::<zend_persistent_script>();
        return accelerator_orig_compile_file.expect("non-null function pointer")(
            file_handle,
            type_0,
        );
    }
    if php_zend_type_core::ptr_is_present(accel_globals.cache_persistent_script.is_null())
        && (php_zend_type_core::ptr_is_absent(executor_globals.current_execute_data.is_null())
            && php_zend_type_core::value_is_nonzero((*file_handle).primary_script as ::core::ffi::c_int)
            && php_zend_type_core::ptr_is_absent(accel_globals.cache_opline.is_null())
            || php_zend_type_core::ptr_is_present(executor_globals.current_execute_data.is_null())
                && php_zend_type_core::ptr_is_present((*executor_globals.current_execute_data).func.is_null())
                && (*(*executor_globals.current_execute_data).func)
                    .common
                    .type_0 as ::core::ffi::c_int
                    != ZEND_INTERNAL_FUNCTION
                && accel_globals.cache_opline == (*executor_globals.current_execute_data).opline)
    {
        persistent_script = accel_globals.cache_persistent_script;
        if php_zend_type_core::value_is_nonzero((*accel_globals.key).len) {
            key = accel_globals.key;
        }
    } else {
        if !accel_globals.accel_directives.revalidate_path {
            key = accel_make_persistent_key((*file_handle).filename as *mut zend_string);
            if php_zend_type_core::ptr_is_absent(key.is_null()) {
                accel_globals.cache_opline = ::core::ptr::null::<zend_op>();
                accel_globals.cache_persistent_script =
                    ::core::ptr::null_mut::<zend_persistent_script>();
                return accelerator_orig_compile_file.expect("non-null function pointer")(
                    file_handle,
                    type_0,
                );
            }
            persistent_script = zend_accel_hash_find(&raw mut (*accel_shared_globals).hash, key)
                as *mut zend_persistent_script;
        } else if (php_is_stream_path(
            &raw mut (*(*file_handle).filename).val as *mut ::core::ffi::c_char,
        ) as ::core::ffi::c_int
            != 0
            && !is_cacheable_stream_path((*file_handle).filename))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            accel_globals.cache_opline = ::core::ptr::null::<zend_op>();
            accel_globals.cache_persistent_script =
                ::core::ptr::null_mut::<zend_persistent_script>();
            return accelerator_orig_compile_file.expect("non-null function pointer")(
                file_handle,
                type_0,
            );
        }
        if php_zend_type_core::ptr_is_absent(persistent_script.is_null()) {
            let mut bucket: *mut zend_accel_hash_entry =
                ::core::ptr::null_mut::<zend_accel_hash_entry>();
            if (*file_handle).type_0 as ::core::ffi::c_int
                == ZEND_HANDLE_FILENAME as ::core::ffi::c_int
                && accelerator_orig_zend_stream_open_function.expect("non-null function pointer")(
                    file_handle,
                ) as ::core::ffi::c_int
                    == FAILURE as ::core::ffi::c_int
            {
                if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                    if type_0 == ZEND_REQUIRE {
                        zend_message_dispatcher(
                            ZMSG_FAILED_REQUIRE_FOPEN as zend_long,
                            &raw mut (*(*file_handle).filename).val as *mut ::core::ffi::c_char
                                as *const ::core::ffi::c_void,
                        );
                    } else {
                        zend_message_dispatcher(
                            ZMSG_FAILED_INCLUDE_FOPEN as zend_long,
                            &raw mut (*(*file_handle).filename).val as *mut ::core::ffi::c_char
                                as *const ::core::ffi::c_void,
                        );
                    }
                }
                return ::core::ptr::null_mut::<zend_op_array>();
            }
            if php_zend_type_core::ptr_is_present((*file_handle).opened_path.is_null()) {
                bucket = zend_accel_hash_find_entry(
                    &raw mut (*accel_shared_globals).hash,
                    (*file_handle).opened_path as *mut zend_string,
                );
                if php_zend_type_core::ptr_is_present(bucket.is_null()) {
                    persistent_script = zend_accel_hash_entry_data(bucket) as *mut zend_persistent_script;
                    if php_zend_type_core::ptr_is_present(key.is_null()) && !(*persistent_script).corrupted {
                        zend_signal_globals.depth += 1;
                        if accel_globals.accel_directives.protect_memory {
                            zend_accel_shared_protect(false_0 != 0);
                        }
                        zend_shared_alloc_lock();
                        zend_accel_add_key(key, bucket);
                        zend_shared_alloc_unlock();
                        if accel_globals.accel_directives.protect_memory {
                            zend_accel_shared_protect(true_0 != 0);
                        }
                        let fresh17 = zend_signal_globals.depth;
                        zend_signal_globals.depth = zend_signal_globals.depth - 1;
                        if fresh17 == zend_signal_globals.blocked {
                            zend_signal_handler_unblock();
                        }
                    }
                }
            }
        }
    }
    accel_globals.cache_opline = ::core::ptr::null::<zend_op>();
    accel_globals.cache_persistent_script = ::core::ptr::null_mut::<zend_persistent_script>();
    if php_zend_type_core::ptr_is_present(persistent_script.is_null()) && php_zend_type_core::value_is_nonzero((*persistent_script).corrupted as ::core::ffi::c_int) {
        persistent_script = ::core::ptr::null_mut::<zend_persistent_script>();
    }
    if !accel_globals.counted {
        if accel_activate_add() as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int {
            if php_zend_type_core::ptr_is_present(accel_globals.accel_directives.file_cache.is_null()) {
                return file_cache_compile_file(file_handle, type_0);
            }
            return accelerator_orig_compile_file.expect("non-null function pointer")(
                file_handle,
                type_0,
            );
        }
        accel_globals.counted = true_0 != 0;
    }
    if php_zend_type_core::ptr_is_present(persistent_script.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        && accel_globals.accel_directives.validate_permission as ::core::ffi::c_int
            as ::core::ffi::c_long
            != 0
        && (*file_handle).type_0 as ::core::ffi::c_int == ZEND_HANDLE_FILENAME as ::core::ffi::c_int
        && (check_persistent_script_access(persistent_script) != 0) as ::core::ffi::c_int
            as ::core::ffi::c_long
            != 0
    {
        if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
            if type_0 == ZEND_REQUIRE {
                zend_message_dispatcher(
                    ZMSG_FAILED_REQUIRE_FOPEN as zend_long,
                    &raw mut (*(*file_handle).filename).val as *mut ::core::ffi::c_char
                        as *const ::core::ffi::c_void,
                );
            } else {
                zend_message_dispatcher(
                    ZMSG_FAILED_INCLUDE_FOPEN as zend_long,
                    &raw mut (*(*file_handle).filename).val as *mut ::core::ffi::c_char
                        as *const ::core::ffi::c_void,
                );
            }
        }
        return ::core::ptr::null_mut::<zend_op_array>();
    }
    zend_signal_globals.depth += 1;
    if accel_globals.accel_directives.protect_memory {
        zend_accel_shared_protect(false_0 != 0);
    }
    if php_zend_type_core::ptr_is_present(persistent_script.is_null())
        && php_zend_type_core::value_is_nonzero(accel_globals.accel_directives.validate_timestamps as ::core::ffi::c_int)
    {
        if validate_timestamp_and_record(persistent_script, file_handle) as ::core::ffi::c_int
            == FAILURE as ::core::ffi::c_int
        {
            zend_accel_lock_discard_script(persistent_script);
            persistent_script = ::core::ptr::null_mut::<zend_persistent_script>();
        }
    }
    if php_zend_type_core::ptr_is_absent(persistent_script.is_null()) && php_zend_type_core::ptr_is_present(accel_globals.accel_directives.file_cache.is_null()) {
        persistent_script = zend_file_cache_script_load(file_handle);
    }
    if php_zend_type_core::ptr_is_absent(persistent_script.is_null()) {
        let mut old_const_num: uint32_t =
            zend_hash_next_free_element(executor_globals.zend_constants) as uint32_t;
        let mut op_array: *mut zend_op_array = ::core::ptr::null_mut::<zend_op_array>();
        (*accel_shared_globals).misses = (*accel_shared_globals).misses.wrapping_add(1);
        if php_zend_type_core::value_is_nonzero((*smm_shared_globals).memory_exhausted as ::core::ffi::c_int)
            || php_zend_type_core::value_is_nonzero((*accel_shared_globals).restart_pending as ::core::ffi::c_int)
        {
            if accel_globals.accel_directives.protect_memory {
                zend_accel_shared_protect(true_0 != 0);
            }
            let fresh18 = zend_signal_globals.depth;
            zend_signal_globals.depth = zend_signal_globals.depth - 1;
            if fresh18 == zend_signal_globals.blocked {
                zend_signal_handler_unblock();
            }
            if php_zend_type_core::ptr_is_present(accel_globals.accel_directives.file_cache.is_null()) {
                return file_cache_compile_file(file_handle, type_0);
            }
            return accelerator_orig_compile_file.expect("non-null function pointer")(
                file_handle,
                type_0,
            );
        }
        zend_begin_record_errors();
        if accel_globals.accel_directives.protect_memory {
            zend_accel_shared_protect(true_0 != 0);
        }
        let fresh19 = zend_signal_globals.depth;
        zend_signal_globals.depth = zend_signal_globals.depth - 1;
        if fresh19 == zend_signal_globals.blocked {
            zend_signal_handler_unblock();
        }
        persistent_script = opcache_compile_file(file_handle, type_0, &raw mut op_array);
        zend_signal_globals.depth += 1;
        if accel_globals.accel_directives.protect_memory {
            zend_accel_shared_protect(false_0 != 0);
        }
        from_shared_memory = false_0 != 0;
        if php_zend_type_core::ptr_is_present(persistent_script.is_null()) {
            if accel_globals.accel_directives.record_warnings {
                (*persistent_script).num_warnings = executor_globals.num_errors;
                (*persistent_script).warnings = executor_globals.errors;
            }
            let mut orig_gc_state: bool = gc_enable(false_0 != 0);
            persistent_script =
                cache_script_in_shared_memory(persistent_script, key, &raw mut from_shared_memory);
            gc_enable(orig_gc_state);
        }
        if php_zend_type_core::ptr_is_absent(persistent_script.is_null()) {
            if accel_globals.accel_directives.protect_memory {
                zend_accel_shared_protect(true_0 != 0);
            }
            let fresh20 = zend_signal_globals.depth;
            zend_signal_globals.depth = zend_signal_globals.depth - 1;
            if fresh20 == zend_signal_globals.blocked {
                zend_signal_handler_unblock();
            }
            zend_emit_recorded_errors();
            zend_free_recorded_errors();
            return op_array;
        }
        if from_shared_memory {
            let mut new_const_num: uint32_t =
                zend_hash_next_free_element(executor_globals.zend_constants) as uint32_t;
            while new_const_num > old_const_num {
                new_const_num = new_const_num.wrapping_sub(1);
                zend_hash_index_del(executor_globals.zend_constants, new_const_num as zend_ulong);
            }
        }
        (*persistent_script).dynamic_members.last_used = accel_globals.request_time;
        if accel_globals.accel_directives.protect_memory {
            zend_accel_shared_protect(true_0 != 0);
        }
        let fresh21 = zend_signal_globals.depth;
        zend_signal_globals.depth = zend_signal_globals.depth - 1;
        if fresh21 == zend_signal_globals.blocked {
            zend_signal_handler_unblock();
        }
        if accel_globals.accel_directives.record_warnings {
            executor_globals.record_errors = false_0 != 0;
            zend_emit_recorded_errors_ex(
                (*persistent_script).num_warnings,
                (*persistent_script).warnings,
            );
        } else {
            zend_emit_recorded_errors();
        }
        zend_free_recorded_errors();
    } else {
        (*accel_shared_globals).hits = (*accel_shared_globals).hits.wrapping_add(1);
        (*persistent_script).dynamic_members.hits =
            (*persistent_script).dynamic_members.hits.wrapping_add(1);
        if php_zend_type_core::ptr_is_present((*persistent_script).script.filename.is_null()) {
            if php_zend_type_core::ptr_is_absent(executor_globals.current_execute_data.is_null())
                || php_zend_type_core::ptr_is_absent((*executor_globals.current_execute_data).func.is_null())
                || !((*(*executor_globals.current_execute_data).func)
                    .common
                    .type_0 as ::core::ffi::c_int
                    != ZEND_INTERNAL_FUNCTION)
                || php_zend_type_core::ptr_is_absent((*executor_globals.current_execute_data).opline.is_null())
                || (*(*executor_globals.current_execute_data).opline).opcode as ::core::ffi::c_int
                    != ZEND_INCLUDE_OR_EVAL
                || (*(*executor_globals.current_execute_data).opline).extended_value
                    != ZEND_INCLUDE_ONCE as uint32_t
                    && (*(*executor_globals.current_execute_data).opline).extended_value
                        != ZEND_REQUIRE_ONCE as uint32_t
            {
                if !zend_hash_add_empty_element(
                    &raw mut executor_globals.included_files,
                    (*persistent_script).script.filename as *mut zend_string,
                )
                .is_null()
                {
                    if (*persistent_script).is_phar {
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
                                st_atim: timespec {
                                    tv_sec: 0,
                                    tv_nsec: 0,
                                },
                                st_mtim: timespec {
                                    tv_sec: 0,
                                    tv_nsec: 0,
                                },
                                st_ctim: timespec {
                                    tv_sec: 0,
                                    tv_nsec: 0,
                                },
                                __glibc_reserved: [0; 3],
                            },
                        };
                        let mut fname: *mut ::core::ffi::c_char = (if 0 != 0 {
                            if (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                                .wrapping_add((*(*persistent_script).script.filename).len as usize)
                                <= 8 as usize
                            {
                                _emalloc_8()
                            } else if (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                                .wrapping_add((*(*persistent_script).script.filename).len as usize)
                                <= 16 as usize
                            {
                                _emalloc_16()
                            } else if (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                                .wrapping_add((*(*persistent_script).script.filename).len as usize)
                                <= 24 as usize
                            {
                                _emalloc_24()
                            } else if (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                                .wrapping_add((*(*persistent_script).script.filename).len as usize)
                                <= 32 as usize
                            {
                                _emalloc_32()
                            } else if (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                                .wrapping_add((*(*persistent_script).script.filename).len as usize)
                                <= 40 as usize
                            {
                                _emalloc_40()
                            } else if (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                                .wrapping_add((*(*persistent_script).script.filename).len as usize)
                                <= 48 as usize
                            {
                                _emalloc_48()
                            } else if (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                                .wrapping_add((*(*persistent_script).script.filename).len as usize)
                                <= 56 as usize
                            {
                                _emalloc_56()
                            } else if (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                                .wrapping_add((*(*persistent_script).script.filename).len as usize)
                                <= 64 as usize
                            {
                                _emalloc_64()
                            } else if (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                                .wrapping_add((*(*persistent_script).script.filename).len as usize)
                                <= 80 as usize
                            {
                                _emalloc_80()
                            } else if (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                                .wrapping_add((*(*persistent_script).script.filename).len as usize)
                                <= 96 as usize
                            {
                                _emalloc_96()
                            } else if (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                                .wrapping_add((*(*persistent_script).script.filename).len as usize)
                                <= 112 as usize
                            {
                                _emalloc_112()
                            } else if (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                                .wrapping_add((*(*persistent_script).script.filename).len as usize)
                                <= 128 as usize
                            {
                                _emalloc_128()
                            } else if (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                                .wrapping_add((*(*persistent_script).script.filename).len as usize)
                                <= 160 as usize
                            {
                                _emalloc_160()
                            } else if (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                                .wrapping_add((*(*persistent_script).script.filename).len as usize)
                                <= 192 as usize
                            {
                                _emalloc_192()
                            } else if (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                                .wrapping_add((*(*persistent_script).script.filename).len as usize)
                                <= 224 as usize
                            {
                                _emalloc_224()
                            } else if (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                                .wrapping_add((*(*persistent_script).script.filename).len as usize)
                                <= 256 as usize
                            {
                                _emalloc_256()
                            } else if (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                                .wrapping_add((*(*persistent_script).script.filename).len as usize)
                                <= 320 as usize
                            {
                                _emalloc_320()
                            } else if (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                                .wrapping_add((*(*persistent_script).script.filename).len as usize)
                                <= 384 as usize
                            {
                                _emalloc_384()
                            } else if (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                                .wrapping_add((*(*persistent_script).script.filename).len as usize)
                                <= 448 as usize
                            {
                                _emalloc_448()
                            } else if (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                                .wrapping_add((*(*persistent_script).script.filename).len as usize)
                                <= 512 as usize
                            {
                                _emalloc_512()
                            } else if (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                                .wrapping_add((*(*persistent_script).script.filename).len as usize)
                                <= 640 as usize
                            {
                                _emalloc_640()
                            } else if (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                                .wrapping_add((*(*persistent_script).script.filename).len as usize)
                                <= 768 as usize
                            {
                                _emalloc_768()
                            } else if (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                                .wrapping_add((*(*persistent_script).script.filename).len as usize)
                                <= 896 as usize
                            {
                                _emalloc_896()
                            } else if (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                                .wrapping_add((*(*persistent_script).script.filename).len as usize)
                                <= 1024 as usize
                            {
                                _emalloc_1024()
                            } else if (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                                .wrapping_add((*(*persistent_script).script.filename).len as usize)
                                <= 1280 as usize
                            {
                                _emalloc_1280()
                            } else if (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                                .wrapping_add((*(*persistent_script).script.filename).len as usize)
                                <= 1536 as usize
                            {
                                _emalloc_1536()
                            } else if (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                                .wrapping_add((*(*persistent_script).script.filename).len as usize)
                                <= 1792 as usize
                            {
                                _emalloc_1792()
                            } else if (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                                .wrapping_add((*(*persistent_script).script.filename).len as usize)
                                <= 2048 as usize
                            {
                                _emalloc_2048()
                            } else if (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                                .wrapping_add((*(*persistent_script).script.filename).len as usize)
                                <= 2560 as usize
                            {
                                _emalloc_2560()
                            } else if (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                                .wrapping_add((*(*persistent_script).script.filename).len as usize)
                                <= 3072 as usize
                            {
                                _emalloc_3072()
                            } else if (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                                .wrapping_add((*(*persistent_script).script.filename).len as usize)
                                <= ZEND_MM_MAX_LARGE_SIZE
                            {
                                _emalloc_large(
                                    (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
                                        .wrapping_add((*(*persistent_script).script.filename).len),
                                )
                            } else {
                                _emalloc_huge(
                                    (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
                                        .wrapping_add((*(*persistent_script).script.filename).len),
                                )
                            }
                        } else {
                            _emalloc(
                                (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
                                    .wrapping_add((*(*persistent_script).script.filename).len),
                            )
                        })
                            as *mut ::core::ffi::c_char;
                        memcpy(
                            fname as *mut ::core::ffi::c_void,
                            b"phar://\0" as *const u8 as *const ::core::ffi::c_char
                                as *const ::core::ffi::c_void,
                            (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
                                .wrapping_sub(1 as size_t),
                        );
                        memcpy(
                            fname
                                .offset(::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize
                                    as isize)
                                .offset(-(1 as ::core::ffi::c_int as isize))
                                as *mut ::core::ffi::c_void,
                            &raw mut (*(*persistent_script).script.filename).val
                                as *mut ::core::ffi::c_char
                                as *const ::core::ffi::c_void,
                            (*(*persistent_script).script.filename)
                                .len
                                .wrapping_add(1 as size_t),
                        );
                        _php_stream_stat_path(
                            fname,
                            0 as ::core::ffi::c_int,
                            &raw mut ssb,
                            ::core::ptr::null_mut::<php_stream_context>(),
                        );
                        _efree(fname as *mut ::core::ffi::c_void);
                    }
                }
            }
        }
        (*persistent_script).dynamic_members.last_used = accel_globals.request_time;
        if accel_globals.accel_directives.protect_memory {
            zend_accel_shared_protect(true_0 != 0);
        }
        let fresh22 = zend_signal_globals.depth;
        zend_signal_globals.depth = zend_signal_globals.depth - 1;
        if fresh22 == zend_signal_globals.blocked {
            zend_signal_handler_unblock();
        }
        zend_emit_recorded_errors_ex(
            (*persistent_script).num_warnings,
            (*persistent_script).warnings,
        );
        from_shared_memory = true_0 != 0;
    }
    if (*persistent_script).ping_auto_globals_mask & !accel_globals.auto_globals_mask != 0 {
        zend_accel_set_auto_globals(
            (*persistent_script).ping_auto_globals_mask & !accel_globals.auto_globals_mask,
        );
    }
    return zend_accel_load_script(persistent_script, from_shared_memory as ::core::ffi::c_int);
}
#[inline(always)]
unsafe extern "C" fn zend_accel_inheritance_cache_find(
    mut entry: *mut zend_inheritance_cache_entry,
    mut ce: *mut zend_class_entry,
    mut parent: *mut zend_class_entry,
    mut traits_and_interfaces: *mut *mut zend_class_entry,
    mut needs_autoload_ptr: *mut bool,
) -> *mut zend_inheritance_cache_entry {
    let mut i: uint32_t = 0;
    while php_zend_type_core::ptr_is_present(entry.is_null()) {
        let mut found: bool = true_0 != 0;
        let mut needs_autoload: bool = false_0 != 0;
        if (*entry).parent != parent {
            found = false_0 != 0;
        } else {
            i = 0 as uint32_t;
            while i < (*ce).num_traits.wrapping_add((*ce).num_interfaces) {
                if *(&raw mut (*entry).traits_and_interfaces as *mut *mut zend_class_entry)
                    .offset(i as isize)
                    != *traits_and_interfaces.offset(i as isize)
                {
                    found = false_0 != 0;
                    break;
                } else {
                    i = i.wrapping_add(1);
                }
            }
            if php_zend_type_core::value_is_nonzero(found as ::core::ffi::c_int) && php_zend_type_core::ptr_is_present((*entry).dependencies.is_null()) {
                i = 0 as uint32_t;
                while i < (*entry).dependencies_count {
                    let mut ce_0: *mut zend_class_entry = zend_lookup_class_ex(
                        (*(*entry).dependencies.offset(i as isize)).name,
                        ::core::ptr::null_mut::<zend_string>(),
                        ZEND_FETCH_CLASS_NO_AUTOLOAD as uint32_t,
                    );
                    if ce_0 != (*(*entry).dependencies.offset(i as isize)).ce {
                        if php_zend_type_core::ptr_is_absent(ce_0.is_null()) {
                            needs_autoload = true_0 != 0;
                        } else {
                            found = false_0 != 0;
                            break;
                        }
                    }
                    i = i.wrapping_add(1);
                }
            }
        }
        if found {
            *needs_autoload_ptr = needs_autoload;
            return entry;
        }
        entry = (*entry).next;
    }
    return ::core::ptr::null_mut::<zend_inheritance_cache_entry>();
}
pub unsafe extern "C" fn persistent_stream_open_function(
    mut handle: *mut zend_file_handle,
) -> zend_result {
    if php_zend_type_core::ptr_is_present(accel_globals.cache_persistent_script.is_null()) {
        if php_zend_type_core::ptr_is_absent(executor_globals.current_execute_data.is_null())
            && php_zend_type_core::value_is_nonzero((*handle).primary_script as ::core::ffi::c_int)
            && php_zend_type_core::ptr_is_absent(accel_globals.cache_opline.is_null())
            || php_zend_type_core::ptr_is_present(executor_globals.current_execute_data.is_null())
                && php_zend_type_core::ptr_is_present((*executor_globals.current_execute_data).func.is_null())
                && (*(*executor_globals.current_execute_data).func)
                    .common
                    .type_0 as ::core::ffi::c_int
                    != ZEND_INTERNAL_FUNCTION
                && accel_globals.cache_opline == (*executor_globals.current_execute_data).opline
        {
            (*handle).opened_path = zend_string_copy(
                (*accel_globals.cache_persistent_script).script.filename as *mut zend_string,
            );
            return SUCCESS;
        }
        accel_globals.cache_opline = ::core::ptr::null::<zend_op>();
        accel_globals.cache_persistent_script = ::core::ptr::null_mut::<zend_persistent_script>();
    }
    return accelerator_orig_zend_stream_open_function.expect("non-null function pointer")(handle);
}
pub unsafe extern "C" fn persistent_zend_resolve_path(
    mut filename: *mut zend_string,
) -> *mut zend_string {
    if !file_cache_only && php_zend_type_core::value_is_nonzero(accel_globals.accelerator_enabled as ::core::ffi::c_int) {
        if php_zend_type_core::ptr_is_absent(executor_globals.current_execute_data.is_null())
            || php_zend_type_core::ptr_is_present(executor_globals.current_execute_data.is_null())
                && php_zend_type_core::ptr_is_present((*executor_globals.current_execute_data).func.is_null())
                && (*(*executor_globals.current_execute_data).func)
                    .common
                    .type_0 as ::core::ffi::c_int
                    != ZEND_INTERNAL_FUNCTION
                && (*(*executor_globals.current_execute_data).opline).opcode as ::core::ffi::c_int
                    == ZEND_INCLUDE_OR_EVAL
                && ((*(*executor_globals.current_execute_data).opline).extended_value
                    == ZEND_INCLUDE_ONCE as uint32_t
                    || (*(*executor_globals.current_execute_data).opline).extended_value
                        == ZEND_REQUIRE_ONCE as uint32_t)
        {
            let mut resolved_path: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
            let mut key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
            if !accel_globals.accel_directives.revalidate_path {
                key = accel_make_persistent_key(filename);
                if php_zend_type_core::ptr_is_present(key.is_null()) {
                    let mut bucket: *mut zend_accel_hash_entry =
                        zend_accel_hash_find_entry(&raw mut (*accel_shared_globals).hash, key);
                    if php_zend_type_core::ptr_is_present(bucket.is_null()) {
                        let mut persistent_script: *mut zend_persistent_script =
                            zend_accel_hash_entry_data(bucket) as *mut zend_persistent_script;
                        if !(*persistent_script).corrupted {
                            accel_globals.cache_opline =
                                if php_zend_type_core::ptr_is_present(executor_globals.current_execute_data.is_null()) {
                                    (*executor_globals.current_execute_data).opline
                                } else {
                                    ::core::ptr::null::<zend_op>()
                                };
                            accel_globals.cache_persistent_script = persistent_script;
                            return zend_string_copy(
                                (*persistent_script).script.filename as *mut zend_string,
                            ) as *mut zend_string;
                        }
                    }
                } else {
                    accel_globals.cache_opline = ::core::ptr::null::<zend_op>();
                    accel_globals.cache_persistent_script =
                        ::core::ptr::null_mut::<zend_persistent_script>();
                    return accelerator_orig_zend_resolve_path.expect("non-null function pointer")(
                        filename,
                    );
                }
            }
            resolved_path =
                accelerator_orig_zend_resolve_path.expect("non-null function pointer")(filename);
            if php_zend_type_core::ptr_is_present(resolved_path.is_null()) {
                let mut bucket_0: *mut zend_accel_hash_entry = zend_accel_hash_find_entry(
                    &raw mut (*accel_shared_globals).hash,
                    resolved_path,
                );
                if php_zend_type_core::ptr_is_present(bucket_0.is_null()) {
                    let mut persistent_script_0: *mut zend_persistent_script =
                        zend_accel_hash_entry_data(bucket_0) as *mut zend_persistent_script;
                    if !(*persistent_script_0).corrupted {
                        if php_zend_type_core::ptr_is_present(key.is_null()) {
                            zend_signal_globals.depth += 1;
                            if accel_globals.accel_directives.protect_memory {
                                zend_accel_shared_protect(false_0 != 0);
                            }
                            zend_shared_alloc_lock();
                            zend_accel_add_key(key, bucket_0);
                            zend_shared_alloc_unlock();
                            if accel_globals.accel_directives.protect_memory {
                                zend_accel_shared_protect(true_0 != 0);
                            }
                            let fresh13 = zend_signal_globals.depth;
                            zend_signal_globals.depth = zend_signal_globals.depth - 1;
                            if fresh13 == zend_signal_globals.blocked {
                                zend_signal_handler_unblock();
                            }
                        } else {
                            (*accel_globals.key).len = 0 as size_t;
                        }
                        accel_globals.cache_opline =
                            if php_zend_type_core::ptr_is_present(executor_globals.current_execute_data.is_null()) {
                                (*executor_globals.current_execute_data).opline
                            } else {
                                ::core::ptr::null::<zend_op>()
                            };
                        accel_globals.cache_persistent_script = persistent_script_0;
                        return resolved_path;
                    }
                }
            }
            accel_globals.cache_opline = ::core::ptr::null::<zend_op>();
            accel_globals.cache_persistent_script =
                ::core::ptr::null_mut::<zend_persistent_script>();
            return resolved_path;
        }
    }
    accel_globals.cache_opline = ::core::ptr::null::<zend_op>();
    accel_globals.cache_persistent_script = ::core::ptr::null_mut::<zend_persistent_script>();
    return accelerator_orig_zend_resolve_path.expect("non-null function pointer")(filename);
}
unsafe extern "C" fn zend_reset_cache_vars() {
    (*smm_shared_globals).memory_exhausted = false_0 != 0;
    (*accel_shared_globals).hits = 0 as zend_ulong;
    (*accel_shared_globals).misses = 0 as zend_ulong;
    (*accel_shared_globals).blacklist_misses = 0 as zend_ulong;
    (*smm_shared_globals).wasted_shared_memory = 0 as size_t;
    (*accel_shared_globals).restart_pending = false_0 != 0;
    (*accel_shared_globals).force_restart_time = 0 as time_t;
    (*accel_shared_globals).map_ptr_last = compiler_globals.map_ptr_last;
    (*accel_shared_globals).map_ptr_static_last = zend_map_ptr_static_last;
}
unsafe extern "C" fn accel_reset_pcre_cache() {
    let mut p: *mut Bucket = ::core::ptr::null_mut::<Bucket>();
    let mut __ht: *const HashTable = &raw mut pcre_globals.pcre_cache;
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
        if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0)
        {
            p = _p;
            if zend_accel_in_shm((*p).key as *mut ::core::ffi::c_void) {
                (*p).key = ::core::ptr::null_mut::<zend_string>();
                zend_hash_del_bucket(&raw mut pcre_globals.pcre_cache, p);
            }
        }
        _p = _p.offset(1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zm_activate_zend_accelerator(
    mut type_0: ::core::ffi::c_int,
    mut module_number: ::core::ffi::c_int,
) -> zend_result {
    if !accel_globals.enabled || !accel_startup_ok {
        accel_globals.accelerator_enabled = false_0 != 0;
        return SUCCESS;
    }
    accel_globals.auto_globals_mask = 0 as ::core::ffi::c_int;
    accel_globals.request_time = sapi_get_request_time() as time_t;
    accel_globals.cache_opline = ::core::ptr::null::<zend_op>();
    accel_globals.cache_persistent_script = ::core::ptr::null_mut::<zend_persistent_script>();
    accel_globals.include_path_key_len = 0 as ::core::ffi::c_int;
    accel_globals.include_path_check = true_0 != 0;
    accel_globals.cwd = ::core::ptr::null_mut::<zend_string>();
    accel_globals.cwd_key_len = 0 as ::core::ffi::c_int;
    accel_globals.cwd_check = true_0 != 0;
    if file_cache_only {
        accel_globals.accelerator_enabled = false_0 != 0;
        return SUCCESS;
    }
    if accel_globals.accel_directives.validate_root {
        let mut buf: stat = stat {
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
            st_atim: timespec {
                tv_sec: 0,
                tv_nsec: 0,
            },
            st_mtim: timespec {
                tv_sec: 0,
                tv_nsec: 0,
            },
            st_ctim: timespec {
                tv_sec: 0,
                tv_nsec: 0,
            },
            __glibc_reserved: [0; 3],
        };
        if stat(
            b"/\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut buf,
        ) != 0 as ::core::ffi::c_int
        {
            accel_globals.root_hash = 0 as zend_ulong;
        } else {
            accel_globals.root_hash = buf.st_ino as zend_ulong;
            if ::core::mem::size_of::<__ino_t>() as usize
                > ::core::mem::size_of::<zend_ulong>() as usize
            {
                if accel_globals.root_hash != buf.st_ino as zend_ulong {
                    let mut key: *mut zend_string = zend_string_init(
                        b"opcache.enable\0" as *const u8 as *const ::core::ffi::c_char,
                        strlen(b"opcache.enable\0" as *const u8 as *const ::core::ffi::c_char),
                        0 as ::core::ffi::c_int != 0,
                    ) as *mut zend_string;
                    zend_alter_ini_entry_chars(
                        key,
                        b"0\0" as *const u8 as *const ::core::ffi::c_char,
                        1 as size_t,
                        ZEND_INI_SYSTEM,
                        ZEND_INI_STAGE_RUNTIME,
                    );
                    zend_string_release_ex(key as *mut zend_string, 0 as ::core::ffi::c_int != 0);
                    zend_accel_error(
                        ACCEL_LOG_WARNING,
                        b"Can't cache files in chroot() directory with too big inode\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    return SUCCESS;
                }
            }
        }
    } else {
        accel_globals.root_hash = 0 as zend_ulong;
    }
    zend_signal_globals.depth += 1;
    if accel_globals.accel_directives.protect_memory {
        zend_accel_shared_protect(false_0 != 0);
    }
    if accel_globals.counted {
        zend_accel_error(
            ACCEL_LOG_WARNING,
            b"Stuck count for pid %d\0" as *const u8 as *const ::core::ffi::c_char,
            getpid(),
        );
        accel_unlock_all();
        accel_globals.counted = false_0 != 0;
    }
    if (*accel_shared_globals).restart_pending {
        zend_shared_alloc_lock();
        if (*accel_shared_globals).restart_pending {
            if accel_restart_begin() {
                zend_accel_error(
                    ACCEL_LOG_DEBUG,
                    b"Restarting!\0" as *const u8 as *const ::core::ffi::c_char,
                );
                (*accel_shared_globals).restart_pending = false_0 != 0;
                match (*accel_shared_globals).restart_reason as ::core::ffi::c_uint {
                    0 => {
                        (*accel_shared_globals).oom_restarts =
                            (*accel_shared_globals).oom_restarts.wrapping_add(1);
                    }
                    1 => {
                        (*accel_shared_globals).hash_restarts =
                            (*accel_shared_globals).hash_restarts.wrapping_add(1);
                    }
                    2 => {
                        (*accel_shared_globals).manual_restarts =
                            (*accel_shared_globals).manual_restarts.wrapping_add(1);
                    }
                    _ => {}
                }
                accel_restart_enter();
                zend_map_ptr_reset();
                zend_reset_cache_vars();
                zend_accel_hash_clean(&raw mut (*accel_shared_globals).hash);
                if php_zend_type_core::ptr_is_present((*accel_shared_globals).interned_strings.saved_top.is_null()) {
                    accel_interned_strings_restore_state();
                }
                zend_shared_alloc_restore_state();
                if php_zend_type_core::ptr_is_present((*accel_shared_globals).preload_script.is_null()) {
                    preload_restart();
                }
                zend_jit_restart();
                (*accel_shared_globals).accelerator_enabled =
                    (*accel_shared_globals).cache_status_before_restart;
                if (*accel_shared_globals).last_restart_time < accel_globals.request_time {
                    (*accel_shared_globals).last_restart_time = accel_globals.request_time;
                } else {
                    (*accel_shared_globals).last_restart_time += 1;
                }
                accel_restart_leave();
                accel_restart_end();
            }
        }
        zend_shared_alloc_unlock();
    }
    accel_globals.accelerator_enabled = (*accel_shared_globals).accelerator_enabled;
    if accel_globals.accelerator_enabled {
        if accel_reader_enter() {
            accel_globals.counted = true_0 != 0;
            accel_globals.pcre_reseted = false_0 != 0;
        } else {
            accel_globals.accelerator_enabled = false_0 != 0;
        }
    }
    if accel_globals.accel_directives.protect_memory {
        zend_accel_shared_protect(true_0 != 0);
    }
    let fresh24 = zend_signal_globals.depth;
    zend_signal_globals.depth = zend_signal_globals.depth - 1;
    if fresh24 == zend_signal_globals.blocked {
        zend_signal_handler_unblock();
    }
    if php_zend_type_core::value_is_nonzero(accel_globals.accelerator_enabled as ::core::ffi::c_int)
        && (*accel_shared_globals).last_restart_time != accel_globals.last_restart_time
    {
        accel_globals.last_restart_time = (*accel_shared_globals).last_restart_time;
        realpath_cache_clean();
        accel_reset_pcre_cache();
        accel_globals.pcre_reseted = false_0 != 0;
    } else if !accel_globals.accelerator_enabled && !accel_globals.pcre_reseted {
        accel_reset_pcre_cache();
        accel_globals.pcre_reseted = true_0 != 0;
    }
    zend_jit_activate();
    if php_zend_type_core::ptr_is_present((*accel_shared_globals).preload_script.is_null()) {
        preload_activate();
    }
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn accel_deactivate() {
    zend_jit_deactivate();
}
#[no_mangle]
pub unsafe extern "C" fn accel_post_deactivate() -> zend_result {
    if php_zend_type_core::ptr_is_present(accel_globals.cwd.is_null()) {
        zend_string_release_ex(
            accel_globals.cwd as *mut zend_string,
            0 as ::core::ffi::c_int != 0,
        );
        accel_globals.cwd = ::core::ptr::null_mut::<zend_string>();
    }
    zend_accel_pending_ce_cache_discard();
    if !accel_globals.enabled || !accel_startup_ok {
        return SUCCESS;
    }
    zend_shared_alloc_safe_unlock();
    accel_unlock_all();
    accel_globals.counted = false_0 != 0;
    accel_globals.accelerator_enabled = false_0 != 0;
    return SUCCESS;
}
unsafe extern "C" fn accelerator_remove_cb(
    mut element1: *mut zend_extension,
    mut element2: *mut zend_extension,
) -> ::core::ffi::c_int {
    if strcmp((*element1).name, ACCELERATOR_PRODUCT_NAME.as_ptr()) == 0 {
        (*element1).startup = None;
        (*element1).activate = None;
        (*element1).deactivate = None;
        (*element1).op_array_handler = None;
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn zps_startup_failure(
    mut reason: *const ::core::ffi::c_char,
    mut api_reason: *const ::core::ffi::c_char,
    mut cb: Option<
        unsafe extern "C" fn(*mut zend_extension, *mut zend_extension) -> ::core::ffi::c_int,
    >,
) {
    accel_startup_ok = false_0 != 0;
    zps_failure_reason = reason;
    zps_api_failure_reason = if php_zend_type_core::ptr_is_present(api_reason.is_null()) {
        api_reason
    } else {
        reason
    };
    zend_llist_del_element(
        &raw mut zend_extensions,
        NULL_0,
        ::core::mem::transmute::<
            Option<
                unsafe extern "C" fn(
                    *mut zend_extension,
                    *mut zend_extension,
                ) -> ::core::ffi::c_int,
            >,
            Option<
                unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *mut ::core::ffi::c_void,
                ) -> ::core::ffi::c_int,
            >,
        >(cb),
    );
}
#[inline]
unsafe extern "C" fn accel_sapi_is_cli() -> bool {
    return strcmp(
        sapi_module.name,
        b"cli\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0 as ::core::ffi::c_int
        || strcmp(
            sapi_module.name,
            b"phpdbg\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn zend_accel_init_shm() -> zend_result {
    let mut i: ::core::ffi::c_int = 0;
    let mut accel_shared_globals_size: size_t = 0;
    zend_shared_alloc_lock();
    if php_zend_type_core::value_is_nonzero(accel_globals.accel_directives.interned_strings_buffer) {
        accel_shared_globals_size = (::core::mem::size_of::<zend_accel_shared_globals>() as usize)
            .wrapping_add(
                (accel_globals.accel_directives.interned_strings_buffer
                    * 1024 as zend_long
                    * 1024 as zend_long) as usize,
            ) as size_t;
    } else {
        accel_shared_globals_size = (::core::mem::size_of::<zend_accel_shared_globals>() as usize)
            .wrapping_add(::core::mem::size_of::<zend_string_table_pos_t>() as usize)
            as size_t;
    }
    accel_shared_globals =
        zend_shared_alloc(accel_shared_globals_size) as *mut zend_accel_shared_globals;
    if php_zend_type_core::ptr_is_absent(accel_shared_globals.is_null()) {
        zend_shared_alloc_unlock();
        zend_accel_error_noreturn(
            ACCEL_LOG_FATAL,
            b"Insufficient shared memory for interned strings buffer! (tried to allocate %zu bytes)\0"
                as *const u8 as *const ::core::ffi::c_char,
            accel_shared_globals_size,
        );
    }
    memset(
        accel_shared_globals as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<zend_accel_shared_globals>() as size_t,
    );
    (*smm_shared_globals).app_shared_globals = accel_shared_globals as *mut ::core::ffi::c_void;
    zend_accel_hash_init(
        &raw mut (*accel_shared_globals).hash,
        accel_globals.accel_directives.max_accelerated_files as uint32_t,
    );
    if php_zend_type_core::value_is_nonzero(accel_globals.accel_directives.interned_strings_buffer) {
        let mut hash_size: uint32_t = 0;
        hash_size = (accel_globals.accel_directives.interned_strings_buffer
            * (32 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as zend_long)
            as uint32_t;
        hash_size |= hash_size >> 1 as ::core::ffi::c_int;
        hash_size |= hash_size >> 2 as ::core::ffi::c_int;
        hash_size |= hash_size >> 4 as ::core::ffi::c_int;
        hash_size |= hash_size >> 8 as ::core::ffi::c_int;
        hash_size |= hash_size >> 16 as ::core::ffi::c_int;
        (*accel_shared_globals).interned_strings.nTableMask = (hash_size as usize)
            .wrapping_mul(::core::mem::size_of::<zend_string_table_pos_t>() as usize)
            as uint32_t;
        (*accel_shared_globals).interned_strings.nNumOfElements = 0 as uint32_t;
        (*accel_shared_globals).interned_strings.start =
            ((&raw mut (*accel_shared_globals).interned_strings as *mut ::core::ffi::c_char)
                .offset(::core::mem::size_of::<zend_string_table>() as usize as isize)
                .offset(
                    (hash_size.wrapping_add(1 as uint32_t) as usize)
                        .wrapping_mul(::core::mem::size_of::<zend_string_table_pos_t>() as usize)
                        as isize,
                ) as *mut zend_string)
                .offset(8 as ::core::ffi::c_int as isize);
        (*accel_shared_globals).interned_strings.top =
            (*accel_shared_globals).interned_strings.start;
        (*accel_shared_globals).interned_strings.end = (accel_shared_globals
            .offset(1 as ::core::ffi::c_int as isize)
            as *mut ::core::ffi::c_char)
            .offset(
                (accel_globals.accel_directives.interned_strings_buffer
                    * 1024 as zend_long
                    * 1024 as zend_long) as isize,
            ) as *mut zend_string;
        (*accel_shared_globals).interned_strings.saved_top = ::core::ptr::null_mut::<zend_string>();
        memset(
            (&raw mut (*accel_shared_globals).interned_strings as *mut ::core::ffi::c_char)
                .offset(::core::mem::size_of::<zend_string_table>() as usize as isize)
                as *mut ::core::ffi::c_void,
            STRTAB_INVALID_POS,
            ((*accel_shared_globals).interned_strings.start as *mut ::core::ffi::c_char)
                .offset_from(
                    (&raw mut (*accel_shared_globals).interned_strings as *mut ::core::ffi::c_char)
                        .offset(::core::mem::size_of::<zend_string_table>() as usize as isize),
                ) as ::core::ffi::c_long as size_t,
        );
    } else {
        *((&raw mut (*accel_shared_globals).interned_strings as *mut ::core::ffi::c_char)
            .offset(::core::mem::size_of::<zend_string_table>() as usize as isize)
            .offset((0 as uint32_t & (*accel_shared_globals).interned_strings.nTableMask) as isize)
            as *mut zend_string_table_pos_t) = STRTAB_INVALID_POS as zend_string_table_pos_t;
    }
    zend_interned_strings_set_request_storage_handlers(
        Some(
            accel_new_interned_string_for_php
                as unsafe extern "C" fn(*mut zend_string) -> *mut zend_string,
        ),
        Some(
            accel_init_interned_string_for_php
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_char,
                    size_t,
                    bool,
                ) -> *mut zend_string,
        ),
        Some(
            accel_init_interned_string_for_php
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_char,
                    size_t,
                    bool,
                ) -> *mut zend_string,
        ),
    );
    zend_reset_cache_vars();
    (*accel_shared_globals).oom_restarts = 0 as zend_ulong;
    (*accel_shared_globals).hash_restarts = 0 as zend_ulong;
    (*accel_shared_globals).manual_restarts = 0 as zend_ulong;
    (*accel_shared_globals).accelerator_enabled = true_0 != 0;
    (*accel_shared_globals).start_time = time(::core::ptr::null_mut::<time_t>());
    (*accel_shared_globals).last_restart_time = 0 as time_t;
    (*accel_shared_globals).restart_in_progress = false_0 != 0;
    i = 0 as ::core::ffi::c_int;
    while (i as uint32_t) < HT_MIN_MASK.wrapping_neg() {
        (*accel_shared_globals).uninitialized_bucket[i as usize] = HT_INVALID_IDX;
        i += 1;
    }
    zend_shared_alloc_unlock();
    return SUCCESS;
}
unsafe extern "C" fn accel_globals_ctor(mut accel_globals_0: *mut zend_accel_globals) {
    memset(
        accel_globals_0 as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<zend_accel_globals>() as size_t,
    );
    (*accel_globals_0).key =
        zend_string_alloc(ZCG_KEY_LEN as size_t, true_0 != 0) as *mut zend_string;
}
unsafe extern "C" fn accel_globals_dtor(mut accel_globals_0: *mut zend_accel_globals) {
    zend_string_free((*accel_globals_0).key as *mut zend_string);
    if !(*accel_globals_0)
        .preloaded_internal_run_time_cache
        .is_null()
    {
        if 1 as ::core::ffi::c_int != 0 {
            free((*accel_globals_0).preloaded_internal_run_time_cache);
        } else {
            _efree((*accel_globals_0).preloaded_internal_run_time_cache);
        };
    }
}
pub const ZEND_HUGE_PAGE_SIZE: ::core::ffi::c_ulong = (2 as ::core::ffi::c_ulong)
    .wrapping_mul(1024 as ::core::ffi::c_ulong)
    .wrapping_mul(1024 as ::core::ffi::c_ulong);
#[inline(never)]
unsafe extern "C" fn accel_remap_huge_pages(
    mut start: *mut ::core::ffi::c_void,
    mut size: size_t,
    mut real_size: size_t,
) -> zend_result {
    let mut ret: *mut ::core::ffi::c_void = MAP_FAILED;
    let mut mem: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
    mem = mmap(
        NULL_0,
        size,
        PROT_READ | PROT_WRITE,
        MAP_PRIVATE | MAP_ANONYMOUS,
        -(1 as ::core::ffi::c_int),
        0 as __off_t,
    );
    if mem == MAP_FAILED {
        zend_error(
            E_WARNING,
            b"Zend OPcache huge_code_pages: mmap failed: %s (%d)\0" as *const u8
                as *const ::core::ffi::c_char,
            strerror(*__errno_location()),
            *__errno_location(),
        );
        return FAILURE;
    }
    memcpy(mem, start, real_size);
    ret = mmap(
        start,
        size,
        PROT_READ | PROT_WRITE | PROT_EXEC,
        MAP_PRIVATE | MAP_ANONYMOUS | MAP_FIXED | MAP_HUGETLB,
        -(1 as ::core::ffi::c_int),
        0 as __off_t,
    );
    if ret == MAP_FAILED {
        ret = mmap(
            start,
            size,
            PROT_READ | PROT_WRITE | PROT_EXEC,
            MAP_PRIVATE | MAP_ANONYMOUS | MAP_FIXED,
            -(1 as ::core::ffi::c_int),
            0 as __off_t,
        );
        if -(1 as ::core::ffi::c_int) == madvise(start, size, MADV_HUGEPAGE) {
            memcpy(start, mem, real_size);
            mprotect(start, size, PROT_READ | PROT_EXEC);
            munmap(mem, size);
            zend_error(
                E_WARNING,
                b"Zend OPcache huge_code_pages: madvise(HUGEPAGE) failed: %s (%d)\0" as *const u8
                    as *const ::core::ffi::c_char,
                strerror(*__errno_location()),
                *__errno_location(),
            );
            return FAILURE;
        }
    }
    memcpy(start, mem, real_size);
    mprotect(start, size, PROT_READ | PROT_EXEC);
    zend_mmap_set_name(
        start,
        size,
        b"zend_huge_code_pages\0" as *const u8 as *const ::core::ffi::c_char,
    );
    munmap(mem, size);
    return SUCCESS;
}
unsafe extern "C" fn accel_dl_iterate_phdr_callback(
    mut info: *mut dl_phdr_info,
    mut size: size_t,
    mut data: *mut ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    if php_zend_type_core::ptr_is_absent((*info).dlpi_name.is_null())
        || strcmp(
            (*info).dlpi_name,
            b"\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
    {
        *(data as *mut uintptr_t) = (*info).dlpi_addr as uintptr_t;
        return 1 as ::core::ffi::c_int;
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn accel_find_program_section(mut section: *mut Elf64_Shdr) -> zend_result {
    let mut base_addr: uintptr_t = 0;
    if dl_iterate_phdr(
        Some(
            accel_dl_iterate_phdr_callback
                as unsafe extern "C" fn(
                    *mut dl_phdr_info,
                    size_t,
                    *mut ::core::ffi::c_void,
                ) -> ::core::ffi::c_int,
        ),
        &raw mut base_addr as *mut ::core::ffi::c_void,
    ) != 1 as ::core::ffi::c_int
    {
        zend_error(
            E_WARNING,
            b"Zend OPcache: opcache.huge_code_pages: executable base address not found\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return FAILURE;
    }
    let mut f: *mut FILE = fopen(
        b"/proc/self/exe\0" as *const u8 as *const ::core::ffi::c_char,
        b"r\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut FILE;
    if php_zend_type_core::ptr_is_absent(f.is_null()) {
        zend_error(
            E_WARNING,
            b"Zend OPcache: opcache.huge_code_pages: fopen(/proc/self/exe) failed: %s (%d)\0"
                as *const u8 as *const ::core::ffi::c_char,
            strerror(*__errno_location()),
            *__errno_location(),
        );
        return FAILURE;
    }
    let mut ehdr: Elf64_Ehdr = Elf64_Ehdr {
        e_ident: [0; 16],
        e_type: 0,
        e_machine: 0,
        e_version: 0,
        e_entry: 0,
        e_phoff: 0,
        e_shoff: 0,
        e_flags: 0,
        e_ehsize: 0,
        e_phentsize: 0,
        e_phnum: 0,
        e_shentsize: 0,
        e_shnum: 0,
        e_shstrndx: 0,
    };
    if fread(
        &raw mut ehdr as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<Elf64_Ehdr>() as size_t,
        1 as size_t,
        f,
    ) == 0
    {
        zend_error(
            E_WARNING,
            b"Zend OPcache: opcache.huge_code_pages: fread() failed: %s (%d)\0" as *const u8
                as *const ::core::ffi::c_char,
            strerror(*__errno_location()),
            *__errno_location(),
        );
        fclose(f);
        return FAILURE;
    }
    let vla = ehdr.e_shnum as usize;
    let mut shdrs: Vec<Elf64_Shdr> = ::std::vec::from_elem(
        Elf64_Shdr {
            sh_name: 0,
            sh_type: 0,
            sh_flags: 0,
            sh_addr: 0,
            sh_offset: 0,
            sh_size: 0,
            sh_link: 0,
            sh_info: 0,
            sh_addralign: 0,
            sh_entsize: 0,
        },
        vla,
    );
    if fseek(f, ehdr.e_shoff as ::core::ffi::c_long, SEEK_SET) != 0 as ::core::ffi::c_int {
        zend_error(
            E_WARNING,
            b"Zend OPcache: opcache.huge_code_pages: fseek() failed: %s (%d)\0" as *const u8
                as *const ::core::ffi::c_char,
            strerror(*__errno_location()),
            *__errno_location(),
        );
        fclose(f);
        return FAILURE;
    }
    if fread(
        shdrs.as_mut_ptr() as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<Elf64_Shdr>() as size_t,
        ehdr.e_shnum as size_t,
        f,
    ) != ehdr.e_shnum as ::core::ffi::c_ulong
    {
        zend_error(
            E_WARNING,
            b"Zend OPcache: opcache.huge_code_pages: fread() failed: %s (%d)\0" as *const u8
                as *const ::core::ffi::c_char,
            strerror(*__errno_location()),
            *__errno_location(),
        );
        fclose(f);
        return FAILURE;
    }
    fclose(f);
    let mut idx: Elf64_Half = 0 as Elf64_Half;
    while (idx as ::core::ffi::c_int) < ehdr.e_shnum as ::core::ffi::c_int {
        let mut sh: *mut Elf64_Shdr = shdrs.as_mut_ptr().offset(idx as isize) as *mut Elf64_Shdr;
        let mut start: uintptr_t = ((*sh).sh_addr as uintptr_t).wrapping_add(base_addr);
        zend_accel_error(
            ACCEL_LOG_DEBUG,
            b"considering section %016lx-%016lx vs %016lx\n\0" as *const u8
                as *const ::core::ffi::c_char,
            start,
            start.wrapping_add((*sh).sh_size as uintptr_t),
            ::core::mem::transmute::<
                Option<unsafe extern "C" fn(*mut Elf64_Shdr) -> zend_result>,
                uintptr_t,
            >(Some(
                accel_find_program_section as unsafe extern "C" fn(*mut Elf64_Shdr) -> zend_result,
            )),
        );
        if ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut Elf64_Shdr) -> zend_result>,
            uintptr_t,
        >(Some(
            accel_find_program_section as unsafe extern "C" fn(*mut Elf64_Shdr) -> zend_result,
        )) >= start
            && ::core::mem::transmute::<
                Option<unsafe extern "C" fn(*mut Elf64_Shdr) -> zend_result>,
                uintptr_t,
            >(Some(
                accel_find_program_section as unsafe extern "C" fn(*mut Elf64_Shdr) -> zend_result,
            )) < start.wrapping_add((*sh).sh_size as uintptr_t)
        {
            *section = *sh;
            (*section).sh_addr = start as Elf64_Addr;
            return SUCCESS;
        }
        idx = idx.wrapping_add(1);
    }
    return FAILURE;
}
unsafe extern "C" fn accel_move_code_to_huge_pages() {
    let mut section: Elf64_Shdr = Elf64_Shdr {
        sh_name: 0,
        sh_type: 0,
        sh_flags: 0,
        sh_addr: 0,
        sh_offset: 0,
        sh_size: 0,
        sh_link: 0,
        sh_info: 0,
        sh_addralign: 0,
        sh_entsize: 0,
    };
    if accel_find_program_section(&raw mut section) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        zend_error(
            E_WARNING,
            b"Zend OPcache: opcache.huge_code_pages: program section not found\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    let mut start: uintptr_t = (section.sh_addr as uintptr_t).wrapping_add(
        (2 as uintptr_t)
            .wrapping_mul(1024 as ::core::ffi::c_int as uintptr_t)
            .wrapping_mul(1024 as ::core::ffi::c_int as uintptr_t)
            .wrapping_sub(1 as ::core::ffi::c_int as uintptr_t),
    ) & !(2 as uintptr_t)
        .wrapping_mul(1024 as ::core::ffi::c_int as uintptr_t)
        .wrapping_mul(1024 as ::core::ffi::c_int as uintptr_t)
        .wrapping_sub(1 as ::core::ffi::c_int as uintptr_t);
    let mut end: uintptr_t = (section.sh_addr as uintptr_t)
        .wrapping_add(section.sh_size as uintptr_t)
        & !(ZEND_HUGE_PAGE_SIZE as uintptr_t).wrapping_sub(1 as uintptr_t);
    if end > start {
        zend_accel_error(
            ACCEL_LOG_DEBUG,
            b"remap to huge page %lx-%lx\n\0" as *const u8 as *const ::core::ffi::c_char,
            start,
            end,
        );
        accel_remap_huge_pages(
            start as *mut ::core::ffi::c_void,
            (end as size_t).wrapping_sub(start as size_t),
            (end as size_t).wrapping_sub(start as size_t),
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn start_accel_extension() {
    zend_register_extension(&raw mut opcache_extension_entry, NULL_0);
}
unsafe extern "C" fn accel_startup(mut extension: *mut zend_extension) -> ::core::ffi::c_int {
    accel_globals_ctor(&raw mut accel_globals);
    zend_jit_init();
    zend_accel_register_ini_entries();
    if php_zend_type_core::value_is_nonzero(accel_globals.accel_directives.huge_code_pages as ::core::ffi::c_int)
        && (strcmp(
            sapi_module.name,
            b"cli\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
            || strcmp(
                sapi_module.name,
                b"cli-server\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int
            || strcmp(
                sapi_module.name,
                b"cgi-fcgi\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int
            || strcmp(
                sapi_module.name,
                b"fpm-fcgi\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int)
    {
        accel_move_code_to_huge_pages();
    }
    if !accel_globals.accel_directives.enable_cli && php_zend_type_core::value_is_nonzero(accel_sapi_is_cli() as ::core::ffi::c_int)
    {
        accel_startup_ok = false_0 != 0;
        zps_startup_failure(
            b"Opcode Caching is disabled for CLI\0" as *const u8 as *const ::core::ffi::c_char,
            ::core::ptr::null::<::core::ffi::c_char>(),
            Some(
                accelerator_remove_cb
                    as unsafe extern "C" fn(
                        *mut zend_extension,
                        *mut zend_extension,
                    ) -> ::core::ffi::c_int,
            ),
        );
        return SUCCESS as ::core::ffi::c_int;
    }
    if php_zend_type_core::value_is_zero(accel_globals.enabled as ::core::ffi::c_int) {
        return SUCCESS as ::core::ffi::c_int;
    }
    orig_post_startup_cb = zend_post_startup_cb;
    zend_post_startup_cb = Some(accel_post_startup as unsafe extern "C" fn() -> zend_result)
        as Option<unsafe extern "C" fn() -> zend_result>;
    (*extension).handle = ::core::ptr::null_mut::<::core::ffi::c_void>();
    return SUCCESS as ::core::ffi::c_int;
}
unsafe extern "C" fn accel_post_startup() -> zend_result {
    let mut func: *mut zend_function = ::core::ptr::null_mut::<zend_function>();
    let mut ini_entry: *mut zend_ini_entry = ::core::ptr::null_mut::<zend_ini_entry>();
    if orig_post_startup_cb.is_some() {
        let mut cb: Option<unsafe extern "C" fn() -> zend_result> = orig_post_startup_cb;
        orig_post_startup_cb = None;
        if cb.expect("non-null function pointer")() as ::core::ffi::c_int
            != SUCCESS as ::core::ffi::c_int
        {
            return FAILURE;
        }
    }
    file_cache_only = accel_globals.accel_directives.file_cache_only;
    if !file_cache_only {
        let mut shm_size: size_t = accel_globals.accel_directives.memory_consumption as size_t;
        let mut jit_size: size_t = 0 as size_t;
        let mut reattached: bool = false_0 != 0;
        if php_zend_type_core::value_is_nonzero(jit_globals.enabled as ::core::ffi::c_int)
            && php_zend_type_core::value_is_nonzero(jit_globals.buffer_size)
            && zend_jit_check_support() == SUCCESS as ::core::ffi::c_int
        {
            let mut page_size: size_t = 0;
            page_size = zend_get_page_size();
            if php_zend_type_core::value_is_zero(page_size) || page_size & page_size.wrapping_sub(1 as size_t) != 0 {
                zend_accel_error_noreturn(
                    ACCEL_LOG_FATAL,
                    b"Failure to initialize shared memory structures - can't get page size.\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
            jit_size = jit_globals.buffer_size as size_t;
            jit_size = jit_size.wrapping_add(page_size.wrapping_sub(1 as size_t))
                & !page_size.wrapping_sub(1 as size_t);
            shm_size = shm_size.wrapping_add(jit_size);
        }
        match zend_shared_alloc_startup(shm_size, jit_size) {
            ALLOC_SUCCESS => {
                if zend_accel_init_shm() as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int {
                    accel_startup_ok = false_0 != 0;
                    return FAILURE;
                }
            }
            ALLOC_FAILURE => {
                accel_startup_ok = false_0 != 0;
                zend_accel_error_noreturn(
                    ACCEL_LOG_FATAL,
                    b"Failure to initialize shared memory structures - probably not enough shared memory.\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
            NO_SHM_BACKEND => {
                zend_accel_error(
                    ACCEL_LOG_INFO,
                    b"Opcode Caching is disabled: No available SHM backend. Set opcache.enable=0 to hide this message.\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
                zps_startup_failure(
                    b"No available SHM backend\0" as *const u8 as *const ::core::ffi::c_char,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    Some(
                        accelerator_remove_cb
                            as unsafe extern "C" fn(
                                *mut zend_extension,
                                *mut zend_extension,
                            )
                                -> ::core::ffi::c_int,
                    ),
                );
                return SUCCESS;
            }
            SUCCESSFULLY_REATTACHED => {
                reattached = true_0 != 0;
                zend_shared_alloc_lock();
                accel_shared_globals =
                    (*smm_shared_globals).app_shared_globals as *mut zend_accel_shared_globals;
                zend_interned_strings_set_request_storage_handlers(
                    Some(
                        accel_new_interned_string_for_php
                            as unsafe extern "C" fn(*mut zend_string) -> *mut zend_string,
                    ),
                    Some(
                        accel_init_interned_string_for_php
                            as unsafe extern "C" fn(
                                *const ::core::ffi::c_char,
                                size_t,
                                bool,
                            )
                                -> *mut zend_string,
                    ),
                    Some(
                        accel_init_interned_string_for_php
                            as unsafe extern "C" fn(
                                *const ::core::ffi::c_char,
                                size_t,
                                bool,
                            )
                                -> *mut zend_string,
                    ),
                );
                zend_shared_alloc_unlock();
            }
            FAILED_REATTACHED => {
                accel_startup_ok = false_0 != 0;
                zend_accel_error_noreturn(
                    ACCEL_LOG_FATAL,
                    b"Failure to initialize shared memory structures - cannot reattach to exiting shared memory.\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
            _ => {}
        }
        accel_globals.last_restart_time = (*accel_shared_globals).last_restart_time;
        zend_shared_alloc_lock();
        if jit_globals.enabled {
            if php_zend_type_core::value_is_zero(jit_globals.buffer_size) {
                jit_globals.enabled = false_0 != 0;
                jit_globals.on = false_0 != 0;
            } else if php_zend_type_core::ptr_is_absent((*smm_shared_globals).reserved.is_null()) {
                zend_accel_error_noreturn(
                    ACCEL_LOG_FATAL,
                    b"Could not enable JIT: could not use reserved buffer!\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            } else {
                zend_jit_startup((*smm_shared_globals).reserved, jit_size, reattached);
                zend_jit_startup_ok = true_0 != 0;
            }
        }
        zend_shared_alloc_save_state();
        zend_shared_alloc_unlock();
        if accel_globals.accel_directives.protect_memory {
            zend_accel_shared_protect(true_0 != 0);
        }
    } else if php_zend_type_core::ptr_is_absent(accel_globals.accel_directives.file_cache.is_null()) {
        accel_startup_ok = false_0 != 0;
        zend_accel_error_noreturn(
            ACCEL_LOG_FATAL,
            b"opcache.file_cache_only is set without a proper setting of opcache.file_cache\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
    } else {
        jit_globals.enabled = false_0 != 0;
        jit_globals.on = false_0 != 0;
        accel_shared_globals = calloc(
            1 as size_t,
            ::core::mem::size_of::<zend_accel_shared_globals>() as size_t,
        ) as *mut zend_accel_shared_globals;
    }
    let mut file_cache_access_mode: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    if accel_globals.accel_directives.file_cache_read_only {
        zend_accel_error(
            ACCEL_LOG_INFO,
            b"opcache.file_cache is in read-only mode\0" as *const u8 as *const ::core::ffi::c_char,
        );
        if php_zend_type_core::ptr_is_absent(accel_globals.accel_directives.file_cache.is_null()) {
            accel_startup_ok = false_0 != 0;
            zend_accel_error_noreturn(
                ACCEL_LOG_FATAL,
                b"opcache.file_cache_read_only is set without a proper setting of opcache.file_cache\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
        file_cache_access_mode = R_OK | X_OK;
    } else {
        file_cache_access_mode = R_OK | W_OK | X_OK;
    }
    if php_zend_type_core::ptr_is_present(accel_globals.accel_directives.file_cache.is_null()) {
        zend_accel_error(
            ACCEL_LOG_INFO,
            b"opcache.file_cache running with PHP build ID: %.32s\0" as *const u8
                as *const ::core::ffi::c_char,
            &raw mut zend_system_id as *mut ::core::ffi::c_char,
        );
        let mut buf: zend_stat_t = stat {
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
            st_atim: timespec {
                tv_sec: 0,
                tv_nsec: 0,
            },
            st_mtim: timespec {
                tv_sec: 0,
                tv_nsec: 0,
            },
            st_ctim: timespec {
                tv_sec: 0,
                tv_nsec: 0,
            },
            __glibc_reserved: [0; 3],
        };
        if !(*accel_globals
            .accel_directives
            .file_cache
            .offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == '/' as i32)
            || stat(accel_globals.accel_directives.file_cache, &raw mut buf)
                != 0 as ::core::ffi::c_int
            || !(buf.st_mode & __S_IFMT as __mode_t == 0o40000 as __mode_t)
            || access(
                accel_globals.accel_directives.file_cache,
                file_cache_access_mode,
            ) != 0 as ::core::ffi::c_int
        {
            accel_startup_ok = false_0 != 0;
            zend_accel_error_noreturn(
                ACCEL_LOG_FATAL,
                b"opcache.file_cache must be a full path of an accessible directory\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    }
    accelerator_orig_compile_file = zend_compile_file;
    zend_compile_file = Some(
        persistent_compile_file
            as unsafe extern "C" fn(
                *mut zend_file_handle,
                ::core::ffi::c_int,
            ) -> *mut zend_op_array,
    )
        as Option<
            unsafe extern "C" fn(*mut zend_file_handle, ::core::ffi::c_int) -> *mut zend_op_array,
        >;
    accelerator_orig_zend_stream_open_function = zend_stream_open_function;
    zend_stream_open_function = Some(
        persistent_stream_open_function
            as unsafe extern "C" fn(*mut zend_file_handle) -> zend_result,
    )
        as Option<unsafe extern "C" fn(*mut zend_file_handle) -> zend_result>;
    accelerator_orig_zend_resolve_path = zend_resolve_path;
    zend_resolve_path = Some(
        persistent_zend_resolve_path as unsafe extern "C" fn(*mut zend_string) -> *mut zend_string,
    ) as Option<unsafe extern "C" fn(*mut zend_string) -> *mut zend_string>;
    func = zend_hash_str_find_ptr(
        compiler_globals.function_table,
        b"chdir\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t).wrapping_sub(1 as size_t),
    ) as *mut zend_function;
    if php_zend_type_core::ptr_is_present(func.is_null()) && (*func).type_0 as ::core::ffi::c_int == ZEND_INTERNAL_FUNCTION {
        orig_chdir = (*func).internal_function.handler;
        (*func).internal_function.handler =
            Some(zif_accel_chdir as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> ())
                as zif_handler;
    }
    accel_globals.cwd = ::core::ptr::null_mut::<zend_string>();
    accel_globals.include_path = ::core::ptr::null_mut::<zend_string>();
    ini_entry = zend_hash_str_find_ptr(
        executor_globals.ini_directives,
        b"include_path\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t).wrapping_sub(1 as size_t),
    ) as *mut zend_ini_entry;
    if php_zend_type_core::ptr_is_present(ini_entry.is_null()) {
        accel_globals.include_path = (*ini_entry).value;
        orig_include_path_on_modify = (*ini_entry).on_modify;
        (*ini_entry).on_modify = Some(
            accel_include_path_on_modify
                as unsafe extern "C" fn(
                    *mut zend_ini_entry,
                    *mut zend_string,
                    *mut ::core::ffi::c_void,
                    *mut ::core::ffi::c_void,
                    *mut ::core::ffi::c_void,
                    ::core::ffi::c_int,
                ) -> ::core::ffi::c_int,
        )
            as Option<
                unsafe extern "C" fn(
                    *mut zend_ini_entry,
                    *mut zend_string,
                    *mut ::core::ffi::c_void,
                    *mut ::core::ffi::c_void,
                    *mut ::core::ffi::c_void,
                    ::core::ffi::c_int,
                ) -> ::core::ffi::c_int,
            >;
    }
    accel_startup_ok = true_0 != 0;
    zend_accel_override_file_functions();
    accel_blacklist.entries = ::core::ptr::null_mut::<zend_blacklist_entry>();
    if php_zend_type_core::value_is_nonzero(accel_globals.enabled as ::core::ffi::c_int)
        && php_zend_type_core::value_is_nonzero(accel_startup_ok as ::core::ffi::c_int)
        && !accel_globals
            .accel_directives
            .user_blacklist_filename
            .is_null()
        && php_zend_type_core::value_is_nonzero(*accel_globals.accel_directives.user_blacklist_filename as ::core::ffi::c_int)
    {
        zend_accel_blacklist_init(&raw mut accel_blacklist);
        zend_accel_blacklist_load(
            &raw mut accel_blacklist,
            accel_globals.accel_directives.user_blacklist_filename,
        );
    }
    if !file_cache_only && php_zend_type_core::value_is_nonzero(accel_globals.accel_directives.interned_strings_buffer) {
        accel_use_shm_interned_strings();
    }
    if accel_finish_startup() as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int {
        return FAILURE;
    }
    if php_zend_type_core::value_is_nonzero(accel_globals.enabled as ::core::ffi::c_int)
        && php_zend_type_core::value_is_nonzero(accel_startup_ok as ::core::ffi::c_int)
    {
        accelerator_orig_inheritance_cache_get = zend_inheritance_cache_get;
        accelerator_orig_inheritance_cache_add = zend_inheritance_cache_add;
        zend_inheritance_cache_get = Some(
            zend_accel_inheritance_cache_get
                as unsafe extern "C" fn(
                    *mut zend_class_entry,
                    *mut zend_class_entry,
                    *mut *mut zend_class_entry,
                ) -> *mut zend_class_entry,
        )
            as Option<
                unsafe extern "C" fn(
                    *mut zend_class_entry,
                    *mut zend_class_entry,
                    *mut *mut zend_class_entry,
                ) -> *mut zend_class_entry,
            >;
        zend_inheritance_cache_add = Some(
            zend_accel_inheritance_cache_add
                as unsafe extern "C" fn(
                    *mut zend_class_entry,
                    *mut zend_class_entry,
                    *mut zend_class_entry,
                    *mut *mut zend_class_entry,
                    *mut HashTable,
                ) -> *mut zend_class_entry,
        )
            as Option<
                unsafe extern "C" fn(
                    *mut zend_class_entry,
                    *mut zend_class_entry,
                    *mut zend_class_entry,
                    *mut *mut zend_class_entry,
                    *mut HashTable,
                ) -> *mut zend_class_entry,
            >;
    }
    return SUCCESS;
}
static mut orig_post_shutdown_cb: Option<unsafe extern "C" fn() -> ()> = None;
unsafe extern "C" fn accel_post_shutdown() {
    if orig_post_shutdown_cb.is_some() {
        orig_post_shutdown_cb.expect("non-null function pointer")();
    }
    zend_shared_alloc_shutdown();
}
#[no_mangle]
pub unsafe extern "C" fn accel_shutdown() {
    let mut ini_entry: *mut zend_ini_entry = ::core::ptr::null_mut::<zend_ini_entry>();
    let mut _file_cache_only: bool = false_0 != 0;
    zend_jit_shutdown();
    zend_accel_blacklist_shutdown(&raw mut accel_blacklist);
    if !accel_globals.enabled || !accel_startup_ok {
        accel_globals_dtor(&raw mut accel_globals);
        return;
    }
    if php_zend_type_core::ptr_is_present((*accel_shared_globals).preload_script.is_null()) {
        preload_shutdown();
    }
    _file_cache_only = file_cache_only;
    accel_reset_pcre_cache();
    accel_globals_dtor(&raw mut accel_globals);
    if !_file_cache_only {
        orig_post_shutdown_cb = zend_post_shutdown_cb;
        zend_post_shutdown_cb = Some(accel_post_shutdown as unsafe extern "C" fn() -> ())
            as Option<unsafe extern "C" fn() -> ()>;
    } else {
        free(accel_shared_globals as *mut ::core::ffi::c_void);
    }
    zend_compile_file = accelerator_orig_compile_file;
    zend_inheritance_cache_get = accelerator_orig_inheritance_cache_get;
    zend_inheritance_cache_add = accelerator_orig_inheritance_cache_add;
    ini_entry = zend_hash_str_find_ptr(
        executor_globals.ini_directives,
        b"include_path\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t).wrapping_sub(1 as size_t),
    ) as *mut zend_ini_entry;
    if php_zend_type_core::ptr_is_present(ini_entry.is_null()) {
        (*ini_entry).on_modify = orig_include_path_on_modify;
    }
    accel_startup_ok = false_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn zend_accel_schedule_restart(mut reason: zend_accel_restart_reason) {
    let mut zend_accel_restart_reason_text: [*const ::core::ffi::c_char; 3] = [
        b"out of memory\0" as *const u8 as *const ::core::ffi::c_char,
        b"hash overflow\0" as *const u8 as *const ::core::ffi::c_char,
        b"user\0" as *const u8 as *const ::core::ffi::c_char,
    ];
    if (*accel_shared_globals).restart_pending {
        return;
    }
    if zend_accel_schedule_restart_hook.is_some() as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        zend_accel_schedule_restart_hook.expect("non-null function pointer")(
            reason as ::core::ffi::c_int,
        );
    }
    zend_accel_error(
        ACCEL_LOG_DEBUG,
        b"Restart Scheduled! Reason: %s\0" as *const u8 as *const ::core::ffi::c_char,
        zend_accel_restart_reason_text[reason as usize],
    );
    zend_signal_globals.depth += 1;
    if accel_globals.accel_directives.protect_memory {
        zend_accel_shared_protect(false_0 != 0);
    }
    (*accel_shared_globals).restart_pending = true_0 != 0;
    (*accel_shared_globals).restart_reason = reason;
    (*accel_shared_globals).cache_status_before_restart =
        (*accel_shared_globals).accelerator_enabled;
    (*accel_shared_globals).accelerator_enabled = false_0 != 0;
    if php_zend_type_core::value_is_nonzero(accel_globals.accel_directives.force_restart_timeout) {
        (*accel_shared_globals).force_restart_time =
            (time(::core::ptr::null_mut::<time_t>()) as zend_long
                + accel_globals.accel_directives.force_restart_timeout) as time_t;
    } else {
        (*accel_shared_globals).force_restart_time = 0 as time_t;
    }
    if accel_globals.accel_directives.protect_memory {
        zend_accel_shared_protect(true_0 != 0);
    }
    let fresh14 = zend_signal_globals.depth;
    zend_signal_globals.depth = zend_signal_globals.depth - 1;
    if fresh14 == zend_signal_globals.blocked {
        zend_signal_handler_unblock();
    }
}
unsafe extern "C" fn accel_deactivate_now() {
    accel_deactivate_sub();
}
#[no_mangle]
pub unsafe extern "C" fn accelerator_shm_read_lock() -> zend_result {
    if accel_globals.counted {
        return SUCCESS;
    } else {
        if accel_activate_add() as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int {
            return FAILURE;
        }
        if (*accel_shared_globals).restart_in_progress {
            accel_deactivate_now();
            return FAILURE;
        }
        accel_globals.counted = true_0 != 0;
    }
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn accelerator_shm_read_unlock() {
    if !accel_globals.counted {
        accel_deactivate_now();
    }
}
static mut preload_scripts: *mut HashTable = ::core::ptr::null::<HashTable>() as *mut HashTable;
static mut preload_orig_compile_file: Option<
    unsafe extern "C" fn(*mut zend_file_handle, ::core::ffi::c_int) -> *mut zend_op_array,
> = None;
unsafe extern "C" fn preload_shutdown() {
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    if php_zend_type_core::ptr_is_present(executor_globals.function_table.is_null()) {
        let mut __ht: *mut HashTable = executor_globals.function_table;
        let mut _idx: uint32_t = (*__ht).nNumUsed;
        let mut _p: *mut Bucket = (*__ht).c2rust_unnamed.arData.offset(_idx as isize);
        let mut _z: *mut zval = ::core::ptr::null_mut::<zval>();
        _idx = (*__ht).nNumUsed;
        while php_zend_type_core::value_is_positive(_idx) {
            _p = _p.offset(-1);
            _z = &raw mut (*_p).val as *mut zval;
            if 0 as ::core::ffi::c_int != 0
                && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT
            {
                _z = (*_z).value.zv as *mut zval;
            }
            if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0)
            {
                zv = _z;
                let mut func: *mut zend_function = (*zv).value.ptr as *mut zend_function;
                if (*func).type_0 as ::core::ffi::c_int == ZEND_INTERNAL_FUNCTION {
                    break;
                }
                (*__ht).nNumOfElements = (*__ht).nNumOfElements.wrapping_sub(1);
                let mut j: uint32_t = _idx.wrapping_sub(1 as uint32_t);
                let mut nIndex: uint32_t = ((*_p).h | (*__ht).nTableMask as zend_ulong) as uint32_t;
                let mut i: uint32_t = *(*__ht)
                    .c2rust_unnamed
                    .arHash
                    .offset(nIndex as int32_t as isize);
                if (j != i) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                    let mut prev: *mut Bucket = (*__ht).c2rust_unnamed.arData.offset(i as isize);
                    while (*prev).val.u2.next != j {
                        i = (*prev).val.u2.next;
                        prev = (*__ht).c2rust_unnamed.arData.offset(i as isize);
                    }
                    (*prev).val.u2.next = (*_p).val.u2.next;
                } else {
                    *(*__ht)
                        .c2rust_unnamed
                        .arHash
                        .offset(nIndex as int32_t as isize) = (*_p).val.u2.next;
                }
            }
            _idx = _idx.wrapping_sub(1);
        }
        (*__ht).nNumUsed = _idx;
    }
    if php_zend_type_core::ptr_is_present(executor_globals.class_table.is_null()) {
        let mut __ht_0: *mut HashTable = executor_globals.class_table;
        let mut _idx_0: uint32_t = (*__ht_0).nNumUsed;
        let mut _p_0: *mut Bucket = (*__ht_0).c2rust_unnamed.arData.offset(_idx_0 as isize);
        let mut _z_0: *mut zval = ::core::ptr::null_mut::<zval>();
        _idx_0 = (*__ht_0).nNumUsed;
        while php_zend_type_core::value_is_positive(_idx_0) {
            _p_0 = _p_0.offset(-1);
            _z_0 = &raw mut (*_p_0).val as *mut zval;
            if 0 as ::core::ffi::c_int != 0
                && zval_get_type(_z_0) as ::core::ffi::c_int == IS_INDIRECT
            {
                _z_0 = (*_z_0).value.zv as *mut zval;
            }
            if !((php_zend_type_core::value_is_zero(zval_get_type(_z_0) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0)
            {
                zv = _z_0;
                let mut ce: *mut zend_class_entry = (*zv).value.ptr as *mut zend_class_entry;
                if (*ce).type_0 as ::core::ffi::c_int == ZEND_INTERNAL_CLASS
                    && zval_get_type(zv) as ::core::ffi::c_int != IS_ALIAS_PTR
                {
                    break;
                }
                (*__ht_0).nNumOfElements = (*__ht_0).nNumOfElements.wrapping_sub(1);
                let mut j_0: uint32_t = _idx_0.wrapping_sub(1 as uint32_t);
                let mut nIndex_0: uint32_t =
                    ((*_p_0).h | (*__ht_0).nTableMask as zend_ulong) as uint32_t;
                let mut i_0: uint32_t = *(*__ht_0)
                    .c2rust_unnamed
                    .arHash
                    .offset(nIndex_0 as int32_t as isize);
                if (j_0 != i_0) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                    let mut prev_0: *mut Bucket =
                        (*__ht_0).c2rust_unnamed.arData.offset(i_0 as isize);
                    while (*prev_0).val.u2.next != j_0 {
                        i_0 = (*prev_0).val.u2.next;
                        prev_0 = (*__ht_0).c2rust_unnamed.arData.offset(i_0 as isize);
                    }
                    (*prev_0).val.u2.next = (*_p_0).val.u2.next;
                } else {
                    *(*__ht_0)
                        .c2rust_unnamed
                        .arHash
                        .offset(nIndex_0 as int32_t as isize) = (*_p_0).val.u2.next;
                }
            }
            _idx_0 = _idx_0.wrapping_sub(1);
        }
        (*__ht_0).nNumUsed = _idx_0;
    }
}
unsafe extern "C" fn preload_activate() {
    if (*(*accel_shared_globals).preload_script).ping_auto_globals_mask
        & !accel_globals.auto_globals_mask
        != 0
    {
        zend_accel_set_auto_globals(
            (*(*accel_shared_globals).preload_script).ping_auto_globals_mask
                & !accel_globals.auto_globals_mask,
        );
    }
}
unsafe extern "C" fn preload_restart() {
    zend_accel_hash_update(
        &raw mut (*accel_shared_globals).hash,
        (*(*accel_shared_globals).preload_script).script.filename,
        0 as ::core::ffi::c_int != 0,
        (*accel_shared_globals).preload_script as *mut ::core::ffi::c_void,
    );
    if php_zend_type_core::ptr_is_present((*accel_shared_globals).saved_scripts.is_null()) {
        let mut p: *mut *mut zend_persistent_script = (*accel_shared_globals).saved_scripts;
        while php_zend_type_core::ptr_is_present((*p).is_null()) {
            zend_accel_hash_update(
                &raw mut (*accel_shared_globals).hash,
                (**p).script.filename,
                0 as ::core::ffi::c_int != 0,
                *p as *mut ::core::ffi::c_void,
            );
            p = p.offset(1);
        }
    }
}
unsafe extern "C" fn preload_try_strip_filename(mut filename: *mut zend_string) -> size_t {
    if (*filename).len > ::core::mem::size_of::<[::core::ffi::c_char; 15]>() as usize
        && *(&raw mut (*filename).val as *mut ::core::ffi::c_char)
            .offset((*filename).len as isize)
            .offset(-(::core::mem::size_of::<[::core::ffi::c_char; 15]>() as usize as isize))
            as ::core::ffi::c_int
            == ':' as i32
    {
        let mut cfilename: *const ::core::ffi::c_char =
            &raw mut (*filename).val as *mut ::core::ffi::c_char;
        let mut cfilenamelen: size_t = (*filename)
            .len
            .wrapping_sub(::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t);
        while php_zend_type_core::value_is_nonzero(cfilenamelen) && {
            cfilenamelen = cfilenamelen.wrapping_sub(1);
            *cfilename.offset(cfilenamelen as isize) as ::core::ffi::c_int != '(' as i32
        } {}
        return cfilenamelen;
    }
    return 0 as size_t;
}
unsafe extern "C" fn preload_move_user_functions(mut src: *mut HashTable, mut dst: *mut HashTable) {
    let mut p: *mut Bucket = ::core::ptr::null_mut::<Bucket>();
    let mut orig_dtor: dtor_func_t = (*src).pDestructor;
    let mut filename: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut copy: bool = false_0 != 0;
    (*src).pDestructor = None;
    zend_hash_extend(
        dst,
        (*dst).nNumUsed.wrapping_add((*src).nNumUsed),
        0 as ::core::ffi::c_int != 0,
    );
    let mut __ht: *mut HashTable = src;
    let mut _idx: uint32_t = (*__ht).nNumUsed;
    let mut _p: *mut Bucket = (*__ht).c2rust_unnamed.arData.offset(_idx as isize);
    let mut _z: *mut zval = ::core::ptr::null_mut::<zval>();
    _idx = (*__ht).nNumUsed;
    while php_zend_type_core::value_is_positive(_idx) {
        _p = _p.offset(-1);
        _z = &raw mut (*_p).val as *mut zval;
        if 0 as ::core::ffi::c_int != 0 && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT {
            _z = (*_z).value.zv as *mut zval;
        }
        if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0)
        {
            p = _p;
            let mut function: *mut zend_function = (*p).val.value.ptr as *mut zend_function;
            if !(((*function).type_0 as ::core::ffi::c_int == 2 as ::core::ffi::c_int)
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0)
            {
                break;
            }
            if (*function).op_array.filename != filename {
                filename = (*function).op_array.filename;
                if php_zend_type_core::ptr_is_present(filename.is_null()) {
                    copy = zend_hash_exists(preload_scripts, filename as *mut zend_string);
                    if !copy {
                        let mut eval_len: size_t = preload_try_strip_filename(filename);
                        if php_zend_type_core::value_is_nonzero(eval_len) {
                            copy = zend_hash_str_exists(
                                preload_scripts,
                                &raw mut (*filename).val as *mut ::core::ffi::c_char,
                                eval_len,
                            );
                        }
                    }
                } else {
                    copy = false_0 != 0;
                }
            }
            if copy {
                _zend_hash_append_ptr(
                    dst,
                    (*p).key as *mut zend_string,
                    function as *mut ::core::ffi::c_void,
                );
            } else {
                orig_dtor.expect("non-null function pointer")(&raw mut (*p).val);
            }
            zend_hash_del_bucket(src, p);
        }
        _idx = _idx.wrapping_sub(1);
    }
    (*src).pDestructor = orig_dtor;
}
unsafe extern "C" fn preload_move_user_classes(mut src: *mut HashTable, mut dst: *mut HashTable) {
    let mut p: *mut Bucket = ::core::ptr::null_mut::<Bucket>();
    let mut orig_dtor: dtor_func_t = (*src).pDestructor;
    let mut filename: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut copy: bool = false_0 != 0;
    (*src).pDestructor = None;
    zend_hash_extend(
        dst,
        (*dst).nNumUsed.wrapping_add((*src).nNumUsed),
        0 as ::core::ffi::c_int != 0,
    );
    let mut __ht: *const HashTable = src;
    let mut _p: *mut Bucket = (*__ht)
        .c2rust_unnamed
        .arData
        .offset(executor_globals.persistent_classes_count as isize);
    let mut _end: *const Bucket = (*__ht)
        .c2rust_unnamed
        .arData
        .offset((*__ht).nNumUsed as isize);
    while _p != _end as *mut Bucket {
        let mut _z: *mut zval = &raw mut (*_p).val;
        if 0 as ::core::ffi::c_int != 0 && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT {
            _z = (*_z).value.zv as *mut zval;
        }
        if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0)
        {
            p = _p;
            let mut ce: *mut zend_class_entry = (*p).val.value.ptr as *mut zend_class_entry;
            if (*ce).type_0 as ::core::ffi::c_int == ZEND_INTERNAL_CLASS {
                _zend_hash_append(dst, (*p).key as *mut zend_string, &raw mut (*p).val);
                zend_hash_del_bucket(src, p);
            } else {
                if (*ce).info.user.filename != filename {
                    filename = (*ce).info.user.filename;
                    if php_zend_type_core::ptr_is_present(filename.is_null()) {
                        copy = zend_hash_exists(preload_scripts, filename as *mut zend_string);
                        if !copy {
                            let mut eval_len: size_t = preload_try_strip_filename(filename);
                            if php_zend_type_core::value_is_nonzero(eval_len) {
                                copy = zend_hash_str_exists(
                                    preload_scripts,
                                    &raw mut (*filename).val as *mut ::core::ffi::c_char,
                                    eval_len,
                                );
                            }
                        }
                    } else {
                        copy = false_0 != 0;
                    }
                }
                if copy {
                    _zend_hash_append(dst, (*p).key as *mut zend_string, &raw mut (*p).val);
                } else {
                    orig_dtor.expect("non-null function pointer")(&raw mut (*p).val);
                }
                zend_hash_del_bucket(src, p);
            }
        }
        _p = _p.offset(1);
    }
    (*src).pDestructor = orig_dtor;
}
unsafe extern "C" fn preload_compile_file(
    mut file_handle: *mut zend_file_handle,
    mut type_0: ::core::ffi::c_int,
) -> *mut zend_op_array {
    let mut op_array: *mut zend_op_array =
        preload_orig_compile_file.expect("non-null function pointer")(file_handle, type_0);
    if php_zend_type_core::ptr_is_present(op_array.is_null()) && php_zend_type_core::ptr_is_present((*op_array).refcount.is_null()) {
        let mut script: *mut zend_persistent_script =
            ::core::ptr::null_mut::<zend_persistent_script>();
        script = create_persistent_script();
        (*script).script.filename =
            zend_string_copy((*op_array).filename as *mut zend_string) as *mut zend_string;
        zend_string_hash_val((*script).script.filename as *mut zend_string);
        (*script).script.main_op_array = *op_array;
        (*op_array).refcount = ::core::ptr::null_mut::<uint32_t>();
        zend_hash_add_ptr(
            preload_scripts,
            (*script).script.filename as *mut zend_string,
            script as *mut ::core::ffi::c_void,
        );
    }
    return op_array;
}
unsafe extern "C" fn preload_sort_classes(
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
    let mut ce: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
    let mut p: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
    while b1 < end {
        '_try_again: loop {
            ce = (*b1).val.value.ptr as *mut zend_class_entry;
            if php_zend_type_core::ptr_is_present((*ce).c2rust_unnamed.parent.is_null())
                && php_zend_type_core::flags_any_set((*ce).ce_flags, ZEND_ACC_LINKED as uint32_t)
            {
                p = (*ce).c2rust_unnamed.parent as *mut zend_class_entry;
                if (*p).type_0 as ::core::ffi::c_int == ZEND_USER_CLASS {
                    b2 = b1.offset(1 as ::core::ffi::c_int as isize);
                    while b2 < end {
                        if p == (*b2).val.value.ptr as *mut zend_class_entry {
                            tmp = *b1;
                            *b1 = *b2;
                            *b2 = tmp;
                            continue '_try_again;
                        } else {
                            b2 = b2.offset(1);
                        }
                    }
                }
            }
            if !(php_zend_type_core::value_is_nonzero((*ce).num_interfaces) && php_zend_type_core::flags_any_set((*ce).ce_flags, ZEND_ACC_LINKED as uint32_t)) {
                break;
            }
            let mut i: uint32_t = 0 as uint32_t;
            i = 0 as uint32_t;
            's_73: loop {
                if !(i < (*ce).num_interfaces) {
                    break '_try_again;
                }
                p = *(*ce).c2rust_unnamed_1.interfaces.offset(i as isize) as *mut zend_class_entry;
                if (*p).type_0 as ::core::ffi::c_int == ZEND_USER_CLASS {
                    b2 = b1.offset(1 as ::core::ffi::c_int as isize);
                    while b2 < end {
                        if p == (*b2).val.value.ptr as *mut zend_class_entry {
                            tmp = *b1;
                            *b1 = *b2;
                            *b2 = tmp;
                            break 's_73;
                        } else {
                            b2 = b2.offset(1);
                        }
                    }
                }
                i = i.wrapping_add(1);
            }
        }
        b1 = b1.offset(1);
    }
}
unsafe extern "C" fn preload_resolve_deps(
    mut error: *mut preload_error,
    mut ce: *const zend_class_entry,
) -> zend_result {
    memset(
        error as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<preload_error>() as size_t,
    );
    if php_zend_type_core::ptr_is_present((*ce).c2rust_unnamed.parent_name.is_null()) {
        let mut key: *mut zend_string = zend_string_tolower((*ce).c2rust_unnamed.parent_name);
        let mut parent: *mut zend_class_entry =
            zend_hash_find_ptr(executor_globals.class_table, key as *mut zend_string)
                as *mut zend_class_entry;
        zend_string_release(key as *mut zend_string);
        if php_zend_type_core::ptr_is_absent(parent.is_null()) {
            (*error).kind = b"Unknown parent \0" as *const u8 as *const ::core::ffi::c_char;
            (*error).name =
                &raw mut (*(*ce).c2rust_unnamed.parent_name).val as *mut ::core::ffi::c_char;
            return FAILURE;
        }
    }
    if php_zend_type_core::value_is_nonzero((*ce).num_interfaces) {
        let mut i: uint32_t = 0 as uint32_t;
        while i < (*ce).num_interfaces {
            let mut interface: *mut zend_class_entry = zend_hash_find_ptr(
                executor_globals.class_table,
                (*(*ce).c2rust_unnamed_1.interface_names.offset(i as isize)).lc_name
                    as *mut zend_string,
            ) as *mut zend_class_entry;
            if php_zend_type_core::ptr_is_absent(interface.is_null()) {
                (*error).kind = b"Unknown interface \0" as *const u8 as *const ::core::ffi::c_char;
                (*error).name =
                    &raw mut (*(*(*ce).c2rust_unnamed_1.interface_names.offset(i as isize)).name)
                        .val as *mut ::core::ffi::c_char;
                return FAILURE;
            }
            i = i.wrapping_add(1);
        }
    }
    if php_zend_type_core::value_is_nonzero((*ce).num_traits) {
        let mut i_0: uint32_t = 0 as uint32_t;
        while i_0 < (*ce).num_traits {
            let mut trait_0: *mut zend_class_entry = zend_hash_find_ptr(
                executor_globals.class_table,
                (*(*ce).trait_names.offset(i_0 as isize)).lc_name as *mut zend_string,
            ) as *mut zend_class_entry;
            if php_zend_type_core::ptr_is_absent(trait_0.is_null()) {
                (*error).kind = b"Unknown trait \0" as *const u8 as *const ::core::ffi::c_char;
                (*error).name = &raw mut (*(*(*ce).trait_names.offset(i_0 as isize)).name).val
                    as *mut ::core::ffi::c_char;
                return FAILURE;
            }
            i_0 = i_0.wrapping_add(1);
        }
    }
    return SUCCESS;
}
unsafe extern "C" fn preload_try_resolve_constants(mut ce: *mut zend_class_entry) -> bool {
    let mut ok: bool = false;
    let mut changed: bool = false;
    let mut was_changed: bool = false_0 != 0;
    let mut c: *mut zend_class_constant = ::core::ptr::null_mut::<zend_class_constant>();
    let mut val: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    executor_globals.exception =
        -(1 as ::core::ffi::c_int) as uintptr_t as *mut ::core::ffi::c_void as *mut zend_object;
    loop {
        ok = true_0 != 0;
        changed = false_0 != 0;
        let mut __ht: *const HashTable = &raw mut (*ce).constants_table;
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
            if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0)
            {
                key = (*_p).key as *mut zend_string;
                c = (*_z).value.ptr as *mut zend_class_constant;
                val = &raw mut (*c).value;
                if zval_get_type(val) as ::core::ffi::c_int == IS_CONSTANT_AST {
                    if php_zend_type_core::flags_any_set((*c).value.u2.constant_flags, ZEND_ACC_DEPRECATED as uint32_t) {
                        ok = false_0 != 0;
                    }
                    if (zend_update_class_constant(c, key, (*c).ce) as ::core::ffi::c_int
                        == SUCCESS as ::core::ffi::c_int)
                        as ::core::ffi::c_int as ::core::ffi::c_long
                        != 0
                    {
                        changed = true_0 != 0;
                        was_changed = changed;
                    } else {
                        ok = false_0 != 0;
                    }
                }
            }
            _p = _p.offset(1);
        }
        if ok {
            (*ce).ce_flags &= !ZEND_ACC_HAS_AST_CONSTANTS as uint32_t;
        }
        if php_zend_type_core::value_is_nonzero((*ce).default_properties_count) {
            let mut i: uint32_t = 0;
            let mut resolved: bool = true_0 != 0;
            i = 0 as uint32_t;
            while i < (*ce).default_properties_count as uint32_t {
                let mut prop: *mut zend_property_info =
                    *(*ce).properties_info_table.offset(i as isize) as *mut zend_property_info;
                if php_zend_type_core::ptr_is_present(prop.is_null()) {
                    val = (*ce).default_properties_table.offset(
                        ((*prop).offset.wrapping_sub((40 as usize).wrapping_add(
                            (::core::mem::size_of::<zval>() as usize).wrapping_mul(0 as usize),
                        ) as uint32_t) as usize)
                            .wrapping_div(::core::mem::size_of::<zval>() as usize)
                            as isize,
                    ) as *mut zval as *mut zval;
                    if zval_get_type(val) as ::core::ffi::c_int == IS_CONSTANT_AST {
                        if (zval_update_constant_ex(val, (*prop).ce) as ::core::ffi::c_int
                            != SUCCESS as ::core::ffi::c_int)
                            as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                        {
                            ok = false_0 != 0;
                            resolved = ok;
                        }
                    }
                }
                i = i.wrapping_add(1);
            }
            if resolved {
                (*ce).ce_flags &= !ZEND_ACC_HAS_AST_PROPERTIES as uint32_t;
            }
        }
        if php_zend_type_core::value_is_nonzero((*ce).default_static_members_count) {
            let mut count: uint32_t = (if php_zend_type_core::ptr_is_present((*ce).c2rust_unnamed.parent.is_null()) {
                (*ce).default_static_members_count
                    - (*(*ce).c2rust_unnamed.parent).default_static_members_count
            } else {
                (*ce).default_static_members_count
            }) as uint32_t;
            let mut resolved_0: bool = true_0 != 0;
            val = (*ce)
                .default_static_members_table
                .offset((*ce).default_static_members_count as isize)
                .offset(-(1 as ::core::ffi::c_int as isize)) as *mut zval;
            while php_zend_type_core::value_is_nonzero(count) {
                if zval_get_type(val) as ::core::ffi::c_int == IS_CONSTANT_AST {
                    if (zval_update_constant_ex(val, ce) as ::core::ffi::c_int
                        != SUCCESS as ::core::ffi::c_int)
                        as ::core::ffi::c_int as ::core::ffi::c_long
                        != 0
                    {
                        ok = false_0 != 0;
                        resolved_0 = ok;
                    }
                }
                val = val.offset(-1);
                count = count.wrapping_sub(1);
            }
            if resolved_0 {
                (*ce).ce_flags &= !ZEND_ACC_HAS_AST_STATICS as uint32_t;
            }
        }
        if !(php_zend_type_core::value_is_nonzero(changed as ::core::ffi::c_int) && !ok) {
            break;
        }
    }
    executor_globals.exception = ::core::ptr::null_mut::<zend_object>();
    compiler_globals.in_compilation = false_0 != 0;
    if ok {
        (*ce).ce_flags |= ZEND_ACC_CONSTANTS_UPDATED as uint32_t;
    }
    return ok as ::core::ffi::c_int != 0 || php_zend_type_core::value_is_nonzero(was_changed as ::core::ffi::c_int);
}
static mut orig_error_cb: Option<
    unsafe extern "C" fn(::core::ffi::c_int, *mut zend_string, uint32_t, *mut zend_string) -> (),
> = None;
unsafe extern "C" fn preload_error_cb(
    mut type_0: ::core::ffi::c_int,
    mut error_filename: *mut zend_string,
    error_lineno: uint32_t,
    mut message: *mut zend_string,
) {
    if php_zend_type_core::flags_any_set(type_0, E_FATAL_ERRORS) {
        _zend_bailout(
            b"/home/hatch/workspace/php-src/ext/opcache/ZendAccelerator.c\0" as *const u8
                as *const ::core::ffi::c_char,
            4176 as uint32_t,
        );
    }
}
unsafe extern "C" fn preload_remove_declares(mut op_array: *mut zend_op_array) {
    let mut opline: *mut zend_op = (*op_array).opcodes as *mut zend_op;
    let mut end: *mut zend_op = opline.offset((*op_array).last as isize);
    let mut skip_dynamic_func_count: uint32_t = 0 as uint32_t;
    let mut key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut func: *mut zend_op_array = ::core::ptr::null_mut::<zend_op_array>();
    while opline != end {
        match (*opline).opcode as ::core::ffi::c_int {
            ZEND_DECLARE_CLASS | ZEND_DECLARE_CLASS_DELAYED => {
                key = (*((opline as *mut ::core::ffi::c_char)
                    .offset((*opline).op1.constant as int32_t as isize)
                    as *mut zval)
                    .offset(1 as ::core::ffi::c_int as isize))
                .value
                .str_0 as *mut zend_string;
                if !zend_hash_exists(compiler_globals.class_table, key as *mut zend_string) {
                    (*opline).opcode = ZEND_NOP as uint8_t;
                    (*opline).op1_type = IS_UNUSED as uint8_t;
                    (*opline).op1.num = -(1 as ::core::ffi::c_int) as uint32_t;
                    (*opline).op2_type = IS_UNUSED as uint8_t;
                    (*opline).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
                    (*opline).result_type = IS_UNUSED as uint8_t;
                    (*opline).result.num = -(1 as ::core::ffi::c_int) as uint32_t;
                }
            }
            ZEND_DECLARE_FUNCTION => {
                (*opline).op2.num = (*opline).op2.num.wrapping_sub(skip_dynamic_func_count);
                key = (*((opline as *mut ::core::ffi::c_char)
                    .offset((*opline).op1.constant as int32_t as isize)
                    as *mut zval))
                    .value
                    .str_0 as *mut zend_string;
                func = zend_hash_find_ptr(executor_globals.function_table, key as *mut zend_string)
                    as *mut zend_op_array;
                if php_zend_type_core::ptr_is_present(func.is_null())
                    && func
                        == *(*op_array)
                            .dynamic_func_defs
                            .offset((*opline).op2.num as isize)
                {
                    let mut dynamic_func_defs: *mut *mut zend_op_array =
                        ::core::ptr::null_mut::<*mut zend_op_array>();
                    (*op_array).num_dynamic_func_defs =
                        (*op_array).num_dynamic_func_defs.wrapping_sub(1);
                    if php_zend_type_core::value_is_zero((*op_array).num_dynamic_func_defs) {
                        dynamic_func_defs = ::core::ptr::null_mut::<*mut zend_op_array>();
                    } else {
                        dynamic_func_defs = (if 0 != 0 {
                            if (::core::mem::size_of::<*mut zend_op_array>() as usize)
                                .wrapping_mul((*op_array).num_dynamic_func_defs as usize)
                                <= 8 as usize
                            {
                                _emalloc_8()
                            } else if (::core::mem::size_of::<*mut zend_op_array>() as usize)
                                .wrapping_mul((*op_array).num_dynamic_func_defs as usize)
                                <= 16 as usize
                            {
                                _emalloc_16()
                            } else if (::core::mem::size_of::<*mut zend_op_array>() as usize)
                                .wrapping_mul((*op_array).num_dynamic_func_defs as usize)
                                <= 24 as usize
                            {
                                _emalloc_24()
                            } else if (::core::mem::size_of::<*mut zend_op_array>() as usize)
                                .wrapping_mul((*op_array).num_dynamic_func_defs as usize)
                                <= 32 as usize
                            {
                                _emalloc_32()
                            } else if (::core::mem::size_of::<*mut zend_op_array>() as usize)
                                .wrapping_mul((*op_array).num_dynamic_func_defs as usize)
                                <= 40 as usize
                            {
                                _emalloc_40()
                            } else if (::core::mem::size_of::<*mut zend_op_array>() as usize)
                                .wrapping_mul((*op_array).num_dynamic_func_defs as usize)
                                <= 48 as usize
                            {
                                _emalloc_48()
                            } else if (::core::mem::size_of::<*mut zend_op_array>() as usize)
                                .wrapping_mul((*op_array).num_dynamic_func_defs as usize)
                                <= 56 as usize
                            {
                                _emalloc_56()
                            } else if (::core::mem::size_of::<*mut zend_op_array>() as usize)
                                .wrapping_mul((*op_array).num_dynamic_func_defs as usize)
                                <= 64 as usize
                            {
                                _emalloc_64()
                            } else if (::core::mem::size_of::<*mut zend_op_array>() as usize)
                                .wrapping_mul((*op_array).num_dynamic_func_defs as usize)
                                <= 80 as usize
                            {
                                _emalloc_80()
                            } else if (::core::mem::size_of::<*mut zend_op_array>() as usize)
                                .wrapping_mul((*op_array).num_dynamic_func_defs as usize)
                                <= 96 as usize
                            {
                                _emalloc_96()
                            } else if (::core::mem::size_of::<*mut zend_op_array>() as usize)
                                .wrapping_mul((*op_array).num_dynamic_func_defs as usize)
                                <= 112 as usize
                            {
                                _emalloc_112()
                            } else if (::core::mem::size_of::<*mut zend_op_array>() as usize)
                                .wrapping_mul((*op_array).num_dynamic_func_defs as usize)
                                <= 128 as usize
                            {
                                _emalloc_128()
                            } else if (::core::mem::size_of::<*mut zend_op_array>() as usize)
                                .wrapping_mul((*op_array).num_dynamic_func_defs as usize)
                                <= 160 as usize
                            {
                                _emalloc_160()
                            } else if (::core::mem::size_of::<*mut zend_op_array>() as usize)
                                .wrapping_mul((*op_array).num_dynamic_func_defs as usize)
                                <= 192 as usize
                            {
                                _emalloc_192()
                            } else if (::core::mem::size_of::<*mut zend_op_array>() as usize)
                                .wrapping_mul((*op_array).num_dynamic_func_defs as usize)
                                <= 224 as usize
                            {
                                _emalloc_224()
                            } else if (::core::mem::size_of::<*mut zend_op_array>() as usize)
                                .wrapping_mul((*op_array).num_dynamic_func_defs as usize)
                                <= 256 as usize
                            {
                                _emalloc_256()
                            } else if (::core::mem::size_of::<*mut zend_op_array>() as usize)
                                .wrapping_mul((*op_array).num_dynamic_func_defs as usize)
                                <= 320 as usize
                            {
                                _emalloc_320()
                            } else if (::core::mem::size_of::<*mut zend_op_array>() as usize)
                                .wrapping_mul((*op_array).num_dynamic_func_defs as usize)
                                <= 384 as usize
                            {
                                _emalloc_384()
                            } else if (::core::mem::size_of::<*mut zend_op_array>() as usize)
                                .wrapping_mul((*op_array).num_dynamic_func_defs as usize)
                                <= 448 as usize
                            {
                                _emalloc_448()
                            } else if (::core::mem::size_of::<*mut zend_op_array>() as usize)
                                .wrapping_mul((*op_array).num_dynamic_func_defs as usize)
                                <= 512 as usize
                            {
                                _emalloc_512()
                            } else if (::core::mem::size_of::<*mut zend_op_array>() as usize)
                                .wrapping_mul((*op_array).num_dynamic_func_defs as usize)
                                <= 640 as usize
                            {
                                _emalloc_640()
                            } else if (::core::mem::size_of::<*mut zend_op_array>() as usize)
                                .wrapping_mul((*op_array).num_dynamic_func_defs as usize)
                                <= 768 as usize
                            {
                                _emalloc_768()
                            } else if (::core::mem::size_of::<*mut zend_op_array>() as usize)
                                .wrapping_mul((*op_array).num_dynamic_func_defs as usize)
                                <= 896 as usize
                            {
                                _emalloc_896()
                            } else if (::core::mem::size_of::<*mut zend_op_array>() as usize)
                                .wrapping_mul((*op_array).num_dynamic_func_defs as usize)
                                <= 1024 as usize
                            {
                                _emalloc_1024()
                            } else if (::core::mem::size_of::<*mut zend_op_array>() as usize)
                                .wrapping_mul((*op_array).num_dynamic_func_defs as usize)
                                <= 1280 as usize
                            {
                                _emalloc_1280()
                            } else if (::core::mem::size_of::<*mut zend_op_array>() as usize)
                                .wrapping_mul((*op_array).num_dynamic_func_defs as usize)
                                <= 1536 as usize
                            {
                                _emalloc_1536()
                            } else if (::core::mem::size_of::<*mut zend_op_array>() as usize)
                                .wrapping_mul((*op_array).num_dynamic_func_defs as usize)
                                <= 1792 as usize
                            {
                                _emalloc_1792()
                            } else if (::core::mem::size_of::<*mut zend_op_array>() as usize)
                                .wrapping_mul((*op_array).num_dynamic_func_defs as usize)
                                <= 2048 as usize
                            {
                                _emalloc_2048()
                            } else if (::core::mem::size_of::<*mut zend_op_array>() as usize)
                                .wrapping_mul((*op_array).num_dynamic_func_defs as usize)
                                <= 2560 as usize
                            {
                                _emalloc_2560()
                            } else if (::core::mem::size_of::<*mut zend_op_array>() as usize)
                                .wrapping_mul((*op_array).num_dynamic_func_defs as usize)
                                <= 3072 as usize
                            {
                                _emalloc_3072()
                            } else if (::core::mem::size_of::<*mut zend_op_array>() as usize)
                                .wrapping_mul((*op_array).num_dynamic_func_defs as usize)
                                <= ZEND_MM_MAX_LARGE_SIZE
                            {
                                _emalloc_large(
                                    (::core::mem::size_of::<*mut zend_op_array>() as size_t)
                                        .wrapping_mul((*op_array).num_dynamic_func_defs as size_t),
                                )
                            } else {
                                _emalloc_huge(
                                    (::core::mem::size_of::<*mut zend_op_array>() as size_t)
                                        .wrapping_mul((*op_array).num_dynamic_func_defs as size_t),
                                )
                            }
                        } else {
                            _emalloc(
                                (::core::mem::size_of::<*mut zend_op_array>() as size_t)
                                    .wrapping_mul((*op_array).num_dynamic_func_defs as size_t),
                            )
                        }) as *mut *mut zend_op_array;
                        if php_zend_type_core::value_is_positive((*opline).op2.num) {
                            memcpy(
                                dynamic_func_defs as *mut ::core::ffi::c_void,
                                (*op_array).dynamic_func_defs as *const ::core::ffi::c_void,
                                (::core::mem::size_of::<*mut zend_op_array>() as size_t)
                                    .wrapping_mul((*opline).op2.num as size_t),
                            );
                        }
                        if (*op_array)
                            .num_dynamic_func_defs
                            .wrapping_sub((*opline).op2.num)
                            > 0 as uint32_t
                        {
                            memcpy(
                                dynamic_func_defs.offset((*opline).op2.num as isize)
                                    as *mut ::core::ffi::c_void,
                                (*op_array)
                                    .dynamic_func_defs
                                    .offset((*opline).op2.num.wrapping_add(1 as uint32_t) as isize)
                                    as *const ::core::ffi::c_void,
                                (::core::mem::size_of::<*mut zend_op_array>() as size_t)
                                    .wrapping_mul(
                                        (*op_array)
                                            .num_dynamic_func_defs
                                            .wrapping_sub((*opline).op2.num)
                                            as size_t,
                                    ),
                            );
                        }
                    }
                    _efree((*op_array).dynamic_func_defs as *mut ::core::ffi::c_void);
                    (*op_array).dynamic_func_defs = dynamic_func_defs;
                    skip_dynamic_func_count = skip_dynamic_func_count.wrapping_add(1);
                    (*opline).opcode = ZEND_NOP as uint8_t;
                    (*opline).op1_type = IS_UNUSED as uint8_t;
                    (*opline).op1.num = -(1 as ::core::ffi::c_int) as uint32_t;
                    (*opline).op2_type = IS_UNUSED as uint8_t;
                    (*opline).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
                    (*opline).result_type = IS_UNUSED as uint8_t;
                    (*opline).result.num = -(1 as ::core::ffi::c_int) as uint32_t;
                }
            }
            ZEND_DECLARE_LAMBDA_FUNCTION => {
                (*opline).op2.num = (*opline).op2.num.wrapping_sub(skip_dynamic_func_count);
            }
            _ => {}
        }
        opline = opline.offset(1);
    }
}
unsafe extern "C" fn preload_link() {
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut script: *mut zend_persistent_script = ::core::ptr::null_mut::<zend_persistent_script>();
    let mut ce: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
    let mut key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut changed: bool = false;
    let mut errors: HashTable = _zend_array {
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
    _zend_hash_init(
        &raw mut errors,
        0 as uint32_t,
        None,
        0 as ::core::ffi::c_int != 0,
    );
    loop {
        changed = false_0 != 0;
        let mut __ht: *const HashTable = executor_globals.class_table;
        let mut _p: *mut Bucket = (*__ht)
            .c2rust_unnamed
            .arData
            .offset(executor_globals.persistent_classes_count as isize);
        let mut _end: *const Bucket = (*__ht)
            .c2rust_unnamed
            .arData
            .offset((*__ht).nNumUsed as isize);
        let mut current_block_60: u64;
        while _p != _end as *mut Bucket {
            let mut _z: *mut zval = &raw mut (*_p).val;
            if 0 as ::core::ffi::c_int != 0
                && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT
            {
                _z = (*_z).value.zv as *mut zval;
            }
            if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0)
            {
                key = (*_p).key as *mut zend_string;
                zv = _z;
                ce = (*zv).value.ptr as *mut zend_class_entry;
                if !((*ce).type_0 as ::core::ffi::c_int == ZEND_INTERNAL_CLASS) {
                    if !((*ce).ce_flags & (ZEND_ACC_TOP_LEVEL | ZEND_ACC_ANON_CLASS) as uint32_t
                        == 0
                        || php_zend_type_core::flags_any_set((*ce).ce_flags, ZEND_ACC_LINKED as uint32_t))
                    {
                        let mut lcname: *mut zend_string = zend_string_tolower((*ce).name);
                        if php_zend_type_core::flags_are_clear((*ce).ce_flags, ZEND_ACC_ANON_CLASS as uint32_t) {
                            if zend_hash_exists(
                                executor_globals.class_table,
                                lcname as *mut zend_string,
                            ) {
                                zend_string_release(lcname as *mut zend_string);
                                current_block_60 = 7815301370352969686;
                            } else {
                                current_block_60 = 15089075282327824602;
                            }
                        } else {
                            current_block_60 = 15089075282327824602;
                        }
                        match current_block_60 {
                            7815301370352969686 => {}
                            _ => {
                                let mut error_info: preload_error = preload_error {
                                    kind: ::core::ptr::null::<::core::ffi::c_char>(),
                                    name: ::core::ptr::null::<::core::ffi::c_char>(),
                                };
                                if preload_resolve_deps(&raw mut error_info, ce)
                                    as ::core::ffi::c_int
                                    == FAILURE as ::core::ffi::c_int
                                {
                                    zend_string_release(lcname as *mut zend_string);
                                } else {
                                    zv = zend_hash_set_bucket_key(
                                        executor_globals.class_table,
                                        zv as *mut Bucket,
                                        lcname as *mut zend_string,
                                    ) as *mut zval;
                                    let mut checkpoint: *mut ::core::ffi::c_void =
                                        zend_arena_checkpoint(compiler_globals.arena);
                                    let mut orig_ce: *mut zend_class_entry = ce;
                                    let mut temporary_flags: uint32_t =
                                        (ZEND_ACC_FILE_CACHED | ZEND_ACC_CACHED) as uint32_t;
                                    (*ce).ce_flags |= temporary_flags;
                                    if php_zend_type_core::ptr_is_present((*ce).c2rust_unnamed.parent_name.is_null()) {
                                        zend_string_addref(
                                            (*ce).c2rust_unnamed.parent_name as *mut zend_string,
                                        );
                                    }
                                    orig_error_cb = zend_error_cb;
                                    zend_error_cb = Some(
                                        preload_error_cb
                                            as unsafe extern "C" fn(
                                                ::core::ffi::c_int,
                                                *mut zend_string,
                                                uint32_t,
                                                *mut zend_string,
                                            )
                                                -> (),
                                    )
                                        as Option<
                                            unsafe extern "C" fn(
                                                ::core::ffi::c_int,
                                                *mut zend_string,
                                                uint32_t,
                                                *mut zend_string,
                                            )
                                                -> (),
                                        >;
                                    zend_begin_record_errors();
                                    compiler_globals.in_compilation = true_0 != 0;
                                    compiler_globals.compiled_filename = (*ce).info.user.filename;
                                    compiler_globals.zend_lineno =
                                        (*ce).info.user.line_start as ::core::ffi::c_int;
                                    let mut __orig_bailout: *mut sigjmp_buf =
                                        executor_globals.bailout;
                                    let mut __bailout: sigjmp_buf = [__jmp_buf_tag {
                                        __jmpbuf: [0; 8],
                                        __mask_was_saved: 0,
                                        __saved_mask: __sigset_t { __val: [0; 16] },
                                    };
                                        1];
                                    executor_globals.bailout = &raw mut __bailout;
                                    if __sigsetjmp(
                                        &raw mut __bailout as *mut __jmp_buf_tag,
                                        0 as ::core::ffi::c_int,
                                    ) == 0 as ::core::ffi::c_int
                                    {
                                        ce = zend_do_link_class(
                                            ce,
                                            ::core::ptr::null_mut::<zend_string>(),
                                            lcname,
                                        );
                                        php_zend_type_core::ptr_is_absent(ce.is_null());
                                        (*ce).ce_flags &= !temporary_flags;
                                        changed = true_0 != 0;
                                        zend_error_cb = orig_error_cb;
                                        zend_emit_recorded_errors();
                                    } else {
                                        executor_globals.bailout = __orig_bailout;
                                        if php_zend_type_core::ptr_is_present(compiler_globals.delayed_variance_obligations.is_null())
                                        {
                                            zend_hash_index_del(
                                                compiler_globals.delayed_variance_obligations,
                                                (*zv).value.ce as zend_ulong,
                                            );
                                        }
                                        zv = zend_hash_set_bucket_key(
                                            executor_globals.class_table,
                                            zv as *mut Bucket,
                                            key as *mut zend_string,
                                        ) as *mut zval;
                                        (*zv).value.ce = orig_ce as *mut zend_class_entry;
                                        (*orig_ce).ce_flags &= !temporary_flags;
                                        zend_arena_release(
                                            &raw mut compiler_globals.arena,
                                            checkpoint,
                                        );
                                        zend_error_cb = orig_error_cb;
                                        executor_globals.record_errors = false_0 != 0;
                                        zend_hash_update_ptr(
                                            &raw mut errors,
                                            key as *mut zend_string,
                                            *executor_globals.errors.offset(
                                                executor_globals
                                                    .num_errors
                                                    .wrapping_sub(1 as uint32_t)
                                                    as isize,
                                            )
                                                as *mut ::core::ffi::c_void,
                                        );
                                        executor_globals.num_errors =
                                            executor_globals.num_errors.wrapping_sub(1);
                                    }
                                    executor_globals.bailout = __orig_bailout;
                                    compiler_globals.in_compilation = false_0 != 0;
                                    compiler_globals.compiled_filename =
                                        ::core::ptr::null_mut::<zend_string>();
                                    zend_free_recorded_errors();
                                    zend_string_release(lcname as *mut zend_string);
                                }
                            }
                        }
                    }
                }
            }
            _p = _p.offset(1);
        }
        if !changed {
            break;
        }
    }
    loop {
        changed = false_0 != 0;
        let mut __ht_0: *mut HashTable = executor_globals.class_table;
        let mut _idx: uint32_t = (*__ht_0).nNumUsed;
        let mut _p_0: *mut Bucket = (*__ht_0).c2rust_unnamed.arData.offset(_idx as isize);
        let mut _z_0: *mut zval = ::core::ptr::null_mut::<zval>();
        _idx = (*__ht_0).nNumUsed;
        while php_zend_type_core::value_is_positive(_idx) {
            _p_0 = _p_0.offset(-1);
            _z_0 = &raw mut (*_p_0).val as *mut zval;
            if 0 as ::core::ffi::c_int != 0
                && zval_get_type(_z_0) as ::core::ffi::c_int == IS_INDIRECT
            {
                _z_0 = (*_z_0).value.zv as *mut zval;
            }
            if !((php_zend_type_core::value_is_zero(zval_get_type(_z_0) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0)
            {
                zv = _z_0;
                ce = (*zv).value.ptr as *mut zend_class_entry;
                if (*ce).type_0 as ::core::ffi::c_int == ZEND_INTERNAL_CLASS {
                    if zval_get_type(zv) as ::core::ffi::c_int != IS_ALIAS_PTR {
                        break;
                    }
                } else if php_zend_type_core::flags_any_set((*ce).ce_flags, ZEND_ACC_LINKED as uint32_t)
                    && php_zend_type_core::flags_are_clear((*ce).ce_flags, ZEND_ACC_CONSTANTS_UPDATED as uint32_t)
                {
                    if php_zend_type_core::flags_are_clear((*ce).ce_flags, ZEND_ACC_TRAIT as uint32_t) {
                        compiler_globals.in_compilation = true_0 != 0;
                        if preload_try_resolve_constants(ce) {
                            changed = true_0 != 0;
                        }
                        compiler_globals.in_compilation = false_0 != 0;
                    }
                }
            }
            _idx = _idx.wrapping_sub(1);
        }
        if !changed {
            break;
        }
    }
    let mut __ht_1: *const HashTable = executor_globals.class_table;
    let mut _p_1: *mut Bucket = (*__ht_1)
        .c2rust_unnamed
        .arData
        .offset(executor_globals.persistent_classes_count as isize);
    let mut _end_0: *const Bucket = (*__ht_1)
        .c2rust_unnamed
        .arData
        .offset((*__ht_1).nNumUsed as isize);
    while _p_1 != _end_0 as *mut Bucket {
        let mut _z_1: *mut zval = &raw mut (*_p_1).val;
        if 0 as ::core::ffi::c_int != 0 && zval_get_type(_z_1) as ::core::ffi::c_int == IS_INDIRECT
        {
            _z_1 = (*_z_1).value.zv as *mut zval;
        }
        if !((php_zend_type_core::value_is_zero(zval_get_type(_z_1) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0)
        {
            key = (*_p_1).key as *mut zend_string;
            zv = _z_1;
            ce = (*zv).value.ptr as *mut zend_class_entry;
            if !((*ce).type_0 as ::core::ffi::c_int == ZEND_INTERNAL_CLASS) {
                if (*ce).ce_flags & (ZEND_ACC_TOP_LEVEL | ZEND_ACC_ANON_CLASS) as uint32_t != 0
                    && php_zend_type_core::flags_are_clear((*ce).ce_flags, ZEND_ACC_LINKED as uint32_t)
                {
                    let mut lcname_0: *mut zend_string = zend_string_tolower((*ce).name);
                    let mut error: preload_error = preload_error {
                        kind: ::core::ptr::null::<::core::ffi::c_char>(),
                        name: ::core::ptr::null::<::core::ffi::c_char>(),
                    };
                    if php_zend_type_core::flags_are_clear((*ce).ce_flags, ZEND_ACC_ANON_CLASS as uint32_t)
                        && zend_hash_exists(
                            executor_globals.class_table,
                            lcname_0 as *mut zend_string,
                        ) as ::core::ffi::c_int
                            != 0
                    {
                        zend_error_at(
                            E_WARNING,
                            (*ce).info.user.filename,
                            (*ce).info.user.line_start,
                            b"Can't preload already declared class %s\0" as *const u8
                                as *const ::core::ffi::c_char,
                            &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
                        );
                    } else if preload_resolve_deps(&raw mut error, ce) as ::core::ffi::c_int
                        == FAILURE as ::core::ffi::c_int
                    {
                        zend_error_at(
                            E_WARNING,
                            (*ce).info.user.filename,
                            (*ce).info.user.line_start,
                            b"Can't preload unlinked class %s: %s%s\0" as *const u8
                                as *const ::core::ffi::c_char,
                            &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
                            error.kind,
                            error.name,
                        );
                    } else {
                        let mut error_0: *mut zend_error_info =
                            zend_hash_find_ptr(&raw mut errors, key as *mut zend_string)
                                as *mut zend_error_info;
                        zend_error_at(
                            E_WARNING,
                            (*error_0).filename,
                            (*error_0).lineno,
                            b"Can't preload unlinked class %s: %s\0" as *const u8
                                as *const ::core::ffi::c_char,
                            &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
                            &raw mut (*(*error_0).message).val as *mut ::core::ffi::c_char,
                        );
                    }
                    zend_string_release(lcname_0 as *mut zend_string);
                }
            }
        }
        _p_1 = _p_1.offset(1);
    }
    zend_hash_destroy(&raw mut errors);
    let mut __ht_2: *const HashTable = preload_scripts;
    let mut _p_2: *mut Bucket = (*__ht_2)
        .c2rust_unnamed
        .arData
        .offset(0 as ::core::ffi::c_int as isize);
    let mut _end_1: *const Bucket = (*__ht_2)
        .c2rust_unnamed
        .arData
        .offset((*__ht_2).nNumUsed as isize);
    while _p_2 != _end_1 as *mut Bucket {
        let mut _z_2: *mut zval = &raw mut (*_p_2).val;
        if 0 as ::core::ffi::c_int != 0 && zval_get_type(_z_2) as ::core::ffi::c_int == IS_INDIRECT
        {
            _z_2 = (*_z_2).value.zv as *mut zval;
        }
        if !((php_zend_type_core::value_is_zero(zval_get_type(_z_2) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0)
        {
            script = (*_z_2).value.ptr as *mut zend_persistent_script;
            let mut op_array: *mut zend_op_array = &raw mut (*script).script.main_op_array;
            preload_remove_declares(op_array);
            if php_zend_type_core::flags_any_set((*op_array).fn_flags, ZEND_ACC_EARLY_BINDING as uint32_t) {
                zend_accel_free_delayed_early_binding_list(script);
                zend_accel_build_delayed_early_binding_list(script);
                if php_zend_type_core::value_is_zero((*script).num_early_bindings) {
                    (*op_array).fn_flags &= !ZEND_ACC_EARLY_BINDING as uint32_t;
                }
            }
        }
        _p_2 = _p_2.offset(1);
    }
    let mut op_array_0: *mut zend_op_array = ::core::ptr::null_mut::<zend_op_array>();
    let mut __ht_3: *const HashTable = executor_globals.function_table;
    let mut _p_3: *mut Bucket = (*__ht_3)
        .c2rust_unnamed
        .arData
        .offset(executor_globals.persistent_functions_count as isize);
    let mut _end_2: *const Bucket = (*__ht_3)
        .c2rust_unnamed
        .arData
        .offset((*__ht_3).nNumUsed as isize);
    while _p_3 != _end_2 as *mut Bucket {
        let mut _z_3: *mut zval = &raw mut (*_p_3).val;
        if 0 as ::core::ffi::c_int != 0 && zval_get_type(_z_3) as ::core::ffi::c_int == IS_INDIRECT
        {
            _z_3 = (*_z_3).value.zv as *mut zval;
        }
        if !((php_zend_type_core::value_is_zero(zval_get_type(_z_3) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0)
        {
            op_array_0 = (*_z_3).value.ptr as *mut zend_op_array;
            preload_remove_declares(op_array_0);
        }
        _p_3 = _p_3.offset(1);
    }
    let mut __ht_4: *const HashTable = executor_globals.class_table;
    let mut _p_4: *mut Bucket = (*__ht_4)
        .c2rust_unnamed
        .arData
        .offset(executor_globals.persistent_classes_count as isize);
    let mut _end_3: *const Bucket = (*__ht_4)
        .c2rust_unnamed
        .arData
        .offset((*__ht_4).nNumUsed as isize);
    while _p_4 != _end_3 as *mut Bucket {
        let mut _z_4: *mut zval = &raw mut (*_p_4).val;
        if 0 as ::core::ffi::c_int != 0 && zval_get_type(_z_4) as ::core::ffi::c_int == IS_INDIRECT
        {
            _z_4 = (*_z_4).value.zv as *mut zval;
        }
        if !((php_zend_type_core::value_is_zero(zval_get_type(_z_4) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0)
        {
            ce = (*_z_4).value.ptr as *mut zend_class_entry;
            let mut __ht_5: *const HashTable = &raw mut (*ce).function_table;
            let mut _p_5: *mut Bucket = (*__ht_5)
                .c2rust_unnamed
                .arData
                .offset(0 as ::core::ffi::c_int as isize);
            let mut _end_4: *const Bucket = (*__ht_5)
                .c2rust_unnamed
                .arData
                .offset((*__ht_5).nNumUsed as isize);
            while _p_5 != _end_4 as *mut Bucket {
                let mut _z_5: *mut zval = &raw mut (*_p_5).val;
                if 0 as ::core::ffi::c_int != 0
                    && zval_get_type(_z_5) as ::core::ffi::c_int == IS_INDIRECT
                {
                    _z_5 = (*_z_5).value.zv as *mut zval;
                }
                if !((php_zend_type_core::value_is_zero(zval_get_type(_z_5) as ::core::ffi::c_int))
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0)
                {
                    op_array_0 = (*_z_5).value.ptr as *mut zend_op_array;
                    if (*op_array_0).type_0 as ::core::ffi::c_int == ZEND_USER_FUNCTION {
                        preload_remove_declares(op_array_0);
                    }
                }
                _p_5 = _p_5.offset(1);
            }
            if php_zend_type_core::value_is_positive((*ce).num_hooked_props) {
                let mut info: *mut zend_property_info =
                    ::core::ptr::null_mut::<zend_property_info>();
                let mut __ht_6: *const HashTable = &raw mut (*ce).properties_info;
                let mut _p_6: *mut Bucket = (*__ht_6)
                    .c2rust_unnamed
                    .arData
                    .offset(0 as ::core::ffi::c_int as isize);
                let mut _end_5: *const Bucket = (*__ht_6)
                    .c2rust_unnamed
                    .arData
                    .offset((*__ht_6).nNumUsed as isize);
                while _p_6 != _end_5 as *mut Bucket {
                    let mut _z_6: *mut zval = &raw mut (*_p_6).val;
                    if 0 as ::core::ffi::c_int != 0
                        && zval_get_type(_z_6) as ::core::ffi::c_int == IS_INDIRECT
                    {
                        _z_6 = (*_z_6).value.zv as *mut zval;
                    }
                    if !((php_zend_type_core::value_is_zero(zval_get_type(_z_6) as ::core::ffi::c_int))
                        as ::core::ffi::c_int as ::core::ffi::c_long
                        != 0)
                    {
                        info = (*_z_6).value.ptr as *mut zend_property_info;
                        if php_zend_type_core::ptr_is_present((*info).hooks.is_null()) {
                            let mut i: uint32_t = 0 as uint32_t;
                            while i < ZEND_PROPERTY_HOOK_COUNT as uint32_t {
                                if !(*(*info).hooks.offset(i as isize)).is_null() {
                                    op_array_0 =
                                        &raw mut (**(*info).hooks.offset(i as isize)).op_array;
                                    if php_zend_type_core::flags_are_clear((*op_array_0).fn_flags, ZEND_ACC_TRAIT_CLONE as uint32_t)
                                    {
                                        preload_remove_declares(op_array_0);
                                    }
                                }
                                i = i.wrapping_add(1);
                            }
                        }
                    }
                    _p_6 = _p_6.offset(1);
                }
            }
        }
        _p_4 = _p_4.offset(1);
    }
}
unsafe extern "C" fn preload_resolve_path(mut filename: *mut zend_string) -> *mut zend_string {
    if php_is_stream_path(&raw mut (*filename).val as *mut ::core::ffi::c_char) {
        return ::core::ptr::null_mut::<zend_string>();
    }
    return zend_resolve_path.expect("non-null function pointer")(filename);
}
unsafe extern "C" fn preload_remove_empty_includes() {
    let mut script: *mut zend_persistent_script = ::core::ptr::null_mut::<zend_persistent_script>();
    let mut changed: bool = false;
    let mut __ht: *const HashTable = preload_scripts;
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
        if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0)
        {
            script = (*_z).value.ptr as *mut zend_persistent_script;
            (*script).empty = true_0 != 0;
        }
        _p = _p.offset(1);
    }
    loop {
        changed = false_0 != 0;
        let mut __ht_0: *const HashTable = preload_scripts;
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
            if !((php_zend_type_core::value_is_zero(zval_get_type(_z_0) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0)
            {
                script = (*_z_0).value.ptr as *mut zend_persistent_script;
                if (*script).empty {
                    let mut empty: bool = true_0 != 0;
                    let mut opline: *mut zend_op =
                        (*script).script.main_op_array.opcodes as *mut zend_op;
                    let mut end: *mut zend_op =
                        opline.offset((*script).script.main_op_array.last as isize);
                    while opline < end {
                        if (*opline).opcode as ::core::ffi::c_int == ZEND_INCLUDE_OR_EVAL
                            && (*opline).extended_value != ZEND_EVAL as uint32_t
                            && (*opline).op1_type as ::core::ffi::c_int == IS_CONST
                            && zval_get_type(
                                (opline as *mut ::core::ffi::c_char)
                                    .offset((*opline).op1.constant as int32_t as isize)
                                    as *mut zval,
                            ) as ::core::ffi::c_int
                                == IS_STRING
                            && (*opline).result_type as ::core::ffi::c_int == IS_UNUSED
                        {
                            let mut resolved_path: *mut zend_string = preload_resolve_path(
                                (*((opline as *mut ::core::ffi::c_char)
                                    .offset((*opline).op1.constant as int32_t as isize)
                                    as *mut zval))
                                    .value
                                    .str_0 as *mut zend_string,
                            );
                            if php_zend_type_core::ptr_is_present(resolved_path.is_null()) {
                                let mut incl: *mut zend_persistent_script = zend_hash_find_ptr(
                                    preload_scripts,
                                    resolved_path as *mut zend_string,
                                )
                                    as *mut zend_persistent_script;
                                zend_string_release(resolved_path as *mut zend_string);
                                if php_zend_type_core::ptr_is_absent(incl.is_null()) || !(*incl).empty {
                                    empty = false_0 != 0;
                                    break;
                                }
                            } else {
                                empty = false_0 != 0;
                                break;
                            }
                        } else if (*opline).opcode as ::core::ffi::c_int != ZEND_NOP
                            && (*opline).opcode as ::core::ffi::c_int != ZEND_RETURN
                            && (*opline).opcode as ::core::ffi::c_int != ZEND_HANDLE_EXCEPTION
                        {
                            empty = false_0 != 0;
                            break;
                        }
                        opline = opline.offset(1);
                    }
                    if !empty {
                        (*script).empty = false_0 != 0;
                        changed = true_0 != 0;
                    }
                }
            }
            _p_0 = _p_0.offset(1);
        }
        if !changed {
            break;
        }
    }
    let mut __ht_1: *const HashTable = preload_scripts;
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
        if !((php_zend_type_core::value_is_zero(zval_get_type(_z_1) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0)
        {
            script = (*_z_1).value.ptr as *mut zend_persistent_script;
            let mut opline_0: *mut zend_op = (*script).script.main_op_array.opcodes as *mut zend_op;
            let mut end_0: *mut zend_op =
                opline_0.offset((*script).script.main_op_array.last as isize);
            while opline_0 < end_0 {
                if (*opline_0).opcode as ::core::ffi::c_int == ZEND_INCLUDE_OR_EVAL
                    && (*opline_0).extended_value != ZEND_EVAL as uint32_t
                    && (*opline_0).op1_type as ::core::ffi::c_int == IS_CONST
                    && zval_get_type(
                        (opline_0 as *mut ::core::ffi::c_char)
                            .offset((*opline_0).op1.constant as int32_t as isize)
                            as *mut zval,
                    ) as ::core::ffi::c_int
                        == IS_STRING
                {
                    let mut resolved_path_0: *mut zend_string = preload_resolve_path(
                        (*((opline_0 as *mut ::core::ffi::c_char)
                            .offset((*opline_0).op1.constant as int32_t as isize)
                            as *mut zval))
                            .value
                            .str_0 as *mut zend_string,
                    );
                    if php_zend_type_core::ptr_is_present(resolved_path_0.is_null()) {
                        let mut incl_0: *mut zend_persistent_script = zend_hash_find_ptr(
                            preload_scripts,
                            resolved_path_0 as *mut zend_string,
                        )
                            as *mut zend_persistent_script;
                        if php_zend_type_core::ptr_is_present(incl_0.is_null())
                            && php_zend_type_core::value_is_nonzero((*incl_0).empty as ::core::ffi::c_int)
                            && (*opline_0).result_type as ::core::ffi::c_int == IS_UNUSED
                        {
                            (*opline_0).opcode = ZEND_NOP as uint8_t;
                            (*opline_0).op1_type = IS_UNUSED as uint8_t;
                            (*opline_0).op1.num = -(1 as ::core::ffi::c_int) as uint32_t;
                            (*opline_0).op2_type = IS_UNUSED as uint8_t;
                            (*opline_0).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
                            (*opline_0).result_type = IS_UNUSED as uint8_t;
                            (*opline_0).result.num = -(1 as ::core::ffi::c_int) as uint32_t;
                        } else if !(*(&raw mut (*(*((opline_0 as *mut ::core::ffi::c_char)
                            .offset((*opline_0).op1.constant as int32_t as isize)
                            as *mut zval))
                            .value
                            .str_0)
                            .val as *mut ::core::ffi::c_char)
                            .offset(0 as ::core::ffi::c_int as isize)
                            as ::core::ffi::c_int
                            == '/' as i32)
                        {
                            zend_string_release(
                                (*((opline_0 as *mut ::core::ffi::c_char)
                                    .offset((*opline_0).op1.constant as int32_t as isize)
                                    as *mut zval))
                                    .value
                                    .str_0 as *mut zend_string,
                            );
                            let mut __z: *mut zval = (opline_0 as *mut ::core::ffi::c_char)
                                .offset((*opline_0).op1.constant as int32_t as isize)
                                as *mut zval;
                            let mut __s: *mut zend_string = resolved_path_0;
                            (*__z).value.str_0 = __s as *mut zend_string;
                            if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t)
                            {
                                (*__z).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
                            } else {
                                zend_gc_addref(&raw mut (*__s).gc);
                                (*__z).u1.type_info = IS_STRING_EX as uint32_t;
                            }
                        }
                        zend_string_release(resolved_path_0 as *mut zend_string);
                    }
                }
                opline_0 = opline_0.offset(1);
            }
        }
        _p_1 = _p_1.offset(1);
    }
}
unsafe extern "C" fn preload_register_trait_methods(mut ce: *mut zend_class_entry) {
    let mut op_array: *mut zend_op_array = ::core::ptr::null_mut::<zend_op_array>();
    let mut info: *mut zend_property_info = ::core::ptr::null_mut::<zend_property_info>();
    let mut __ht: *const HashTable = &raw mut (*ce).function_table;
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
        if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0)
        {
            op_array = (*_z).value.ptr as *mut zend_op_array;
            if php_zend_type_core::flags_are_clear((*op_array).fn_flags, ZEND_ACC_TRAIT_CLONE as uint32_t) {
                zend_shared_alloc_register_xlat_entry(
                    (*op_array).refcount as *const ::core::ffi::c_void,
                    op_array as *const ::core::ffi::c_void,
                );
            }
        }
        _p = _p.offset(1);
    }
    if php_zend_type_core::value_is_positive((*ce).num_hooked_props) {
        let mut __ht_0: *const HashTable = &raw mut (*ce).properties_info;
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
            if !((php_zend_type_core::value_is_zero(zval_get_type(_z_0) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0)
            {
                info = (*_z_0).value.ptr as *mut zend_property_info;
                if php_zend_type_core::ptr_is_present((*info).hooks.is_null()) {
                    let mut i: uint32_t = 0 as uint32_t;
                    while i < ZEND_PROPERTY_HOOK_COUNT as uint32_t {
                        if !(*(*info).hooks.offset(i as isize)).is_null() {
                            op_array = &raw mut (**(*info).hooks.offset(i as isize)).op_array;
                            if php_zend_type_core::flags_are_clear((*op_array).fn_flags, ZEND_ACC_TRAIT_CLONE as uint32_t) {
                                zend_shared_alloc_register_xlat_entry(
                                    (*op_array).refcount as *const ::core::ffi::c_void,
                                    op_array as *const ::core::ffi::c_void,
                                );
                            }
                        }
                        i = i.wrapping_add(1);
                    }
                }
            }
            _p_0 = _p_0.offset(1);
        }
    }
}
unsafe extern "C" fn preload_fix_trait_op_array(mut op_array: *mut zend_op_array) {
    if php_zend_type_core::flags_are_clear((*op_array).fn_flags, ZEND_ACC_TRAIT_CLONE as uint32_t) {
        return;
    }
    let mut orig_op_array: *mut zend_op_array =
        zend_shared_alloc_get_xlat_entry((*op_array).refcount as *const ::core::ffi::c_void)
            as *mut zend_op_array;
    let mut function_name: *mut zend_string = (*op_array).function_name;
    let mut scope: *mut zend_class_entry = (*op_array).scope;
    let mut fn_flags: uint32_t = (*op_array).fn_flags;
    let mut prototype: *mut zend_function = (*op_array).prototype;
    let mut ht: *mut HashTable = (*op_array).static_variables;
    let mut prop_info: *const zend_property_info = (*op_array).prop_info;
    *op_array = *orig_op_array;
    (*op_array).function_name = function_name;
    (*op_array).scope = scope;
    (*op_array).fn_flags = fn_flags;
    (*op_array).prototype = prototype;
    (*op_array).static_variables = ht;
    (*op_array).prop_info = prop_info;
}
unsafe extern "C" fn preload_fix_trait_methods(mut ce: *mut zend_class_entry) {
    let mut op_array: *mut zend_op_array = ::core::ptr::null_mut::<zend_op_array>();
    let mut __ht: *const HashTable = &raw mut (*ce).function_table;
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
        if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0)
        {
            op_array = (*_z).value.ptr as *mut zend_op_array;
            preload_fix_trait_op_array(op_array);
        }
        _p = _p.offset(1);
    }
    if php_zend_type_core::value_is_positive((*ce).num_hooked_props) {
        let mut info: *mut zend_property_info = ::core::ptr::null_mut::<zend_property_info>();
        let mut __ht_0: *const HashTable = &raw mut (*ce).properties_info;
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
            if !((php_zend_type_core::value_is_zero(zval_get_type(_z_0) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0)
            {
                info = (*_z_0).value.ptr as *mut zend_property_info;
                if php_zend_type_core::ptr_is_present((*info).hooks.is_null()) {
                    let mut i: uint32_t = 0 as uint32_t;
                    while i < ZEND_PROPERTY_HOOK_COUNT as uint32_t {
                        if !(*(*info).hooks.offset(i as isize)).is_null() {
                            op_array = &raw mut (**(*info).hooks.offset(i as isize)).op_array;
                            preload_fix_trait_op_array(op_array);
                        }
                        i = i.wrapping_add(1);
                    }
                }
            }
            _p_0 = _p_0.offset(1);
        }
    }
}
unsafe extern "C" fn preload_optimize(mut script: *mut zend_persistent_script) {
    let mut ce: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
    let mut tmp_script: *mut zend_persistent_script =
        ::core::ptr::null_mut::<zend_persistent_script>();
    zend_shared_alloc_init_xlat_table();
    let mut __ht: *const HashTable = &raw mut (*script).script.class_table;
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
        if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0)
        {
            ce = (*_z).value.ptr as *mut zend_class_entry;
            if php_zend_type_core::flags_any_set((*ce).ce_flags, ZEND_ACC_TRAIT as uint32_t) {
                preload_register_trait_methods(ce);
            }
        }
        _p = _p.offset(1);
    }
    let mut __ht_0: *const HashTable = preload_scripts;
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
        if !((php_zend_type_core::value_is_zero(zval_get_type(_z_0) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0)
        {
            tmp_script = (*_z_0).value.ptr as *mut zend_persistent_script;
            let mut __ht_1: *const HashTable = &raw mut (*tmp_script).script.class_table;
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
                if 0 as ::core::ffi::c_int != 0
                    && zval_get_type(_z_1) as ::core::ffi::c_int == IS_INDIRECT
                {
                    _z_1 = (*_z_1).value.zv as *mut zval;
                }
                if !((php_zend_type_core::value_is_zero(zval_get_type(_z_1) as ::core::ffi::c_int))
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0)
                {
                    ce = (*_z_1).value.ptr as *mut zend_class_entry;
                    if php_zend_type_core::flags_any_set((*ce).ce_flags, ZEND_ACC_TRAIT as uint32_t) {
                        preload_register_trait_methods(ce);
                    }
                }
                _p_1 = _p_1.offset(1);
            }
        }
        _p_0 = _p_0.offset(1);
    }
    zend_optimize_script(
        &raw mut (*script).script,
        accel_globals.accel_directives.optimization_level,
        accel_globals.accel_directives.opt_debug_level,
    );
    zend_accel_finalize_delayed_early_binding_list(script);
    let mut __ht_2: *const HashTable = &raw mut (*script).script.class_table;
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
        if 0 as ::core::ffi::c_int != 0 && zval_get_type(_z_2) as ::core::ffi::c_int == IS_INDIRECT
        {
            _z_2 = (*_z_2).value.zv as *mut zval;
        }
        if !((php_zend_type_core::value_is_zero(zval_get_type(_z_2) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0)
        {
            ce = (*_z_2).value.ptr as *mut zend_class_entry;
            preload_fix_trait_methods(ce);
        }
        _p_2 = _p_2.offset(1);
    }
    let mut __ht_3: *const HashTable = preload_scripts;
    let mut _p_3: *mut Bucket = (*__ht_3)
        .c2rust_unnamed
        .arData
        .offset(0 as ::core::ffi::c_int as isize);
    let mut _end_3: *const Bucket = (*__ht_3)
        .c2rust_unnamed
        .arData
        .offset((*__ht_3).nNumUsed as isize);
    while _p_3 != _end_3 as *mut Bucket {
        let mut _z_3: *mut zval = &raw mut (*_p_3).val;
        if 0 as ::core::ffi::c_int != 0 && zval_get_type(_z_3) as ::core::ffi::c_int == IS_INDIRECT
        {
            _z_3 = (*_z_3).value.zv as *mut zval;
        }
        if !((php_zend_type_core::value_is_zero(zval_get_type(_z_3) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0)
        {
            script = (*_z_3).value.ptr as *mut zend_persistent_script;
            let mut __ht_4: *const HashTable = &raw mut (*script).script.class_table;
            let mut _p_4: *mut Bucket = (*__ht_4)
                .c2rust_unnamed
                .arData
                .offset(0 as ::core::ffi::c_int as isize);
            let mut _end_4: *const Bucket = (*__ht_4)
                .c2rust_unnamed
                .arData
                .offset((*__ht_4).nNumUsed as isize);
            while _p_4 != _end_4 as *mut Bucket {
                let mut _z_4: *mut zval = &raw mut (*_p_4).val;
                if 0 as ::core::ffi::c_int != 0
                    && zval_get_type(_z_4) as ::core::ffi::c_int == IS_INDIRECT
                {
                    _z_4 = (*_z_4).value.zv as *mut zval;
                }
                if !((php_zend_type_core::value_is_zero(zval_get_type(_z_4) as ::core::ffi::c_int))
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0)
                {
                    ce = (*_z_4).value.ptr as *mut zend_class_entry;
                    preload_fix_trait_methods(ce);
                }
                _p_4 = _p_4.offset(1);
            }
        }
        _p_3 = _p_3.offset(1);
    }
    zend_shared_alloc_destroy_xlat_table();
    let mut __ht_5: *const HashTable = preload_scripts;
    let mut _p_5: *mut Bucket = (*__ht_5)
        .c2rust_unnamed
        .arData
        .offset(0 as ::core::ffi::c_int as isize);
    let mut _end_5: *const Bucket = (*__ht_5)
        .c2rust_unnamed
        .arData
        .offset((*__ht_5).nNumUsed as isize);
    while _p_5 != _end_5 as *mut Bucket {
        let mut _z_5: *mut zval = &raw mut (*_p_5).val;
        if 0 as ::core::ffi::c_int != 0 && zval_get_type(_z_5) as ::core::ffi::c_int == IS_INDIRECT
        {
            _z_5 = (*_z_5).value.zv as *mut zval;
        }
        if !((php_zend_type_core::value_is_zero(zval_get_type(_z_5) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0)
        {
            script = (*_z_5).value.ptr as *mut zend_persistent_script;
            zend_optimize_script(
                &raw mut (*script).script,
                accel_globals.accel_directives.optimization_level,
                accel_globals.accel_directives.opt_debug_level,
            );
            zend_accel_finalize_delayed_early_binding_list(script);
        }
        _p_5 = _p_5.offset(1);
    }
}
unsafe extern "C" fn preload_script_in_shared_memory(
    mut new_persistent_script: *mut zend_persistent_script,
) -> *mut zend_persistent_script {
    let mut bucket: *mut zend_accel_hash_entry = ::core::ptr::null_mut::<zend_accel_hash_entry>();
    let mut memory_used: uint32_t = 0;
    let mut checkpoint: uint32_t = 0;
    if zend_accel_hash_is_full(&raw mut (*accel_shared_globals).hash) {
        zend_accel_error_noreturn(
            ACCEL_LOG_FATAL,
            b"Not enough entries in hash table for preloading. Consider increasing the value for the opcache.max_accelerated_files directive in php.ini.\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
    }
    checkpoint = zend_shared_alloc_checkpoint_xlat_table();
    memory_used = zend_accel_script_persist_calc(new_persistent_script, 1 as ::core::ffi::c_int);
    accel_globals.mem = zend_shared_alloc_aligned(memory_used as size_t);
    if php_zend_type_core::ptr_is_absent(accel_globals.mem.is_null()) {
        zend_accel_error_noreturn(
            ACCEL_LOG_FATAL,
            b"Not enough shared memory for preloading. Consider increasing the value for the opcache.memory_consumption directive in php.ini.\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
    }
    bzero_aligned(accel_globals.mem, memory_used as size_t);
    zend_shared_alloc_restore_xlat_table(checkpoint);
    new_persistent_script =
        zend_accel_script_persist(new_persistent_script, 1 as ::core::ffi::c_int);
    (*new_persistent_script).is_phar = is_phar_file((*new_persistent_script).script.filename);
    if ((*new_persistent_script).mem as *mut ::core::ffi::c_char)
        .offset((*new_persistent_script).size as isize)
        != accel_globals.mem as *mut ::core::ffi::c_char
    {
        zend_accel_error(
            if ((*new_persistent_script).mem as *mut ::core::ffi::c_char)
                .offset((*new_persistent_script).size as isize)
                < accel_globals.mem as *mut ::core::ffi::c_char
            {
                ACCEL_LOG_ERROR
            } else {
                ACCEL_LOG_WARNING
            },
            b"Internal error: wrong size calculation: %s start=0x%016zx, end=0x%016zx, real=0x%016zx\n\0"
                as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*new_persistent_script).script.filename).val
                as *mut ::core::ffi::c_char,
            (*new_persistent_script).mem as size_t,
            ((*new_persistent_script).mem as *mut ::core::ffi::c_char)
                .offset((*new_persistent_script).size as isize) as size_t,
            accel_globals.mem as size_t,
        );
    }
    bucket = zend_accel_hash_update(
        &raw mut (*accel_shared_globals).hash,
        (*new_persistent_script).script.filename,
        0 as ::core::ffi::c_int != 0,
        new_persistent_script as *mut ::core::ffi::c_void,
    );
    if php_zend_type_core::ptr_is_present(bucket.is_null()) {
        zend_accel_error(
            ACCEL_LOG_INFO,
            b"Cached script '%s'\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*new_persistent_script).script.filename).val as *mut ::core::ffi::c_char,
        );
    }
    (*new_persistent_script).dynamic_members.memory_consumption =
        ((*new_persistent_script).size.wrapping_add(
            (if ::core::mem::align_of::<align_test>() < 8 as usize {
                8 as size_t
            } else {
                ::core::mem::align_of::<align_test>()
            })
            .wrapping_sub(1 as size_t),
        ) & !(if ::core::mem::align_of::<align_test>() < 8 as usize {
            8 as size_t
        } else {
            ::core::mem::align_of::<align_test>()
        })
        .wrapping_sub(1 as size_t)) as ::core::ffi::c_uint;
    return new_persistent_script;
}
unsafe extern "C" fn preload_load(mut orig_map_ptr_static_last: size_t) {
    let mut script: *mut zend_script = &raw mut (*(*accel_shared_globals).preload_script).script;
    if zend_hash_num_elements(&raw mut (*script).function_table) != 0 {
        let mut p: *mut Bucket = (*script).function_table.c2rust_unnamed.arData;
        let mut end: *mut Bucket = p.offset((*script).function_table.nNumUsed as isize);
        zend_hash_extend(
            compiler_globals.function_table,
            (*compiler_globals.function_table)
                .nNumUsed
                .wrapping_add((*script).function_table.nNumUsed),
            0 as ::core::ffi::c_int != 0,
        );
        while p != end {
            _zend_hash_append_ptr_ex(
                compiler_globals.function_table,
                (*p).key as *mut zend_string,
                (*p).val.value.ptr,
                1 as ::core::ffi::c_int != 0,
            );
            p = p.offset(1);
        }
    }
    if zend_hash_num_elements(&raw mut (*script).class_table) != 0 {
        let mut p_0: *mut Bucket = (*script).class_table.c2rust_unnamed.arData;
        let mut end_0: *mut Bucket = p_0.offset((*script).class_table.nNumUsed as isize);
        zend_hash_extend(
            compiler_globals.class_table,
            (*compiler_globals.class_table)
                .nNumUsed
                .wrapping_add((*script).class_table.nNumUsed),
            0 as ::core::ffi::c_int != 0,
        );
        while p_0 != end_0 {
            _zend_hash_append_ex(
                compiler_globals.class_table,
                (*p_0).key as *mut zend_string,
                &raw mut (*p_0).val,
                1 as ::core::ffi::c_int != 0,
            );
            p_0 = p_0.offset(1);
        }
    }
    let mut old_map_ptr_last: size_t = compiler_globals.map_ptr_last;
    if zend_map_ptr_static_last != (*accel_shared_globals).map_ptr_static_last
        || old_map_ptr_last != (*accel_shared_globals).map_ptr_last
    {
        compiler_globals.map_ptr_last = (*accel_shared_globals).map_ptr_last;
        compiler_globals.map_ptr_size = (*accel_shared_globals)
            .map_ptr_last
            .wrapping_add(1 as size_t)
            .wrapping_add((4096 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
            & !(4096 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t;
        zend_map_ptr_static_last = (*accel_shared_globals).map_ptr_static_last;
        let mut new_static_size: size_t = zend_map_ptr_static_last
            .wrapping_add((4096 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
            & !(4096 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t;
        if zend_map_ptr_static_size != new_static_size {
            let mut new_base: *mut ::core::ffi::c_void = if 1 as ::core::ffi::c_int != 0 {
                __zend_malloc(
                    new_static_size
                        .wrapping_add(compiler_globals.map_ptr_size)
                        .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t),
                )
            } else if 0 != 0 {
                if new_static_size
                    .wrapping_add(compiler_globals.map_ptr_size)
                    .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t)
                    <= 8 as size_t
                {
                    _emalloc_8()
                } else if new_static_size
                    .wrapping_add(compiler_globals.map_ptr_size)
                    .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t)
                    <= 16 as size_t
                {
                    _emalloc_16()
                } else if new_static_size
                    .wrapping_add(compiler_globals.map_ptr_size)
                    .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t)
                    <= 24 as size_t
                {
                    _emalloc_24()
                } else if new_static_size
                    .wrapping_add(compiler_globals.map_ptr_size)
                    .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t)
                    <= 32 as size_t
                {
                    _emalloc_32()
                } else if new_static_size
                    .wrapping_add(compiler_globals.map_ptr_size)
                    .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t)
                    <= 40 as size_t
                {
                    _emalloc_40()
                } else if new_static_size
                    .wrapping_add(compiler_globals.map_ptr_size)
                    .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t)
                    <= 48 as size_t
                {
                    _emalloc_48()
                } else if new_static_size
                    .wrapping_add(compiler_globals.map_ptr_size)
                    .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t)
                    <= 56 as size_t
                {
                    _emalloc_56()
                } else if new_static_size
                    .wrapping_add(compiler_globals.map_ptr_size)
                    .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t)
                    <= 64 as size_t
                {
                    _emalloc_64()
                } else if new_static_size
                    .wrapping_add(compiler_globals.map_ptr_size)
                    .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t)
                    <= 80 as size_t
                {
                    _emalloc_80()
                } else if new_static_size
                    .wrapping_add(compiler_globals.map_ptr_size)
                    .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t)
                    <= 96 as size_t
                {
                    _emalloc_96()
                } else if new_static_size
                    .wrapping_add(compiler_globals.map_ptr_size)
                    .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t)
                    <= 112 as size_t
                {
                    _emalloc_112()
                } else if new_static_size
                    .wrapping_add(compiler_globals.map_ptr_size)
                    .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t)
                    <= 128 as size_t
                {
                    _emalloc_128()
                } else if new_static_size
                    .wrapping_add(compiler_globals.map_ptr_size)
                    .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t)
                    <= 160 as size_t
                {
                    _emalloc_160()
                } else if new_static_size
                    .wrapping_add(compiler_globals.map_ptr_size)
                    .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t)
                    <= 192 as size_t
                {
                    _emalloc_192()
                } else if new_static_size
                    .wrapping_add(compiler_globals.map_ptr_size)
                    .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t)
                    <= 224 as size_t
                {
                    _emalloc_224()
                } else if new_static_size
                    .wrapping_add(compiler_globals.map_ptr_size)
                    .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t)
                    <= 256 as size_t
                {
                    _emalloc_256()
                } else if new_static_size
                    .wrapping_add(compiler_globals.map_ptr_size)
                    .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t)
                    <= 320 as size_t
                {
                    _emalloc_320()
                } else if new_static_size
                    .wrapping_add(compiler_globals.map_ptr_size)
                    .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t)
                    <= 384 as size_t
                {
                    _emalloc_384()
                } else if new_static_size
                    .wrapping_add(compiler_globals.map_ptr_size)
                    .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t)
                    <= 448 as size_t
                {
                    _emalloc_448()
                } else if new_static_size
                    .wrapping_add(compiler_globals.map_ptr_size)
                    .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t)
                    <= 512 as size_t
                {
                    _emalloc_512()
                } else if new_static_size
                    .wrapping_add(compiler_globals.map_ptr_size)
                    .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t)
                    <= 640 as size_t
                {
                    _emalloc_640()
                } else if new_static_size
                    .wrapping_add(compiler_globals.map_ptr_size)
                    .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t)
                    <= 768 as size_t
                {
                    _emalloc_768()
                } else if new_static_size
                    .wrapping_add(compiler_globals.map_ptr_size)
                    .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t)
                    <= 896 as size_t
                {
                    _emalloc_896()
                } else if new_static_size
                    .wrapping_add(compiler_globals.map_ptr_size)
                    .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t)
                    <= 1024 as size_t
                {
                    _emalloc_1024()
                } else if new_static_size
                    .wrapping_add(compiler_globals.map_ptr_size)
                    .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t)
                    <= 1280 as size_t
                {
                    _emalloc_1280()
                } else if new_static_size
                    .wrapping_add(compiler_globals.map_ptr_size)
                    .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t)
                    <= 1536 as size_t
                {
                    _emalloc_1536()
                } else if new_static_size
                    .wrapping_add(compiler_globals.map_ptr_size)
                    .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t)
                    <= 1792 as size_t
                {
                    _emalloc_1792()
                } else if new_static_size
                    .wrapping_add(compiler_globals.map_ptr_size)
                    .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t)
                    <= 2048 as size_t
                {
                    _emalloc_2048()
                } else if new_static_size
                    .wrapping_add(compiler_globals.map_ptr_size)
                    .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t)
                    <= 2560 as size_t
                {
                    _emalloc_2560()
                } else if new_static_size
                    .wrapping_add(compiler_globals.map_ptr_size)
                    .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t)
                    <= 3072 as size_t
                {
                    _emalloc_3072()
                } else if new_static_size
                    .wrapping_add(compiler_globals.map_ptr_size)
                    .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t)
                    <= ZEND_MM_MAX_LARGE_SIZE
                {
                    _emalloc_large(
                        new_static_size
                            .wrapping_add(compiler_globals.map_ptr_size)
                            .wrapping_mul(
                                ::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t
                            ),
                    )
                } else {
                    _emalloc_huge(
                        new_static_size
                            .wrapping_add(compiler_globals.map_ptr_size)
                            .wrapping_mul(
                                ::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t
                            ),
                    )
                }
            } else {
                _emalloc(
                    new_static_size
                        .wrapping_add(compiler_globals.map_ptr_size)
                        .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t),
                )
            };
            if php_zend_type_core::ptr_is_present(compiler_globals.map_ptr_real_base.is_null()) {
                memcpy(
                    (new_base as *mut *mut ::core::ffi::c_void)
                        .offset(new_static_size as isize)
                        .offset(-(zend_map_ptr_static_size as isize))
                        as *mut ::core::ffi::c_void,
                    compiler_globals.map_ptr_real_base,
                    old_map_ptr_last
                        .wrapping_add(zend_map_ptr_static_size)
                        .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t),
                );
                if 1 as ::core::ffi::c_int != 0 {
                    free(compiler_globals.map_ptr_real_base);
                } else {
                    _efree(compiler_globals.map_ptr_real_base);
                };
            }
            compiler_globals.map_ptr_real_base = new_base;
            zend_map_ptr_static_size = new_static_size;
        } else {
            compiler_globals.map_ptr_real_base = if 1 as ::core::ffi::c_int != 0 {
                __zend_realloc(
                    compiler_globals.map_ptr_real_base,
                    zend_map_ptr_static_size
                        .wrapping_add(compiler_globals.map_ptr_size)
                        .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t),
                )
            } else {
                _erealloc(
                    compiler_globals.map_ptr_real_base,
                    zend_map_ptr_static_size
                        .wrapping_add(compiler_globals.map_ptr_size)
                        .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t),
                )
            };
        }
        memset(
            (compiler_globals.map_ptr_real_base as *mut *mut ::core::ffi::c_void)
                .offset(zend_map_ptr_static_size as isize)
                .offset(old_map_ptr_last as isize) as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            compiler_globals
                .map_ptr_last
                .wrapping_sub(old_map_ptr_last)
                .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t),
        );
        compiler_globals.map_ptr_base = (compiler_globals.map_ptr_real_base as uintptr_t)
            .wrapping_add(
                (zend_map_ptr_static_size as uintptr_t)
                    .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_void>() as uintptr_t),
            )
            .wrapping_sub(1 as ::core::ffi::c_int as uintptr_t)
            as *mut ::core::ffi::c_void;
    }
    if orig_map_ptr_static_last != zend_map_ptr_static_last {
        let mut runtime_cache_size: size_t = zend_internal_run_time_cache_reserved_size();
        accel_globals.preloaded_internal_run_time_cache_size = zend_map_ptr_static_last
            .wrapping_sub(orig_map_ptr_static_last)
            .wrapping_mul(runtime_cache_size);
        let mut cache: *mut ::core::ffi::c_char = (if 1 as ::core::ffi::c_int != 0 {
            __zend_malloc(accel_globals.preloaded_internal_run_time_cache_size)
        } else if 0 != 0 {
            if accel_globals.preloaded_internal_run_time_cache_size <= 8 as size_t {
                _emalloc_8()
            } else if accel_globals.preloaded_internal_run_time_cache_size <= 16 as size_t {
                _emalloc_16()
            } else if accel_globals.preloaded_internal_run_time_cache_size <= 24 as size_t {
                _emalloc_24()
            } else if accel_globals.preloaded_internal_run_time_cache_size <= 32 as size_t {
                _emalloc_32()
            } else if accel_globals.preloaded_internal_run_time_cache_size <= 40 as size_t {
                _emalloc_40()
            } else if accel_globals.preloaded_internal_run_time_cache_size <= 48 as size_t {
                _emalloc_48()
            } else if accel_globals.preloaded_internal_run_time_cache_size <= 56 as size_t {
                _emalloc_56()
            } else if accel_globals.preloaded_internal_run_time_cache_size <= 64 as size_t {
                _emalloc_64()
            } else if accel_globals.preloaded_internal_run_time_cache_size <= 80 as size_t {
                _emalloc_80()
            } else if accel_globals.preloaded_internal_run_time_cache_size <= 96 as size_t {
                _emalloc_96()
            } else if accel_globals.preloaded_internal_run_time_cache_size <= 112 as size_t {
                _emalloc_112()
            } else if accel_globals.preloaded_internal_run_time_cache_size <= 128 as size_t {
                _emalloc_128()
            } else if accel_globals.preloaded_internal_run_time_cache_size <= 160 as size_t {
                _emalloc_160()
            } else if accel_globals.preloaded_internal_run_time_cache_size <= 192 as size_t {
                _emalloc_192()
            } else if accel_globals.preloaded_internal_run_time_cache_size <= 224 as size_t {
                _emalloc_224()
            } else if accel_globals.preloaded_internal_run_time_cache_size <= 256 as size_t {
                _emalloc_256()
            } else if accel_globals.preloaded_internal_run_time_cache_size <= 320 as size_t {
                _emalloc_320()
            } else if accel_globals.preloaded_internal_run_time_cache_size <= 384 as size_t {
                _emalloc_384()
            } else if accel_globals.preloaded_internal_run_time_cache_size <= 448 as size_t {
                _emalloc_448()
            } else if accel_globals.preloaded_internal_run_time_cache_size <= 512 as size_t {
                _emalloc_512()
            } else if accel_globals.preloaded_internal_run_time_cache_size <= 640 as size_t {
                _emalloc_640()
            } else if accel_globals.preloaded_internal_run_time_cache_size <= 768 as size_t {
                _emalloc_768()
            } else if accel_globals.preloaded_internal_run_time_cache_size <= 896 as size_t {
                _emalloc_896()
            } else if accel_globals.preloaded_internal_run_time_cache_size <= 1024 as size_t {
                _emalloc_1024()
            } else if accel_globals.preloaded_internal_run_time_cache_size <= 1280 as size_t {
                _emalloc_1280()
            } else if accel_globals.preloaded_internal_run_time_cache_size <= 1536 as size_t {
                _emalloc_1536()
            } else if accel_globals.preloaded_internal_run_time_cache_size <= 1792 as size_t {
                _emalloc_1792()
            } else if accel_globals.preloaded_internal_run_time_cache_size <= 2048 as size_t {
                _emalloc_2048()
            } else if accel_globals.preloaded_internal_run_time_cache_size <= 2560 as size_t {
                _emalloc_2560()
            } else if accel_globals.preloaded_internal_run_time_cache_size <= 3072 as size_t {
                _emalloc_3072()
            } else if accel_globals.preloaded_internal_run_time_cache_size <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(accel_globals.preloaded_internal_run_time_cache_size)
            } else {
                _emalloc_huge(accel_globals.preloaded_internal_run_time_cache_size)
            }
        } else {
            _emalloc(accel_globals.preloaded_internal_run_time_cache_size)
        }) as *mut ::core::ffi::c_char;
        accel_globals.preloaded_internal_run_time_cache = cache as *mut ::core::ffi::c_void;
        let mut cur_static_map_ptr: size_t = orig_map_ptr_static_last;
        while cur_static_map_ptr < zend_map_ptr_static_last {
            let ref mut fresh5 = *(compiler_globals.map_ptr_real_base
                as *mut *mut ::core::ffi::c_void)
                .offset(zend_map_ptr_static_size as isize)
                .offset(
                    -((cur_static_map_ptr.wrapping_add(1 as size_t).wrapping_add(
                        (4096 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t,
                    ) & !(4096 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                        as isize),
                )
                .offset((cur_static_map_ptr & 4095 as size_t) as isize);
            *fresh5 = cache as *mut ::core::ffi::c_void;
            cache = cache.offset(runtime_cache_size as isize);
            cur_static_map_ptr = cur_static_map_ptr.wrapping_add(1);
        }
    }
}
unsafe extern "C" fn zend_accel_clear_call_graph_ptrs(mut op_array: *mut zend_op_array) {
    let mut info: *mut zend_func_info =
        (*op_array).reserved[zend_func_info_rid as usize] as *mut zend_func_info;
    if php_zend_type_core::ptr_is_present(info.is_null()) {
        (*info).caller_info = ::core::ptr::null_mut::<zend_call_info>();
        (*info).callee_info = ::core::ptr::null_mut::<zend_call_info>();
    }
}
unsafe extern "C" fn accel_reset_arena_info(mut script: *mut zend_persistent_script) {
    let mut op_array: *mut zend_op_array = ::core::ptr::null_mut::<zend_op_array>();
    let mut ce: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
    zend_accel_clear_call_graph_ptrs(&raw mut (*script).script.main_op_array);
    let mut __ht: *const HashTable = &raw mut (*script).script.function_table;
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
        if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0)
        {
            op_array = (*_z).value.ptr as *mut zend_op_array;
            zend_accel_clear_call_graph_ptrs(op_array);
        }
        _p = _p.offset(1);
    }
    let mut __ht_0: *const HashTable = &raw mut (*script).script.class_table;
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
        if !((php_zend_type_core::value_is_zero(zval_get_type(_z_0) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0)
        {
            ce = (*_z_0).value.ptr as *mut zend_class_entry;
            let mut __ht_1: *const HashTable = &raw mut (*ce).function_table;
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
                if 0 as ::core::ffi::c_int != 0
                    && zval_get_type(_z_1) as ::core::ffi::c_int == IS_INDIRECT
                {
                    _z_1 = (*_z_1).value.zv as *mut zval;
                }
                if !((php_zend_type_core::value_is_zero(zval_get_type(_z_1) as ::core::ffi::c_int))
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0)
                {
                    op_array = (*_z_1).value.ptr as *mut zend_op_array;
                    if (*op_array).scope == ce
                        && (*op_array).type_0 as ::core::ffi::c_int == ZEND_USER_FUNCTION
                        && php_zend_type_core::flags_are_clear((*op_array).fn_flags, ZEND_ACC_ABSTRACT as uint32_t)
                        && php_zend_type_core::flags_are_clear((*op_array).fn_flags, ZEND_ACC_TRAIT_CLONE as uint32_t)
                    {
                        zend_accel_clear_call_graph_ptrs(op_array);
                    }
                }
                _p_1 = _p_1.offset(1);
            }
        }
        _p_0 = _p_0.offset(1);
    }
}
unsafe extern "C" fn accel_preload(
    mut config: *const ::core::ffi::c_char,
    mut in_child: bool,
) -> zend_result {
    let mut file_handle: zend_file_handle = _zend_file_handle {
        handle: C2RustUnnamed_16 {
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
    let mut ret: zend_result = SUCCESS;
    let mut orig_open_basedir: *mut ::core::ffi::c_char =
        ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut orig_map_ptr_last: size_t = 0;
    let mut orig_map_ptr_static_last: size_t = 0;
    let mut orig_compiler_options: uint32_t = 0;
    accel_globals.enabled = false_0 != 0;
    accel_globals.accelerator_enabled = false_0 != 0;
    orig_open_basedir = core_globals.open_basedir;
    core_globals.open_basedir = ::core::ptr::null_mut::<::core::ffi::c_char>();
    preload_orig_compile_file = accelerator_orig_compile_file;
    accelerator_orig_compile_file = Some(
        preload_compile_file
            as unsafe extern "C" fn(
                *mut zend_file_handle,
                ::core::ffi::c_int,
            ) -> *mut zend_op_array,
    )
        as Option<
            unsafe extern "C" fn(*mut zend_file_handle, ::core::ffi::c_int) -> *mut zend_op_array,
        >;
    orig_map_ptr_last = compiler_globals.map_ptr_last;
    orig_map_ptr_static_last = zend_map_ptr_static_last;
    zend_stream_init_filename(&raw mut file_handle, config as *mut ::core::ffi::c_char);
    preload_scripts = (if 0 != 0 {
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
        } else if ::core::mem::size_of::<HashTable>() as usize <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large(::core::mem::size_of::<HashTable>() as size_t)
        } else {
            _emalloc_huge(::core::mem::size_of::<HashTable>() as size_t)
        }
    } else {
        _emalloc(::core::mem::size_of::<HashTable>() as size_t)
    }) as *mut HashTable;
    _zend_hash_init(
        preload_scripts,
        0 as uint32_t,
        None,
        0 as ::core::ffi::c_int != 0,
    );
    orig_compiler_options = compiler_globals.compiler_options;
    if in_child {
        compiler_globals.compiler_options |= ZEND_COMPILE_PRELOAD_IN_CHILD as uint32_t;
    }
    compiler_globals.compiler_options |= ZEND_COMPILE_PRELOAD as uint32_t;
    compiler_globals.compiler_options |= ZEND_COMPILE_HANDLE_OP_ARRAY as uint32_t;
    compiler_globals.compiler_options |= ZEND_COMPILE_DELAYED_BINDING as uint32_t;
    compiler_globals.compiler_options |= ZEND_COMPILE_NO_CONSTANT_SUBSTITUTION as uint32_t;
    compiler_globals.compiler_options |= ZEND_COMPILE_IGNORE_OTHER_FILES as uint32_t;
    compiler_globals.skip_shebang = true_0 != 0;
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
        let mut op_array: *mut zend_op_array = ::core::ptr::null_mut::<zend_op_array>();
        ret = SUCCESS;
        op_array = zend_compile_file.expect("non-null function pointer")(
            &raw mut file_handle,
            ZEND_REQUIRE,
        );
        if php_zend_type_core::ptr_is_present(file_handle.opened_path.is_null()) {
            zend_hash_add_empty_element(
                &raw mut executor_globals.included_files,
                file_handle.opened_path,
            );
        }
        zend_destroy_file_handle(&raw mut file_handle);
        if php_zend_type_core::ptr_is_present(op_array.is_null()) {
            zend_execute(op_array, ::core::ptr::null_mut::<zval>());
            zend_exception_restore();
            if php_zend_type_core::ptr_is_present(executor_globals.exception.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                if zval_get_type(&raw mut executor_globals.user_exception_handler)
                    as ::core::ffi::c_int
                    != IS_UNDEF
                {
                    zend_user_exception_handler();
                }
                if php_zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
                    ret = zend_exception_error(executor_globals.exception, E_ERROR);
                    if ret as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int {
                        compiler_globals.unclean_shutdown = true_0 != 0;
                    }
                }
            }
            destroy_op_array(op_array);
            if 0 != 0 {
                if ::core::mem::size_of::<zend_op_array>() as usize <= 8 as usize {
                    _efree_8(op_array as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 16 as usize {
                    _efree_16(op_array as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 24 as usize {
                    _efree_24(op_array as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 32 as usize {
                    _efree_32(op_array as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 40 as usize {
                    _efree_40(op_array as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 48 as usize {
                    _efree_48(op_array as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 56 as usize {
                    _efree_56(op_array as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 64 as usize {
                    _efree_64(op_array as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 80 as usize {
                    _efree_80(op_array as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 96 as usize {
                    _efree_96(op_array as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 112 as usize {
                    _efree_112(op_array as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 128 as usize {
                    _efree_128(op_array as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 160 as usize {
                    _efree_160(op_array as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 192 as usize {
                    _efree_192(op_array as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 224 as usize {
                    _efree_224(op_array as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 256 as usize {
                    _efree_256(op_array as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 320 as usize {
                    _efree_320(op_array as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 384 as usize {
                    _efree_384(op_array as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 448 as usize {
                    _efree_448(op_array as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 512 as usize {
                    _efree_512(op_array as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 640 as usize {
                    _efree_640(op_array as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 768 as usize {
                    _efree_768(op_array as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 896 as usize {
                    _efree_896(op_array as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 1024 as usize {
                    _efree_1024(op_array as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 1280 as usize {
                    _efree_1280(op_array as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 1536 as usize {
                    _efree_1536(op_array as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 1792 as usize {
                    _efree_1792(op_array as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 2048 as usize {
                    _efree_2048(op_array as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 2560 as usize {
                    _efree_2560(op_array as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 3072 as usize {
                    _efree_3072(op_array as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= ZEND_MM_MAX_LARGE_SIZE
                {
                    _efree_large(
                        op_array as *mut ::core::ffi::c_void,
                        ::core::mem::size_of::<zend_op_array>() as size_t,
                    );
                } else {
                    _efree_huge(
                        op_array as *mut ::core::ffi::c_void,
                        ::core::mem::size_of::<zend_op_array>() as size_t,
                    );
                }
            } else {
                _efree(op_array as *mut ::core::ffi::c_void);
            }
        } else {
            if php_zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
                zend_exception_error(executor_globals.exception, E_ERROR);
            }
            compiler_globals.unclean_shutdown = true_0 != 0;
            ret = FAILURE;
        }
    } else {
        executor_globals.bailout = __orig_bailout;
        ret = FAILURE;
    }
    executor_globals.bailout = __orig_bailout;
    core_globals.open_basedir = orig_open_basedir;
    accelerator_orig_compile_file = preload_orig_compile_file;
    accel_globals.enabled = true_0 != 0;
    zend_destroy_file_handle(&raw mut file_handle);
    if ret as ::core::ffi::c_int == SUCCESS as ::core::ffi::c_int {
        let mut script: *mut zend_persistent_script =
            ::core::ptr::null_mut::<zend_persistent_script>();
        let mut ping_auto_globals_mask: ::core::ffi::c_int = 0;
        let mut i: ::core::ffi::c_int = 0;
        if core_globals.auto_globals_jit {
            ping_auto_globals_mask = zend_accel_get_auto_globals();
        } else {
            ping_auto_globals_mask = 0 as ::core::ffi::c_int;
        }
        if php_zend_type_core::ptr_is_present(executor_globals.zend_constants.is_null()) {
            let mut __ht: *const HashTable = preload_scripts;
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
                if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0)
                {
                    script = (*_z).value.ptr as *mut zend_persistent_script;
                    let mut orig_execute_data: *mut zend_execute_data =
                        executor_globals.current_execute_data as *mut zend_execute_data;
                    let mut fake_execute_data: zend_execute_data = _zend_execute_data {
                        opline: ::core::ptr::null::<zend_op>(),
                        call: ::core::ptr::null_mut::<zend_execute_data>(),
                        return_value: ::core::ptr::null_mut::<zval>(),
                        func: ::core::ptr::null_mut::<zend_function>(),
                        This: _zval_struct {
                            value: _zend_value { lval: 0 },
                            u1: C2RustUnnamed_0 { type_info: 0 },
                            u2: C2RustUnnamed { next: 0 },
                        },
                        prev_execute_data: ::core::ptr::null_mut::<zend_execute_data>(),
                        symbol_table: ::core::ptr::null_mut::<zend_array>(),
                        run_time_cache: ::core::ptr::null_mut::<*mut ::core::ffi::c_void>(),
                        extra_named_params: ::core::ptr::null_mut::<zend_array>(),
                    };
                    let mut offset: *mut zval = ::core::ptr::null_mut::<zval>();
                    memset(
                        &raw mut fake_execute_data as *mut ::core::ffi::c_void,
                        0 as ::core::ffi::c_int,
                        ::core::mem::size_of::<zend_execute_data>() as size_t,
                    );
                    fake_execute_data.func =
                        &raw mut (*script).script.main_op_array as *mut zend_function;
                    executor_globals.current_execute_data =
                        &raw mut fake_execute_data as *mut _zend_execute_data;
                    offset = zend_get_constant_str(
                        b"__COMPILER_HALT_OFFSET__\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    );
                    if php_zend_type_core::ptr_is_present(offset.is_null()) {
                        (*script).compiler_halt_offset = (*offset).value.lval;
                    }
                    executor_globals.current_execute_data =
                        orig_execute_data as *mut _zend_execute_data;
                }
                _p = _p.offset(1);
            }
        }
        executor_globals.flags =
            (executor_globals.flags as ::core::ffi::c_int | EG_FLAGS_IN_SHUTDOWN) as uint8_t;
        php_call_shutdown_functions();
        zend_call_destructors();
        php_output_end_all();
        php_free_shutdown_functions();
        zend_shutdown_executor_values(false_0 != 0);
        _zend_hash_init(
            &raw mut executor_globals.symbol_table,
            0 as uint32_t,
            Some(zval_ptr_dtor as unsafe extern "C" fn(*mut zval) -> ()),
            0 as ::core::ffi::c_int != 0,
        );
        compiler_globals.map_ptr_last = orig_map_ptr_last;
        if executor_globals.full_tables_cleanup {
            zend_accel_error_noreturn(
                ACCEL_LOG_FATAL,
                b"Preloading is not compatible with dl() function.\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        } else {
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
                preload_link();
                executor_globals.bailout = __orig_bailout_0;
                preload_remove_empty_includes();
                script = create_persistent_script();
                (*script).ping_auto_globals_mask = ping_auto_globals_mask;
                compiler_globals.compiled_filename = zend_string_init(
                    b"$PRELOAD$\0" as *const u8 as *const ::core::ffi::c_char,
                    strlen(b"$PRELOAD$\0" as *const u8 as *const ::core::ffi::c_char),
                    0 as ::core::ffi::c_int != 0,
                ) as *mut zend_string;
                init_op_array(
                    &raw mut (*script).script.main_op_array,
                    ZEND_USER_FUNCTION as uint8_t,
                    2 as ::core::ffi::c_int,
                );
                (*script).script.main_op_array.fn_flags |= ZEND_ACC_DONE_PASS_TWO as uint32_t;
                (*script).script.main_op_array.last = 1 as uint32_t;
                (*script).script.main_op_array.last_literal = 1 as ::core::ffi::c_int;
                (*script).script.main_op_array.T =
                    (zend_observer_fcall_op_array_extension != -(1 as ::core::ffi::c_int))
                        as ::core::ffi::c_int as uint32_t;
                (*script).script.main_op_array.literals = (*script)
                    .script
                    .main_op_array
                    .opcodes
                    .offset(1 as ::core::ffi::c_int as isize)
                    as *mut zval;
                (*(*script).script.main_op_array.literals).u1.type_info = IS_NULL as uint32_t;
                memset(
                    (*script).script.main_op_array.opcodes as *mut ::core::ffi::c_void,
                    0 as ::core::ffi::c_int,
                    ::core::mem::size_of::<zend_op>() as size_t,
                );
                (*(*script)
                    .script
                    .main_op_array
                    .opcodes
                    .offset(0 as ::core::ffi::c_int as isize))
                .opcode = ZEND_RETURN as uint8_t;
                (*(*script)
                    .script
                    .main_op_array
                    .opcodes
                    .offset(0 as ::core::ffi::c_int as isize))
                .op1_type = IS_CONST as uint8_t;
                (*(*script)
                    .script
                    .main_op_array
                    .opcodes
                    .offset(0 as ::core::ffi::c_int as isize))
                .op1
                .constant = 0 as uint32_t;
                (*(*script)
                    .script
                    .main_op_array
                    .opcodes
                    .offset(0 as ::core::ffi::c_int as isize))
                .op1
                .constant = ((*script).script.main_op_array.literals.offset(
                    (*(*script)
                        .script
                        .main_op_array
                        .opcodes
                        .offset(0 as ::core::ffi::c_int as isize))
                    .op1
                    .constant as isize,
                ) as *mut ::core::ffi::c_char)
                    .offset_from((*script).script.main_op_array.opcodes as *mut ::core::ffi::c_char)
                    as ::core::ffi::c_long as uint32_t;
                zend_vm_set_opcode_handler((*script).script.main_op_array.opcodes as *mut zend_op);
                (*script).script.filename = compiler_globals.compiled_filename;
                compiler_globals.compiled_filename = ::core::ptr::null_mut::<zend_string>();
                preload_move_user_functions(
                    compiler_globals.function_table,
                    &raw mut (*script).script.function_table,
                );
                preload_move_user_classes(
                    compiler_globals.class_table,
                    &raw mut (*script).script.class_table,
                );
                zend_hash_sort_ex(
                    &raw mut (*script).script.class_table,
                    Some(
                        preload_sort_classes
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
                preload_optimize(script);
                zend_shared_alloc_init_xlat_table();
                zend_signal_globals.depth += 1;
                if accel_globals.accel_directives.protect_memory {
                    zend_accel_shared_protect(false_0 != 0);
                }
                (*accel_shared_globals).preload_script = preload_script_in_shared_memory(script);
                if accel_globals.accel_directives.protect_memory {
                    zend_accel_shared_protect(true_0 != 0);
                }
                let fresh6 = zend_signal_globals.depth;
                zend_signal_globals.depth = zend_signal_globals.depth - 1;
                if fresh6 == zend_signal_globals.blocked {
                    zend_signal_handler_unblock();
                }
                preload_load(orig_map_ptr_static_last);
                executor_globals.persistent_functions_count =
                    (*executor_globals.function_table).nNumUsed;
                executor_globals.persistent_classes_count =
                    (*executor_globals.class_table).nNumUsed;
                executor_globals.persistent_constants_count =
                    (*executor_globals.zend_constants).nNumUsed;
                zend_signal_globals.depth += 1;
                if accel_globals.accel_directives.protect_memory {
                    zend_accel_shared_protect(false_0 != 0);
                }
                i = 0 as ::core::ffi::c_int;
                (*accel_shared_globals).saved_scripts = zend_shared_alloc(
                    (zend_hash_num_elements(preload_scripts).wrapping_add(1 as uint32_t) as size_t)
                        .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t),
                )
                    as *mut *mut zend_persistent_script;
                let mut __ht_0: *const HashTable = preload_scripts;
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
                    if !((php_zend_type_core::value_is_zero(zval_get_type(_z_0) as ::core::ffi::c_int))
                        as ::core::ffi::c_int as ::core::ffi::c_long
                        != 0)
                    {
                        script = (*_z_0).value.ptr as *mut zend_persistent_script;
                        if zend_hash_num_elements(&raw mut (*script).script.class_table)
                            > 1 as uint32_t
                        {
                            zend_hash_sort_ex(
                                &raw mut (*script).script.class_table,
                                Some(
                                    preload_sort_classes
                                        as unsafe extern "C" fn(
                                            *mut ::core::ffi::c_void,
                                            size_t,
                                            size_t,
                                            compare_func_t,
                                            swap_func_t,
                                        )
                                            -> (),
                                ),
                                None,
                                0 as ::core::ffi::c_int != 0,
                            );
                        }
                        let fresh7 = i;
                        i = i + 1;
                        let ref mut fresh8 = *(*accel_shared_globals)
                            .saved_scripts
                            .offset(fresh7 as isize);
                        *fresh8 = preload_script_in_shared_memory(script);
                    }
                    _p_0 = _p_0.offset(1);
                }
                let ref mut fresh9 = *(*accel_shared_globals).saved_scripts.offset(i as isize);
                *fresh9 = ::core::ptr::null_mut::<zend_persistent_script>();
                accel_reset_arena_info((*accel_shared_globals).preload_script);
                let mut scripts: *mut *mut zend_persistent_script =
                    (*accel_shared_globals).saved_scripts;
                while php_zend_type_core::ptr_is_present((*scripts).is_null()) {
                    accel_reset_arena_info(*scripts);
                    scripts = scripts.offset(1);
                }
                zend_shared_alloc_save_state();
                accel_interned_strings_save_state();
                zend_jit_save_restart_point();
                if accel_globals.accel_directives.protect_memory {
                    zend_accel_shared_protect(true_0 != 0);
                }
                let fresh10 = zend_signal_globals.depth;
                zend_signal_globals.depth = zend_signal_globals.depth - 1;
                if fresh10 == zend_signal_globals.blocked {
                    zend_signal_handler_unblock();
                }
                zend_shared_alloc_destroy_xlat_table();
            } else {
                executor_globals.bailout = __orig_bailout_0;
                compiler_globals.map_ptr_last = orig_map_ptr_last;
                ret = FAILURE;
            }
        }
    } else {
        compiler_globals.map_ptr_last = orig_map_ptr_last;
    }
    compiler_globals.compiler_options = orig_compiler_options;
    zend_hash_destroy(preload_scripts);
    _efree(preload_scripts as *mut ::core::ffi::c_void);
    preload_scripts = ::core::ptr::null_mut::<HashTable>();
    return ret;
}
unsafe extern "C" fn preload_ub_write(
    mut str: *const ::core::ffi::c_char,
    mut str_length: size_t,
) -> size_t {
    return fwrite(
        str as *const ::core::ffi::c_void,
        1 as size_t,
        str_length,
        stdout,
    ) as size_t;
}
unsafe extern "C" fn preload_flush(mut server_context: *mut ::core::ffi::c_void) {
    fflush(stdout);
}
unsafe extern "C" fn preload_header_handler(
    mut h: *mut sapi_header_struct,
    mut op: sapi_header_op_enum,
    mut s: *mut sapi_headers_struct,
) -> ::core::ffi::c_int {
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn preload_send_headers(
    mut sapi_headers: *mut sapi_headers_struct,
) -> ::core::ffi::c_int {
    return SAPI_HEADER_SENT_SUCCESSFULLY;
}
unsafe extern "C" fn preload_send_header(
    mut sapi_header: *mut sapi_header_struct,
    mut server_context: *mut ::core::ffi::c_void,
) {
}
unsafe extern "C" fn accel_finish_startup_preload(mut in_child: bool) -> zend_result {
    let mut ret: zend_result = SUCCESS;
    let mut orig_error_reporting: ::core::ffi::c_int = 0;
    let mut orig_activate: Option<unsafe extern "C" fn() -> ::core::ffi::c_int> =
        sapi_module.activate;
    let mut orig_deactivate: Option<unsafe extern "C" fn() -> ::core::ffi::c_int> =
        sapi_module.deactivate;
    let mut orig_register_server_variables: Option<unsafe extern "C" fn(*mut zval) -> ()> =
        sapi_module.register_server_variables;
    let mut orig_header_handler: Option<
        unsafe extern "C" fn(
            *mut sapi_header_struct,
            sapi_header_op_enum,
            *mut sapi_headers_struct,
        ) -> ::core::ffi::c_int,
    > = sapi_module.header_handler;
    let mut orig_send_headers: Option<
        unsafe extern "C" fn(*mut sapi_headers_struct) -> ::core::ffi::c_int,
    > = sapi_module.send_headers;
    let mut orig_send_header: Option<
        unsafe extern "C" fn(*mut sapi_header_struct, *mut ::core::ffi::c_void) -> (),
    > = sapi_module.send_header;
    let mut orig_getenv: Option<
        unsafe extern "C" fn(*const ::core::ffi::c_char, size_t) -> *mut ::core::ffi::c_char,
    > = sapi_module.getenv;
    let mut orig_ub_write: Option<
        unsafe extern "C" fn(*const ::core::ffi::c_char, size_t) -> size_t,
    > = sapi_module.ub_write;
    let mut orig_flush: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()> =
        sapi_module.flush;
    let mut old_reset_signals: bool = zend_signal_globals.reset;
    accel_globals.preloading = true_0 != 0;
    sapi_module.activate = None;
    sapi_module.deactivate = None;
    sapi_module.register_server_variables = None;
    sapi_module.header_handler = Some(
        preload_header_handler
            as unsafe extern "C" fn(
                *mut sapi_header_struct,
                sapi_header_op_enum,
                *mut sapi_headers_struct,
            ) -> ::core::ffi::c_int,
    )
        as Option<
            unsafe extern "C" fn(
                *mut sapi_header_struct,
                sapi_header_op_enum,
                *mut sapi_headers_struct,
            ) -> ::core::ffi::c_int,
        >;
    sapi_module.send_headers = Some(
        preload_send_headers
            as unsafe extern "C" fn(*mut sapi_headers_struct) -> ::core::ffi::c_int,
    )
        as Option<unsafe extern "C" fn(*mut sapi_headers_struct) -> ::core::ffi::c_int>;
    sapi_module.send_header = Some(
        preload_send_header
            as unsafe extern "C" fn(*mut sapi_header_struct, *mut ::core::ffi::c_void) -> (),
    )
        as Option<unsafe extern "C" fn(*mut sapi_header_struct, *mut ::core::ffi::c_void) -> ()>;
    sapi_module.getenv = None;
    sapi_module.ub_write = Some(
        preload_ub_write as unsafe extern "C" fn(*const ::core::ffi::c_char, size_t) -> size_t,
    )
        as Option<unsafe extern "C" fn(*const ::core::ffi::c_char, size_t) -> size_t>;
    sapi_module.flush = Some(preload_flush as unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ())
        as Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>;
    zend_interned_strings_switch_storage(1 as ::core::ffi::c_int != 0);
    zend_signal_globals.reset = false_0 != 0;
    orig_error_reporting = executor_globals.error_reporting;
    executor_globals.error_reporting = 0 as ::core::ffi::c_int;
    let rc: zend_result = php_request_startup() as zend_result;
    zend_mm_set_max_allocs(0 as uint64_t);
    executor_globals.error_reporting = orig_error_reporting;
    if rc as ::core::ffi::c_int == SUCCESS as ::core::ffi::c_int {
        let mut orig_report_memleaks: bool = false;
        sapi_globals.headers_sent = true_0 as ::core::ffi::c_uchar;
        sapi_globals.request_info.no_headers = true_0 != 0;
        php_output_set_status(0 as ::core::ffi::c_int);
        accel_globals.auto_globals_mask = 0 as ::core::ffi::c_int;
        accel_globals.request_time = sapi_get_request_time() as time_t;
        accel_globals.cache_opline = ::core::ptr::null::<zend_op>();
        accel_globals.cache_persistent_script = ::core::ptr::null_mut::<zend_persistent_script>();
        accel_globals.include_path_key_len = 0 as ::core::ffi::c_int;
        accel_globals.include_path_check = true_0 != 0;
        accel_globals.cwd = ::core::ptr::null_mut::<zend_string>();
        accel_globals.cwd_key_len = 0 as ::core::ffi::c_int;
        accel_globals.cwd_check = true_0 != 0;
        if accel_preload(accel_globals.accel_directives.preload, in_child) as ::core::ffi::c_int
            != SUCCESS as ::core::ffi::c_int
        {
            ret = FAILURE;
        }
        preload_flush(NULL_0);
        orig_report_memleaks = core_globals.report_memleaks;
        core_globals.report_memleaks = false_0 != 0;
        zend_signal_globals.check = false_0 != 0;
        php_request_shutdown(NULL_0);
        executor_globals.class_table = ::core::ptr::null_mut::<HashTable>();
        executor_globals.function_table = ::core::ptr::null_mut::<HashTable>();
        core_globals.report_memleaks = orig_report_memleaks;
    } else {
        zend_shared_alloc_unlock();
        ret = FAILURE;
    }
    zend_signal_globals.reset = old_reset_signals;
    sapi_module.activate = orig_activate;
    sapi_module.deactivate = orig_deactivate;
    sapi_module.register_server_variables = orig_register_server_variables;
    sapi_module.header_handler = orig_header_handler;
    sapi_module.send_headers = orig_send_headers;
    sapi_module.send_header = orig_send_header;
    sapi_module.getenv = orig_getenv;
    sapi_module.ub_write = orig_ub_write;
    sapi_module.flush = orig_flush;
    accel_globals.preloading = false_0 != 0;
    sapi_activate();
    return ret;
}
unsafe extern "C" fn accel_finish_startup_preload_subprocess(mut pid: *mut pid_t) -> zend_result {
    let mut euid: uid_t = geteuid() as uid_t;
    if php_zend_type_core::value_is_nonzero(euid) {
        if php_zend_type_core::ptr_is_present(accel_globals.accel_directives.preload_user.is_null())
            && php_zend_type_core::value_is_nonzero(*accel_globals.accel_directives.preload_user as ::core::ffi::c_int)
        {
            zend_accel_error(
                ACCEL_LOG_WARNING,
                b"\"opcache.preload_user\" is ignored because the current user is not \"root\"\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
        *pid = -(1 as ::core::ffi::c_int) as pid_t;
        return SUCCESS;
    }
    if php_zend_type_core::ptr_is_absent(accel_globals.accel_directives.preload_user.is_null())
        || *accel_globals.accel_directives.preload_user == 0
    {
        let mut sapi_requires_preload_user: bool = !(strcmp(
            sapi_module.name,
            b"cli\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
            || strcmp(
                sapi_module.name,
                b"phpdbg\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int);
        if !sapi_requires_preload_user {
            *pid = -(1 as ::core::ffi::c_int) as pid_t;
            return SUCCESS;
        }
        zend_shared_alloc_unlock();
        zend_accel_error_noreturn(
            ACCEL_LOG_FATAL,
            b"\"opcache.preload\" requires \"opcache.preload_user\" when running under uid 0\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
    }
    let mut pw: *mut passwd = getpwnam(accel_globals.accel_directives.preload_user);
    if php_zend_type_core::ptr_is_absent(pw.is_null()) {
        zend_shared_alloc_unlock();
        zend_accel_error_noreturn(
            ACCEL_LOG_FATAL,
            b"Preloading failed to getpwnam(\"%s\")\0" as *const u8 as *const ::core::ffi::c_char,
            accel_globals.accel_directives.preload_user,
        );
    }
    if (*pw).pw_uid == euid {
        *pid = -(1 as ::core::ffi::c_int) as pid_t;
        return SUCCESS;
    }
    *pid = fork() as pid_t;
    if *pid == -(1 as ::core::ffi::c_int) {
        zend_shared_alloc_unlock();
        zend_accel_error_noreturn(
            ACCEL_LOG_FATAL,
            b"Preloading failed to fork()\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    if *pid == 0 as ::core::ffi::c_int {
        if setgid((*pw).pw_gid) < 0 as ::core::ffi::c_int {
            zend_accel_error(
                ACCEL_LOG_WARNING,
                b"Preloading failed to setgid(%d)\0" as *const u8 as *const ::core::ffi::c_char,
                (*pw).pw_gid,
            );
            exit(1 as ::core::ffi::c_int);
        }
        if initgroups((*pw).pw_name, (*pw).pw_gid) < 0 as ::core::ffi::c_int {
            zend_accel_error(
                ACCEL_LOG_WARNING,
                b"Preloading failed to initgroups(\"%s\", %d)\0" as *const u8
                    as *const ::core::ffi::c_char,
                (*pw).pw_name,
                (*pw).pw_uid,
            );
            exit(1 as ::core::ffi::c_int);
        }
        if setuid((*pw).pw_uid) < 0 as ::core::ffi::c_int {
            zend_accel_error(
                ACCEL_LOG_WARNING,
                b"Preloading failed to setuid(%d)\0" as *const u8 as *const ::core::ffi::c_char,
                (*pw).pw_uid,
            );
            exit(1 as ::core::ffi::c_int);
        }
        php_child_init();
    }
    return SUCCESS;
}
unsafe extern "C" fn accel_finish_startup() -> zend_result {
    if !accel_globals.enabled || !accel_startup_ok {
        return SUCCESS;
    }
    if !(php_zend_type_core::ptr_is_present(accel_globals.accel_directives.preload.is_null())
        && php_zend_type_core::value_is_nonzero(*accel_globals.accel_directives.preload as ::core::ffi::c_int))
    {
        return SUCCESS;
    }
    if file_cache_only as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_accel_error(
            ACCEL_LOG_WARNING,
            b"Preloading doesn't work in \"file_cache_only\" mode\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return SUCCESS;
    }
    zend_shared_alloc_lock();
    if php_zend_type_core::ptr_is_present((*accel_shared_globals).preload_script.is_null()) {
        preload_load(zend_map_ptr_static_last);
        zend_shared_alloc_unlock();
        return SUCCESS;
    }
    let mut pid: pid_t = 0;
    if accel_finish_startup_preload_subprocess(&raw mut pid) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        zend_shared_alloc_unlock();
        return FAILURE;
    }
    if pid == -(1 as ::core::ffi::c_int) {
        return accel_finish_startup_preload(false_0 != 0);
    } else if pid == 0 as ::core::ffi::c_int {
        let ret: zend_result = accel_finish_startup_preload(true_0 != 0) as zend_result;
        exit(
            if ret as ::core::ffi::c_int == SUCCESS as ::core::ffi::c_int {
                0 as ::core::ffi::c_int
            } else {
                1 as ::core::ffi::c_int
            },
        );
    } else {
        let mut status: ::core::ffi::c_int = 0;
        if waitpid(pid as __pid_t, &raw mut status, 0 as ::core::ffi::c_int)
            < 0 as ::core::ffi::c_int
        {
            zend_shared_alloc_unlock();
            zend_accel_error_noreturn(
                ACCEL_LOG_FATAL,
                b"Preloading failed to waitpid(%d)\0" as *const u8 as *const ::core::ffi::c_char,
                pid,
            );
        }
        if php_zend_type_core::ptr_is_present((*accel_shared_globals).preload_script.is_null()) {
            preload_load(zend_map_ptr_static_last);
        }
        zend_shared_alloc_unlock();
        if status & 0x7f as ::core::ffi::c_int == 0 as ::core::ffi::c_int
            && (status & 0xff00 as ::core::ffi::c_int) >> 8 as ::core::ffi::c_int
                == 0 as ::core::ffi::c_int
        {
            return SUCCESS;
        } else {
            return FAILURE;
        }
    };
}
unsafe extern "C" fn accel_activate() {
    if php_zend_type_core::ptr_is_present(accel_globals.preloaded_internal_run_time_cache.is_null()) {
        memset(
            accel_globals.preloaded_internal_run_time_cache,
            0 as ::core::ffi::c_int,
            accel_globals.preloaded_internal_run_time_cache_size,
        );
    }
}
// Round 517 (harness): the harness rebuilds the function table every
// request, so the chdir override accel_post_startup installs once in
// C must be re-installed per request (same reason phar re-installs
// its handlers). This mirrors the post_startup snippet exactly:
// save the current (fresh) chdir handler as orig_chdir and replace
// it with zif_accel_chdir. No-op unless the accelerator started.
#[no_mangle]
pub unsafe extern "C" fn accel_override_chdir() {
    if !accel_globals.enabled || !accel_startup_ok {
        return;
    }
    let func = zend_hash_str_find_ptr(
        compiler_globals.function_table,
        b"chdir\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t).wrapping_sub(1 as size_t),
    ) as *mut zend_function;
    if php_zend_type_core::ptr_is_present(func.is_null()) && (*func).type_0 as ::core::ffi::c_int == ZEND_INTERNAL_FUNCTION {
        // On the first request accel_post_startup already installed
        // the override on this same table; re-saving it as
        // orig_chdir would make zif_accel_chdir call itself.
        let accel_handler =
            Some(zif_accel_chdir as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> ())
                as zif_handler;
        if (*func).internal_function.handler != accel_handler {
            orig_chdir = (*func).internal_function.handler;
            (*func).internal_function.handler = accel_handler;
        }
    }
}

// Round 557 (harness): re-append the preloaded classes/functions
// to the compiler tables when they are missing. C appends them
// once at module startup (preload_load, from accel_preload /
// accel_finish_startup) into the persistent compiler tables every
// request then shares. The harness rebuilds fresh tables per
// request (re-running the MINIT region), so the first request
// already has the entries preload_load appended and later
// requests (-S/FPM/FastCGI workers, lib-test requests) have none;
// append exactly the missing ones, mirroring preload_load's
// table half (the map_ptr half is the harness's fixed base,
// captured after the preload cycle). No-op without a preload
// script.
#[no_mangle]
pub unsafe extern "C" fn accel_preload_reload_tables() {
    if php_zend_type_core::ptr_is_absent(accel_shared_globals.is_null())
        || php_zend_type_core::ptr_is_absent((*accel_shared_globals).preload_script.is_null())
    {
        return;
    }
    let script: *mut zend_script =
        &raw mut (*(*accel_shared_globals).preload_script).script;
    if zend_hash_num_elements(&raw mut (*script).function_table) != 0 {
        let mut p: *mut Bucket = (*script).function_table.c2rust_unnamed.arData;
        let end: *mut Bucket =
            p.offset((*script).function_table.nNumUsed as isize);
        while p != end {
            if php_zend_type_core::value_is_nonzero((*p).val.u1.type_info)
                && php_zend_type_core::ptr_is_present((*p).key.is_null())
                && !zend_hash_exists(
                    compiler_globals.function_table,
                    (*p).key as *mut zend_string,
                )
            {
                _zend_hash_append_ptr_ex(
                    compiler_globals.function_table,
                    (*p).key as *mut zend_string,
                    (*p).val.value.ptr,
                    true,
                );
            }
            p = p.offset(1);
        }
    }
    if zend_hash_num_elements(&raw mut (*script).class_table) != 0 {
        let mut p: *mut Bucket = (*script).class_table.c2rust_unnamed.arData;
        let end: *mut Bucket = p.offset((*script).class_table.nNumUsed as isize);
        while p != end {
            if php_zend_type_core::value_is_nonzero((*p).val.u1.type_info)
                && php_zend_type_core::ptr_is_present((*p).key.is_null())
                && !zend_hash_exists(
                    compiler_globals.class_table,
                    (*p).key as *mut zend_string,
                )
            {
                _zend_hash_append_ex(
                    compiler_globals.class_table,
                    (*p).key as *mut zend_string,
                    &raw mut (*p).val,
                    true,
                );
            }
            p = p.offset(1);
        }
    }
}

// Round 517 (harness): per-script extension activate hook
// (accel_activate above), exposed for the harness's request startup;
// C runs it via zend_activate_extensions in zend_activate.
#[no_mangle]
pub unsafe extern "C" fn accel_extension_activate() {
    accel_activate();
}
static mut opcache_extension_entry: zend_extension = unsafe {
    _zend_extension {
        name: ACCELERATOR_PRODUCT_NAME.as_ptr(),
        version: PHP_VERSION.as_ptr(),
        author: b"Zend Technologies\0" as *const u8 as *const ::core::ffi::c_char,
        URL: b"http://www.zend.com/\0" as *const u8 as *const ::core::ffi::c_char,
        copyright: b"Copyright (c)\0" as *const u8 as *const ::core::ffi::c_char,
        startup: Some(
            accel_startup as unsafe extern "C" fn(*mut zend_extension) -> ::core::ffi::c_int,
        ),
        shutdown: None,
        activate: Some(accel_activate as unsafe extern "C" fn() -> ()),
        deactivate: Some(accel_deactivate as unsafe extern "C" fn() -> ()),
        message_handler: None,
        op_array_handler: None,
        statement_handler: None,
        fcall_begin_handler: None,
        fcall_end_handler: None,
        op_array_ctor: None,
        op_array_dtor: None,
        api_no_check: None,
        build_id_check: None,
        op_array_persist_calc: None,
        op_array_persist: None,
        reserved5: NULL_0,
        reserved6: NULL_0,
        reserved7: NULL_0,
        reserved8: NULL_0,
        handle: NULL_0,
        resource_number: -(1 as ::core::ffi::c_int),
    }
};
pub const ALLOC_FAILURE: ::core::ffi::c_int = 0;
pub const ALLOC_SUCCESS: ::core::ffi::c_int = 1;
pub const FAILED_REATTACHED: ::core::ffi::c_int = 2;
pub const SUCCESSFULLY_REATTACHED: ::core::ffi::c_int = 4;
pub const NO_SHM_BACKEND: ::core::ffi::c_int = 10;
#[inline]
unsafe extern "C" fn zend_shared_alloc_aligned(mut size: size_t) -> *mut ::core::ffi::c_void {
    let mut p: *mut ::core::ffi::c_void = zend_shared_alloc(size.wrapping_add(64 as size_t));
    return ((p as uintptr_t).wrapping_add(63 as ::core::ffi::c_long as uintptr_t)
        & !(63 as ::core::ffi::c_long) as uintptr_t) as *mut ::core::ffi::c_void;
}
pub const PR_SET_VMA: ::core::ffi::c_int = 0x53564d41 as ::core::ffi::c_int;
pub const PR_SET_VMA_ANON_NAME: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_mmap_set_name(
    mut start: *const ::core::ffi::c_void,
    mut len: size_t,
    mut name: *const ::core::ffi::c_char,
) {
    prctl(
        PR_SET_VMA,
        PR_SET_VMA_ANON_NAME,
        start as ::core::ffi::c_ulong,
        len,
        name as ::core::ffi::c_ulong,
    );
}
pub const SAPI_HEADER_SENT_SUCCESSFULLY: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const PHP_STREAM_URL_STAT_QUIET: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const STREAM_LOCATE_WRAPPERS_ONLY: ::core::ffi::c_int = 0x40 as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn php_is_stream_path(mut filename: *const ::core::ffi::c_char) -> bool {
    let mut p: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    p = filename;
    while *p as ::core::ffi::c_int >= 'a' as i32 && *p as ::core::ffi::c_int <= 'z' as i32
        || *p as ::core::ffi::c_int >= 'A' as i32 && *p as ::core::ffi::c_int <= 'Z' as i32
        || *p as ::core::ffi::c_int >= '0' as i32 && *p as ::core::ffi::c_int <= '9' as i32
        || *p as ::core::ffi::c_int == '+' as i32
        || *p as ::core::ffi::c_int == '-' as i32
        || *p as ::core::ffi::c_int == '.' as i32
    {
        p = p.offset(1);
    }
    return p != filename
        && *p.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int == ':' as i32
        && *p.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int == '/' as i32
        && *p.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_int == '/' as i32;
}
pub const F_GETLK64: ::core::ffi::c_int = 5 as ::core::ffi::c_int;
pub const F_SETLK64: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const F_SETLKW64: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const F_GETLK: ::core::ffi::c_int = F_GETLK64;
pub const F_SETLK: ::core::ffi::c_int = F_SETLK64;
pub const F_SETLKW: ::core::ffi::c_int = F_SETLKW64;
pub const F_RDLCK: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const F_WRLCK: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const F_UNLCK: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const SEEK_SET: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const MAP_FAILED: *mut ::core::ffi::c_void =
    -(1 as ::core::ffi::c_int) as *mut ::core::ffi::c_void;
pub const ZEND_MM_ALIGNMENT: size_t = 8 as ::core::ffi::c_int as size_t;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const PATH_MAX: ::core::ffi::c_int = 4096 as ::core::ffi::c_int;
pub const E_ERROR: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long;
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_long;
pub const E_PARSE: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_long;
pub const E_CORE_ERROR: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_long;
pub const E_COMPILE_ERROR: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_long;
pub const E_USER_ERROR: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_long;
pub const E_RECOVERABLE_ERROR: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 12 as ::core::ffi::c_long;
pub const E_FATAL_ERRORS: ::core::ffi::c_int =
    E_ERROR | E_CORE_ERROR | E_COMPILE_ERROR | E_USER_ERROR | E_RECOVERABLE_ERROR | E_PARSE;
pub const ZEND_MM_CHUNK_SIZE: size_t =
    (2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int =
    4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t =
    ZEND_MM_CHUNK_SIZE.wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
pub const __S_IFMT: ::core::ffi::c_int = 0o170000 as ::core::ffi::c_int;
pub const SIGTERM: ::core::ffi::c_int = 15 as ::core::ffi::c_int;
pub const SIGKILL: ::core::ffi::c_int = 9 as ::core::ffi::c_int;
pub const ESRCH: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const MAXPATHLEN: ::core::ffi::c_int = PATH_MAX;
pub const ZEND_ACC_ABSTRACT: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
pub const ZEND_ACC_HAS_TYPE_HINTS: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int;
pub const ZEND_ACC_TOP_LEVEL: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int;
pub const ZEND_ACC_DEPRECATED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 11 as ::core::ffi::c_int;
pub const ZEND_ACC_TRAIT: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const ZEND_ACC_ANON_CLASS: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
pub const ZEND_ACC_LINKED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int;
pub const ZEND_ACC_CONSTANTS_UPDATED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 12 as ::core::ffi::c_int;
pub const ZEND_ACC_CACHED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int;
pub const ZEND_ACC_HAS_AST_CONSTANTS: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 24 as ::core::ffi::c_int;
pub const ZEND_ACC_HAS_AST_PROPERTIES: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int;
pub const ZEND_ACC_HAS_AST_STATICS: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 26 as ::core::ffi::c_int;
pub const ZEND_ACC_FILE_CACHED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 27 as ::core::ffi::c_int;
pub const ZEND_ACC_HAS_RETURN_TYPE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 13 as ::core::ffi::c_int;
pub const ZEND_ACC_VARIADIC: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 14 as ::core::ffi::c_int;
pub const ZEND_ACC_EARLY_BINDING: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 16 as ::core::ffi::c_int;
pub const ZEND_ACC_TRAIT_CLONE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 20 as ::core::ffi::c_int;
pub const ZEND_ACC_DONE_PASS_TWO: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int;
pub const ZEND_PROPERTY_HOOK_COUNT: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const IS_UNUSED: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const IS_CONST: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const ZEND_FETCH_CLASS_NO_AUTOLOAD: ::core::ffi::c_int = 0x80 as ::core::ffi::c_int;
pub const ZEND_INTERNAL_FUNCTION: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_USER_FUNCTION: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const ZEND_INTERNAL_CLASS: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_USER_CLASS: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const ZEND_EVAL: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const ZEND_INCLUDE_ONCE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
pub const ZEND_REQUIRE: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int;
pub const ZEND_REQUIRE_ONCE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int;
pub const ZEND_COMPILE_HANDLE_OP_ARRAY: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
pub const ZEND_COMPILE_IGNORE_INTERNAL_CLASSES: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int;
pub const ZEND_COMPILE_DELAYED_BINDING: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int;
pub const ZEND_COMPILE_NO_CONSTANT_SUBSTITUTION: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
pub const ZEND_COMPILE_WITH_FILE_CACHE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 12 as ::core::ffi::c_int;
pub const ZEND_COMPILE_IGNORE_OTHER_FILES: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 13 as ::core::ffi::c_int;
pub const ZEND_COMPILE_PRELOAD: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 15 as ::core::ffi::c_int;
pub const ZEND_COMPILE_PRELOAD_IN_CHILD: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 17 as ::core::ffi::c_int;
pub const ZEND_COMPILE_IGNORE_OBSERVER: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 18 as ::core::ffi::c_int;
pub const __ATOMIC_ACQUIRE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const __ATOMIC_RELEASE: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const PHP_VERSION: [::core::ffi::c_char; 11] =
    unsafe { ::core::mem::transmute::<[u8; 11], [::core::ffi::c_char; 11]>(*b"8.5.14-dev\0") };

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct _IO_wide_data {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct _IO_codecvt {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct _IO_marker {
    _private: [u8; 0],
}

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
pub struct _zend_encoding {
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
pub struct _zend_jit_trace_stack_frame {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct _zend_jit_trace_rec {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct _sym_node {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct _zend_regexp_list {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct pcre2_real_general_context_8 {
    _private: [u8; 0],
}


// ---------------------------------------------------------------------------
// Hand-written (round 15): c2rust failed to translate these four
// functions ("Unimplemented builtin __c11_atomic_thread_fence").
// Faithful translations of ext/opcache/ZendAccelerator.c; the only
// deviation is ZEND_ATOMIC_FENCE_RELEASE()/ACQUIRE() ->
// ::core::sync::atomic::fence(Release/Acquire) — the same precedent
// as zend_alloc_ce_cache in zend.rs (round 9). ZEND_ASSERTs are
// no-ops in this build and are omitted.
// ---------------------------------------------------------------------------
pub const _ZSTR_HEADER_SIZE: ::core::ffi::c_ulong = 24 as ::core::ffi::c_ulong;

#[inline(always)]
unsafe extern "C" fn strtab_str_size(mut s: *mut zend_string) -> size_t {
    // STRTAB_STR_SIZE(s): ZEND_MM_ALIGNED_SIZE_EX(_ZSTR_STRUCT_SIZE(
    // ZSTR_LEN(s)) + sizeof(zend_string_table_pos_t),
    // ZEND_STRING_TABLE_POS_ALIGNMENT).
    let mut size: size_t = (_ZSTR_HEADER_SIZE as size_t)
        .wrapping_add((*s).len)
        .wrapping_add(1 as size_t)
        .wrapping_add(::core::mem::size_of::<zend_string_table_pos_t>() as size_t);
    size = size
        .wrapping_add(ZEND_STRING_TABLE_POS_ALIGNMENT as size_t - 1 as size_t)
        & !(ZEND_STRING_TABLE_POS_ALIGNMENT as size_t - 1 as size_t);
    return size;
}

#[inline(always)]
unsafe extern "C" fn strtab_hash_to_slot(mut h: zend_ulong) -> *mut zend_string_table_pos_t {
    // STRTAB_HASH_TO_SLOT(&ZCSG(interned_strings), h)
    (&raw mut (*accel_shared_globals).interned_strings as *mut ::core::ffi::c_char)
        .offset(::core::mem::size_of::<zend_string_table>() as usize as isize)
        .offset((h & (*accel_shared_globals).interned_strings.nTableMask as zend_ulong) as isize)
        as *mut zend_string_table_pos_t
}

#[inline(always)]
unsafe extern "C" fn strtab_pos_to_str(mut pos: zend_string_table_pos_t) -> *mut zend_string {
    // STRTAB_POS_TO_STR(&ZCSG(interned_strings), pos)
    (&raw mut (*accel_shared_globals).interned_strings as *mut ::core::ffi::c_char)
        .offset(
            (pos as uintptr_t).wrapping_mul(ZEND_STRING_TABLE_POS_ALIGNMENT as uintptr_t)
                as isize,
        ) as *mut zend_string
}

#[inline(always)]
unsafe extern "C" fn strtab_collision(mut s: *mut zend_string) -> *mut zend_string_table_pos_t {
    // STRTAB_COLLISION(s) (lvalue)
    (s as *mut ::core::ffi::c_char)
        .offset(-(::core::mem::size_of::<zend_string_table_pos_t>() as usize as isize))
        as *mut zend_string_table_pos_t
}

#[inline(always)]
unsafe extern "C" fn strtab_str_to_pos(mut s: *mut zend_string) -> zend_string_table_pos_t {
    // STRTAB_STR_TO_POS(&ZCSG(interned_strings), s)
    ((s as *mut ::core::ffi::c_char).offset_from(
        &raw mut (*accel_shared_globals).interned_strings as *mut ::core::ffi::c_char,
    ) as ::core::ffi::c_long
        / ZEND_STRING_TABLE_POS_ALIGNMENT as ::core::ffi::c_long)
        as zend_string_table_pos_t
}

unsafe extern "C" fn accel_interned_strings_restore_state() {
    let mut s: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut top: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut hash_slot: *mut zend_string_table_pos_t =
        ::core::ptr::null_mut::<zend_string_table_pos_t>();
    let mut n: zend_string_table_pos_t = 0 as zend_string_table_pos_t;
    // clear removed content
    memset(
        (*accel_shared_globals).interned_strings.saved_top as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ((*accel_shared_globals).interned_strings.top as *mut ::core::ffi::c_char)
            .offset_from(
                (*accel_shared_globals).interned_strings.saved_top
                    as *mut ::core::ffi::c_char,
            ) as size_t,
    );
    // Reset "top"
    (*accel_shared_globals).interned_strings.top =
        (*accel_shared_globals).interned_strings.saved_top;
    // rehash
    let mut hash_area: *mut ::core::ffi::c_char =
        (&raw mut (*accel_shared_globals).interned_strings as *mut ::core::ffi::c_char)
            .offset(::core::mem::size_of::<zend_string_table>() as isize);
    memset(
        hash_area as *mut ::core::ffi::c_void,
        STRTAB_INVALID_POS,
        ((*accel_shared_globals).interned_strings.start as *mut ::core::ffi::c_char)
            .offset_from(hash_area) as size_t,
    );
    s = (*accel_shared_globals).interned_strings.start;
    top = (*accel_shared_globals).interned_strings.top;
    n = 0 as zend_string_table_pos_t;
    if s < top {
        loop {
            if zstr_has_ce_cache(s as *const zend_string) {
                // Discard non-global CE_CACHE slots on reset.
                let mut idx: size_t = (zend_gc_refcount(&raw const (*s).gc) as size_t)
                    .wrapping_sub(1 as size_t)
                    .wrapping_div(::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t);
                if idx >= (*accel_shared_globals).map_ptr_last {
                    (*s).gc.u.type_info &=
                        !((IS_STR_CLASS_NAME_MAP_PTR << GC_FLAGS_SHIFT) as uint32_t);
                    ::core::sync::atomic::fence(::core::sync::atomic::Ordering::Release);
                    zend_gc_set_refcount(&raw mut (*s).gc, 2 as uint32_t);
                }
            }
            hash_slot = strtab_hash_to_slot((*s).h);
            *strtab_collision(s) = *hash_slot;
            *hash_slot = strtab_str_to_pos(s);
            s = (s as *mut ::core::ffi::c_char)
                .offset(strtab_str_size(s) as isize) as *mut zend_string;
            n = n.wrapping_add(1);
            if !(s < top) {
                break;
            }
        }
    }
    (*accel_shared_globals).interned_strings.nNumOfElements = n;
}

#[no_mangle]
pub unsafe extern "C" fn accel_new_interned_string(
    mut str: *mut zend_string,
) -> *mut zend_string {
    let mut h: zend_ulong = 0;
    let mut pos: zend_string_table_pos_t = 0;
    let mut hash_slot: *mut zend_string_table_pos_t =
        ::core::ptr::null_mut::<zend_string_table_pos_t>();
    let mut s: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut found: bool = false;
    if file_cache_only {
        return str;
    }
    if (str as *mut ::core::ffi::c_char)
        >= (*accel_shared_globals).interned_strings.start as *mut ::core::ffi::c_char
        && (str as *mut ::core::ffi::c_char)
            < (*accel_shared_globals).interned_strings.top as *mut ::core::ffi::c_char
    {
        // this is already an interned string
        return str;
    }
    h = zend_string_hash_val(str as *mut zend_string);
    // check for existing interned string
    hash_slot = strtab_hash_to_slot(h);
    pos = *hash_slot;
    if pos != STRTAB_INVALID_POS as zend_string_table_pos_t {
        loop {
            s = strtab_pos_to_str(pos);
            if (*s).h == h && zend_string_equal_content(s, str) {
                found = true;
                break;
            }
            pos = *strtab_collision(s);
            if !(pos != STRTAB_INVALID_POS as zend_string_table_pos_t) {
                break;
            }
        }
    }
    if !found {
        if (((*accel_shared_globals).interned_strings.end as *mut ::core::ffi::c_char)
            .offset_from(
                (*accel_shared_globals).interned_strings.top as *mut ::core::ffi::c_char,
            ) as size_t)
            < strtab_str_size(str)
        {
            // no memory, return the same non-interned string
            zend_accel_error(
                ACCEL_LOG_WARNING,
                b"Interned string buffer overflow\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return str;
        }
        // create new interned string in shared interned strings buffer
        (*accel_shared_globals).interned_strings.nNumOfElements =
            (*accel_shared_globals)
                .interned_strings
                .nNumOfElements
                .wrapping_add(1);
        s = (*accel_shared_globals).interned_strings.top;
        hash_slot = strtab_hash_to_slot(h);
        *strtab_collision(s) = *hash_slot;
        *hash_slot = strtab_str_to_pos(s);
        zend_gc_set_refcount(&raw mut (*s).gc, 2 as uint32_t);
        (*s).gc.u.type_info = (GC_STRING
            | ((IS_STR_INTERNED | IS_STR_PERMANENT) << GC_FLAGS_SHIFT)
            | (if php_zend_type_core::flags_any_set(zval_gc_flags((*str).gc.u.type_info), IS_STR_VALID_UTF8 as uint32_t) {
                IS_STR_VALID_UTF8
            } else {
                0 as ::core::ffi::c_int
            })) as uint32_t;
        (*s).h = h;
        (*s).len = (*str).len;
        memcpy(
            (*s).val.as_mut_ptr() as *mut ::core::ffi::c_void,
            (*str).val.as_ptr() as *const ::core::ffi::c_void,
            (*s).len.wrapping_add(1 as size_t),
        );
        (*accel_shared_globals).interned_strings.top = (s as *mut ::core::ffi::c_char)
            .offset(strtab_str_size(s) as isize)
            as *mut zend_string;
    }
    // finish: transfer CE_CACHE map ptr slot to new interned string.
    // Should only happen for permanent interned strings with a
    // permanent map_ptr slot.
    if zstr_has_ce_cache(str as *const zend_string)
        && !zstr_has_ce_cache(s as *const zend_string)
    {
        zend_gc_set_refcount(
            &raw mut (*s).gc,
            zend_gc_refcount(&raw const (*str).gc),
        );
        ::core::sync::atomic::fence(::core::sync::atomic::Ordering::Release);
        (*s).gc.u.type_info |= ((IS_STR_CLASS_NAME_MAP_PTR << GC_FLAGS_SHIFT) as uint32_t);
    }
    zend_string_release(str as *mut zend_string);
    return s;
}

unsafe extern "C" fn zend_accel_inheritance_cache_get(
    mut ce: *mut zend_class_entry,
    mut parent: *mut zend_class_entry,
    mut traits_and_interfaces: *mut *mut zend_class_entry,
) -> *mut zend_class_entry {
    let mut i: uint32_t = 0;
    let mut needs_autoload: bool = false;
    let mut entry: *mut zend_inheritance_cache_entry = (*ce).inheritance_cache;
    if php_zend_type_core::ptr_is_present(entry.is_null()) {
        ::core::sync::atomic::fence(::core::sync::atomic::Ordering::Acquire);
    }
    while php_zend_type_core::ptr_is_present(entry.is_null()) {
        entry = zend_accel_inheritance_cache_find(
            entry,
            ce,
            parent,
            traits_and_interfaces,
            &raw mut needs_autoload,
        );
        if php_zend_type_core::ptr_is_present(entry.is_null()) {
            if !needs_autoload {
                zend_emit_recorded_errors_ex((*entry).num_warnings, (*entry).warnings);
                if (*accel_shared_globals).map_ptr_last > compiler_globals.map_ptr_last {
                    zend_map_ptr_extend((*accel_shared_globals).map_ptr_last);
                }
                ce = (*entry).ce;
                if zstr_has_ce_cache((*ce).name as *const zend_string) {
                    // ZSTR_SET_CE_CACHE_EX(ce->name, ce, 0), validated
                    // as in zend_types.h — the same pattern as the
                    // round-9 fix in zend_API.rs.
                    if (zend_gc_refcount(&raw mut (*(*ce).name).gc)
                        .wrapping_sub(1 as uint32_t) as usize)
                        .wrapping_div(
                            ::core::mem::size_of::<*mut ::core::ffi::c_void>() as usize,
                        )
                        < compiler_globals.map_ptr_last
                    {
                        *((compiler_globals.map_ptr_base as *mut ::core::ffi::c_char)
                            .offset(
                                zend_gc_refcount(&raw mut (*(*ce).name).gc) as isize,
                            )
                            as *mut *mut ::core::ffi::c_void
                            as *mut *mut zend_class_entry) = ce;
                    }
                }
                return ce;
            }
            i = 0 as uint32_t;
            while i < (*entry).dependencies_count {
                let mut dep_ce: *mut zend_class_entry = zend_lookup_class_ex(
                    (*(*entry).dependencies.offset(i as isize)).name,
                    ::core::ptr::null_mut::<zend_string>(),
                    0 as uint32_t,
                );
                if php_zend_type_core::ptr_is_absent(dep_ce.is_null()) {
                    return ::core::ptr::null_mut::<zend_class_entry>();
                }
                i = i.wrapping_add(1);
            }
        }
    }
    return ::core::ptr::null_mut::<zend_class_entry>();
}

unsafe extern "C" fn zend_accel_inheritance_cache_add(
    mut ce: *mut zend_class_entry,
    mut proto: *mut zend_class_entry,
    mut parent: *mut zend_class_entry,
    mut traits_and_interfaces: *mut *mut zend_class_entry,
    mut dependencies: *mut HashTable,
) -> *mut zend_class_entry {
    let mut dummy: zend_persistent_script;
    let mut size: size_t = 0;
    let mut i: uint32_t = 0;
    let mut needs_autoload: bool = false;
    let mut new_ce: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
    let mut entry: *mut zend_inheritance_cache_entry =
        ::core::ptr::null_mut::<zend_inheritance_cache_entry>();
    if !accel_globals.accelerator_enabled
        || ((*accel_shared_globals).restart_in_progress && php_zend_type_core::value_is_nonzero(accel_restart_is_active()))
    {
        return ::core::ptr::null_mut::<zend_class_entry>();
    }
    if php_zend_type_core::ptr_is_present(traits_and_interfaces.is_null()) && php_zend_type_core::ptr_is_present(dependencies.is_null()) {
        i = 0 as uint32_t;
        while i < (*proto).num_traits.wrapping_add((*proto).num_interfaces) {
            if !(*traits_and_interfaces.offset(i as isize)).is_null() {
                zend_hash_del(
                    dependencies,
                    (*(*traits_and_interfaces.offset(i as isize))).name,
                );
            }
            i = i.wrapping_add(1);
        }
    }
    // SHM_UNPROTECT()
    if accel_globals.accel_directives.protect_memory {
        zend_accel_shared_protect(false);
    }
    zend_shared_alloc_lock();
    entry = (*proto).inheritance_cache;
    while php_zend_type_core::ptr_is_present(entry.is_null()) {
        entry = zend_accel_inheritance_cache_find(
            entry,
            proto,
            parent,
            traits_and_interfaces,
            &raw mut needs_autoload,
        );
        if php_zend_type_core::ptr_is_present(entry.is_null()) {
            zend_shared_alloc_unlock();
            // SHM_PROTECT()
            if accel_globals.accel_directives.protect_memory {
                zend_accel_shared_protect(true);
            }
            if !needs_autoload {
                zend_map_ptr_extend((*accel_shared_globals).map_ptr_last);
                return (*entry).ce;
            } else {
                return ::core::ptr::null_mut::<zend_class_entry>();
            }
        }
    }
    zend_shared_alloc_init_xlat_table();
    dummy = unsafe { ::core::mem::zeroed() };
    dummy.size = ((::core::mem::size_of::<zend_inheritance_cache_entry>()
        .wrapping_sub(::core::mem::size_of::<*mut ::core::ffi::c_void>())
        .wrapping_add(
            (::core::mem::size_of::<*mut ::core::ffi::c_void>() as usize).wrapping_mul(
                (*proto)
                    .num_traits
                    .wrapping_add((*proto).num_interfaces) as usize,
            ),
        ))
    .wrapping_add(ZEND_MM_ALIGNMENT - 1 as size_t)
        & ZEND_MM_ALIGNMENT_MASK) as size_t;
    if php_zend_type_core::ptr_is_present(dependencies.is_null()) {
        dummy.size = (dummy.size).wrapping_add(
            ((zend_hash_num_elements(dependencies) as usize)
                .wrapping_mul(::core::mem::size_of::<zend_class_dependency>() as usize))
            .wrapping_add(ZEND_MM_ALIGNMENT - 1 as size_t)
                & ZEND_MM_ALIGNMENT_MASK,
        );
    }
    accel_globals.current_persistent_script = &raw mut dummy;
    zend_persist_class_entry_calc(ce);
    zend_persist_warnings_calc(executor_globals.num_errors, executor_globals.errors);
    size = dummy.size;
    zend_shared_alloc_clear_xlat_table();
    accel_globals.mem = zend_shared_alloc(size);
    if php_zend_type_core::ptr_is_absent(accel_globals.mem.is_null()) {
        zend_shared_alloc_destroy_xlat_table();
        zend_shared_alloc_unlock();
        // SHM_PROTECT()
        if accel_globals.accel_directives.protect_memory {
            zend_accel_shared_protect(true);
        }
        return ::core::ptr::null_mut::<zend_class_entry>();
    }
    zend_map_ptr_extend((*accel_shared_globals).map_ptr_last);
    zend_accel_pending_ce_cache_begin();
    memset(accel_globals.mem, 0 as ::core::ffi::c_int, size);
    entry = accel_globals.mem as *mut zend_inheritance_cache_entry;
    accel_globals.mem = (accel_globals.mem as *mut ::core::ffi::c_char)
        .offset(
            ((::core::mem::size_of::<zend_inheritance_cache_entry>()
                .wrapping_sub(::core::mem::size_of::<*mut ::core::ffi::c_void>())
                .wrapping_add(
                    (::core::mem::size_of::<*mut ::core::ffi::c_void>() as usize)
                        .wrapping_mul(
                            (*proto)
                                .num_traits
                                .wrapping_add((*proto).num_interfaces)
                                as usize,
                        ),
                ))
            .wrapping_add(ZEND_MM_ALIGNMENT - 1 as size_t)
                & ZEND_MM_ALIGNMENT_MASK) as isize,
        ) as *mut ::core::ffi::c_void;
    (*entry).parent = parent;
    i = 0 as uint32_t;
    while i < (*proto).num_traits.wrapping_add((*proto).num_interfaces) {
        *(*entry)
            .traits_and_interfaces
            .as_mut_ptr()
            .offset(i as isize) = *traits_and_interfaces.offset(i as isize);
        i = i.wrapping_add(1);
    }
    if php_zend_type_core::ptr_is_present(dependencies.is_null()) && zend_hash_num_elements(dependencies) != 0 {
        i = 0 as uint32_t;
        (*entry).dependencies_count = zend_hash_num_elements(dependencies);
        (*entry).dependencies = accel_globals.mem as *mut zend_class_dependency;
        // ZEND_HASH_MAP_FOREACH_STR_KEY_PTR(dependencies, dep_name, dep_ce)
        let mut __ht: *const HashTable = dependencies;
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
            if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0)
            {
                (*(*entry).dependencies.offset(i as isize)).name = (*_p).key;
                (*(*entry).dependencies.offset(i as isize)).ce =
                    (*_p).val.value.ptr as *mut zend_class_entry;
                i = i.wrapping_add(1);
            }
            _p = _p.offset(1);
        }
        accel_globals.mem = (accel_globals.mem as *mut ::core::ffi::c_char)
            .offset(
                (zend_hash_num_elements(dependencies) as usize)
                    .wrapping_mul(::core::mem::size_of::<zend_class_dependency>() as usize)
                    as isize,
            ) as *mut ::core::ffi::c_void;
    }
    // HAVE_JIT: suspend JIT while persisting the class entry (GH-15657).
    let mut jit_on_old: bool = jit_globals.on;
    jit_globals.on = false;
    (*entry).ce = zend_persist_class_entry(ce);
    new_ce = (*entry).ce;
    zend_update_parent_ce(new_ce);
    jit_globals.on = jit_on_old;
    (*entry).num_warnings = executor_globals.num_errors;
    (*entry).warnings =
        zend_persist_warnings(executor_globals.num_errors, executor_globals.errors);
    (*entry).next = (*proto).inheritance_cache;
    (*accel_shared_globals).map_ptr_last = compiler_globals.map_ptr_last;
    ::core::sync::atomic::fence(::core::sync::atomic::Ordering::Release);
    (*proto).inheritance_cache = entry;
    zend_accel_pending_ce_cache_commit();
    zend_shared_alloc_destroy_xlat_table();
    zend_shared_alloc_unlock();
    // SHM_PROTECT()
    if accel_globals.accel_directives.protect_memory {
        zend_accel_shared_protect(true);
    }
    // Consistency check
    if (entry as *mut ::core::ffi::c_char).offset(size as isize)
        != accel_globals.mem as *mut ::core::ffi::c_char
    {
        zend_accel_error(
            if (entry as *mut ::core::ffi::c_char).offset(size as isize)
                < accel_globals.mem as *mut ::core::ffi::c_char
            {
                ACCEL_LOG_ERROR
            } else {
                ACCEL_LOG_WARNING
            },
            b"Internal error: wrong class size calculation: %s start=0x%016zx, end=0x%016zx, real=0x%016zx\n\0"
                as *const u8 as *const ::core::ffi::c_char,
            (*(*ce).name).val.as_ptr() as *const ::core::ffi::c_char,
            entry as size_t,
            (entry as *mut ::core::ffi::c_char).offset(size as isize) as size_t,
            accel_globals.mem as size_t,
        );
    }
    zend_map_ptr_extend((*accel_shared_globals).map_ptr_last);
    return new_ce;
}
