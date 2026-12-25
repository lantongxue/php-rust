// Round 550: sapi/phpdbg TU translated mechanically with
// c2rust (see NOTES.md); one of 19 modules of crates/phpdbg,
// linked into the phpdbg bin target. Engine/PHP symbols resolve
// from the main crate at link time, as in the C build.
// Opaque forward declarations (c2rust emitted these as extern types,
// which are unstable on stable Rust; empty repr(C) structs are equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct _IO_wide_data {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _IO_codecvt {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _IO_marker {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _zend_unserialize_data {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _zend_serialize_data {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _zend_mm_heap {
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
extern "C" {
    fn fclose(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn fopen(
        __filename: *const ::core::ffi::c_char,
        __modes: *const ::core::ffi::c_char,
    ) -> *mut FILE;
    fn asprintf(
        __ptr: *mut *mut ::core::ffi::c_char,
        __fmt: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn fgets(
        __s: *mut ::core::ffi::c_char,
        __n: ::core::ffi::c_int,
        __stream: *mut FILE,
    ) -> *mut ::core::ffi::c_char;
    fn pclose(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn popen(
        __command: *const ::core::ffi::c_char,
        __modes: *const ::core::ffi::c_char,
    ) -> *mut FILE;
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn memmove(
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
    fn strdup(__s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn strchr(
        __s: *const ::core::ffi::c_char,
        __c: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
    fn strtok(
        __s: *mut ::core::ffi::c_char,
        __delim: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn realloc(
        __ptr: *mut ::core::ffi::c_void,
        __size: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn getenv(__name: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn dlopen(
        __file: *const ::core::ffi::c_char,
        __mode: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_void;
    fn dlclose(__handle: *mut ::core::ffi::c_void) -> ::core::ffi::c_int;
    fn dlsym(
        __handle: *mut ::core::ffi::c_void,
        __name: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_void;
    fn dlerror() -> *mut ::core::ffi::c_char;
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
    fn zend_print_zval_r(expr: *mut zval, indent: ::core::ffi::c_int);
    fn zend_error_noreturn(
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    ) -> !;
    static mut zend_compile_file: Option<
        unsafe extern "C" fn(
            *mut zend_file_handle,
            ::core::ffi::c_int,
        ) -> *mut zend_op_array,
    >;
    static mut zend_compile_string: Option<
        unsafe extern "C" fn(
            *mut zend_string,
            *const ::core::ffi::c_char,
            zend_compile_position,
        ) -> *mut zend_op_array,
    >;
    fn destroy_op_array(op_array: *mut zend_op_array);
    fn zend_user_exception_handler();
    static mut module_registry: HashTable;
    fn zend_ini_string_ex(
        name: *const ::core::ffi::c_char,
        name_length: size_t,
        orig: ::core::ffi::c_int,
        exists: *mut bool,
    ) -> *mut ::core::ffi::c_char;
    fn zend_register_module_ex(
        module: *mut zend_module_entry,
        module_type: ::core::ffi::c_int,
    ) -> *mut zend_module_entry;
    fn zend_startup_module_ex(module: *mut zend_module_entry) -> zend_result;
    fn zend_update_property_string(
        scope: *const zend_class_entry,
        object: *mut zend_object,
        name: *const ::core::ffi::c_char,
        name_length: size_t,
        value: *const ::core::ffi::c_char,
    );
    fn zend_read_property_ex(
        scope: *mut zend_class_entry,
        object: *mut zend_object,
        name: *mut zend_string,
        silent: bool,
        rv: *mut zval,
    ) -> *mut zval;
    fn add_next_index_long(arg: *mut zval, n: zend_long) -> zend_result;
    fn add_next_index_str(arg: *mut zval, str: *mut zend_string) -> zend_result;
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
    fn zend_rebuild_symbol_table() -> *mut zend_array;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _erealloc(
        ptr: *mut ::core::ffi::c_void,
        size: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _estrndup(
        s: *const ::core::ffi::c_char,
        length: size_t,
    ) -> *mut ::core::ffi::c_char;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree_112(_: *mut ::core::ffi::c_void);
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
    fn _efree_2048(_: *mut ::core::ffi::c_void);
    fn _efree_2560(_: *mut ::core::ffi::c_void);
    fn _efree_3072(_: *mut ::core::ffi::c_void);
    fn _efree_160(_: *mut ::core::ffi::c_void);
    fn _efree_192(_: *mut ::core::ffi::c_void);
    fn _efree_224(_: *mut ::core::ffi::c_void);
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
    fn _efree_128(_: *mut ::core::ffi::c_void);
    fn _efree_large(_: *mut ::core::ffi::c_void, size: size_t);
    fn _efree_huge(_: *mut ::core::ffi::c_void, size: size_t);
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn zend_llist_apply(l: *mut zend_llist, func: llist_apply_func_t);
    fn chdir(__path: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    static mut zend_empty_string: *mut zend_string;
    static mut zend_known_strings: *mut *mut zend_string;
    fn zend_hash_clean(ht: *mut HashTable);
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
    fn zend_hash_index_fupdate(
        ht: *mut HashTable,
        h: zend_ulong,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_apply(ht: *mut HashTable, apply_func: apply_func_t);
    fn zend_hash_del(ht: *mut HashTable, key: *mut zend_string) -> zend_result;
    fn zend_hash_find(ht: *const HashTable, key: *mut zend_string) -> *mut zval;
    fn zend_hash_str_find(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
    ) -> *mut zval;
    fn zend_hash_index_find(ht: *const HashTable, h: zend_ulong) -> *mut zval;
    fn _zend_new_array_0() -> *mut HashTable;
    fn _zend_new_array(size: uint32_t) -> *mut HashTable;
    fn zend_array_destroy(ht: *mut HashTable);
    fn zend_hash_str_find_ptr_lc(
        ht: *const HashTable,
        str: *const ::core::ffi::c_char,
        len: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn stat(__file: *const ::core::ffi::c_char, __buf: *mut stat) -> ::core::ffi::c_int;
    fn zval_ptr_dtor(zval_ptr: *mut zval);
    fn gc_possible_root(ref_0: *mut zend_refcounted);
    fn zend_stream_init_filename(
        handle: *mut zend_file_handle,
        filename: *const ::core::ffi::c_char,
    );
    fn zend_stream_fixup(
        file_handle: *mut zend_file_handle,
        buf: *mut *mut ::core::ffi::c_char,
        len: *mut size_t,
    ) -> zend_result;
    fn zend_destroy_file_handle(file_handle: *mut zend_file_handle);
    fn zval_get_long_func(op: *const zval, is_strict: bool) -> zend_long;
    fn zval_get_string_func(op: *mut zval) -> *mut zend_string;
    fn zend_str_tolower_dup(
        source: *const ::core::ffi::c_char,
        length: size_t,
    ) -> *mut ::core::ffi::c_char;
    fn __sigsetjmp(
        __env: *mut __jmp_buf_tag,
        __savemask: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    static mut compiler_globals: _zend_compiler_globals;
    static mut executor_globals: zend_executor_globals;
    static mut zend_execute_ex: Option<
        unsafe extern "C" fn(*mut zend_execute_data) -> (),
    >;
    fn zend_execute(op_array: *mut zend_op_array, return_value: *mut zval);
    fn execute_ex(execute_data: *mut zend_execute_data);
    fn zend_eval_stringl(
        str: *const ::core::ffi::c_char,
        str_len: size_t,
        retval_ptr: *mut zval,
        string_name: *const ::core::ffi::c_char,
    ) -> zend_result;
    fn zend_call_stack_size_error();
    fn zend_get_executed_filename() -> *const ::core::ffi::c_char;
    fn zend_get_executed_lineno() -> uint32_t;
    fn zend_objects_store_del(object: *mut zend_object);
    fn zend_exception_restore();
    fn zend_throw_exception_internal(exception: *mut zend_object);
    fn zend_get_exception_base(object: *const zend_object) -> *mut zend_class_entry;
    fn zend_clear_exception();
    fn zend_exception_error(
        exception: *mut zend_object,
        severity: ::core::ffi::c_int,
    ) -> zend_result;
    fn zend_is_unwind_exit(ex: *const zend_object) -> bool;
    fn zend_vm_call_opcode_handler(ex: *mut zend_execute_data) -> ::core::ffi::c_int;
    static mut zend_ce_generator: *mut zend_class_entry;
    fn zend_generator_check_placeholder_frame(
        ptr: *mut zend_execute_data,
    ) -> *mut zend_execute_data;
    fn zend_generator_update_current(
        generator: *mut zend_generator,
    ) -> *mut zend_generator;
    fn zend_generator_update_root(generator: *mut zend_generator) -> *mut zend_generator;
    fn smart_str_ferealloc(str: *mut smart_str, len: size_t, fallible: bool) -> bool;
    fn smart_str_frealloc(str: *mut smart_str, len: size_t, fallible: bool) -> bool;
    static mut output_globals: zend_output_globals;
    fn php_output_activate() -> ::core::ffi::c_int;
    fn php_output_deactivate();
    fn __ctype_b_loc() -> *mut *const ::core::ffi::c_ushort;
    static mut core_globals: _php_core_globals;
    fn virtual_chdir_file(
        path: *const ::core::ffi::c_char,
        p_chdir: Option<
            unsafe extern "C" fn(*const ::core::ffi::c_char) -> ::core::ffi::c_int,
        >,
    ) -> ::core::ffi::c_int;
    static mut sapi_globals: sapi_globals_struct;
    fn php_build_argv(s: *const ::core::ffi::c_char, track_vars_array: *mut zval);
    static mut zend_extensions: zend_llist;
    fn zend_append_version_info(extension: *const zend_extension);
    fn zend_register_extension(
        new_extension: *mut zend_extension,
        handle: *mut ::core::ffi::c_void,
    );
    fn php_stream_open_for_zend_ex(
        handle: *mut zend_file_handle,
        mode: ::core::ffi::c_int,
    ) -> zend_result;
    fn phpdbg_print(
        severity: ::core::ffi::c_int,
        fd: ::core::ffi::c_int,
        strfmt: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn phpdbg_out_internal(
        fd: ::core::ffi::c_int,
        fmt: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn phpdbg_free_err_buf();
    fn phpdbg_activate_err_buf(active: bool);
    fn phpdbg_output_err_buf(
        strfmt: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn phpdbg_read_input(
        buffered: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn phpdbg_destroy_input(input: *mut *mut ::core::ffi::c_char);
    fn phpdbg_ask_user_permission(
        question: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn phpdbg_stack_execute(
        stack: *mut phpdbg_param_t,
        allow_async_unsafe: bool,
    ) -> ::core::ffi::c_int;
    fn phpdbg_stack_free(stack: *mut phpdbg_param_t);
    fn phpdbg_get_param_type(_: *const phpdbg_param_t) -> *const ::core::ffi::c_char;
    fn phpdbg_current_file() -> *const ::core::ffi::c_char;
    fn phpdbg_resolve_path(_: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn phpdbg_parse_variable(
        input: *mut ::core::ffi::c_char,
        len: size_t,
        parent: *mut HashTable,
        i: size_t,
        callback: phpdbg_parse_var_func,
        silent: bool,
    ) -> ::core::ffi::c_int;
    fn phpdbg_check_caught_ex(
        ex: *mut zend_execute_data,
        exception: *mut zend_object,
    ) -> bool;
    static phpdbg_watch_commands: [phpdbg_command_t; 0];
    fn phpdbg_create_var_watchpoint(
        input: *mut ::core::ffi::c_char,
        len: size_t,
    ) -> ::core::ffi::c_int;
    fn phpdbg_print_changed_zvals() -> ::core::ffi::c_int;
    fn phpdbg_list_watchpoints();
    fn phpdbg_resolve_op_array_breaks(op_array: *mut zend_op_array);
    fn phpdbg_set_breakpoint_file(
        filename: *const ::core::ffi::c_char,
        path_len: size_t,
        lineno: zend_ulong,
    );
    fn phpdbg_set_breakpoint_symbol(
        func_name: *const ::core::ffi::c_char,
        func_name_len: size_t,
    );
    fn phpdbg_set_breakpoint_method(
        class_name: *const ::core::ffi::c_char,
        func_name: *const ::core::ffi::c_char,
    );
    fn phpdbg_set_breakpoint_opcode(
        opname: *const ::core::ffi::c_char,
        opname_len: size_t,
    );
    fn phpdbg_set_breakpoint_opline(opline: zend_ulong);
    fn phpdbg_set_breakpoint_method_opline(
        class: *const ::core::ffi::c_char,
        method: *const ::core::ffi::c_char,
        opline: zend_ulong,
    );
    fn phpdbg_set_breakpoint_function_opline(
        function: *const ::core::ffi::c_char,
        opline: zend_ulong,
    );
    fn phpdbg_set_breakpoint_file_opline(
        file: *const ::core::ffi::c_char,
        opline: zend_ulong,
    );
    fn phpdbg_set_breakpoint_expression(
        expression: *const ::core::ffi::c_char,
        expression_len: size_t,
    );
    fn phpdbg_find_breakpoint(_: *mut zend_execute_data) -> *mut phpdbg_breakbase_t;
    fn phpdbg_hit_breakpoint(brake: *mut phpdbg_breakbase_t, output: bool);
    fn phpdbg_reset_breakpoints();
    fn phpdbg_clear_breakpoints();
    fn phpdbg_export_breakpoints(handle: *mut FILE);
    fn phpdbg_do_parse(
        stack: *mut phpdbg_param_t,
        input: *mut ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn phpdbg_register_file_handles();
    fn phpdbg_mixed_read(
        fd: ::core::ffi::c_int,
        ptr: *mut ::core::ffi::c_char,
        len: ::core::ffi::c_int,
        tmo: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    static phpdbg_help_commands: [phpdbg_command_t; 0];
    fn phpdbg_do_print_method(param: *const phpdbg_param_t) -> ::core::ffi::c_int;
    fn phpdbg_do_print_func(param: *const phpdbg_param_t) -> ::core::ffi::c_int;
    fn phpdbg_do_print_stack(param: *const phpdbg_param_t) -> ::core::ffi::c_int;
    static phpdbg_print_commands: [phpdbg_command_t; 0];
    fn phpdbg_print_opline(execute_data: *mut zend_execute_data, ignore_flags: bool);
    static phpdbg_break_commands: [phpdbg_command_t; 0];
    static phpdbg_info_commands: [phpdbg_command_t; 0];
    fn phpdbg_do_list_lines(param: *const phpdbg_param_t) -> ::core::ffi::c_int;
    fn phpdbg_do_list_method(param: *const phpdbg_param_t) -> ::core::ffi::c_int;
    fn phpdbg_list_function_byname(_: *const ::core::ffi::c_char, _: size_t);
    fn phpdbg_list_file(
        _: *mut zend_string,
        _: uint32_t,
        _: ::core::ffi::c_int,
        _: uint32_t,
    );
    static phpdbg_list_commands: [phpdbg_command_t; 0];
    static mut phpdbg_globals: zend_phpdbg_globals;
    static mut phpdbg_startup_run: ::core::ffi::c_int;
    fn phpdbg_do_help(param: *const phpdbg_param_t) -> ::core::ffi::c_int;
    static phpdbg_set_commands: [phpdbg_command_t; 0];
    fn phpdbg_compile_stackframe(_: *mut zend_execute_data) -> *mut zend_string;
    fn phpdbg_restore_frame();
    fn phpdbg_switch_frame(_: ::core::ffi::c_int);
    fn phpdbg_dump_backtrace(_: size_t);
    fn phpdbg_open_generator_frame(_: *mut zend_generator);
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
pub type __pid_t = ::core::ffi::c_int;
pub type __clock_t = ::core::ffi::c_long;
pub type __time_t = ::core::ffi::c_long;
pub type __blksize_t = ::core::ffi::c_long;
pub type __blkcnt_t = ::core::ffi::c_long;
pub type __ssize_t = ::core::ffi::c_long;
pub type __syscall_slong_t = ::core::ffi::c_long;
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
pub type ssize_t = __ssize_t;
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
pub type pthread_t = ::core::ffi::c_ulong;
pub type uint8_t = __uint8_t;
pub type uint16_t = __uint16_t;
pub type uint32_t = __uint32_t;
pub type uint64_t = __uint64_t;
pub type uintptr_t = usize;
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
pub type zend_mm_heap = _zend_mm_heap;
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
pub type llist_apply_func_t = Option<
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
pub type zend_stream_fsizer_t = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void) -> size_t,
>;
pub type zend_stream_reader_t = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        *mut ::core::ffi::c_char,
        size_t,
    ) -> ssize_t,
>;
pub type zend_stream_closer_t = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void) -> (),
>;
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
    pub handle: C2RustUnnamed_15,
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
pub union C2RustUnnamed_15 {
    pub fp: *mut FILE,
    pub stream: zend_stream,
}
pub type zend_file_handle = _zend_file_handle;
pub type zend_stat_t = stat;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct smart_str {
    pub s: *mut zend_string,
    pub a: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct siginfo_t {
    pub si_signo: ::core::ffi::c_int,
    pub si_errno: ::core::ffi::c_int,
    pub si_code: ::core::ffi::c_int,
    pub __pad0: ::core::ffi::c_int,
    pub _sifields: C2RustUnnamed_16,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_16 {
    pub _pad: [::core::ffi::c_int; 28],
    pub _kill: C2RustUnnamed_25,
    pub _timer: C2RustUnnamed_24,
    pub _rt: C2RustUnnamed_23,
    pub _sigchld: C2RustUnnamed_22,
    pub _sigfault: C2RustUnnamed_19,
    pub _sigpoll: C2RustUnnamed_18,
    pub _sigsys: C2RustUnnamed_17,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_17 {
    pub _call_addr: *mut ::core::ffi::c_void,
    pub _syscall: ::core::ffi::c_int,
    pub _arch: ::core::ffi::c_uint,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_18 {
    pub si_band: ::core::ffi::c_long,
    pub si_fd: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_19 {
    pub si_addr: *mut ::core::ffi::c_void,
    pub si_addr_lsb: ::core::ffi::c_short,
    pub _bounds: C2RustUnnamed_20,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_20 {
    pub _addr_bnd: C2RustUnnamed_21,
    pub _pkey: __uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_21 {
    pub _lower: *mut ::core::ffi::c_void,
    pub _upper: *mut ::core::ffi::c_void,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_22 {
    pub si_pid: __pid_t,
    pub si_uid: __uid_t,
    pub si_status: ::core::ffi::c_int,
    pub si_utime: __clock_t,
    pub si_stime: __clock_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_23 {
    pub si_pid: __pid_t,
    pub si_uid: __uid_t,
    pub si_sigval: __sigval_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_24 {
    pub si_tid: ::core::ffi::c_int,
    pub si_overrun: ::core::ffi::c_int,
    pub si_sigval: __sigval_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_25 {
    pub si_pid: __pid_t,
    pub si_uid: __uid_t,
}
pub type __sighandler_t = Option<unsafe extern "C" fn(::core::ffi::c_int) -> ()>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sigaction {
    pub __sigaction_handler: C2RustUnnamed_26,
    pub sa_mask: __sigset_t,
    pub sa_flags: ::core::ffi::c_int,
    pub sa_restorer: Option<unsafe extern "C" fn() -> ()>,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_26 {
    pub sa_handler: __sighandler_t,
    pub sa_sigaction: Option<
        unsafe extern "C" fn(
            ::core::ffi::c_int,
            *mut siginfo_t,
            *mut ::core::ffi::c_void,
        ) -> (),
    >,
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
pub type _zend_compile_position = ::core::ffi::c_uint;
pub const ZEND_COMPILE_POSITION_AFTER_OPEN_TAG: _zend_compile_position = 2;
pub const ZEND_COMPILE_POSITION_AT_OPEN_TAG: _zend_compile_position = 1;
pub const ZEND_COMPILE_POSITION_AT_SHEBANG: _zend_compile_position = 0;
pub type zend_compile_position = _zend_compile_position;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_generator_node {
    pub parent: *mut zend_generator,
    pub children: uint32_t,
    pub child: C2RustUnnamed_28,
    pub ptr: C2RustUnnamed_27,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_27 {
    pub leaf: *mut zend_generator,
    pub root: *mut zend_generator,
}
pub type zend_generator = _zend_generator;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_generator {
    pub std: zend_object,
    pub execute_data: *mut zend_execute_data,
    pub frozen_call_stack: *mut zend_execute_data,
    pub value: zval,
    pub key: zval,
    pub retval: zval,
    pub send_target: *mut zval,
    pub largest_used_integer_key: zend_long,
    pub values: zval,
    pub node: zend_generator_node,
    pub execute_fake: zend_execute_data,
    pub func: *mut zend_function,
    pub flags: uint8_t,
}
pub type zend_generator_node = _zend_generator_node;
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_28 {
    pub ht: *mut HashTable,
    pub single: *mut zend_generator,
}
pub type C2RustUnnamed_29 = ::core::ffi::c_uint;
pub const _ISalnum: C2RustUnnamed_29 = 8;
pub const _ISpunct: C2RustUnnamed_29 = 4;
pub const _IScntrl: C2RustUnnamed_29 = 2;
pub const _ISblank: C2RustUnnamed_29 = 1;
pub const _ISgraph: C2RustUnnamed_29 = 32768;
pub const _ISprint: C2RustUnnamed_29 = 16384;
pub const _ISspace: C2RustUnnamed_29 = 8192;
pub const _ISxdigit: C2RustUnnamed_29 = 4096;
pub const _ISdigit: C2RustUnnamed_29 = 2048;
pub const _ISalpha: C2RustUnnamed_29 = 1024;
pub const _ISlower: C2RustUnnamed_29 = 512;
pub const _ISupper: C2RustUnnamed_29 = 256;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_output_buffer {
    pub data: *mut ::core::ffi::c_char,
    pub size: size_t,
    pub used: size_t,
    pub free__reserved: [u8; 4],
    pub c2rust_padding: [u8; 4],
}
// Hand-written bitfield accessors (round 549, after round 514): c2rust-bitfields derive dropped, layout mirrors C.
impl _php_output_buffer {
    pub fn free(&self) -> u32 {
        ((u32::from_le_bytes(self.free__reserved) >> 0) & 1) as u32
    }
    pub fn set_free(&mut self, value: u32) {
        let value = value as u32;
        let mut bits = u32::from_le_bytes(self.free__reserved);
        bits = (bits & !(1 << 0)) | ((value & 1) << 0);
        self.free__reserved = bits.to_le_bytes();
    }
    pub fn _reserved(&self) -> u32 {
        ((u32::from_le_bytes(self.free__reserved) >> 1) & 2147483647) as u32
    }
    pub fn set__reserved(&mut self, value: u32) {
        let value = value as u32;
        let mut bits = u32::from_le_bytes(self.free__reserved);
        bits = (bits & !(2147483647 << 1)) | ((value & 2147483647) << 1);
        self.free__reserved = bits.to_le_bytes();
    }
}
pub type php_output_buffer = _php_output_buffer;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_output_context {
    pub op: ::core::ffi::c_int,
    pub in_0: php_output_buffer,
    pub out: php_output_buffer,
}
pub type php_output_context = _php_output_context;
pub type php_output_handler_context_func_t = Option<
    unsafe extern "C" fn(
        *mut *mut ::core::ffi::c_void,
        *mut php_output_context,
    ) -> zend_result,
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_output_handler {
    pub name: *mut zend_string,
    pub flags: ::core::ffi::c_int,
    pub level: ::core::ffi::c_int,
    pub size: size_t,
    pub buffer: php_output_buffer,
    pub opaq: *mut ::core::ffi::c_void,
    pub dtor: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
    pub func: C2RustUnnamed_30,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_30 {
    pub user: *mut php_output_handler_user_func_t,
    pub internal: php_output_handler_context_func_t,
}
pub type php_output_handler_user_func_t = _php_output_handler_user_func_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_output_handler_user_func_t {
    pub fci: zend_fcall_info,
    pub fcc: zend_fcall_info_cache,
    pub zoh: zval,
}
pub type php_output_handler = _php_output_handler;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_output_globals {
    pub handlers: zend_stack,
    pub active: *mut php_output_handler,
    pub running: *mut php_output_handler,
    pub output_start_filename: *mut zend_string,
    pub output_start_lineno: ::core::ffi::c_int,
    pub flags: ::core::ffi::c_int,
}
pub type zend_output_globals = _zend_output_globals;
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
    pub is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error: [u8; 2],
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
// Hand-written bitfield accessors (round 549, after round 514): c2rust-bitfields derive dropped, layout mirrors C.
impl _php_stream {
    pub fn is_persistent(&self) -> u16 {
        ((u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 0) & 1) as u16
    }
    pub fn set_is_persistent(&mut self, value: u16) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 0)) | ((value & 1) << 0);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn in_free(&self) -> u16 {
        ((u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 1) & 3) as u16
    }
    pub fn set_in_free(&mut self, value: u16) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(3 << 1)) | ((value & 3) << 1);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn eof(&self) -> u16 {
        ((u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 3) & 1) as u16
    }
    pub fn set_eof(&mut self, value: u16) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 3)) | ((value & 1) << 3);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn __exposed(&self) -> u16 {
        ((u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 4) & 1) as u16
    }
    pub fn set___exposed(&mut self, value: u16) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 4)) | ((value & 1) << 4);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn fclose_stdiocast(&self) -> u16 {
        ((u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 5) & 3) as u16
    }
    pub fn set_fclose_stdiocast(&mut self, value: u16) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(3 << 5)) | ((value & 3) << 5);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn has_buffered_data(&self) -> u16 {
        ((u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 7) & 1) as u16
    }
    pub fn set_has_buffered_data(&mut self, value: u16) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 7)) | ((value & 1) << 7);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn fclose_stdiocast_flush_in_progress(&self) -> u16 {
        ((u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 8) & 1) as u16
    }
    pub fn set_fclose_stdiocast_flush_in_progress(&mut self, value: u16) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 8)) | ((value & 1) << 8);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn fatal_error(&self) -> u16 {
        ((u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 9) & 1) as u16
    }
    pub fn set_fatal_error(&mut self, value: u16) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 9)) | ((value & 1) << 9);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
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
        unsafe extern "C" fn(
            *mut php_stream_wrapper,
            *mut php_stream,
        ) -> ::core::ffi::c_int,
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
        unsafe extern "C" fn(
            *mut php_stream,
            *const ::core::ffi::c_char,
            size_t,
        ) -> ssize_t,
    >,
    pub read: Option<
        unsafe extern "C" fn(
            *mut php_stream,
            *mut ::core::ffi::c_char,
            size_t,
        ) -> ssize_t,
    >,
    pub close: Option<
        unsafe extern "C" fn(*mut php_stream, ::core::ffi::c_int) -> ::core::ffi::c_int,
    >,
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
        unsafe extern "C" fn(
            *mut php_stream,
            *mut php_stream_statbuf,
        ) -> ::core::ffi::c_int,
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sapi_headers_struct {
    pub headers: zend_llist,
    pub http_response_code: ::core::ffi::c_int,
    pub send_default_content_type: ::core::ffi::c_uchar,
    pub mimetype: *mut ::core::ffi::c_char,
    pub http_status_line: *mut ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _sapi_post_entry {
    pub content_type: *mut ::core::ffi::c_char,
    pub content_type_len: uint32_t,
    pub post_reader: Option<unsafe extern "C" fn() -> ()>,
    pub post_handler: Option<
        unsafe extern "C" fn(*mut ::core::ffi::c_char, *mut ::core::ffi::c_void) -> (),
    >,
}
pub type sapi_post_entry = _sapi_post_entry;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sapi_request_parse_body_context {
    pub throw_exceptions: bool,
    pub options_cache: [C2RustUnnamed_31; 5],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_31 {
    pub set: bool,
    pub value: zend_long,
}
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
pub type sapi_globals_struct = _sapi_globals_struct;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_extension_version_info {
    pub zend_extension_api_no: ::core::ffi::c_int,
    pub build_id: *const ::core::ffi::c_char,
}
pub type zend_extension_version_info = _zend_extension_version_info;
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
    pub api_no_check: Option<
        unsafe extern "C" fn(::core::ffi::c_int) -> ::core::ffi::c_int,
    >,
    pub build_id_check: Option<
        unsafe extern "C" fn(*const ::core::ffi::c_char) -> ::core::ffi::c_int,
    >,
    pub op_array_persist_calc: op_array_persist_calc_func_t,
    pub op_array_persist: op_array_persist_func_t,
    pub reserved5: *mut ::core::ffi::c_void,
    pub reserved6: *mut ::core::ffi::c_void,
    pub reserved7: *mut ::core::ffi::c_void,
    pub reserved8: *mut ::core::ffi::c_void,
    pub handle: *mut ::core::ffi::c_void,
    pub resource_number: ::core::ffi::c_int,
}
pub type op_array_persist_func_t = Option<
    unsafe extern "C" fn(*mut zend_op_array, *mut ::core::ffi::c_void) -> size_t,
>;
pub type op_array_persist_calc_func_t = Option<
    unsafe extern "C" fn(*mut zend_op_array) -> size_t,
>;
pub type op_array_dtor_func_t = Option<unsafe extern "C" fn(*mut zend_op_array) -> ()>;
pub type op_array_ctor_func_t = Option<unsafe extern "C" fn(*mut zend_op_array) -> ()>;
pub type fcall_end_handler_func_t = Option<
    unsafe extern "C" fn(*mut zend_execute_data) -> (),
>;
pub type fcall_begin_handler_func_t = Option<
    unsafe extern "C" fn(*mut zend_execute_data) -> (),
>;
pub type statement_handler_func_t = Option<
    unsafe extern "C" fn(*mut zend_execute_data) -> (),
>;
pub type op_array_handler_func_t = Option<
    unsafe extern "C" fn(*mut zend_op_array) -> (),
>;
pub type message_handler_func_t = Option<
    unsafe extern "C" fn(::core::ffi::c_int, *mut ::core::ffi::c_void) -> (),
>;
pub type deactivate_func_t = Option<unsafe extern "C" fn() -> ()>;
pub type activate_func_t = Option<unsafe extern "C" fn() -> ()>;
pub type shutdown_func_t = Option<unsafe extern "C" fn(*mut zend_extension) -> ()>;
pub type zend_extension = _zend_extension;
pub type startup_func_t = Option<
    unsafe extern "C" fn(*mut zend_extension) -> ::core::ffi::c_int,
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct phpdbg_signal_safe_mem {
    pub mem: *mut ::core::ffi::c_char,
    pub allocated: bool,
    pub heap: *mut zend_mm_heap,
    pub old_heap: *mut zend_mm_heap,
}
pub type C2RustUnnamed_32 = ::core::ffi::c_uint;
pub const P_LOG: C2RustUnnamed_32 = 7;
pub const P_STDERR: C2RustUnnamed_32 = 6;
pub const P_STDOUT: C2RustUnnamed_32 = 5;
pub const P_WRITE: C2RustUnnamed_32 = 4;
pub const P_WRITELN: C2RustUnnamed_32 = 3;
pub const P_NOTICE: C2RustUnnamed_32 = 2;
pub const P_ERROR: C2RustUnnamed_32 = 1;
pub type phpdbg_param_type = ::core::ffi::c_uint;
pub const RUN_PARAM: phpdbg_param_type = 15;
pub const ORIG_PARAM: phpdbg_param_type = 14;
pub const OP_PARAM: phpdbg_param_type = 13;
pub const COND_PARAM: phpdbg_param_type = 12;
pub const SHELL_PARAM: phpdbg_param_type = 11;
pub const EVAL_PARAM: phpdbg_param_type = 10;
pub const STACK_PARAM: phpdbg_param_type = 9;
pub const NUMERIC_METHOD_PARAM: phpdbg_param_type = 8;
pub const NUMERIC_FUNCTION_PARAM: phpdbg_param_type = 7;
pub const NUMERIC_PARAM: phpdbg_param_type = 6;
pub const STR_PARAM: phpdbg_param_type = 5;
pub const METHOD_PARAM: phpdbg_param_type = 4;
pub const NUMERIC_FILE_PARAM: phpdbg_param_type = 3;
pub const FILE_PARAM: phpdbg_param_type = 2;
pub const ADDR_PARAM: phpdbg_param_type = 1;
pub const EMPTY_PARAM: phpdbg_param_type = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _phpdbg_param {
    pub type_0: phpdbg_param_type,
    pub num: zend_long,
    pub addr: zend_ulong,
    pub file: C2RustUnnamed_34,
    pub method: C2RustUnnamed_33,
    pub str_0: *mut ::core::ffi::c_char,
    pub len: size_t,
    pub next: *mut phpdbg_param_t,
    pub top: *mut phpdbg_param_t,
}
pub type phpdbg_param_t = _phpdbg_param;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_33 {
    pub class: *mut ::core::ffi::c_char,
    pub name: *mut ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_34 {
    pub name: *mut ::core::ffi::c_char,
    pub line: zend_ulong,
}
pub type phpdbg_command_handler_t = Option<
    unsafe extern "C" fn(*const phpdbg_param_t) -> ::core::ffi::c_int,
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _phpdbg_command_t {
    pub name: *const ::core::ffi::c_char,
    pub name_len: size_t,
    pub tip: *const ::core::ffi::c_char,
    pub tip_len: size_t,
    pub alias: ::core::ffi::c_char,
    pub handler: phpdbg_command_handler_t,
    pub subs: *const phpdbg_command_t,
    pub args: *mut ::core::ffi::c_char,
    pub parent: *const phpdbg_command_t,
    pub flags: bool,
}
pub type phpdbg_command_t = _phpdbg_command_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct phpdbg_frame_t {
    pub num: ::core::ffi::c_int,
    pub generator: *mut zend_generator,
    pub execute_data: *mut zend_execute_data,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct phpdbg_lexer_data {
    pub len: ::core::ffi::c_uint,
    pub text: *mut ::core::ffi::c_uchar,
    pub cursor: *mut ::core::ffi::c_uchar,
    pub marker: *mut ::core::ffi::c_uchar,
    pub ctxmarker: *mut ::core::ffi::c_uchar,
    pub state: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _phpdbg_color_t {
    pub name: *mut ::core::ffi::c_char,
    pub name_length: size_t,
    pub code: [::core::ffi::c_char; 12],
}
pub type phpdbg_color_t = _phpdbg_color_t;
pub type phpdbg_parse_var_func = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_char,
        size_t,
        *mut ::core::ffi::c_char,
        size_t,
        *mut HashTable,
        *mut zval,
    ) -> ::core::ffi::c_int,
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct phpdbg_btree_result {
    pub idx: zend_ulong,
    pub ptr: *mut ::core::ffi::c_void,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union _phpdbg_btree_branch {
    pub branches: [*mut phpdbg_btree_branch; 2],
    pub result: phpdbg_btree_result,
}
pub type phpdbg_btree_branch = _phpdbg_btree_branch;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct phpdbg_btree {
    pub count: zend_ulong,
    pub depth: zend_ulong,
    pub persistent: bool,
    pub branch: *mut phpdbg_btree_branch,
}
pub type phpdbg_watchtype = ::core::ffi::c_uint;
pub const WATCH_ON_BUCKET: phpdbg_watchtype = 5;
pub const WATCH_ON_HASHDATA: phpdbg_watchtype = 4;
pub const WATCH_ON_STR: phpdbg_watchtype = 3;
pub const WATCH_ON_REFCOUNTED: phpdbg_watchtype = 2;
pub const WATCH_ON_HASHTABLE: phpdbg_watchtype = 1;
pub const WATCH_ON_ZVAL: phpdbg_watchtype = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _phpdbg_watch_collision {
    pub ref_0: phpdbg_watchpoint_t,
    pub reference: phpdbg_watchpoint_t,
    pub parents: HashTable,
}
pub type phpdbg_watchpoint_t = _phpdbg_watchpoint_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _phpdbg_watchpoint_t {
    pub addr: C2RustUnnamed_36,
    pub size: size_t,
    pub type_0: phpdbg_watchtype,
    pub ref_0: *mut zend_refcounted,
    pub elements: HashTable,
    pub coll: *mut phpdbg_watch_collision,
    pub backup: C2RustUnnamed_35,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_35 {
    pub zv: zval,
    pub bucket: Bucket,
    pub ref_0: zend_refcounted,
    pub ht: HashTable,
    pub str_0: *mut zend_string,
}
pub type phpdbg_watch_collision = _phpdbg_watch_collision;
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_36 {
    pub zv: *mut zval,
    pub ref_0: *mut zend_refcounted,
    pub bucket: *mut Bucket,
    pub ptr: *mut ::core::ffi::c_void,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _phpdbg_watch_element {
    pub id: uint32_t,
    pub watch: *mut phpdbg_watchpoint_t,
    pub flags: ::core::ffi::c_char,
    pub child: *mut _phpdbg_watch_element,
    pub parent: *mut _phpdbg_watch_element,
    pub child_container: HashTable,
    pub parent_container: *mut HashTable,
    pub name_in_parent: *mut zend_string,
    pub str_0: *mut zend_string,
    pub backup: C2RustUnnamed_37,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_37 {
    pub zv: zval,
    pub ref_0: zend_refcounted,
    pub ht: HashTable,
}
pub type phpdbg_watch_element = _phpdbg_watch_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _phpdbg_breakbase_t {
    pub id: ::core::ffi::c_int,
    pub type_0: uint8_t,
    pub hits: zend_ulong,
    pub disabled: bool,
    pub name: *const ::core::ffi::c_char,
}
pub type phpdbg_breakbase_t = _phpdbg_breakbase_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _phpdbg_oplog_entry {
    pub next: *mut phpdbg_oplog_entry,
    pub function_name: *mut zend_string,
    pub scope: *mut zend_class_entry,
    pub filename: *mut zend_string,
    pub opcodes: *mut zend_op,
    pub op: *mut zend_op,
}
pub type phpdbg_oplog_entry = _phpdbg_oplog_entry;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _phpdbg_oplog_list {
    pub prev: *mut phpdbg_oplog_list,
    pub start: phpdbg_oplog_entry,
}
pub type phpdbg_oplog_list = _phpdbg_oplog_list;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_phpdbg_globals {
    pub bp: [HashTable; 11],
    pub registered: HashTable,
    pub seek: HashTable,
    pub seek_ex: *mut zend_execute_data,
    pub handled_exception: *mut zend_object,
    pub frame: phpdbg_frame_t,
    pub last_line: uint32_t,
    pub cur_command: *mut ::core::ffi::c_char,
    pub lexer: phpdbg_lexer_data,
    pub parser_stack: *mut phpdbg_param_t,
    pub old_sigsegv_signal: sigaction,
    pub watch_userfaultfd: ::core::ffi::c_int,
    pub watch_userfault_thread: pthread_t,
    pub watchpoint_tree: phpdbg_btree,
    pub watch_HashTables: phpdbg_btree,
    pub watch_elements: HashTable,
    pub watch_collisions: HashTable,
    pub watch_recreation: HashTable,
    pub watch_free: HashTable,
    pub watchlist_mem: *mut HashTable,
    pub original_watchlist_mem: *mut HashTable,
    pub watchlist_mem_backup: *mut HashTable,
    pub watchpoint_hit: bool,
    pub original_free_function: Option<
        unsafe extern "C" fn(*mut ::core::ffi::c_void) -> (),
    >,
    pub watch_tmp: *mut phpdbg_watch_element,
    pub exec: *mut ::core::ffi::c_char,
    pub exec_len: size_t,
    pub ops: *mut zend_op_array,
    pub retval: zval,
    pub bp_count: ::core::ffi::c_int,
    pub vmret: ::core::ffi::c_int,
    pub in_execution: bool,
    pub unclean_eval: bool,
    pub compile_file: Option<
        unsafe extern "C" fn(
            *mut zend_file_handle,
            ::core::ffi::c_int,
        ) -> *mut zend_op_array,
    >,
    pub init_compile_file: Option<
        unsafe extern "C" fn(
            *mut zend_file_handle,
            ::core::ffi::c_int,
        ) -> *mut zend_op_array,
    >,
    pub compile_string: Option<
        unsafe extern "C" fn(
            *mut zend_string,
            *const ::core::ffi::c_char,
            zend_compile_position,
        ) -> *mut zend_op_array,
    >,
    pub file_sources: HashTable,
    pub oplog_arena: *mut zend_arena,
    pub oplog_list: *mut phpdbg_oplog_list,
    pub oplog_cur: *mut phpdbg_oplog_entry,
    pub io: [C2RustUnnamed_39; 3],
    pub php_stdiop_write: Option<
        unsafe extern "C" fn(
            *mut php_stream,
            *const ::core::ffi::c_char,
            size_t,
        ) -> ssize_t,
    >,
    pub err_buf: C2RustUnnamed_38,
    pub req_id: zend_ulong,
    pub prompt: [*mut ::core::ffi::c_char; 2],
    pub colors: [*const phpdbg_color_t; 3],
    pub buffer: *mut ::core::ffi::c_char,
    pub last_was_newline: bool,
    pub stdin_file: *mut FILE,
    pub orig_url_wrap_php: *const php_stream_wrapper,
    pub input_buffer: [::core::ffi::c_char; 500],
    pub input_buflen: ::core::ffi::c_int,
    pub sigsafe_mem: phpdbg_signal_safe_mem,
    pub sigsegv_bailout: *mut sigjmp_buf,
    pub flags: uint64_t,
    pub sapi_name_ptr: *mut ::core::ffi::c_char,
    pub lines: zend_ulong,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_38 {
    pub active: bool,
    pub type_0: ::core::ffi::c_int,
    pub fd: ::core::ffi::c_int,
    pub msg: *mut ::core::ffi::c_char,
    pub msglen: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_39 {
    pub fd: ::core::ffi::c_int,
}
pub type zend_phpdbg_globals = _zend_phpdbg_globals;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct phpdbg_file_source {
    pub buf: *mut ::core::ffi::c_char,
    pub len: size_t,
    pub op_array: zend_op_array,
    pub lines: uint32_t,
    pub line: [uint32_t; 1],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct phpdbg_init_state {
    pub line: ::core::ffi::c_int,
    pub in_code: bool,
    pub code: *mut ::core::ffi::c_char,
    pub code_len: size_t,
    pub init_file: *const ::core::ffi::c_char,
}
pub const RTLD_LAZY: ::core::ffi::c_int = 0x1 as ::core::ffi::c_int;
pub const RTLD_GLOBAL: ::core::ffi::c_int = 0x100 as ::core::ffi::c_int;
pub const PHP_RTLD_MODE: ::core::ffi::c_int = RTLD_LAZY;
pub const IS_UNDEF: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const IS_PTR: ::core::ffi::c_int = 13 as ::core::ffi::c_int;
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
unsafe extern "C" fn zend_gc_delref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_sub(1);
    return (*p).refcount;
}
#[inline(always)]
unsafe extern "C" fn zval_refcount_p(mut pz: *const zval) -> uint32_t {
    return zend_gc_refcount(&raw mut (*(*pz).value.counted).gc);
}
#[inline(always)]
unsafe extern "C" fn zval_delref_p(mut pz: *mut zval) -> uint32_t {
    return zend_gc_delref(&raw mut (*(*pz).value.counted).gc);
}
pub const ZEND_CALL_HAS_SYMBOL_TABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 20 as ::core::ffi::c_int;
pub const ZEND_INTERNAL_FUNCTION: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_USER_FUNCTION: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const ZEND_INCLUDE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_int;
pub const ZEND_DO_FCALL: ::core::ffi::c_int = 60 as ::core::ffi::c_int;
pub const ZEND_RETURN: ::core::ffi::c_int = 62 as ::core::ffi::c_int;
pub const ZEND_CATCH: ::core::ffi::c_int = 107 as ::core::ffi::c_int;
pub const ZEND_DO_UCALL: ::core::ffi::c_int = 130 as ::core::ffi::c_int;
pub const ZEND_DO_FCALL_BY_NAME: ::core::ffi::c_int = 131 as ::core::ffi::c_int;
pub const ZEND_HANDLE_EXCEPTION: ::core::ffi::c_int = 149 as ::core::ffi::c_int;
pub const ZEND_YIELD: ::core::ffi::c_int = 160 as ::core::ffi::c_int;
pub const ZEND_GENERATOR_RETURN: ::core::ffi::c_int = 161 as ::core::ffi::c_int;
pub const ZEND_FAST_RET: ::core::ffi::c_int = 163 as ::core::ffi::c_int;
pub const ZEND_YIELD_FROM: ::core::ffi::c_int = 166 as ::core::ffi::c_int;
pub const MODULE_PERSISTENT: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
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
pub const HASH_NOMEM: *mut zval = -(1 as ::core::ffi::c_int) as *mut zval;
#[inline(always)]
unsafe extern "C" fn zend_hash_str_exists(
    mut ht: *const HashTable,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
) -> bool {
    return !zend_hash_str_find(ht, str, len).is_null();
}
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
unsafe extern "C" fn zend_hash_str_update_ptr(
    mut ht: *mut HashTable,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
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
    zv = zend_hash_str_update(ht, str, len, &raw mut tmp);
    return (*zv).value.ptr;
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
unsafe extern "C" fn zend_unwrap_reference(mut op: *mut zval) {
    if zval_refcount_p(op) == 1 as uint32_t {
        let mut _z: *mut zval = op;
        let mut ref_0: *mut zend_reference = ::core::ptr::null_mut::<zend_reference>();
        ref_0 = (*_z).value.ref_0;
        let mut _z1: *mut zval = _z;
        let mut _z2: *const zval = &raw mut (*ref_0).val;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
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
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 1024 as usize
            {
                _efree_1024(ref_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 1280 as usize
            {
                _efree_1280(ref_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 1536 as usize
            {
                _efree_1536(ref_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 1792 as usize
            {
                _efree_1792(ref_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 2048 as usize
            {
                _efree_2048(ref_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 2560 as usize
            {
                _efree_2560(ref_0 as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_reference>() as usize <= 3072 as usize
            {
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
    } else {
        zval_delref_p(op as *mut zval);
        let mut _z1_0: *mut zval = op;
        let mut _z2_0: *const zval = &raw mut (*(*op).value.ref_0).val;
        let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
        let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
        (*_z1_0).value.counted = _gc_0;
        (*_z1_0).u1.type_info = _t_0;
        if php_zend_type_core::flags_any_set(_t_0, Z_TYPE_FLAGS_MASK as uint32_t) {
            zend_gc_addref(&raw mut (*_gc_0).gc);
        }
    };
}
pub const OBJ_BUCKET_INVALID: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_int;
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
#[inline(always)]
unsafe extern "C" fn zend_call_stack_overflowed(
    mut stack_limit: *mut ::core::ffi::c_void,
) -> bool {
    return zend_call_stack_position() as uintptr_t <= stack_limit as uintptr_t;
}
static mut ZEND_GENERATOR_CURRENTLY_RUNNING: uint8_t = 0x1 as uint8_t;
#[inline(always)]
unsafe extern "C" fn zend_generator_get_current(
    mut generator: *mut zend_generator,
) -> *mut zend_generator {
    if php_zend_type_core::ptr_is_absent((*generator).node.parent.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        return generator;
    }
    let mut root: *mut zend_generator = (*generator).node.ptr.root;
    if php_zend_type_core::ptr_is_absent(root.is_null()) {
        root = zend_generator_update_root(generator);
    }
    if php_zend_type_core::ptr_is_present((*root).execute_data.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return root;
    }
    return zend_generator_update_current(generator);
}
#[inline(always)]
unsafe extern "C" fn smart_str_falloc(
    mut str: *mut smart_str,
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> size_t {
    let mut current_block_11: u64;
    if php_zend_type_core::ptr_is_absent((*str).s.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        current_block_11 = 6592140302793545061;
    } else {
        len = len.wrapping_add((*(*str).s).len);
        if (len >= (*str).a) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            current_block_11 = 6592140302793545061;
        } else {
            current_block_11 = 11050875288958768710;
        }
    }
    match current_block_11 {
        6592140302793545061 => {
            if persistent {
                let mut success: bool = smart_str_frealloc(str, len, fallible);
                if (if 0 != 0 {
                    fallible as ::core::ffi::c_int
                } else {
                    1 as ::core::ffi::c_int
                }) != 0 && !success
                {
                    return -(1 as ::core::ffi::c_int) as size_t;
                }
            } else {
                let mut success_0: bool = smart_str_ferealloc(str, len, fallible);
                if (if 0 != 0 {
                    fallible as ::core::ffi::c_int
                } else {
                    1 as ::core::ffi::c_int
                }) != 0 && !success_0
                {
                    return -(1 as ::core::ffi::c_int) as size_t;
                }
            }
        }
        _ => {}
    }
    return len;
}
#[inline(always)]
unsafe extern "C" fn smart_str_0(mut str: *mut smart_str) {
    if php_zend_type_core::ptr_is_present((*str).s.is_null()) {
        *(&raw mut (*(*str).s).val as *mut ::core::ffi::c_char)
            .offset((*(*str).s).len as isize) = '\0' as i32 as ::core::ffi::c_char;
    }
}
#[inline(always)]
unsafe extern "C" fn smart_str_fappendl_ex(
    mut dest: *mut smart_str,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> bool {
    let mut new_len: size_t = smart_str_falloc(dest, len, persistent, fallible);
    if (if 0 != 0 { fallible as ::core::ffi::c_int } else { 1 as ::core::ffi::c_int })
        != 0 && new_len == -(1 as ::core::ffi::c_int) as size_t
    {
        return false_0 != 0;
    }
    memcpy(
        (&raw mut (*(*dest).s).val as *mut ::core::ffi::c_char)
            .offset((*(*dest).s).len as isize) as *mut ::core::ffi::c_void,
        str as *const ::core::ffi::c_void,
        len,
    );
    (*(*dest).s).len = new_len;
    return true_0 != 0;
}
#[inline(always)]
unsafe extern "C" fn smart_str_appendl_ex(
    mut dest: *mut smart_str,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut persistent: bool,
) {
    smart_str_fappendl_ex(dest, str, len, persistent, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn smart_str_appendl(
    mut dest: *mut smart_str,
    mut src: *const ::core::ffi::c_char,
    mut length: size_t,
) {
    smart_str_appendl_ex(dest, src, length, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn smart_str_appends(
    mut dest: *mut smart_str,
    mut src: *const ::core::ffi::c_char,
) {
    smart_str_appendl_ex(dest, src, strlen(src), false_0 != 0);
}
pub const USE_PATH: ::core::ffi::c_int = 0x1 as ::core::ffi::c_int;
pub const STREAM_OPEN_FOR_INCLUDE: ::core::ffi::c_int = 0x80 as ::core::ffi::c_int;
pub const TRACK_VARS_SERVER: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const DEFAULT_SLASH: ::core::ffi::c_int = '/' as i32;
pub const ZEND_EXTENSION_API_NO: ::core::ffi::c_int = 420250925 as ::core::ffi::c_int;
pub const S_IFREG: ::core::ffi::c_int = __S_IFREG;
pub const S_IFLNK: ::core::ffi::c_int = __S_IFLNK;
pub const PHPDBG_MAX_CMD: ::core::ffi::c_int = 500 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn phpdbg_user_execute_data(
    mut ex: *mut zend_execute_data,
) -> *mut zend_execute_data {
    while php_zend_type_core::ptr_is_absent((*ex).func.is_null())
        || !((*(*ex).func).common.type_0 as ::core::ffi::c_int != ZEND_INTERNAL_FUNCTION)
    {
        ex = (*ex).prev_execute_data as *mut zend_execute_data;
    }
    return ex;
}
pub const PHPDBG_BREAK_FILE: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const PHPDBG_BREAK_SYM: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const PHPDBG_BREAK_OPLINE: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const PHPDBG_BREAK_METHOD: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const PHPDBG_BREAK_COND: ::core::ffi::c_int = 5 as ::core::ffi::c_int;
pub const PHPDBG_BREAK_FUNCTION_OPLINE: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const PHPDBG_BREAK_METHOD_OPLINE: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const PHPDBG_BREAK_FILE_OPLINE: ::core::ffi::c_int = 9 as ::core::ffi::c_int;
pub const PHPDBG_NEXT: ::core::ffi::c_int = 2;
pub const PHPDBG_UNTIL: ::core::ffi::c_int = 3;
pub const PHPDBG_FINISH: ::core::ffi::c_int = 4;
pub const PHPDBG_LEAVE: ::core::ffi::c_int = 5;
pub const PHPDBG_HAS_FILE_BP: ::core::ffi::c_ulonglong = (1 as ::core::ffi::c_ulonglong)
    << 1 as ::core::ffi::c_int;
pub const PHPDBG_HAS_SYM_BP: ::core::ffi::c_ulonglong = (1 as ::core::ffi::c_ulonglong)
    << 3 as ::core::ffi::c_int;
pub const PHPDBG_HAS_OPLINE_BP: ::core::ffi::c_ulonglong = (1
    as ::core::ffi::c_ulonglong) << 4 as ::core::ffi::c_int;
pub const PHPDBG_HAS_METHOD_BP: ::core::ffi::c_ulonglong = (1
    as ::core::ffi::c_ulonglong) << 5 as ::core::ffi::c_int;
pub const PHPDBG_HAS_COND_BP: ::core::ffi::c_ulonglong = (1 as ::core::ffi::c_ulonglong)
    << 6 as ::core::ffi::c_int;
pub const PHPDBG_HAS_OPCODE_BP: ::core::ffi::c_ulonglong = (1
    as ::core::ffi::c_ulonglong) << 7 as ::core::ffi::c_int;
pub const PHPDBG_HAS_FUNCTION_OPLINE_BP: ::core::ffi::c_ulonglong = (1
    as ::core::ffi::c_ulonglong) << 8 as ::core::ffi::c_int;
pub const PHPDBG_HAS_METHOD_OPLINE_BP: ::core::ffi::c_ulonglong = (1
    as ::core::ffi::c_ulonglong) << 9 as ::core::ffi::c_int;
pub const PHPDBG_HAS_FILE_OPLINE_BP: ::core::ffi::c_ulonglong = (1
    as ::core::ffi::c_ulonglong) << 10 as ::core::ffi::c_int;
pub const PHPDBG_IN_COND_BP: ::core::ffi::c_ulonglong = (1 as ::core::ffi::c_ulonglong)
    << 11 as ::core::ffi::c_int;
pub const PHPDBG_IN_EVAL: ::core::ffi::c_ulonglong = (1 as ::core::ffi::c_ulonglong)
    << 12 as ::core::ffi::c_int;
pub const PHPDBG_IS_STEPPING: ::core::ffi::c_ulonglong = (1 as ::core::ffi::c_ulonglong)
    << 13 as ::core::ffi::c_int;
pub const PHPDBG_STEP_OPCODE: ::core::ffi::c_ulonglong = (1 as ::core::ffi::c_ulonglong)
    << 14 as ::core::ffi::c_int;
pub const PHPDBG_IS_QUIET: ::core::ffi::c_ulonglong = (1 as ::core::ffi::c_ulonglong)
    << 15 as ::core::ffi::c_int;
pub const PHPDBG_IS_QUITTING: ::core::ffi::c_ulonglong = (1 as ::core::ffi::c_ulonglong)
    << 16 as ::core::ffi::c_int;
pub const PHPDBG_IS_CLEANING: ::core::ffi::c_ulonglong = (1 as ::core::ffi::c_ulonglong)
    << 18 as ::core::ffi::c_int;
pub const PHPDBG_IS_RUNNING: ::core::ffi::c_ulonglong = (1 as ::core::ffi::c_ulonglong)
    << 19 as ::core::ffi::c_int;
pub const PHPDBG_IN_UNTIL: ::core::ffi::c_ulonglong = (1 as ::core::ffi::c_ulonglong)
    << 20 as ::core::ffi::c_int;
pub const PHPDBG_IN_FINISH: ::core::ffi::c_ulonglong = (1 as ::core::ffi::c_ulonglong)
    << 21 as ::core::ffi::c_int;
pub const PHPDBG_IN_LEAVE: ::core::ffi::c_ulonglong = (1 as ::core::ffi::c_ulonglong)
    << 22 as ::core::ffi::c_int;
pub const PHPDBG_IS_STEPONEVAL: ::core::ffi::c_ulonglong = (1
    as ::core::ffi::c_ulonglong) << 24 as ::core::ffi::c_int;
pub const PHPDBG_IS_INITIALIZING: ::core::ffi::c_ulonglong = (1
    as ::core::ffi::c_ulonglong) << 25 as ::core::ffi::c_int;
pub const PHPDBG_IS_SIGNALED: ::core::ffi::c_ulonglong = (1 as ::core::ffi::c_ulonglong)
    << 26 as ::core::ffi::c_int;
pub const PHPDBG_IS_INTERACTIVE: ::core::ffi::c_ulonglong = (1
    as ::core::ffi::c_ulonglong) << 27 as ::core::ffi::c_int;
pub const PHPDBG_PREVENT_INTERACTIVE: ::core::ffi::c_ulonglong = (1
    as ::core::ffi::c_ulonglong) << 28 as ::core::ffi::c_int;
pub const PHPDBG_IN_SIGNAL_HANDLER: ::core::ffi::c_ulonglong = (1
    as ::core::ffi::c_ulonglong) << 31 as ::core::ffi::c_int;
pub const PHPDBG_SEEK_MASK: ::core::ffi::c_ulonglong = PHPDBG_IN_UNTIL | PHPDBG_IN_FINISH
    | PHPDBG_IN_LEAVE;
pub const PHPDBG_BP_RESOLVE_MASK: ::core::ffi::c_ulonglong = PHPDBG_HAS_FUNCTION_OPLINE_BP
    | PHPDBG_HAS_METHOD_OPLINE_BP | PHPDBG_HAS_FILE_OPLINE_BP;
pub const PHPDBG_BP_MASK: ::core::ffi::c_ulonglong = PHPDBG_HAS_FILE_BP
    | PHPDBG_HAS_SYM_BP | PHPDBG_HAS_METHOD_BP | PHPDBG_HAS_OPLINE_BP
    | PHPDBG_HAS_COND_BP | PHPDBG_HAS_OPCODE_BP | PHPDBG_HAS_FUNCTION_OPLINE_BP
    | PHPDBG_HAS_METHOD_OPLINE_BP | PHPDBG_HAS_FILE_OPLINE_BP;
pub const PHPDBG_IS_STOPPING: ::core::ffi::c_ulonglong = PHPDBG_IS_QUITTING
    | PHPDBG_IS_CLEANING;
pub const PHPDBG_STDIN: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const PHPDBG_STDOUT: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
#[no_mangle]
pub static mut phpdbg_prompt_commands: [phpdbg_command_t; 28] = [_phpdbg_command_t {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    name_len: 0,
    tip: ::core::ptr::null::<::core::ffi::c_char>(),
    tip_len: 0,
    alias: 0,
    handler: None,
    subs: ::core::ptr::null::<phpdbg_command_t>(),
    args: ::core::ptr::null_mut::<::core::ffi::c_char>(),
    parent: ::core::ptr::null::<phpdbg_command_t>(),
    flags: false,
}; 28];
#[inline]
unsafe extern "C" fn phpdbg_call_register(
    mut stack: *mut phpdbg_param_t,
) -> ::core::ffi::c_int {
    let mut name: *mut phpdbg_param_t = ::core::ptr::null_mut::<phpdbg_param_t>();
    if (*stack).type_0 as ::core::ffi::c_uint
        == STACK_PARAM as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        name = (*stack).next;
        if php_zend_type_core::ptr_is_absent(name.is_null())
            || (*name).type_0 as ::core::ffi::c_uint
                != STR_PARAM as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            return FAILURE as ::core::ffi::c_int;
        }
        let mut user_fn: *mut zend_function = zend_hash_str_find_ptr_lc(
            &raw mut phpdbg_globals.registered,
            (*name).str_0,
            (*name).len,
        ) as *mut zend_function;
        if php_zend_type_core::ptr_is_present(user_fn.is_null()) {
            let mut params_ht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
            if php_zend_type_core::ptr_is_present((*name).next.is_null()) {
                let mut next: *mut phpdbg_param_t = (*name).next;
                let mut params: zval = _zval_struct {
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
                let mut __z: *mut zval = &raw mut params;
                (*__z).value.arr = __arr as *mut zend_array;
                (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
                while php_zend_type_core::ptr_is_present(next.is_null()) {
                    let mut buffered: *mut zend_string = ::core::ptr::null_mut::<
                        zend_string,
                    >();
                    match (*next).type_0 as ::core::ffi::c_uint {
                        13 | 12 | 5 => {
                            add_next_index_stringl(
                                &raw mut params,
                                (*next).str_0,
                                (*next).len,
                            );
                        }
                        6 => {
                            add_next_index_long(&raw mut params, (*next).num);
                        }
                        4 => {
                            buffered = zend_strpprintf(
                                0 as size_t,
                                b"%s::%s\0" as *const u8 as *const ::core::ffi::c_char,
                                (*next).method.class,
                                (*next).method.name,
                            );
                            add_next_index_str(&raw mut params, buffered);
                        }
                        8 => {
                            buffered = zend_strpprintf(
                                0 as size_t,
                                b"%s::%s#%ld\0" as *const u8 as *const ::core::ffi::c_char,
                                (*next).method.class,
                                (*next).method.name,
                                (*next).num,
                            );
                            add_next_index_str(&raw mut params, buffered);
                        }
                        7 => {
                            buffered = zend_strpprintf(
                                0 as size_t,
                                b"%s#%ld\0" as *const u8 as *const ::core::ffi::c_char,
                                (*next).str_0,
                                (*next).num,
                            );
                            add_next_index_str(&raw mut params, buffered);
                        }
                        2 => {
                            buffered = zend_strpprintf(
                                0 as size_t,
                                b"%s:%lu\0" as *const u8 as *const ::core::ffi::c_char,
                                (*next).file.name,
                                (*next).file.line,
                            );
                            add_next_index_str(&raw mut params, buffered);
                        }
                        3 => {
                            buffered = zend_strpprintf(
                                0 as size_t,
                                b"%s:#%lu\0" as *const u8 as *const ::core::ffi::c_char,
                                (*next).file.name,
                                (*next).file.line,
                            );
                            add_next_index_str(&raw mut params, buffered);
                        }
                        _ => {}
                    }
                    next = (*next).next;
                }
                params_ht = params.value.arr as *mut HashTable;
            }
            phpdbg_activate_err_buf(0 as ::core::ffi::c_int != 0);
            phpdbg_free_err_buf();
            zend_call_known_function(
                user_fn,
                ::core::ptr::null_mut::<zend_object>(),
                ::core::ptr::null_mut::<zend_class_entry>(),
                ::core::ptr::null_mut::<zval>(),
                0 as uint32_t,
                ::core::ptr::null_mut::<zval>(),
                params_ht,
            );
            phpdbg_out_internal(
                phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                b"\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            if php_zend_type_core::ptr_is_present(params_ht.is_null()) {
                zend_array_destroy(params_ht);
            }
            return SUCCESS as ::core::ffi::c_int;
        }
    }
    return FAILURE as ::core::ffi::c_int;
}
unsafe extern "C" fn phpdbg_line_init(
    mut cmd: *mut ::core::ffi::c_char,
    mut state: *mut phpdbg_init_state,
) {
    let mut cmd_len: size_t = strlen(cmd);
    (*state).line += 1;
    while php_zend_type_core::value_is_positive(cmd_len)
        && *(*__ctype_b_loc())
            .offset(
                *cmd.offset(cmd_len.wrapping_sub(1 as size_t) as isize)
                    as ::core::ffi::c_uchar as ::core::ffi::c_int as isize,
            ) as ::core::ffi::c_int
            & _ISspace as ::core::ffi::c_int as ::core::ffi::c_ushort
                as ::core::ffi::c_int != 0
    {
        cmd_len = cmd_len.wrapping_sub(1);
    }
    *cmd.offset(cmd_len as isize) = '\0' as i32 as ::core::ffi::c_char;
    if php_zend_type_core::value_is_nonzero(*cmd as ::core::ffi::c_int) && php_zend_type_core::value_is_positive(cmd_len)
        && *cmd.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            != '#' as i32
    {
        if cmd_len == 2 as size_t {
            if memcmp(
                cmd as *const ::core::ffi::c_void,
                b"<:\0" as *const u8 as *const ::core::ffi::c_char
                    as *const ::core::ffi::c_void,
                (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) == SUCCESS as ::core::ffi::c_int
            {
                (*state).in_code = 1 as ::core::ffi::c_int != 0;
                return;
            } else if memcmp(
                cmd as *const ::core::ffi::c_void,
                b":>\0" as *const u8 as *const ::core::ffi::c_char
                    as *const ::core::ffi::c_void,
                (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) == SUCCESS as ::core::ffi::c_int
            {
                (*state).in_code = 0 as ::core::ffi::c_int != 0;
                *(*state).code.offset((*state).code_len as isize) = '\0' as i32
                    as ::core::ffi::c_char;
                zend_eval_stringl(
                    (*state).code,
                    (*state).code_len,
                    ::core::ptr::null_mut::<zval>(),
                    b"phpdbginit code\0" as *const u8 as *const ::core::ffi::c_char,
                );
                free((*state).code as *mut ::core::ffi::c_void);
                (*state).code = ::core::ptr::null_mut::<::core::ffi::c_char>();
                return;
            }
        }
        if (*state).in_code {
            if php_zend_type_core::ptr_is_absent((*state).code.is_null()) {
                (*state).code = malloc(cmd_len.wrapping_add(1 as size_t))
                    as *mut ::core::ffi::c_char;
            } else {
                (*state).code = realloc(
                    (*state).code as *mut ::core::ffi::c_void,
                    (*state).code_len.wrapping_add(cmd_len).wrapping_add(1 as size_t),
                ) as *mut ::core::ffi::c_char;
            }
            if php_zend_type_core::ptr_is_present((*state).code.is_null()) {
                memcpy(
                    (*state).code.offset((*state).code_len as isize)
                        as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
                    cmd as *const ::core::ffi::c_void,
                    cmd_len,
                );
                (*state).code_len = (*state).code_len.wrapping_add(cmd_len);
            }
            return;
        }
        let mut __orig_bailout: *mut sigjmp_buf = executor_globals.bailout;
        let mut __bailout: sigjmp_buf = [__jmp_buf_tag {
            __jmpbuf: [0; 8],
            __mask_was_saved: 0,
            __saved_mask: __sigset_t { __val: [0; 16] },
        }; 1];
        executor_globals.bailout = &raw mut __bailout;
        if __sigsetjmp(&raw mut __bailout as *mut __jmp_buf_tag, 0 as ::core::ffi::c_int)
            == 0 as ::core::ffi::c_int
        {
            let mut input: *mut ::core::ffi::c_char = phpdbg_read_input(cmd);
            let mut stack: phpdbg_param_t = _phpdbg_param {
                type_0: EMPTY_PARAM,
                num: 0,
                addr: 0,
                file: C2RustUnnamed_34 {
                    name: ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    line: 0,
                },
                method: C2RustUnnamed_33 {
                    class: ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    name: ::core::ptr::null_mut::<::core::ffi::c_char>(),
                },
                str_0: ::core::ptr::null_mut::<::core::ffi::c_char>(),
                len: 0,
                next: ::core::ptr::null_mut::<phpdbg_param_t>(),
                top: ::core::ptr::null_mut::<phpdbg_param_t>(),
            };
            stack.type_0 = STACK_PARAM;
            stack.addr = 0 as zend_ulong;
            stack.num = 0 as zend_long;
            stack.file.name = ::core::ptr::null_mut::<::core::ffi::c_char>();
            stack.file.line = 0 as zend_ulong;
            stack.method.class = ::core::ptr::null_mut::<::core::ffi::c_char>();
            stack.method.name = ::core::ptr::null_mut::<::core::ffi::c_char>();
            stack.str_0 = ::core::ptr::null_mut::<::core::ffi::c_char>();
            stack.len = 0 as size_t;
            stack.next = ::core::ptr::null_mut::<phpdbg_param_t>();
            stack.top = ::core::ptr::null_mut::<phpdbg_param_t>();
            phpdbg_activate_err_buf(1 as ::core::ffi::c_int != 0);
            if phpdbg_do_parse(&raw mut stack, input) <= 0 as ::core::ffi::c_int {
                match phpdbg_stack_execute(
                    &raw mut stack,
                    1 as ::core::ffi::c_int != 0,
                ) {
                    -1 => {
                        phpdbg_activate_err_buf(0 as ::core::ffi::c_int != 0);
                        if phpdbg_call_register(&raw mut stack)
                            == FAILURE as ::core::ffi::c_int
                        {
                            if php_zend_type_core::ptr_is_present((*state).init_file.is_null()) {
                                phpdbg_output_err_buf(
                                    b"Unrecognized command in %s:%d: %s, %s!\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    (*state).init_file,
                                    (*state).line,
                                    input,
                                    phpdbg_globals.err_buf.msg,
                                );
                            } else {
                                phpdbg_output_err_buf(
                                    b"Unrecognized command on line %d: %s, %s!\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    (*state).line,
                                    input,
                                    phpdbg_globals.err_buf.msg,
                                );
                            }
                        }
                    }
                    _ => {}
                }
            }
            phpdbg_activate_err_buf(0 as ::core::ffi::c_int != 0);
            phpdbg_free_err_buf();
            phpdbg_stack_free(&raw mut stack);
            phpdbg_destroy_input(&raw mut input);
        } else {
            executor_globals.bailout = __orig_bailout;
            phpdbg_globals.flags = (phpdbg_globals.flags as ::core::ffi::c_ulonglong
                & !(PHPDBG_IS_RUNNING | PHPDBG_IS_CLEANING)) as uint64_t;
            if php_zend_type_core::flags_any_set(phpdbg_globals.flags as ::core::ffi::c_ulonglong, PHPDBG_IS_QUITTING)
            {
                _zend_bailout(
                    b"/home/hatch/workspace/php-src/sapi/phpdbg/phpdbg_prompt.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    264 as uint32_t,
                );
            }
        }
        executor_globals.bailout = __orig_bailout;
    }
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_string_init(mut buffer: *mut ::core::ffi::c_char) {
    let mut state: phpdbg_init_state = phpdbg_init_state {
        line: 0 as ::core::ffi::c_int,
        in_code: false,
        code: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        code_len: 0,
        init_file: ::core::ptr::null::<::core::ffi::c_char>(),
    };
    let mut str: *mut ::core::ffi::c_char = strtok(
        buffer,
        b"\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    while php_zend_type_core::ptr_is_present(str.is_null()) {
        phpdbg_line_init(str, &raw mut state);
        str = strtok(
            ::core::ptr::null_mut::<::core::ffi::c_char>(),
            b"\n\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    if php_zend_type_core::ptr_is_present(state.code.is_null()) {
        free(state.code as *mut ::core::ffi::c_void);
    }
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_try_file_init(
    mut init_file: *mut ::core::ffi::c_char,
    mut init_file_len: size_t,
    mut free_init: bool,
) {
    let mut sb: zend_stat_t = stat {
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
    if php_zend_type_core::ptr_is_present(init_file.is_null()) && stat(init_file, &raw mut sb) != -(1 as ::core::ffi::c_int)
    {
        let mut fp: *mut FILE = fopen(
            init_file,
            b"r\0" as *const u8 as *const ::core::ffi::c_char,
        ) as *mut FILE;
        if php_zend_type_core::ptr_is_present(fp.is_null()) {
            let mut cmd: [::core::ffi::c_char; 500] = [0; 500];
            let mut state: phpdbg_init_state = phpdbg_init_state {
                line: 0 as ::core::ffi::c_int,
                in_code: false,
                code: ::core::ptr::null_mut::<::core::ffi::c_char>(),
                code_len: 0,
                init_file: ::core::ptr::null::<::core::ffi::c_char>(),
            };
            state.init_file = init_file;
            while !fgets(&raw mut cmd as *mut ::core::ffi::c_char, PHPDBG_MAX_CMD, fp)
                .is_null()
            {
                phpdbg_line_init(
                    &raw mut cmd as *mut ::core::ffi::c_char,
                    &raw mut state,
                );
            }
            if php_zend_type_core::ptr_is_present(state.code.is_null()) {
                free(state.code as *mut ::core::ffi::c_void);
            }
            fclose(fp);
        } else {
            phpdbg_print(
                P_ERROR as ::core::ffi::c_int,
                phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                b"Failed to open %s for initialization\0" as *const u8
                    as *const ::core::ffi::c_char,
                init_file,
            );
        }
        if free_init {
            free(init_file as *mut ::core::ffi::c_void);
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_init(
    mut init_file: *mut ::core::ffi::c_char,
    mut init_file_len: size_t,
    mut use_default: bool,
) {
    if php_zend_type_core::ptr_is_present(init_file.is_null()) {
        phpdbg_try_file_init(init_file, init_file_len, 1 as ::core::ffi::c_int != 0);
    } else if use_default {
        let mut scan_dir: *mut ::core::ffi::c_char = getenv(
            b"PHP_INI_SCAN_DIR\0" as *const u8 as *const ::core::ffi::c_char,
        );
        let mut sys_ini: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        let mut i: ::core::ffi::c_int = 0;
        let mut sys_ini_length: size_t = asprintf(
            &raw mut sys_ini,
            b"%s/.phpdbginit\0" as *const u8 as *const ::core::ffi::c_char,
            PHP_CONFIG_FILE_PATH.as_ptr(),
        ) as size_t;
        phpdbg_try_file_init(sys_ini, sys_ini_length, 0 as ::core::ffi::c_int != 0);
        free(sys_ini as *mut ::core::ffi::c_void);
        if php_zend_type_core::ptr_is_absent(scan_dir.is_null()) {
            scan_dir = PHP_CONFIG_FILE_SCAN_DIR.as_ptr() as *mut ::core::ffi::c_char;
        }
        while php_zend_type_core::value_is_nonzero(*scan_dir as ::core::ffi::c_int) {
            i = 0 as ::core::ffi::c_int;
            while *scan_dir.offset(i as isize) as ::core::ffi::c_int != ':' as i32 {
                let fresh0 = i;
                i = i + 1;
                if !(*scan_dir.offset(fresh0 as isize) as ::core::ffi::c_int
                    == 0 as ::core::ffi::c_int)
                {
                    continue;
                }
                i = -(1 as ::core::ffi::c_int);
                break;
            }
            if i != -(1 as ::core::ffi::c_int) {
                *scan_dir.offset(i as isize) = 0 as ::core::ffi::c_char;
            }
            ({
                let mut __x: ::core::ffi::c_int = asprintf(
                    &raw mut init_file,
                    b"%s/%s\0" as *const u8 as *const ::core::ffi::c_char,
                    scan_dir,
                    b".phpdbginit\0" as *const u8 as *const ::core::ffi::c_char,
                ) as ::core::ffi::c_int;
            });
            phpdbg_try_file_init(init_file, init_file_len, 0 as ::core::ffi::c_int != 0);
            free(init_file as *mut ::core::ffi::c_void);
            if i == -(1 as ::core::ffi::c_int) {
                break;
            }
            scan_dir = scan_dir.offset((i + 1 as ::core::ffi::c_int) as isize);
        }
        phpdbg_try_file_init(
            b".phpdbginit\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
                .wrapping_sub(1 as size_t),
            0 as ::core::ffi::c_int != 0,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_clean(mut full: bool, mut resubmit: bool) {
    if php_zend_type_core::ptr_is_present(phpdbg_globals.ops.is_null()) {
        destroy_op_array(phpdbg_globals.ops);
        _efree(phpdbg_globals.ops as *mut ::core::ffi::c_void);
        phpdbg_globals.ops = ::core::ptr::null_mut::<zend_op_array>();
    }
    if !resubmit && php_zend_type_core::ptr_is_present(phpdbg_globals.cur_command.is_null()) {
        free(phpdbg_globals.cur_command as *mut ::core::ffi::c_void);
        phpdbg_globals.cur_command = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    if full {
        phpdbg_globals.flags = (phpdbg_globals.flags as ::core::ffi::c_ulonglong
            | PHPDBG_IS_CLEANING) as uint64_t;
    }
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_do_exec(
    mut param: *const phpdbg_param_t,
) -> ::core::ffi::c_int {
    let mut sb: zend_stat_t = stat {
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
    if stat((*param).str_0, &raw mut sb) != FAILURE as ::core::ffi::c_int {
        if sb.st_mode & (S_IFREG | S_IFLNK) as __mode_t != 0 {
            let mut res: *mut ::core::ffi::c_char = phpdbg_resolve_path((*param).str_0);
            let mut res_len: size_t = strlen(res);
            if res_len != phpdbg_globals.exec_len
                || memcmp(
                    res as *const ::core::ffi::c_void,
                    phpdbg_globals.exec as *const ::core::ffi::c_void,
                    res_len,
                ) != SUCCESS as ::core::ffi::c_int
            {
                if phpdbg_globals.in_execution {
                    if phpdbg_ask_user_permission(
                        b"Do you really want to stop execution to set a new execution context?\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    ) == FAILURE as ::core::ffi::c_int
                    {
                        free(res as *mut ::core::ffi::c_void);
                        return FAILURE as ::core::ffi::c_int;
                    }
                }
                if php_zend_type_core::ptr_is_present(phpdbg_globals.exec.is_null()) {
                    phpdbg_print(
                        P_NOTICE as ::core::ffi::c_int,
                        phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                        b"Unsetting old execution context: %s\0" as *const u8
                            as *const ::core::ffi::c_char,
                        phpdbg_globals.exec,
                    );
                    free(phpdbg_globals.exec as *mut ::core::ffi::c_void);
                    phpdbg_globals.exec = ::core::ptr::null_mut::<::core::ffi::c_char>();
                    phpdbg_globals.exec_len = 0 as size_t;
                }
                if php_zend_type_core::ptr_is_present(phpdbg_globals.ops.is_null()) {
                    phpdbg_print(
                        P_NOTICE as ::core::ffi::c_int,
                        phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                        b"Destroying compiled opcodes\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    phpdbg_clean(
                        0 as ::core::ffi::c_int != 0,
                        0 as ::core::ffi::c_int != 0,
                    );
                }
                phpdbg_globals.exec = res;
                phpdbg_globals.exec_len = res_len;
                virtual_chdir_file(
                    res,
                    Some(
                        chdir
                            as unsafe extern "C" fn(
                                *const ::core::ffi::c_char,
                            ) -> ::core::ffi::c_int,
                    ),
                );
                *sapi_globals.request_info.argv = _estrndup(
                    phpdbg_globals.exec,
                    phpdbg_globals.exec_len,
                );
                php_build_argv(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    (&raw mut core_globals.http_globals as *mut zval)
                        .offset(TRACK_VARS_SERVER as isize) as *mut zval,
                );
                phpdbg_print(
                    P_NOTICE as ::core::ffi::c_int,
                    phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                    b"Set execution context: %s\0" as *const u8
                        as *const ::core::ffi::c_char,
                    phpdbg_globals.exec,
                );
                if phpdbg_globals.in_execution {
                    phpdbg_clean(
                        1 as ::core::ffi::c_int != 0,
                        0 as ::core::ffi::c_int != 0,
                    );
                    return SUCCESS as ::core::ffi::c_int;
                }
                phpdbg_compile();
            } else {
                free(res as *mut ::core::ffi::c_void);
                phpdbg_print(
                    P_NOTICE as ::core::ffi::c_int,
                    phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                    b"Execution context not changed\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
        } else {
            phpdbg_print(
                P_ERROR as ::core::ffi::c_int,
                phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                b"Cannot use %s as execution context, not a valid file or symlink\0"
                    as *const u8 as *const ::core::ffi::c_char,
                (*param).str_0,
            );
        }
    } else {
        phpdbg_print(
            P_ERROR as ::core::ffi::c_int,
            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
            b"Cannot stat %s, ensure the file exists\0" as *const u8
                as *const ::core::ffi::c_char,
            (*param).str_0,
        );
    }
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_do_stdin(
    mut param: *const phpdbg_param_t,
) -> ::core::ffi::c_int {
    let mut current_block: u64;
    let mut code: smart_str = smart_str {
        s: ::core::ptr::null_mut::<zend_string>(),
        a: 0,
    };
    let mut buf: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut sep: *mut ::core::ffi::c_char = (*param).str_0;
    let mut seplen: ::core::ffi::c_int = (*param).len as ::core::ffi::c_int;
    let mut bytes: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    smart_str_appends(&raw mut code, b"?>\0" as *const u8 as *const ::core::ffi::c_char);
    's_17: loop {
        phpdbg_globals.input_buflen += bytes;
        if !(phpdbg_globals.input_buflen <= 0 as ::core::ffi::c_int) {
            if php_zend_type_core::ptr_is_present(sep.is_null()) && php_zend_type_core::value_is_nonzero(seplen) {
                buf = &raw mut phpdbg_globals.input_buffer as *mut ::core::ffi::c_char;
                let mut nl: *mut ::core::ffi::c_char = buf;
                loop {
                    if buf == nl.offset(seplen as isize) {
                        if memcmp(
                            sep as *const ::core::ffi::c_void,
                            nl as *const ::core::ffi::c_void,
                            seplen as size_t,
                        ) == 0
                            && (*buf as ::core::ffi::c_int == '\n' as i32
                                || *buf as ::core::ffi::c_int == '\r' as i32
                                    && *buf.offset(1 as ::core::ffi::c_int as isize)
                                        as ::core::ffi::c_int == '\n' as i32)
                        {
                            smart_str_appendl(
                                &raw mut code,
                                &raw mut phpdbg_globals.input_buffer
                                    as *mut ::core::ffi::c_char,
                                nl
                                    .offset_from(
                                        &raw mut phpdbg_globals.input_buffer
                                            as *mut ::core::ffi::c_char,
                                    ) as ::core::ffi::c_long as size_t,
                            );
                            buf = buf.offset(1);
                            phpdbg_globals.input_buflen -= 1;
                            memmove(
                                &raw mut phpdbg_globals.input_buffer
                                    as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
                                buf as *const ::core::ffi::c_void,
                                phpdbg_globals.input_buflen as size_t,
                            );
                            current_block = 17393729588669427420;
                            break 's_17;
                        }
                    }
                    if *buf as ::core::ffi::c_int == '\n' as i32 {
                        nl = buf.offset(1 as ::core::ffi::c_int as isize);
                    }
                    buf = buf.offset(1);
                    phpdbg_globals.input_buflen -= 1;
                    if !(php_zend_type_core::value_is_nonzero(phpdbg_globals.input_buflen)) {
                        break;
                    }
                }
                if buf != nl && buf <= nl.offset(seplen as isize) {
                    smart_str_appendl(
                        &raw mut code,
                        &raw mut phpdbg_globals.input_buffer as *mut ::core::ffi::c_char,
                        nl
                            .offset_from(
                                &raw mut phpdbg_globals.input_buffer
                                    as *mut ::core::ffi::c_char,
                            ) as ::core::ffi::c_long as size_t,
                    );
                    phpdbg_globals.input_buflen = buf.offset_from(nl)
                        as ::core::ffi::c_long as ::core::ffi::c_int;
                    memmove(
                        &raw mut phpdbg_globals.input_buffer as *mut ::core::ffi::c_char
                            as *mut ::core::ffi::c_void,
                        nl as *const ::core::ffi::c_void,
                        phpdbg_globals.input_buflen as size_t,
                    );
                } else {
                    phpdbg_globals.input_buflen = 0 as ::core::ffi::c_int;
                    smart_str_appendl(
                        &raw mut code,
                        &raw mut phpdbg_globals.input_buffer as *mut ::core::ffi::c_char,
                        buf
                            .offset_from(
                                &raw mut phpdbg_globals.input_buffer
                                    as *mut ::core::ffi::c_char,
                            ) as ::core::ffi::c_long as size_t,
                    );
                }
            } else {
                smart_str_appendl(
                    &raw mut code,
                    &raw mut phpdbg_globals.input_buffer as *mut ::core::ffi::c_char,
                    phpdbg_globals.input_buflen as size_t,
                );
                phpdbg_globals.input_buflen = 0 as ::core::ffi::c_int;
            }
        }
        bytes = phpdbg_mixed_read(
            phpdbg_globals.io[PHPDBG_STDIN as usize].fd,
            (&raw mut phpdbg_globals.input_buffer as *mut ::core::ffi::c_char)
                .offset(phpdbg_globals.input_buflen as isize),
            PHPDBG_MAX_CMD - phpdbg_globals.input_buflen,
            -(1 as ::core::ffi::c_int),
        );
        if !(bytes > 0 as ::core::ffi::c_int) {
            current_block = 13472856163611868459;
            break;
        }
    }
    match current_block {
        13472856163611868459 => {
            if bytes < 0 as ::core::ffi::c_int {
                phpdbg_globals.flags = (phpdbg_globals.flags as ::core::ffi::c_ulonglong
                    | PHPDBG_IS_QUITTING) as uint64_t;
                _zend_bailout(
                    b"/home/hatch/workspace/php-src/sapi/phpdbg/phpdbg_prompt.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    483 as uint32_t,
                );
            }
        }
        _ => {}
    }
    smart_str_0(&raw mut code);
    if phpdbg_compile_stdin(code.s) == FAILURE as ::core::ffi::c_int {
        zend_exception_error(executor_globals.exception, E_ERROR);
        _zend_bailout(
            b"/home/hatch/workspace/php-src/sapi/phpdbg/phpdbg_prompt.c\0" as *const u8
                as *const ::core::ffi::c_char,
            491 as uint32_t,
        );
    }
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_compile_stdin(
    mut code: *mut zend_string,
) -> ::core::ffi::c_int {
    phpdbg_globals.ops = zend_compile_string
        .expect(
            "non-null function pointer",
        )(
        code,
        b"Standard input code\0" as *const u8 as *const ::core::ffi::c_char,
        ZEND_COMPILE_POSITION_AFTER_OPEN_TAG,
    );
    zend_string_release(code as *mut zend_string);
    if php_zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
        return FAILURE as ::core::ffi::c_int;
    }
    if php_zend_type_core::ptr_is_present(phpdbg_globals.exec.is_null()) {
        free(phpdbg_globals.exec as *mut ::core::ffi::c_void);
    }
    phpdbg_globals.exec = strdup(
        b"Standard input code\0" as *const u8 as *const ::core::ffi::c_char,
    );
    phpdbg_globals.exec_len = (::core::mem::size_of::<[::core::ffi::c_char; 20]>()
        as usize)
        .wrapping_sub(1 as usize) as size_t;
    let mut i: ::core::ffi::c_int = 0;
    let mut source_path: *mut zend_string = zend_strpprintf(
        0 as size_t,
        b"Standard input code%c%p\0" as *const u8 as *const ::core::ffi::c_char,
        0 as ::core::ffi::c_int,
        (*phpdbg_globals.ops).opcodes,
    );
    let mut data: *mut phpdbg_file_source = zend_hash_find_ptr(
        &raw mut phpdbg_globals.file_sources,
        source_path as *mut zend_string,
    ) as *mut phpdbg_file_source;
    let mut dtor: dtor_func_t = phpdbg_globals.file_sources.pDestructor;
    phpdbg_globals.file_sources.pDestructor = None;
    zend_hash_del(&raw mut phpdbg_globals.file_sources, source_path as *mut zend_string);
    phpdbg_globals.file_sources.pDestructor = dtor;
    zend_hash_str_update_ptr(
        &raw mut phpdbg_globals.file_sources,
        b"Standard input code\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t)
            .wrapping_sub(1 as size_t),
        data as *mut ::core::ffi::c_void,
    );
    zend_string_release(source_path as *mut zend_string);
    i = 1 as ::core::ffi::c_int;
    while i as uint32_t <= (*data).lines {
        let ref mut fresh1 = *(&raw mut (*data).line as *mut uint32_t)
            .offset(i as isize);
        *fresh1 = (*fresh1).wrapping_sub(2 as uint32_t);
        i += 1;
    }
    (*data).len = (*data).len.wrapping_sub(2 as size_t);
    memmove(
        (*data).buf as *mut ::core::ffi::c_void,
        (*data).buf.offset(2 as ::core::ffi::c_int as isize)
            as *const ::core::ffi::c_void,
        (*data).len,
    );
    phpdbg_print(
        P_NOTICE as ::core::ffi::c_int,
        phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
        b"Successful compilation of stdin input\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_compile() -> ::core::ffi::c_int {
    let mut fh: zend_file_handle = _zend_file_handle {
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
    let mut buf: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut len: size_t = 0;
    if php_zend_type_core::ptr_is_absent(phpdbg_globals.exec.is_null()) {
        phpdbg_print(
            P_ERROR as ::core::ffi::c_int,
            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
            b"No execution context\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return FAILURE as ::core::ffi::c_int;
    }
    zend_stream_init_filename(&raw mut fh, phpdbg_globals.exec);
    if php_stream_open_for_zend_ex(&raw mut fh, USE_PATH | STREAM_OPEN_FOR_INCLUDE)
        as ::core::ffi::c_int == SUCCESS as ::core::ffi::c_int
        && zend_stream_fixup(&raw mut fh, &raw mut buf, &raw mut len)
            as ::core::ffi::c_int == SUCCESS as ::core::ffi::c_int
    {
        compiler_globals.skip_shebang = 1 as ::core::ffi::c_int != 0;
        phpdbg_globals.ops = zend_compile_file
            .expect("non-null function pointer")(&raw mut fh, ZEND_INCLUDE);
        zend_destroy_file_handle(&raw mut fh);
        if php_zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
            zend_exception_error(executor_globals.exception, E_ERROR);
            _zend_bailout(
                b"/home/hatch/workspace/php-src/sapi/phpdbg/phpdbg_prompt.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                552 as uint32_t,
            );
        }
        phpdbg_print(
            P_NOTICE as ::core::ffi::c_int,
            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
            b"Successful compilation of %s\0" as *const u8 as *const ::core::ffi::c_char,
            phpdbg_globals.exec,
        );
        return SUCCESS as ::core::ffi::c_int;
    } else {
        phpdbg_print(
            P_ERROR as ::core::ffi::c_int,
            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
            b"Could not open file %s\0" as *const u8 as *const ::core::ffi::c_char,
            phpdbg_globals.exec,
        );
    }
    zend_destroy_file_handle(&raw mut fh);
    return FAILURE as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_do_step(
    mut param: *const phpdbg_param_t,
) -> ::core::ffi::c_int {
    if phpdbg_globals.in_execution {
        phpdbg_globals.flags = (phpdbg_globals.flags as ::core::ffi::c_ulonglong
            | PHPDBG_IS_STEPPING) as uint64_t;
    }
    return PHPDBG_NEXT;
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_do_continue(
    mut param: *const phpdbg_param_t,
) -> ::core::ffi::c_int {
    return PHPDBG_NEXT;
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_skip_line_helper() -> ::core::ffi::c_int {
    let mut ex: *mut zend_execute_data = phpdbg_user_execute_data(
        executor_globals.current_execute_data as *mut zend_execute_data,
    );
    let mut op_array: *const zend_op_array = &raw mut (*(*ex).func).op_array;
    let mut opline: *const zend_op = (*op_array).opcodes;
    phpdbg_globals.flags = (phpdbg_globals.flags as ::core::ffi::c_ulonglong
        | PHPDBG_IN_UNTIL) as uint64_t;
    phpdbg_globals.seek_ex = ex;
    loop {
        if (*opline).lineno != (*(*ex).opline).lineno
            || (*opline).opcode as ::core::ffi::c_int == ZEND_RETURN
            || (*opline).opcode as ::core::ffi::c_int == ZEND_FAST_RET
            || (*opline).opcode as ::core::ffi::c_int == ZEND_GENERATOR_RETURN
            || (*opline).opcode as ::core::ffi::c_int == ZEND_YIELD
            || (*opline).opcode as ::core::ffi::c_int == ZEND_YIELD_FROM
        {
            zend_hash_index_update_ptr(
                &raw mut phpdbg_globals.seek,
                opline as zend_ulong,
                opline as *mut ::core::ffi::c_void,
            );
        }
        opline = opline.offset(1);
        if !(opline
            < (*op_array).opcodes.offset((*op_array).last as isize) as *const zend_op)
        {
            break;
        }
    }
    return PHPDBG_UNTIL;
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_do_until(
    mut param: *const phpdbg_param_t,
) -> ::core::ffi::c_int {
    if !phpdbg_globals.in_execution {
        phpdbg_print(
            P_ERROR as ::core::ffi::c_int,
            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
            b"Not executing\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return SUCCESS as ::core::ffi::c_int;
    }
    return phpdbg_skip_line_helper();
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_do_next(
    mut param: *const phpdbg_param_t,
) -> ::core::ffi::c_int {
    if !phpdbg_globals.in_execution {
        phpdbg_print(
            P_ERROR as ::core::ffi::c_int,
            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
            b"Not executing\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return SUCCESS as ::core::ffi::c_int;
    }
    phpdbg_globals.flags = (phpdbg_globals.flags as ::core::ffi::c_ulonglong
        | PHPDBG_IS_STEPPING) as uint64_t;
    return phpdbg_skip_line_helper();
}
unsafe extern "C" fn phpdbg_seek_to_end() {
    let mut ex: *mut zend_execute_data = phpdbg_user_execute_data(
        executor_globals.current_execute_data as *mut zend_execute_data,
    );
    let mut op_array: *const zend_op_array = &raw mut (*(*ex).func).op_array;
    let mut opline: *const zend_op = (*op_array).opcodes;
    phpdbg_globals.seek_ex = ex;
    loop {
        match (*opline).opcode as ::core::ffi::c_int {
            ZEND_RETURN
            | ZEND_FAST_RET
            | ZEND_GENERATOR_RETURN
            | ZEND_YIELD
            | ZEND_YIELD_FROM => {
                zend_hash_index_update_ptr(
                    &raw mut phpdbg_globals.seek,
                    opline as zend_ulong,
                    opline as *mut ::core::ffi::c_void,
                );
            }
            _ => {}
        }
        opline = opline.offset(1);
        if !(opline
            < (*op_array).opcodes.offset((*op_array).last as isize) as *const zend_op)
        {
            break;
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_do_finish(
    mut param: *const phpdbg_param_t,
) -> ::core::ffi::c_int {
    if !phpdbg_globals.in_execution {
        phpdbg_print(
            P_ERROR as ::core::ffi::c_int,
            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
            b"Not executing\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return SUCCESS as ::core::ffi::c_int;
    }
    phpdbg_seek_to_end();
    if zend_hash_index_exists(
        &raw mut phpdbg_globals.seek,
        (*phpdbg_user_execute_data(
            executor_globals.current_execute_data as *mut zend_execute_data,
        ))
            .opline as zend_ulong,
    ) {
        zend_hash_clean(&raw mut phpdbg_globals.seek);
    } else {
        phpdbg_globals.flags = (phpdbg_globals.flags as ::core::ffi::c_ulonglong
            | PHPDBG_IN_FINISH) as uint64_t;
    }
    return PHPDBG_FINISH;
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_do_leave(
    mut param: *const phpdbg_param_t,
) -> ::core::ffi::c_int {
    if !phpdbg_globals.in_execution {
        phpdbg_print(
            P_ERROR as ::core::ffi::c_int,
            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
            b"Not executing\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return SUCCESS as ::core::ffi::c_int;
    }
    phpdbg_seek_to_end();
    if zend_hash_index_exists(
        &raw mut phpdbg_globals.seek,
        (*phpdbg_user_execute_data(
            executor_globals.current_execute_data as *mut zend_execute_data,
        ))
            .opline as zend_ulong,
    ) {
        zend_hash_clean(&raw mut phpdbg_globals.seek);
        phpdbg_print(
            P_NOTICE as ::core::ffi::c_int,
            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
            b"Already at the end of the function\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return SUCCESS as ::core::ffi::c_int;
    } else {
        phpdbg_globals.flags = (phpdbg_globals.flags as ::core::ffi::c_ulonglong
            | PHPDBG_IN_LEAVE) as uint64_t;
        return PHPDBG_LEAVE;
    };
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_do_frame(
    mut param: *const phpdbg_param_t,
) -> ::core::ffi::c_int {
    if php_zend_type_core::ptr_is_absent(param.is_null()) {
        phpdbg_print(
            P_NOTICE as ::core::ffi::c_int,
            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
            b"Currently in frame #%d\0" as *const u8 as *const ::core::ffi::c_char,
            phpdbg_globals.frame.num,
        );
    } else {
        phpdbg_switch_frame((*param).num as ::core::ffi::c_int);
    }
    return SUCCESS as ::core::ffi::c_int;
}
#[inline]
unsafe extern "C" fn phpdbg_handle_exception() {
    let mut ex: *mut zend_object = executor_globals.exception;
    let mut msg: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut file: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut line: zend_long = 0;
    let mut rv: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    executor_globals.exception = ::core::ptr::null_mut::<zend_object>();
    zend_call_known_instance_method_with_0_params(
        (*(*ex).ce).__tostring as *mut zend_function,
        ex,
        &raw mut tmp,
    );
    file = zval_get_string(
        zend_read_property_ex(
            zend_get_exception_base(ex),
            ex,
            *zend_known_strings.offset(ZEND_STR_FILE as ::core::ffi::c_int as isize)
                as *mut zend_string,
            true_0 != 0,
            &raw mut rv,
        ) as *mut zval,
    );
    line = zval_get_long(
        zend_read_property_ex(
            zend_get_exception_base(ex),
            ex,
            *zend_known_strings.offset(ZEND_STR_LINE as ::core::ffi::c_int as isize)
                as *mut zend_string,
            true_0 != 0,
            &raw mut rv,
        ),
    );
    if php_zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
        executor_globals.exception = ::core::ptr::null_mut::<zend_object>();
        msg = zend_empty_string as *mut zend_string;
    } else {
        if (zval_get_type(&raw mut tmp) as ::core::ffi::c_int
            == 10 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            zend_unwrap_reference(&raw mut tmp);
        }
        zend_update_property_string(
            zend_get_exception_base(ex),
            ex,
            b"string\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
                .wrapping_sub(1 as size_t),
            &raw mut (*tmp.value.str_0).val as *mut ::core::ffi::c_char,
        );
        zval_ptr_dtor(&raw mut tmp);
        msg = zval_get_string(
            zend_read_property_ex(
                zend_get_exception_base(ex),
                ex,
                *zend_known_strings
                    .offset(ZEND_STR_STRING as ::core::ffi::c_int as isize)
                    as *mut zend_string,
                true_0 != 0,
                &raw mut rv,
            ) as *mut zval,
        );
    }
    phpdbg_print(
        P_ERROR as ::core::ffi::c_int,
        phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
        b"Uncaught %s in %s on line %ld\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut (*(*(*ex).ce).name).val as *mut ::core::ffi::c_char,
        &raw mut (*file).val as *mut ::core::ffi::c_char,
        line,
    );
    zend_string_release(file as *mut zend_string);
    phpdbg_print(
        P_WRITELN as ::core::ffi::c_int,
        phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
        b"%s\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut (*msg).val as *mut ::core::ffi::c_char,
    );
    zend_string_release(msg as *mut zend_string);
    if php_zend_type_core::ptr_is_present(executor_globals.prev_exception.is_null()) {
        zend_object_release(executor_globals.prev_exception);
        executor_globals.prev_exception = ::core::ptr::null_mut::<zend_object>();
    }
    zend_object_release(ex);
    executor_globals.opline_before_exception = ::core::ptr::null::<zend_op>();
    executor_globals.exit_status = 255 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_do_run(
    mut param: *const phpdbg_param_t,
) -> ::core::ffi::c_int {
    let mut current_block: u64;
    if php_zend_type_core::ptr_is_present(phpdbg_globals.ops.is_null()) || php_zend_type_core::ptr_is_present(phpdbg_globals.exec.is_null()) {
        let mut ex: *mut zend_execute_data = executor_globals.current_execute_data
            as *mut zend_execute_data;
        let mut restore: bool = 1 as ::core::ffi::c_int != 0;
        if phpdbg_globals.in_execution {
            if phpdbg_ask_user_permission(
                b"Do you really want to restart execution?\0" as *const u8
                    as *const ::core::ffi::c_char,
            ) == SUCCESS as ::core::ffi::c_int
            {
                phpdbg_startup_run += 1;
                phpdbg_clean(1 as ::core::ffi::c_int != 0, 1 as ::core::ffi::c_int != 0);
            }
            return SUCCESS as ::core::ffi::c_int;
        }
        if php_zend_type_core::ptr_is_absent(phpdbg_globals.ops.is_null()) {
            if phpdbg_compile() == FAILURE as ::core::ffi::c_int {
                phpdbg_print(
                    P_ERROR as ::core::ffi::c_int,
                    phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                    b"Failed to compile %s, cannot run\0" as *const u8
                        as *const ::core::ffi::c_char,
                    phpdbg_globals.exec,
                );
                executor_globals.exit_status = FAILURE as ::core::ffi::c_int;
                current_block = 17568351531268050917;
            } else {
                current_block = 13109137661213826276;
            }
        } else {
            current_block = 13109137661213826276;
        }
        match current_block {
            17568351531268050917 => {}
            _ => {
                if php_zend_type_core::ptr_is_present(param.is_null())
                    && (*param).type_0 as ::core::ffi::c_uint
                        != EMPTY_PARAM as ::core::ffi::c_int as ::core::ffi::c_uint
                    && php_zend_type_core::value_is_nonzero((*param).len)
                {
                    let mut argv: *mut *mut ::core::ffi::c_char = (if 0 != 0 {
                        if (5 as usize)
                            .wrapping_mul(
                                ::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize,
                            ) <= 8 as usize
                        {
                            _emalloc_8()
                        } else if (5 as usize)
                            .wrapping_mul(
                                ::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize,
                            ) <= 16 as usize
                        {
                            _emalloc_16()
                        } else if (5 as usize)
                            .wrapping_mul(
                                ::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize,
                            ) <= 24 as usize
                        {
                            _emalloc_24()
                        } else if (5 as usize)
                            .wrapping_mul(
                                ::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize,
                            ) <= 32 as usize
                        {
                            _emalloc_32()
                        } else if (5 as usize)
                            .wrapping_mul(
                                ::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize,
                            ) <= 40 as usize
                        {
                            _emalloc_40()
                        } else if (5 as usize)
                            .wrapping_mul(
                                ::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize,
                            ) <= 48 as usize
                        {
                            _emalloc_48()
                        } else if (5 as usize)
                            .wrapping_mul(
                                ::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize,
                            ) <= 56 as usize
                        {
                            _emalloc_56()
                        } else if (5 as usize)
                            .wrapping_mul(
                                ::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize,
                            ) <= 64 as usize
                        {
                            _emalloc_64()
                        } else if (5 as usize)
                            .wrapping_mul(
                                ::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize,
                            ) <= 80 as usize
                        {
                            _emalloc_80()
                        } else if (5 as usize)
                            .wrapping_mul(
                                ::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize,
                            ) <= 96 as usize
                        {
                            _emalloc_96()
                        } else if (5 as usize)
                            .wrapping_mul(
                                ::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize,
                            ) <= 112 as usize
                        {
                            _emalloc_112()
                        } else if (5 as usize)
                            .wrapping_mul(
                                ::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize,
                            ) <= 128 as usize
                        {
                            _emalloc_128()
                        } else if (5 as usize)
                            .wrapping_mul(
                                ::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize,
                            ) <= 160 as usize
                        {
                            _emalloc_160()
                        } else if (5 as usize)
                            .wrapping_mul(
                                ::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize,
                            ) <= 192 as usize
                        {
                            _emalloc_192()
                        } else if (5 as usize)
                            .wrapping_mul(
                                ::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize,
                            ) <= 224 as usize
                        {
                            _emalloc_224()
                        } else if (5 as usize)
                            .wrapping_mul(
                                ::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize,
                            ) <= 256 as usize
                        {
                            _emalloc_256()
                        } else if (5 as usize)
                            .wrapping_mul(
                                ::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize,
                            ) <= 320 as usize
                        {
                            _emalloc_320()
                        } else if (5 as usize)
                            .wrapping_mul(
                                ::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize,
                            ) <= 384 as usize
                        {
                            _emalloc_384()
                        } else if (5 as usize)
                            .wrapping_mul(
                                ::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize,
                            ) <= 448 as usize
                        {
                            _emalloc_448()
                        } else if (5 as usize)
                            .wrapping_mul(
                                ::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize,
                            ) <= 512 as usize
                        {
                            _emalloc_512()
                        } else if (5 as usize)
                            .wrapping_mul(
                                ::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize,
                            ) <= 640 as usize
                        {
                            _emalloc_640()
                        } else if (5 as usize)
                            .wrapping_mul(
                                ::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize,
                            ) <= 768 as usize
                        {
                            _emalloc_768()
                        } else if (5 as usize)
                            .wrapping_mul(
                                ::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize,
                            ) <= 896 as usize
                        {
                            _emalloc_896()
                        } else if (5 as usize)
                            .wrapping_mul(
                                ::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize,
                            ) <= 1024 as usize
                        {
                            _emalloc_1024()
                        } else if (5 as usize)
                            .wrapping_mul(
                                ::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize,
                            ) <= 1280 as usize
                        {
                            _emalloc_1280()
                        } else if (5 as usize)
                            .wrapping_mul(
                                ::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize,
                            ) <= 1536 as usize
                        {
                            _emalloc_1536()
                        } else if (5 as usize)
                            .wrapping_mul(
                                ::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize,
                            ) <= 1792 as usize
                        {
                            _emalloc_1792()
                        } else if (5 as usize)
                            .wrapping_mul(
                                ::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize,
                            ) <= 2048 as usize
                        {
                            _emalloc_2048()
                        } else if (5 as usize)
                            .wrapping_mul(
                                ::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize,
                            ) <= 2560 as usize
                        {
                            _emalloc_2560()
                        } else if (5 as usize)
                            .wrapping_mul(
                                ::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize,
                            ) <= 3072 as usize
                        {
                            _emalloc_3072()
                        } else if (5 as usize)
                            .wrapping_mul(
                                ::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize,
                            ) <= ZEND_MM_MAX_LARGE_SIZE
                        {
                            _emalloc_large(
                                (5 as size_t)
                                    .wrapping_mul(
                                        ::core::mem::size_of::<*mut ::core::ffi::c_char>() as size_t,
                                    ),
                            )
                        } else {
                            _emalloc_huge(
                                (5 as size_t)
                                    .wrapping_mul(
                                        ::core::mem::size_of::<*mut ::core::ffi::c_char>() as size_t,
                                    ),
                            )
                        }
                    } else {
                        _emalloc(
                            (5 as size_t)
                                .wrapping_mul(
                                    ::core::mem::size_of::<*mut ::core::ffi::c_char>() as size_t,
                                ),
                        )
                    }) as *mut *mut ::core::ffi::c_char;
                    let mut end: *mut ::core::ffi::c_char = (*param)
                        .str_0
                        .offset((*param).len as isize);
                    let mut p: *mut ::core::ffi::c_char = (*param).str_0;
                    let mut last_byte: ::core::ffi::c_char = 0;
                    let mut argc: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
                    let mut i: ::core::ffi::c_int = 0;
                    while *end as ::core::ffi::c_int == '\r' as i32
                        || *end as ::core::ffi::c_int == '\n' as i32
                    {
                        let fresh2 = end;
                        end = end.offset(-1);
                        *fresh2 = 0 as ::core::ffi::c_char;
                    }
                    last_byte = *end.offset(1 as ::core::ffi::c_int as isize);
                    *end.offset(1 as ::core::ffi::c_int as isize) = 0
                        as ::core::ffi::c_char;
                    while *p as ::core::ffi::c_int == ' ' as i32 {
                        p = p.offset(1);
                    }
                    while *p != 0 {
                        let mut sep: ::core::ffi::c_char = ' ' as i32
                            as ::core::ffi::c_char;
                        let mut buf: *mut ::core::ffi::c_char = (if 0 != 0 {
                            if end.offset_from(p) as ::core::ffi::c_long
                                + 2 as ::core::ffi::c_long <= 8 as ::core::ffi::c_long
                            {
                                _emalloc_8()
                            } else if end.offset_from(p) as ::core::ffi::c_long
                                + 2 as ::core::ffi::c_long <= 16 as ::core::ffi::c_long
                            {
                                _emalloc_16()
                            } else if end.offset_from(p) as ::core::ffi::c_long
                                + 2 as ::core::ffi::c_long <= 24 as ::core::ffi::c_long
                            {
                                _emalloc_24()
                            } else if end.offset_from(p) as ::core::ffi::c_long
                                + 2 as ::core::ffi::c_long <= 32 as ::core::ffi::c_long
                            {
                                _emalloc_32()
                            } else if end.offset_from(p) as ::core::ffi::c_long
                                + 2 as ::core::ffi::c_long <= 40 as ::core::ffi::c_long
                            {
                                _emalloc_40()
                            } else if end.offset_from(p) as ::core::ffi::c_long
                                + 2 as ::core::ffi::c_long <= 48 as ::core::ffi::c_long
                            {
                                _emalloc_48()
                            } else if end.offset_from(p) as ::core::ffi::c_long
                                + 2 as ::core::ffi::c_long <= 56 as ::core::ffi::c_long
                            {
                                _emalloc_56()
                            } else if end.offset_from(p) as ::core::ffi::c_long
                                + 2 as ::core::ffi::c_long <= 64 as ::core::ffi::c_long
                            {
                                _emalloc_64()
                            } else if end.offset_from(p) as ::core::ffi::c_long
                                + 2 as ::core::ffi::c_long <= 80 as ::core::ffi::c_long
                            {
                                _emalloc_80()
                            } else if end.offset_from(p) as ::core::ffi::c_long
                                + 2 as ::core::ffi::c_long <= 96 as ::core::ffi::c_long
                            {
                                _emalloc_96()
                            } else if end.offset_from(p) as ::core::ffi::c_long
                                + 2 as ::core::ffi::c_long <= 112 as ::core::ffi::c_long
                            {
                                _emalloc_112()
                            } else if end.offset_from(p) as ::core::ffi::c_long
                                + 2 as ::core::ffi::c_long <= 128 as ::core::ffi::c_long
                            {
                                _emalloc_128()
                            } else if end.offset_from(p) as ::core::ffi::c_long
                                + 2 as ::core::ffi::c_long <= 160 as ::core::ffi::c_long
                            {
                                _emalloc_160()
                            } else if end.offset_from(p) as ::core::ffi::c_long
                                + 2 as ::core::ffi::c_long <= 192 as ::core::ffi::c_long
                            {
                                _emalloc_192()
                            } else if end.offset_from(p) as ::core::ffi::c_long
                                + 2 as ::core::ffi::c_long <= 224 as ::core::ffi::c_long
                            {
                                _emalloc_224()
                            } else if end.offset_from(p) as ::core::ffi::c_long
                                + 2 as ::core::ffi::c_long <= 256 as ::core::ffi::c_long
                            {
                                _emalloc_256()
                            } else if end.offset_from(p) as ::core::ffi::c_long
                                + 2 as ::core::ffi::c_long <= 320 as ::core::ffi::c_long
                            {
                                _emalloc_320()
                            } else if end.offset_from(p) as ::core::ffi::c_long
                                + 2 as ::core::ffi::c_long <= 384 as ::core::ffi::c_long
                            {
                                _emalloc_384()
                            } else if end.offset_from(p) as ::core::ffi::c_long
                                + 2 as ::core::ffi::c_long <= 448 as ::core::ffi::c_long
                            {
                                _emalloc_448()
                            } else if end.offset_from(p) as ::core::ffi::c_long
                                + 2 as ::core::ffi::c_long <= 512 as ::core::ffi::c_long
                            {
                                _emalloc_512()
                            } else if end.offset_from(p) as ::core::ffi::c_long
                                + 2 as ::core::ffi::c_long <= 640 as ::core::ffi::c_long
                            {
                                _emalloc_640()
                            } else if end.offset_from(p) as ::core::ffi::c_long
                                + 2 as ::core::ffi::c_long <= 768 as ::core::ffi::c_long
                            {
                                _emalloc_768()
                            } else if end.offset_from(p) as ::core::ffi::c_long
                                + 2 as ::core::ffi::c_long <= 896 as ::core::ffi::c_long
                            {
                                _emalloc_896()
                            } else if end.offset_from(p) as ::core::ffi::c_long
                                + 2 as ::core::ffi::c_long <= 1024 as ::core::ffi::c_long
                            {
                                _emalloc_1024()
                            } else if end.offset_from(p) as ::core::ffi::c_long
                                + 2 as ::core::ffi::c_long <= 1280 as ::core::ffi::c_long
                            {
                                _emalloc_1280()
                            } else if end.offset_from(p) as ::core::ffi::c_long
                                + 2 as ::core::ffi::c_long <= 1536 as ::core::ffi::c_long
                            {
                                _emalloc_1536()
                            } else if end.offset_from(p) as ::core::ffi::c_long
                                + 2 as ::core::ffi::c_long <= 1792 as ::core::ffi::c_long
                            {
                                _emalloc_1792()
                            } else if end.offset_from(p) as ::core::ffi::c_long
                                + 2 as ::core::ffi::c_long <= 2048 as ::core::ffi::c_long
                            {
                                _emalloc_2048()
                            } else if end.offset_from(p) as ::core::ffi::c_long
                                + 2 as ::core::ffi::c_long <= 2560 as ::core::ffi::c_long
                            {
                                _emalloc_2560()
                            } else if end.offset_from(p) as ::core::ffi::c_long
                                + 2 as ::core::ffi::c_long <= 3072 as ::core::ffi::c_long
                            {
                                _emalloc_3072()
                            } else if (end.offset_from(p) as ::core::ffi::c_long
                                + 2 as ::core::ffi::c_long) as size_t
                                <= ZEND_MM_MAX_LARGE_SIZE
                            {
                                _emalloc_large(
                                    (end.offset_from(p) as ::core::ffi::c_long
                                        + 2 as ::core::ffi::c_long) as size_t,
                                )
                            } else {
                                _emalloc_huge(
                                    (end.offset_from(p) as ::core::ffi::c_long
                                        + 2 as ::core::ffi::c_long) as size_t,
                                )
                            }
                        } else {
                            _emalloc(
                                (end.offset_from(p) as ::core::ffi::c_long
                                    + 2 as ::core::ffi::c_long) as size_t,
                            )
                        }) as *mut ::core::ffi::c_char;
                        let mut q: *mut ::core::ffi::c_char = buf;
                        if *p as ::core::ffi::c_int == '<' as i32 {
                            loop {
                                p = p.offset(1);
                                if !(*p as ::core::ffi::c_int == ' ' as i32) {
                                    break;
                                }
                            }
                            if *p as ::core::ffi::c_int == '\'' as i32
                                || *p as ::core::ffi::c_int == '"' as i32
                            {
                                let fresh3 = p;
                                p = p.offset(1);
                                sep = *fresh3;
                            }
                            while php_zend_type_core::value_is_nonzero(*p as ::core::ffi::c_int)
                                && *p as ::core::ffi::c_int != sep as ::core::ffi::c_int
                            {
                                if *p as ::core::ffi::c_int == '\\' as i32
                                    && (*p.offset(1 as ::core::ffi::c_int as isize)
                                        as ::core::ffi::c_int == sep as ::core::ffi::c_int
                                        || *p.offset(1 as ::core::ffi::c_int as isize)
                                            as ::core::ffi::c_int == '\\' as i32)
                                {
                                    p = p.offset(1);
                                }
                                let fresh4 = p;
                                p = p.offset(1);
                                let fresh5 = q;
                                q = q.offset(1);
                                *fresh5 = *fresh4;
                            }
                            let fresh6 = q;
                            q = q.offset(1);
                            *fresh6 = 0 as ::core::ffi::c_char;
                            if *p != 0 {
                                loop {
                                    p = p.offset(1);
                                    if !(*p as ::core::ffi::c_int == ' ' as i32) {
                                        break;
                                    }
                                }
                            }
                            if *p != 0 {
                                phpdbg_print(
                                    P_ERROR as ::core::ffi::c_int,
                                    phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                                    b"Invalid run command, cannot put further arguments after stdin\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                );
                            } else {
                                phpdbg_globals.stdin_file = fopen(
                                    buf,
                                    b"r\0" as *const u8 as *const ::core::ffi::c_char,
                                ) as *mut FILE;
                                if php_zend_type_core::ptr_is_absent(phpdbg_globals.stdin_file.is_null()) {
                                    phpdbg_print(
                                        P_ERROR as ::core::ffi::c_int,
                                        phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                                        b"Could not open '%s' for reading from stdin\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        buf,
                                    );
                                } else {
                                    _efree(buf as *mut ::core::ffi::c_void);
                                    phpdbg_register_file_handles();
                                    break;
                                }
                            }
                        } else {
                            if argc >= 4 as ::core::ffi::c_int && argc == argc & -argc {
                                argv = _erealloc(
                                    argv as *mut ::core::ffi::c_void,
                                    ((argc * 2 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                                        as size_t)
                                        .wrapping_mul(
                                            ::core::mem::size_of::<*mut ::core::ffi::c_char>() as size_t,
                                        ),
                                ) as *mut *mut ::core::ffi::c_char;
                            }
                            if *p as ::core::ffi::c_int == '\'' as i32
                                || *p as ::core::ffi::c_int == '"' as i32
                            {
                                let fresh7 = p;
                                p = p.offset(1);
                                sep = *fresh7;
                            }
                            if *p as ::core::ffi::c_int == '\\' as i32
                                && (*p.offset(1 as ::core::ffi::c_int as isize)
                                    as ::core::ffi::c_int == '<' as i32
                                    || *p.offset(1 as ::core::ffi::c_int as isize)
                                        as ::core::ffi::c_int == '\'' as i32
                                    || *p.offset(1 as ::core::ffi::c_int as isize)
                                        as ::core::ffi::c_int == '"' as i32)
                            {
                                p = p.offset(1);
                            }
                            while php_zend_type_core::value_is_nonzero(*p as ::core::ffi::c_int)
                                && *p as ::core::ffi::c_int != sep as ::core::ffi::c_int
                            {
                                if *p as ::core::ffi::c_int == '\\' as i32
                                    && (*p.offset(1 as ::core::ffi::c_int as isize)
                                        as ::core::ffi::c_int == sep as ::core::ffi::c_int
                                        || *p.offset(1 as ::core::ffi::c_int as isize)
                                            as ::core::ffi::c_int == '\\' as i32
                                        || *p.offset(1 as ::core::ffi::c_int as isize)
                                            as ::core::ffi::c_int == '#' as i32
                                            && sep as ::core::ffi::c_int == ' ' as i32)
                                {
                                    p = p.offset(1);
                                }
                                let fresh8 = p;
                                p = p.offset(1);
                                let fresh9 = q;
                                q = q.offset(1);
                                *fresh9 = *fresh8;
                            }
                            if *p == 0 && sep as ::core::ffi::c_int != ' ' as i32 {
                                phpdbg_print(
                                    P_ERROR as ::core::ffi::c_int,
                                    phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                                    b"Invalid run command, unterminated escape sequence\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                );
                            } else {
                                let fresh10 = q;
                                q = q.offset(1);
                                *fresh10 = 0 as ::core::ffi::c_char;
                                argc += 1;
                                let ref mut fresh11 = *argv.offset(argc as isize);
                                *fresh11 = _erealloc(
                                    buf as *mut ::core::ffi::c_void,
                                    q.offset_from(buf) as ::core::ffi::c_long as size_t,
                                ) as *mut ::core::ffi::c_char;
                                if *p != 0 {
                                    loop {
                                        p = p.offset(1);
                                        if !(*p as ::core::ffi::c_int == ' ' as i32) {
                                            break;
                                        }
                                    }
                                }
                                continue;
                            }
                        }
                        _efree(buf as *mut ::core::ffi::c_void);
                        i = 0 as ::core::ffi::c_int;
                        while i < argc {
                            _efree(*argv.offset(i as isize) as *mut ::core::ffi::c_void);
                            i += 1;
                        }
                        _efree(argv as *mut ::core::ffi::c_void);
                        *end.offset(1 as ::core::ffi::c_int as isize) = last_byte;
                        return SUCCESS as ::core::ffi::c_int;
                    }
                    *end.offset(1 as ::core::ffi::c_int as isize) = last_byte;
                    let ref mut fresh12 = *argv.offset(0 as ::core::ffi::c_int as isize);
                    *fresh12 = *sapi_globals
                        .request_info
                        .argv
                        .offset(0 as ::core::ffi::c_int as isize);
                    i = sapi_globals.request_info.argc;
                    loop {
                        i -= 1;
                        if !(php_zend_type_core::value_is_nonzero(i)) {
                            break;
                        }
                        _efree(
                            *sapi_globals.request_info.argv.offset(i as isize)
                                as *mut ::core::ffi::c_void,
                        );
                    }
                    _efree(sapi_globals.request_info.argv as *mut ::core::ffi::c_void);
                    argc += 1;
                    sapi_globals.request_info.argv = _erealloc(
                        argv as *mut ::core::ffi::c_void,
                        (argc as size_t)
                            .wrapping_mul(
                                ::core::mem::size_of::<*mut ::core::ffi::c_char>() as size_t,
                            ),
                    ) as *mut *mut ::core::ffi::c_char;
                    sapi_globals.request_info.argc = argc;
                    php_build_argv(
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        (&raw mut core_globals.http_globals as *mut zval)
                            .offset(TRACK_VARS_SERVER as isize) as *mut zval,
                    );
                }
                if php_zend_type_core::ptr_is_present(ex.is_null())
                    && php_zend_type_core::flags_any_set((*ex).This.u1.type_info, ZEND_CALL_HAS_SYMBOL_TABLE as uint32_t)
                {
                    zend_hash_clean((*ex).symbol_table as *mut HashTable);
                } else {
                    zend_rebuild_symbol_table();
                }
                phpdbg_globals.handled_exception = ::core::ptr::null_mut::<
                    zend_object,
                >();
                phpdbg_globals.flags = (phpdbg_globals.flags as ::core::ffi::c_ulonglong
                    & !PHPDBG_SEEK_MASK) as uint64_t;
                zend_hash_clean(&raw mut phpdbg_globals.seek);
                phpdbg_reset_breakpoints();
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
                    phpdbg_globals.flags = (phpdbg_globals.flags
                        as ::core::ffi::c_ulonglong ^ PHPDBG_IS_INTERACTIVE) as uint64_t;
                    phpdbg_globals.flags = (phpdbg_globals.flags
                        as ::core::ffi::c_ulonglong | PHPDBG_IS_RUNNING) as uint64_t;
                    zend_execute(phpdbg_globals.ops, &raw mut phpdbg_globals.retval);
                    phpdbg_globals.flags = (phpdbg_globals.flags
                        as ::core::ffi::c_ulonglong ^ PHPDBG_IS_INTERACTIVE) as uint64_t;
                } else {
                    executor_globals.bailout = __orig_bailout;
                    phpdbg_globals.in_execution = 0 as ::core::ffi::c_int != 0;
                    if php_zend_type_core::flags_are_clear(phpdbg_globals.flags as ::core::ffi::c_ulonglong, PHPDBG_IS_STOPPING)
                    {
                        restore = 0 as ::core::ffi::c_int != 0;
                    } else {
                        _zend_bailout(
                            b"/home/hatch/workspace/php-src/sapi/phpdbg/phpdbg_prompt.c\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            874 as uint32_t,
                        );
                    }
                }
                executor_globals.bailout = __orig_bailout;
                if restore {
                    zend_exception_restore();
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
                        if php_zend_type_core::ptr_is_present(executor_globals.exception.is_null()) as ::core::ffi::c_int
                            as ::core::ffi::c_long != 0
                        {
                            if zval_get_type(
                                &raw mut executor_globals.user_exception_handler,
                            ) as ::core::ffi::c_int != IS_UNDEF
                            {
                                zend_user_exception_handler();
                            }
                        }
                        phpdbg_globals.in_execution = 1 as ::core::ffi::c_int != 0;
                    } else {
                        executor_globals.bailout = __orig_bailout_0;
                        phpdbg_globals.in_execution = 0 as ::core::ffi::c_int != 0;
                        if php_zend_type_core::flags_any_set(phpdbg_globals.flags as ::core::ffi::c_ulonglong, PHPDBG_IS_STOPPING)
                        {
                            _zend_bailout(
                                b"/home/hatch/workspace/php-src/sapi/phpdbg/phpdbg_prompt.c\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                887 as uint32_t,
                            );
                        }
                    }
                    executor_globals.bailout = __orig_bailout_0;
                    if php_zend_type_core::ptr_is_present(executor_globals.exception.is_null())
                        && !zend_is_unwind_exit(executor_globals.exception)
                    {
                        phpdbg_handle_exception();
                    }
                }
                phpdbg_globals.flags = (phpdbg_globals.flags as ::core::ffi::c_ulonglong
                    & !PHPDBG_IS_RUNNING) as uint64_t;
                phpdbg_clean(1 as ::core::ffi::c_int != 0, 0 as ::core::ffi::c_int != 0);
            }
        }
    } else {
        phpdbg_print(
            P_ERROR as ::core::ffi::c_int,
            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
            b"Nothing to execute!\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    phpdbg_globals.frame.num = 0 as ::core::ffi::c_int;
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_output_ev_variable(
    mut name: *mut ::core::ffi::c_char,
    mut len: size_t,
    mut keyname: *mut ::core::ffi::c_char,
    mut keylen: size_t,
    mut parent: *mut HashTable,
    mut zv: *mut zval,
) -> ::core::ffi::c_int {
    phpdbg_print(
        P_NOTICE as ::core::ffi::c_int,
        phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
        b"Printing variable %.*s\0" as *const u8 as *const ::core::ffi::c_char,
        len as ::core::ffi::c_int,
        name,
    );
    zend_print_zval_r(zv as *mut zval, 0 as ::core::ffi::c_int);
    phpdbg_out_internal(
        phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
        b"\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    _efree(name as *mut ::core::ffi::c_void);
    _efree(keyname as *mut ::core::ffi::c_void);
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_do_ev(
    mut param: *const phpdbg_param_t,
) -> ::core::ffi::c_int {
    let mut stepping: bool = phpdbg_globals.flags as ::core::ffi::c_ulonglong
        & PHPDBG_IS_STEPPING == PHPDBG_IS_STEPPING;
    let mut retval: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut original_execute_data: *mut zend_execute_data = executor_globals
        .current_execute_data as *mut zend_execute_data;
    let mut original_stack: zend_vm_stack = executor_globals.vm_stack;
    let mut ex: *mut zend_object = ::core::ptr::null_mut::<zend_object>();
    let mut output_globals_ptr: *mut zend_output_globals = ::core::ptr::null_mut::<
        zend_output_globals,
    >();
    let mut original_output_globals: zend_output_globals = _zend_output_globals {
        handlers: _zend_stack {
            size: 0,
            top: 0,
            max: 0,
            elements: ::core::ptr::null::<::core::ffi::c_void>()
                as *mut ::core::ffi::c_void,
        },
        active: ::core::ptr::null::<php_output_handler>() as *mut php_output_handler,
        running: ::core::ptr::null::<php_output_handler>() as *mut php_output_handler,
        output_start_filename: ::core::ptr::null::<zend_string>() as *mut zend_string,
        output_start_lineno: 0,
        flags: 0,
    };
    output_globals_ptr = &raw mut output_globals;
    original_output_globals = *output_globals_ptr;
    memset(
        output_globals_ptr as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<zend_output_globals>() as size_t,
    );
    php_output_activate();
    (*original_stack).top = executor_globals.vm_stack_top;
    if php_zend_type_core::flags_any_set(phpdbg_globals.flags as ::core::ffi::c_ulonglong, PHPDBG_IN_SIGNAL_HANDLER) {
        let mut __orig_bailout: *mut sigjmp_buf = phpdbg_globals.sigsegv_bailout;
        let mut __bailout: sigjmp_buf = [__jmp_buf_tag {
            __jmpbuf: [0; 8],
            __mask_was_saved: 0,
            __saved_mask: __sigset_t { __val: [0; 16] },
        }; 1];
        phpdbg_globals.sigsegv_bailout = &raw mut __bailout;
        if __sigsetjmp(&raw mut __bailout as *mut __jmp_buf_tag, 0 as ::core::ffi::c_int)
            == 0 as ::core::ffi::c_int
        {
            phpdbg_parse_variable(
                (*param).str_0,
                (*param).len,
                &raw mut executor_globals.symbol_table,
                0 as size_t,
                Some(
                    phpdbg_output_ev_variable
                        as unsafe extern "C" fn(
                            *mut ::core::ffi::c_char,
                            size_t,
                            *mut ::core::ffi::c_char,
                            size_t,
                            *mut HashTable,
                            *mut zval,
                        ) -> ::core::ffi::c_int,
                ),
                0 as ::core::ffi::c_int != 0,
            );
        } else {
            phpdbg_globals.sigsegv_bailout = __orig_bailout;
            phpdbg_print(
                P_ERROR as ::core::ffi::c_int,
                phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                b"Could not fetch data, invalid data source\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
        phpdbg_globals.sigsegv_bailout = __orig_bailout;
        php_output_deactivate();
        *output_globals_ptr = original_output_globals;
        return SUCCESS as ::core::ffi::c_int;
    }
    if php_zend_type_core::flags_are_clear(phpdbg_globals.flags as ::core::ffi::c_ulonglong, PHPDBG_IS_STEPONEVAL) {
        phpdbg_globals.flags = (phpdbg_globals.flags as ::core::ffi::c_ulonglong
            & !PHPDBG_IS_STEPPING) as uint64_t;
    }
    phpdbg_globals.flags = (phpdbg_globals.flags as ::core::ffi::c_ulonglong
        | PHPDBG_IN_EVAL) as uint64_t;
    let mut __orig_bailout_0: *mut sigjmp_buf = executor_globals.bailout;
    let mut __bailout_0: sigjmp_buf = [__jmp_buf_tag {
        __jmpbuf: [0; 8],
        __mask_was_saved: 0,
        __saved_mask: __sigset_t { __val: [0; 16] },
    }; 1];
    executor_globals.bailout = &raw mut __bailout_0;
    if __sigsetjmp(&raw mut __bailout_0 as *mut __jmp_buf_tag, 0 as ::core::ffi::c_int)
        == 0 as ::core::ffi::c_int
    {
        if zend_eval_stringl(
            (*param).str_0,
            (*param).len,
            &raw mut retval,
            b"eval()'d code\0" as *const u8 as *const ::core::ffi::c_char,
        ) as ::core::ffi::c_int == SUCCESS as ::core::ffi::c_int
        {
            if php_zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
                ex = executor_globals.exception;
                zend_exception_error(executor_globals.exception, E_ERROR);
            } else {
                zend_print_zval_r(&raw mut retval, 0 as ::core::ffi::c_int);
                phpdbg_out_internal(
                    phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                    b"\n\0" as *const u8 as *const ::core::ffi::c_char,
                );
                zval_ptr_dtor(&raw mut retval);
            }
        }
    } else {
        executor_globals.bailout = __orig_bailout_0;
        phpdbg_globals.unclean_eval = 1 as ::core::ffi::c_int != 0;
        if php_zend_type_core::ptr_is_present(ex.is_null()) {
            zend_object_release(ex);
        }
        executor_globals.current_execute_data = original_execute_data
            as *mut _zend_execute_data;
        executor_globals.vm_stack_top = (*original_stack).top;
        executor_globals.vm_stack_end = (*original_stack).end;
        executor_globals.vm_stack = original_stack;
        executor_globals.exit_status = 0 as ::core::ffi::c_int;
    }
    executor_globals.bailout = __orig_bailout_0;
    phpdbg_globals.flags = (phpdbg_globals.flags as ::core::ffi::c_ulonglong
        & !PHPDBG_IN_EVAL) as uint64_t;
    if php_zend_type_core::value_is_nonzero(stepping as ::core::ffi::c_int)
        && php_zend_type_core::flags_are_clear(phpdbg_globals.flags as ::core::ffi::c_ulonglong, PHPDBG_IS_STEPONEVAL)
    {
        phpdbg_globals.flags = (phpdbg_globals.flags as ::core::ffi::c_ulonglong
            | PHPDBG_IS_STEPPING) as uint64_t;
    }
    compiler_globals.unclean_shutdown = 0 as ::core::ffi::c_int != 0;
    php_output_deactivate();
    *output_globals_ptr = original_output_globals;
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_do_back(
    mut param: *const phpdbg_param_t,
) -> ::core::ffi::c_int {
    if !phpdbg_globals.in_execution {
        phpdbg_print(
            P_ERROR as ::core::ffi::c_int,
            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
            b"Not executing!\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return SUCCESS as ::core::ffi::c_int;
    }
    if php_zend_type_core::ptr_is_absent(param.is_null()) {
        phpdbg_dump_backtrace(0 as size_t);
    } else {
        phpdbg_dump_backtrace((*param).num as size_t);
    }
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_do_generator(
    mut param: *const phpdbg_param_t,
) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = 0;
    if !phpdbg_globals.in_execution {
        phpdbg_print(
            P_ERROR as ::core::ffi::c_int,
            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
            b"Not executing!\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return SUCCESS as ::core::ffi::c_int;
    }
    if php_zend_type_core::ptr_is_present(param.is_null()) {
        i = (*param).num as ::core::ffi::c_int;
        let mut obj: *mut *mut zend_object = executor_globals
            .objects_store
            .object_buckets
            .offset(i as isize);
        if (i as uint32_t) < executor_globals.objects_store.top && php_zend_type_core::ptr_is_present((*obj).is_null())
            && php_zend_type_core::flags_are_clear(*obj as uintptr_t, OBJ_BUCKET_INVALID as uintptr_t)
            && (**obj).ce == zend_ce_generator
        {
            let mut gen: *mut zend_generator = *obj as *mut zend_generator;
            if php_zend_type_core::ptr_is_present((*gen).execute_data.is_null()) {
                if (*zend_generator_get_current(gen)).flags as ::core::ffi::c_int & ZEND_GENERATOR_CURRENTLY_RUNNING as ::core::ffi::c_int != 0
                {
                    phpdbg_print(
                        P_ERROR as ::core::ffi::c_int,
                        phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                        b"Generator currently running\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                } else {
                    phpdbg_open_generator_frame(gen);
                }
            } else {
                phpdbg_print(
                    P_ERROR as ::core::ffi::c_int,
                    phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                    b"Generator already closed\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
        } else {
            phpdbg_print(
                P_ERROR as ::core::ffi::c_int,
                phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                b"Invalid object handle\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
    } else {
        i = 0 as ::core::ffi::c_int;
        while (i as uint32_t) < executor_globals.objects_store.top {
            let mut obj_0: *mut zend_object = *executor_globals
                .objects_store
                .object_buckets
                .offset(i as isize);
            if php_zend_type_core::ptr_is_present(obj_0.is_null())
                && php_zend_type_core::flags_are_clear(obj_0 as uintptr_t, OBJ_BUCKET_INVALID as uintptr_t)
                && (*obj_0).ce == zend_ce_generator
            {
                let mut gen_0: *mut zend_generator = obj_0 as *mut zend_generator;
                let mut current: *mut zend_generator = zend_generator_get_current(gen_0);
                if php_zend_type_core::ptr_is_present((*gen_0).execute_data.is_null()) {
                    let mut s: *mut zend_string = phpdbg_compile_stackframe(
                        (*gen_0).execute_data,
                    );
                    phpdbg_out_internal(
                        phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                        b"#%d: %.*s\0" as *const u8 as *const ::core::ffi::c_char,
                        i,
                        (*s).len as ::core::ffi::c_int,
                        &raw mut (*s).val as *mut ::core::ffi::c_char,
                    );
                    zend_string_release(s as *mut zend_string);
                    if gen_0 != current {
                        if (*gen_0).node.parent != current {
                            phpdbg_out_internal(
                                phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                                b" with direct parent #%d and\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                (*(*gen_0).node.parent).std.handle,
                            );
                        }
                        phpdbg_out_internal(
                            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                            b" executing #%d currently\0" as *const u8
                                as *const ::core::ffi::c_char,
                            (*current).std.handle,
                        );
                    }
                    phpdbg_out_internal(
                        phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                        b"\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            }
            i += 1;
        }
    }
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_do_print(
    mut param: *const phpdbg_param_t,
) -> ::core::ffi::c_int {
    if php_zend_type_core::ptr_is_absent(param.is_null())
        || (*param).type_0 as ::core::ffi::c_uint
            == EMPTY_PARAM as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return phpdbg_do_print_stack(param)
    } else {
        match (*param).type_0 as ::core::ffi::c_uint {
            5 => return phpdbg_do_print_func(param),
            4 => return phpdbg_do_print_method(param),
            _ => {
                phpdbg_print(
                    P_ERROR as ::core::ffi::c_int,
                    phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                    b"Invalid arguments to print, expected nothing, function name or method name\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
                return SUCCESS as ::core::ffi::c_int;
            }
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_do_info(
    mut param: *const phpdbg_param_t,
) -> ::core::ffi::c_int {
    phpdbg_out_internal(
        phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
        b"Execution Context Information\n\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    phpdbg_print(
        P_WRITELN as ::core::ffi::c_int,
        phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
        b"Readline   unavailable\0" as *const u8 as *const ::core::ffi::c_char,
    );
    phpdbg_print(
        P_WRITELN as ::core::ffi::c_int,
        phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
        b"Exec       %s\0" as *const u8 as *const ::core::ffi::c_char,
        if php_zend_type_core::ptr_is_present(phpdbg_globals.exec.is_null()) {
            phpdbg_globals.exec as *const ::core::ffi::c_char
        } else {
            b"none\0" as *const u8 as *const ::core::ffi::c_char
        },
    );
    phpdbg_print(
        P_WRITELN as ::core::ffi::c_int,
        phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
        b"Compiled   %s\0" as *const u8 as *const ::core::ffi::c_char,
        if php_zend_type_core::ptr_is_present(phpdbg_globals.ops.is_null()) {
            b"yes\0" as *const u8 as *const ::core::ffi::c_char
        } else {
            b"no\0" as *const u8 as *const ::core::ffi::c_char
        },
    );
    phpdbg_print(
        P_WRITELN as ::core::ffi::c_int,
        phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
        b"Stepping   %s\0" as *const u8 as *const ::core::ffi::c_char,
        if php_zend_type_core::flags_any_set(phpdbg_globals.flags as ::core::ffi::c_ulonglong, PHPDBG_IS_STEPPING) {
            b"on\0" as *const u8 as *const ::core::ffi::c_char
        } else {
            b"off\0" as *const u8 as *const ::core::ffi::c_char
        },
    );
    phpdbg_print(
        P_WRITELN as ::core::ffi::c_int,
        phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
        b"Quietness  %s\0" as *const u8 as *const ::core::ffi::c_char,
        if php_zend_type_core::flags_any_set(phpdbg_globals.flags as ::core::ffi::c_ulonglong, PHPDBG_IS_QUIET) {
            b"on\0" as *const u8 as *const ::core::ffi::c_char
        } else {
            b"off\0" as *const u8 as *const ::core::ffi::c_char
        },
    );
    if php_zend_type_core::ptr_is_present(phpdbg_globals.ops.is_null()) {
        phpdbg_print(
            P_WRITELN as ::core::ffi::c_int,
            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
            b"Opcodes    %d\0" as *const u8 as *const ::core::ffi::c_char,
            (*phpdbg_globals.ops).last,
        );
        phpdbg_print(
            P_WRITELN as ::core::ffi::c_int,
            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
            b"Variables  %d\0" as *const u8 as *const ::core::ffi::c_char,
            if php_zend_type_core::value_is_nonzero((*phpdbg_globals.ops).last_var) {
                (*phpdbg_globals.ops).last_var - 1 as ::core::ffi::c_int
            } else {
                0 as ::core::ffi::c_int
            },
        );
    }
    phpdbg_print(
        P_WRITELN as ::core::ffi::c_int,
        phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
        b"Executing  %s\0" as *const u8 as *const ::core::ffi::c_char,
        if php_zend_type_core::value_is_nonzero(phpdbg_globals.in_execution as ::core::ffi::c_int) {
            b"yes\0" as *const u8 as *const ::core::ffi::c_char
        } else {
            b"no\0" as *const u8 as *const ::core::ffi::c_char
        },
    );
    if phpdbg_globals.in_execution {
        phpdbg_print(
            P_WRITELN as ::core::ffi::c_int,
            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
            b"VM Return  %d\0" as *const u8 as *const ::core::ffi::c_char,
            phpdbg_globals.vmret,
        );
    }
    phpdbg_print(
        P_WRITELN as ::core::ffi::c_int,
        phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
        b"Classes    %d\0" as *const u8 as *const ::core::ffi::c_char,
        zend_hash_num_elements(executor_globals.class_table),
    );
    phpdbg_print(
        P_WRITELN as ::core::ffi::c_int,
        phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
        b"Functions  %d\0" as *const u8 as *const ::core::ffi::c_char,
        zend_hash_num_elements(executor_globals.function_table),
    );
    phpdbg_print(
        P_WRITELN as ::core::ffi::c_int,
        phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
        b"Constants  %d\0" as *const u8 as *const ::core::ffi::c_char,
        zend_hash_num_elements(executor_globals.zend_constants),
    );
    phpdbg_print(
        P_WRITELN as ::core::ffi::c_int,
        phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
        b"Included   %d\0" as *const u8 as *const ::core::ffi::c_char,
        zend_hash_num_elements(&raw mut executor_globals.included_files),
    );
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_do_set(
    mut param: *const phpdbg_param_t,
) -> ::core::ffi::c_int {
    phpdbg_print(
        P_ERROR as ::core::ffi::c_int,
        phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
        b"No set command selected!\0" as *const u8 as *const ::core::ffi::c_char,
    );
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_do_break(
    mut param: *const phpdbg_param_t,
) -> ::core::ffi::c_int {
    if php_zend_type_core::ptr_is_absent(param.is_null()) {
        if php_zend_type_core::ptr_is_present(phpdbg_globals.exec.is_null()) {
            phpdbg_set_breakpoint_file(
                zend_get_executed_filename(),
                strlen(zend_get_executed_filename()),
                zend_get_executed_lineno() as zend_ulong,
            );
        } else {
            phpdbg_print(
                P_ERROR as ::core::ffi::c_int,
                phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                b"Execution context not set!\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    } else {
        match (*param).type_0 as ::core::ffi::c_uint {
            1 => {
                phpdbg_set_breakpoint_opline((*param).addr);
            }
            6 => {
                if php_zend_type_core::ptr_is_present(phpdbg_globals.exec.is_null()) {
                    phpdbg_set_breakpoint_file(
                        phpdbg_current_file(),
                        strlen(phpdbg_current_file()),
                        (*param).num as zend_ulong,
                    );
                } else {
                    phpdbg_print(
                        P_ERROR as ::core::ffi::c_int,
                        phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                        b"Execution context not set!\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
            }
            4 => {
                phpdbg_set_breakpoint_method(
                    (*param).method.class,
                    (*param).method.name,
                );
            }
            8 => {
                phpdbg_set_breakpoint_method_opline(
                    (*param).method.class,
                    (*param).method.name,
                    (*param).num as zend_ulong,
                );
            }
            7 => {
                phpdbg_set_breakpoint_function_opline(
                    (*param).str_0,
                    (*param).num as zend_ulong,
                );
            }
            2 => {
                phpdbg_set_breakpoint_file(
                    (*param).file.name,
                    0 as size_t,
                    (*param).file.line,
                );
            }
            3 => {
                phpdbg_set_breakpoint_file_opline(
                    (*param).file.name,
                    (*param).file.line,
                );
            }
            12 => {
                phpdbg_set_breakpoint_expression((*param).str_0, (*param).len);
            }
            5 => {
                phpdbg_set_breakpoint_symbol((*param).str_0, (*param).len);
            }
            13 => {
                phpdbg_set_breakpoint_opcode((*param).str_0, (*param).len);
            }
            _ => {
                phpdbg_print(
                    P_ERROR as ::core::ffi::c_int,
                    phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                    b"Unsupported parameter type (%s) for command\0" as *const u8
                        as *const ::core::ffi::c_char,
                    phpdbg_get_param_type(param),
                );
            }
        }
    }
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_do_sh(
    mut param: *const phpdbg_param_t,
) -> ::core::ffi::c_int {
    let mut fd: *mut FILE = ::core::ptr::null_mut::<FILE>();
    fd = popen((*param).str_0, b"w\0" as *const u8 as *const ::core::ffi::c_char);
    if php_zend_type_core::ptr_is_present(fd.is_null()) {
        pclose(fd);
    } else {
        phpdbg_print(
            P_ERROR as ::core::ffi::c_int,
            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
            b"Failed to execute %s\0" as *const u8 as *const ::core::ffi::c_char,
            (*param).str_0,
        );
    }
    return SUCCESS as ::core::ffi::c_int;
}
unsafe extern "C" fn add_module_info(
    mut module: *mut zend_module_entry,
) -> ::core::ffi::c_int {
    phpdbg_print(
        P_WRITE as ::core::ffi::c_int,
        phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
        b"%s\n\0" as *const u8 as *const ::core::ffi::c_char,
        (*module).name,
    );
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn add_zendext_info(mut ext: *mut zend_extension) {
    phpdbg_print(
        P_WRITE as ::core::ffi::c_int,
        phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
        b"%s\n\0" as *const u8 as *const ::core::ffi::c_char,
        (*ext).name,
    );
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_load_module_or_extension(
    mut path: *mut *mut ::core::ffi::c_char,
    mut name: *mut *const ::core::ffi::c_char,
) -> *const ::core::ffi::c_char {
    let mut current_block: u64;
    let mut handle: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
        ::core::ffi::c_void,
    >();
    let mut extension_dir: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    extension_dir = zend_ini_string_ex(
        b"extension_dir\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"extension_dir\0" as *const u8 as *const ::core::ffi::c_char),
        0 as ::core::ffi::c_int,
        ::core::ptr::null_mut::<bool>(),
    );
    if !(!strchr(*path, '/' as i32).is_null() || !strchr(*path, DEFAULT_SLASH).is_null())
    {
        if php_zend_type_core::ptr_is_present(extension_dir.is_null())
            && *extension_dir.offset(0 as ::core::ffi::c_int as isize)
                as ::core::ffi::c_int != 0
        {
            let mut libpath: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                ::core::ffi::c_char,
            >();
            let mut extension_dir_len: ::core::ffi::c_int = strlen(extension_dir)
                as ::core::ffi::c_int;
            if *extension_dir
                .offset((extension_dir_len - 1 as ::core::ffi::c_int) as isize)
                as ::core::ffi::c_int == '/' as i32
            {
                zend_spprintf(
                    &raw mut libpath,
                    0 as size_t,
                    b"%s%s\0" as *const u8 as *const ::core::ffi::c_char,
                    extension_dir,
                    *path,
                );
            } else {
                zend_spprintf(
                    &raw mut libpath,
                    0 as size_t,
                    b"%s%c%s\0" as *const u8 as *const ::core::ffi::c_char,
                    extension_dir,
                    DEFAULT_SLASH,
                    *path,
                );
            }
            _efree(*path as *mut ::core::ffi::c_void);
            *path = libpath;
        } else {
            phpdbg_print(
                P_ERROR as ::core::ffi::c_int,
                phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                b"Not a full path given or extension_dir ini setting is not set\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            return ::core::ptr::null::<::core::ffi::c_char>();
        }
    }
    handle = dlopen(*path, PHP_RTLD_MODE | RTLD_GLOBAL);
    if php_zend_type_core::ptr_is_absent(handle.is_null()) {
        phpdbg_print(
            P_ERROR as ::core::ffi::c_int,
            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            dlerror(),
        );
        return ::core::ptr::null::<::core::ffi::c_char>();
    }
    let mut new_extension: *mut zend_extension = ::core::ptr::null_mut::<
        zend_extension,
    >();
    let mut extension_version_info: *const zend_extension_version_info = dlsym(
        handle,
        b"extension_version_info\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *const zend_extension_version_info;
    if php_zend_type_core::ptr_is_absent(extension_version_info.is_null()) {
        extension_version_info = dlsym(
            handle,
            b"_extension_version_info\0" as *const u8 as *const ::core::ffi::c_char,
        ) as *const zend_extension_version_info;
    }
    new_extension = dlsym(
        handle,
        b"zend_extension_entry\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut zend_extension;
    if php_zend_type_core::ptr_is_absent(new_extension.is_null()) {
        new_extension = dlsym(
            handle,
            b"_zend_extension_entry\0" as *const u8 as *const ::core::ffi::c_char,
        ) as *mut zend_extension;
    }
    if php_zend_type_core::ptr_is_absent(extension_version_info.is_null()) || php_zend_type_core::ptr_is_absent(new_extension.is_null()) {
        let mut module_entry: *mut zend_module_entry = ::core::ptr::null_mut::<
            zend_module_entry,
        >();
        let mut get_module: Option<unsafe extern "C" fn() -> *mut zend_module_entry> = None;
        get_module = ::core::mem::transmute::<
            *mut ::core::ffi::c_void,
            Option<unsafe extern "C" fn() -> *mut zend_module_entry>,
        >(dlsym(handle, b"get_module\0" as *const u8 as *const ::core::ffi::c_char));
        if get_module.is_none() {
            get_module = ::core::mem::transmute::<
                *mut ::core::ffi::c_void,
                Option<unsafe extern "C" fn() -> *mut zend_module_entry>,
            >(
                dlsym(
                    handle,
                    b"_get_module\0" as *const u8 as *const ::core::ffi::c_char,
                ),
            );
        }
        if get_module.is_none() {
            phpdbg_print(
                P_ERROR as ::core::ffi::c_int,
                phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                b"This shared object is nor a Zend extension nor a module\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        } else {
            module_entry = get_module.expect("non-null function pointer")();
            *name = (*module_entry).name;
            if strcmp(
                b"API420250925,NTS\0" as *const u8 as *const ::core::ffi::c_char,
                (*module_entry).build_id,
            ) != 0
            {
                phpdbg_print(
                    P_ERROR as ::core::ffi::c_int,
                    phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                    b"%s was built with configuration %s, whereas running engine is %s\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    (*module_entry).name,
                    (*module_entry).build_id,
                    b"API420250925,NTS\0" as *const u8 as *const ::core::ffi::c_char,
                );
            } else {
                module_entry = zend_register_module_ex(module_entry, MODULE_PERSISTENT);
                if php_zend_type_core::ptr_is_absent(module_entry.is_null()) {
                    phpdbg_print(
                        P_ERROR as ::core::ffi::c_int,
                        phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                        b"Unable to register module %s\0" as *const u8
                            as *const ::core::ffi::c_char,
                        *name,
                    );
                } else {
                    (*module_entry).handle = handle;
                    if zend_startup_module_ex(module_entry) as ::core::ffi::c_int
                        == FAILURE as ::core::ffi::c_int
                    {
                        phpdbg_print(
                            P_ERROR as ::core::ffi::c_int,
                            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                            b"Unable to startup module %s\0" as *const u8
                                as *const ::core::ffi::c_char,
                            (*module_entry).name,
                        );
                    } else {
                        if (*module_entry).request_startup_func.is_some() {
                            if (*module_entry)
                                .request_startup_func
                                .expect(
                                    "non-null function pointer",
                                )(MODULE_PERSISTENT, (*module_entry).module_number)
                                as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
                            {
                                phpdbg_print(
                                    P_ERROR as ::core::ffi::c_int,
                                    phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                                    b"Unable to initialize module %s\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    (*module_entry).name,
                                );
                                current_block = 5855612747012821124;
                            } else {
                                current_block = 12556861819962772176;
                            }
                        } else {
                            current_block = 12556861819962772176;
                        }
                        match current_block {
                            5855612747012821124 => {}
                            _ => {
                                return b"module\0" as *const u8
                                    as *const ::core::ffi::c_char;
                            }
                        }
                    }
                }
            }
        }
    } else if (*extension_version_info).zend_extension_api_no != ZEND_EXTENSION_API_NO
        && ((*new_extension).api_no_check.is_none()
            || (*new_extension)
                .api_no_check
                .expect("non-null function pointer")(ZEND_EXTENSION_API_NO)
                != SUCCESS as ::core::ffi::c_int)
    {
        phpdbg_print(
            P_ERROR as ::core::ffi::c_int,
            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
            b"%s requires Zend Engine API version %d, which does not match the installed Zend Engine API version %d\0"
                as *const u8 as *const ::core::ffi::c_char,
            (*new_extension).name,
            (*extension_version_info).zend_extension_api_no,
            ZEND_EXTENSION_API_NO,
        );
    } else if strcmp(
        b"API420250925,NTS\0" as *const u8 as *const ::core::ffi::c_char,
        (*extension_version_info).build_id,
    ) != 0
        && ((*new_extension).build_id_check.is_none()
            || (*new_extension)
                .build_id_check
                .expect(
                    "non-null function pointer",
                )(b"API420250925,NTS\0" as *const u8 as *const ::core::ffi::c_char)
                != SUCCESS as ::core::ffi::c_int)
    {
        phpdbg_print(
            P_ERROR as ::core::ffi::c_int,
            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
            b"%s was built with configuration %s, whereas running engine is %s\0"
                as *const u8 as *const ::core::ffi::c_char,
            (*new_extension).name,
            (*extension_version_info).build_id,
            b"API420250925,NTS\0" as *const u8 as *const ::core::ffi::c_char,
        );
    } else {
        *name = (*new_extension).name;
        zend_register_extension(new_extension, handle);
        if (*new_extension).startup.is_some() {
            if (*new_extension)
                .startup
                .expect("non-null function pointer")(new_extension)
                != SUCCESS as ::core::ffi::c_int
            {
                phpdbg_print(
                    P_ERROR as ::core::ffi::c_int,
                    phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                    b"Unable to startup Zend extension %s\0" as *const u8
                        as *const ::core::ffi::c_char,
                    (*new_extension).name,
                );
                current_block = 5855612747012821124;
            } else {
                zend_append_version_info(new_extension);
                current_block = 1118134448028020070;
            }
        } else {
            current_block = 1118134448028020070;
        }
        match current_block {
            5855612747012821124 => {}
            _ => return b"Zend extension\0" as *const u8 as *const ::core::ffi::c_char,
        }
    }
    dlclose(handle);
    return ::core::ptr::null::<::core::ffi::c_char>();
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_do_dl(
    mut param: *const phpdbg_param_t,
) -> ::core::ffi::c_int {
    let mut type_0: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut name: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut path: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if php_zend_type_core::ptr_is_absent(param.is_null())
        || (*param).type_0 as ::core::ffi::c_uint
            == EMPTY_PARAM as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        phpdbg_print(
            P_NOTICE as ::core::ffi::c_int,
            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
            b"Zend extensions\0" as *const u8 as *const ::core::ffi::c_char,
        );
        zend_llist_apply(
            &raw mut zend_extensions,
            ::core::mem::transmute::<
                Option<unsafe extern "C" fn(*mut zend_extension) -> ()>,
                llist_apply_func_t,
            >(Some(add_zendext_info as unsafe extern "C" fn(*mut zend_extension) -> ())),
        );
        phpdbg_out_internal(
            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
            b"\n\0" as *const u8 as *const ::core::ffi::c_char,
        );
        phpdbg_print(
            P_NOTICE as ::core::ffi::c_int,
            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
            b"Modules\0" as *const u8 as *const ::core::ffi::c_char,
        );
        zend_hash_apply(
            &raw mut module_registry,
            ::core::mem::transmute::<
                Option<
                    unsafe extern "C" fn(*mut zend_module_entry) -> ::core::ffi::c_int,
                >,
                apply_func_t,
            >(
                Some(
                    add_module_info
                        as unsafe extern "C" fn(
                            *mut zend_module_entry,
                        ) -> ::core::ffi::c_int,
                ),
            ),
        );
    } else {
        match (*param).type_0 as ::core::ffi::c_uint {
            5 => {
                path = _estrndup((*param).str_0, (*param).len);
                phpdbg_activate_err_buf(1 as ::core::ffi::c_int != 0);
                type_0 = phpdbg_load_module_or_extension(&raw mut path, &raw mut name);
                if php_zend_type_core::ptr_is_absent(type_0.is_null()) {
                    phpdbg_print(
                        P_ERROR as ::core::ffi::c_int,
                        phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                        b"Could not load %s, not found or invalid zend extension / module: %s\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        path,
                        phpdbg_globals.err_buf.msg,
                    );
                } else {
                    phpdbg_print(
                        P_NOTICE as ::core::ffi::c_int,
                        phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                        b"Successfully loaded the %s %s at path %s\0" as *const u8
                            as *const ::core::ffi::c_char,
                        type_0,
                        name,
                        path,
                    );
                }
                phpdbg_activate_err_buf(0 as ::core::ffi::c_int != 0);
                phpdbg_free_err_buf();
                _efree(path as *mut ::core::ffi::c_void);
            }
            _ => {
                phpdbg_print(
                    P_ERROR as ::core::ffi::c_int,
                    phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                    b"Unsupported parameter type (%s) for command\0" as *const u8
                        as *const ::core::ffi::c_char,
                    phpdbg_get_param_type(param),
                );
            }
        }
    }
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_do_source(
    mut param: *const phpdbg_param_t,
) -> ::core::ffi::c_int {
    let mut sb: zend_stat_t = stat {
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
    if stat((*param).str_0, &raw mut sb) != -(1 as ::core::ffi::c_int) {
        phpdbg_try_file_init((*param).str_0, (*param).len, 0 as ::core::ffi::c_int != 0);
    } else {
        phpdbg_print(
            P_ERROR as ::core::ffi::c_int,
            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
            b"Failed to stat %s, file does not exist\0" as *const u8
                as *const ::core::ffi::c_char,
            (*param).str_0,
        );
    }
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_do_export(
    mut param: *const phpdbg_param_t,
) -> ::core::ffi::c_int {
    let mut handle: *mut FILE = fopen(
        (*param).str_0,
        b"w+\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut FILE;
    if php_zend_type_core::ptr_is_present(handle.is_null()) {
        phpdbg_export_breakpoints(handle);
        fclose(handle);
    } else {
        phpdbg_print(
            P_ERROR as ::core::ffi::c_int,
            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
            b"Failed to open or create %s, check path and permissions\0" as *const u8
                as *const ::core::ffi::c_char,
            (*param).str_0,
        );
    }
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_do_register(
    mut param: *const phpdbg_param_t,
) -> ::core::ffi::c_int {
    let mut function: *mut zend_function = ::core::ptr::null_mut::<zend_function>();
    let mut lcname: *mut ::core::ffi::c_char = zend_str_tolower_dup(
        (*param).str_0,
        (*param).len,
    );
    let mut lcname_len: size_t = (*param).len;
    if !zend_hash_str_exists(&raw mut phpdbg_globals.registered, lcname, lcname_len) {
        function = zend_hash_str_find_ptr(
            executor_globals.function_table,
            lcname,
            lcname_len,
        ) as *mut zend_function;
        if php_zend_type_core::ptr_is_present(function.is_null()) {
            zend_hash_str_update_ptr(
                &raw mut phpdbg_globals.registered,
                lcname,
                lcname_len,
                function as *mut ::core::ffi::c_void,
            );
            phpdbg_print(
                P_NOTICE as ::core::ffi::c_int,
                phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                b"Registered %s\0" as *const u8 as *const ::core::ffi::c_char,
                lcname,
            );
        } else {
            phpdbg_print(
                P_ERROR as ::core::ffi::c_int,
                phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                b"The requested function (%s) could not be found\0" as *const u8
                    as *const ::core::ffi::c_char,
                (*param).str_0,
            );
        }
    } else {
        phpdbg_print(
            P_ERROR as ::core::ffi::c_int,
            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
            b"The requested name (%s) is already in use\0" as *const u8
                as *const ::core::ffi::c_char,
            lcname,
        );
    }
    _efree(lcname as *mut ::core::ffi::c_void);
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_do_quit(
    mut param: *const phpdbg_param_t,
) -> ::core::ffi::c_int {
    phpdbg_globals.flags = (phpdbg_globals.flags as ::core::ffi::c_ulonglong
        | PHPDBG_IS_QUITTING) as uint64_t;
    phpdbg_globals.flags = (phpdbg_globals.flags as ::core::ffi::c_ulonglong
        & !PHPDBG_IS_CLEANING) as uint64_t;
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_do_clean(
    mut param: *const phpdbg_param_t,
) -> ::core::ffi::c_int {
    if phpdbg_globals.in_execution {
        if phpdbg_ask_user_permission(
            b"Do you really want to clean your current environment?\0" as *const u8
                as *const ::core::ffi::c_char,
        ) == FAILURE as ::core::ffi::c_int
        {
            return SUCCESS as ::core::ffi::c_int;
        }
    }
    phpdbg_out_internal(
        phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
        b"Cleaning Execution Environment\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    phpdbg_print(
        P_WRITELN as ::core::ffi::c_int,
        phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
        b"Classes    %d\0" as *const u8 as *const ::core::ffi::c_char,
        zend_hash_num_elements(executor_globals.class_table),
    );
    phpdbg_print(
        P_WRITELN as ::core::ffi::c_int,
        phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
        b"Functions  %d\0" as *const u8 as *const ::core::ffi::c_char,
        zend_hash_num_elements(executor_globals.function_table),
    );
    phpdbg_print(
        P_WRITELN as ::core::ffi::c_int,
        phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
        b"Constants  %d\0" as *const u8 as *const ::core::ffi::c_char,
        zend_hash_num_elements(executor_globals.zend_constants),
    );
    phpdbg_print(
        P_WRITELN as ::core::ffi::c_int,
        phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
        b"Includes   %d\0" as *const u8 as *const ::core::ffi::c_char,
        zend_hash_num_elements(&raw mut executor_globals.included_files),
    );
    phpdbg_clean(1 as ::core::ffi::c_int != 0, 0 as ::core::ffi::c_int != 0);
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_do_clear(
    mut param: *const phpdbg_param_t,
) -> ::core::ffi::c_int {
    phpdbg_out_internal(
        phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
        b"Clearing Breakpoints\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    phpdbg_print(
        P_WRITELN as ::core::ffi::c_int,
        phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
        b"File              %d\0" as *const u8 as *const ::core::ffi::c_char,
        zend_hash_num_elements(
            (&raw mut phpdbg_globals.bp as *mut HashTable)
                .offset(PHPDBG_BREAK_FILE as isize) as *mut HashTable,
        ),
    );
    phpdbg_print(
        P_WRITELN as ::core::ffi::c_int,
        phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
        b"Functions         %d\0" as *const u8 as *const ::core::ffi::c_char,
        zend_hash_num_elements(
            (&raw mut phpdbg_globals.bp as *mut HashTable)
                .offset(PHPDBG_BREAK_SYM as isize) as *mut HashTable,
        ),
    );
    phpdbg_print(
        P_WRITELN as ::core::ffi::c_int,
        phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
        b"Methods           %d\0" as *const u8 as *const ::core::ffi::c_char,
        zend_hash_num_elements(
            (&raw mut phpdbg_globals.bp as *mut HashTable)
                .offset(PHPDBG_BREAK_METHOD as isize) as *mut HashTable,
        ),
    );
    phpdbg_print(
        P_WRITELN as ::core::ffi::c_int,
        phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
        b"Oplines           %d\0" as *const u8 as *const ::core::ffi::c_char,
        zend_hash_num_elements(
            (&raw mut phpdbg_globals.bp as *mut HashTable)
                .offset(PHPDBG_BREAK_OPLINE as isize) as *mut HashTable,
        ),
    );
    phpdbg_print(
        P_WRITELN as ::core::ffi::c_int,
        phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
        b"File oplines      %d\0" as *const u8 as *const ::core::ffi::c_char,
        zend_hash_num_elements(
            (&raw mut phpdbg_globals.bp as *mut HashTable)
                .offset(PHPDBG_BREAK_FILE_OPLINE as isize) as *mut HashTable,
        ),
    );
    phpdbg_print(
        P_WRITELN as ::core::ffi::c_int,
        phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
        b"Function oplines  %d\0" as *const u8 as *const ::core::ffi::c_char,
        zend_hash_num_elements(
            (&raw mut phpdbg_globals.bp as *mut HashTable)
                .offset(PHPDBG_BREAK_FUNCTION_OPLINE as isize) as *mut HashTable,
        ),
    );
    phpdbg_print(
        P_WRITELN as ::core::ffi::c_int,
        phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
        b"Method oplines    %d\0" as *const u8 as *const ::core::ffi::c_char,
        zend_hash_num_elements(
            (&raw mut phpdbg_globals.bp as *mut HashTable)
                .offset(PHPDBG_BREAK_METHOD_OPLINE as isize) as *mut HashTable,
        ),
    );
    phpdbg_print(
        P_WRITELN as ::core::ffi::c_int,
        phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
        b"Conditionals      %d\0" as *const u8 as *const ::core::ffi::c_char,
        zend_hash_num_elements(
            (&raw mut phpdbg_globals.bp as *mut HashTable)
                .offset(PHPDBG_BREAK_COND as isize) as *mut HashTable,
        ),
    );
    phpdbg_clear_breakpoints();
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_do_list(
    mut param: *const phpdbg_param_t,
) -> ::core::ffi::c_int {
    if php_zend_type_core::ptr_is_absent(param.is_null()) {
        return phpdbg_do_list_lines(param)
    } else {
        match (*param).type_0 as ::core::ffi::c_uint {
            6 => return phpdbg_do_list_lines(param),
            2 => return phpdbg_do_list_lines(param),
            5 => {
                phpdbg_list_function_byname((*param).str_0, (*param).len);
            }
            4 => return phpdbg_do_list_method(param),
            _ => {
                phpdbg_print(
                    P_ERROR as ::core::ffi::c_int,
                    phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                    b"Unsupported parameter type (%s) for command\0" as *const u8
                        as *const ::core::ffi::c_char,
                    phpdbg_get_param_type(param),
                );
            }
        }
    }
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_do_watch(
    mut param: *const phpdbg_param_t,
) -> ::core::ffi::c_int {
    if php_zend_type_core::ptr_is_absent(param.is_null())
        || (*param).type_0 as ::core::ffi::c_uint
            == EMPTY_PARAM as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        phpdbg_list_watchpoints();
    } else {
        match (*param).type_0 as ::core::ffi::c_uint {
            5 => {
                phpdbg_create_var_watchpoint((*param).str_0, (*param).len);
            }
            _ => {
                phpdbg_print(
                    P_ERROR as ::core::ffi::c_int,
                    phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                    b"Unsupported parameter type (%s) for command\0" as *const u8
                        as *const ::core::ffi::c_char,
                    phpdbg_get_param_type(param),
                );
            }
        }
    }
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_interactive(
    mut allow_async_unsafe: bool,
    mut input: *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut ret: ::core::ffi::c_int = SUCCESS as ::core::ffi::c_int;
    let mut stack: phpdbg_param_t = _phpdbg_param {
        type_0: EMPTY_PARAM,
        num: 0,
        addr: 0,
        file: C2RustUnnamed_34 {
            name: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            line: 0,
        },
        method: C2RustUnnamed_33 {
            class: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            name: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        },
        str_0: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        len: 0,
        next: ::core::ptr::null_mut::<phpdbg_param_t>(),
        top: ::core::ptr::null_mut::<phpdbg_param_t>(),
    };
    phpdbg_globals.flags = (phpdbg_globals.flags as ::core::ffi::c_ulonglong
        | PHPDBG_IS_INTERACTIVE) as uint64_t;
    while ret == SUCCESS as ::core::ffi::c_int || ret == FAILURE as ::core::ffi::c_int {
        if php_zend_type_core::flags_any_set(phpdbg_globals.flags as ::core::ffi::c_ulonglong, PHPDBG_IS_STOPPING) {
            _zend_bailout(
                b"/home/hatch/workspace/php-src/sapi/phpdbg/phpdbg_prompt.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                1514 as uint32_t,
            );
        }
        if php_zend_type_core::ptr_is_absent(input.is_null())
            && {
                input = phpdbg_read_input(::core::ptr::null::<::core::ffi::c_char>());
                php_zend_type_core::ptr_is_absent(input.is_null())
            }
        {
            break;
        }
        stack.type_0 = STACK_PARAM;
        stack.addr = 0 as zend_ulong;
        stack.num = 0 as zend_long;
        stack.file.name = ::core::ptr::null_mut::<::core::ffi::c_char>();
        stack.file.line = 0 as zend_ulong;
        stack.method.class = ::core::ptr::null_mut::<::core::ffi::c_char>();
        stack.method.name = ::core::ptr::null_mut::<::core::ffi::c_char>();
        stack.str_0 = ::core::ptr::null_mut::<::core::ffi::c_char>();
        stack.len = 0 as size_t;
        stack.next = ::core::ptr::null_mut::<phpdbg_param_t>();
        stack.top = ::core::ptr::null_mut::<phpdbg_param_t>();
        if phpdbg_do_parse(&raw mut stack, input) <= 0 as ::core::ffi::c_int {
            phpdbg_activate_err_buf(1 as ::core::ffi::c_int != 0);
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
                ret = phpdbg_stack_execute(&raw mut stack, allow_async_unsafe);
            } else {
                executor_globals.bailout = __orig_bailout;
                phpdbg_stack_free(&raw mut stack);
                phpdbg_destroy_input(&raw mut input);
                _zend_bailout(
                    b"/home/hatch/workspace/php-src/sapi/phpdbg/phpdbg_prompt.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    1533 as uint32_t,
                );
            }
            executor_globals.bailout = __orig_bailout;
            match ret {
                -1 => {
                    if php_zend_type_core::flags_are_clear(phpdbg_globals.flags as ::core::ffi::c_ulonglong, PHPDBG_IS_STOPPING)
                    {
                        if !allow_async_unsafe
                            || phpdbg_call_register(&raw mut stack)
                                == FAILURE as ::core::ffi::c_int
                        {
                            if phpdbg_globals.err_buf.active {
                                phpdbg_output_err_buf(
                                    b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                                    phpdbg_globals.err_buf.msg,
                                );
                            }
                        }
                    }
                }
                PHPDBG_LEAVE | PHPDBG_FINISH | PHPDBG_UNTIL | PHPDBG_NEXT => {
                    phpdbg_activate_err_buf(0 as ::core::ffi::c_int != 0);
                    phpdbg_free_err_buf();
                    if !phpdbg_globals.in_execution
                        && php_zend_type_core::flags_are_clear(phpdbg_globals.flags as ::core::ffi::c_ulonglong, PHPDBG_IS_STOPPING)
                    {
                        phpdbg_print(
                            P_ERROR as ::core::ffi::c_int,
                            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                            b"Not running\0" as *const u8 as *const ::core::ffi::c_char,
                        );
                    }
                }
                _ => {}
            }
            phpdbg_activate_err_buf(0 as ::core::ffi::c_int != 0);
            phpdbg_free_err_buf();
        }
        phpdbg_stack_free(&raw mut stack);
        phpdbg_destroy_input(&raw mut input);
        phpdbg_globals.req_id = 0 as zend_ulong;
        input = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    if php_zend_type_core::ptr_is_present(input.is_null()) {
        phpdbg_stack_free(&raw mut stack);
        phpdbg_destroy_input(&raw mut input);
        phpdbg_globals.req_id = 0 as zend_ulong;
    }
    if phpdbg_globals.in_execution {
        phpdbg_restore_frame();
    }
    phpdbg_globals.flags = (phpdbg_globals.flags as ::core::ffi::c_ulonglong
        & !PHPDBG_IS_INTERACTIVE) as uint64_t;
    phpdbg_print_changed_zvals();
    return ret;
}
#[inline]
unsafe extern "C" fn list_code() {
    if php_zend_type_core::flags_are_clear(phpdbg_globals.flags as ::core::ffi::c_ulonglong, PHPDBG_IN_EVAL) {
        let mut file_char: *const ::core::ffi::c_char = zend_get_executed_filename();
        let mut file: *mut zend_string = zend_string_init(
            file_char,
            strlen(file_char),
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        phpdbg_list_file(
            file,
            3 as uint32_t,
            zend_get_executed_lineno().wrapping_sub(1 as uint32_t) as ::core::ffi::c_int,
            zend_get_executed_lineno(),
        );
        _efree(file as *mut ::core::ffi::c_void);
    }
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_execute_ex(mut execute_data: *mut zend_execute_data) {
    let mut current_block: u64;
    let mut original_in_execution: bool = phpdbg_globals.in_execution;
    if php_zend_type_core::flags_any_set(phpdbg_globals.flags as ::core::ffi::c_ulonglong, PHPDBG_IS_STOPPING)
        && php_zend_type_core::flags_are_clear(phpdbg_globals.flags as ::core::ffi::c_ulonglong, PHPDBG_IS_RUNNING)
    {
        _zend_bailout(
            b"/home/hatch/workspace/php-src/sapi/phpdbg/phpdbg_prompt.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1633 as uint32_t,
        );
    }
    phpdbg_globals.in_execution = 1 as ::core::ffi::c_int != 0;
    if zend_call_stack_overflowed(executor_globals.stack_limit) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        zend_call_stack_size_error();
        executor_globals.opline_before_exception = ::core::ptr::null::<zend_op>();
    }
    loop {
        let mut exception: *mut zend_object = executor_globals.exception;
        if php_zend_type_core::flags_any_set(phpdbg_globals.flags as ::core::ffi::c_ulonglong, PHPDBG_BP_RESOLVE_MASK)
        {
            phpdbg_resolve_op_array_breaks(&raw mut (*(*execute_data).func).op_array);
        }
        if php_zend_type_core::ptr_is_present(exception.is_null())
            && php_zend_type_core::value_is_nonzero(zend_is_unwind_exit(exception) as ::core::ffi::c_int)
        {
            _zend_bailout(
                b"/home/hatch/workspace/php-src/sapi/phpdbg/phpdbg_prompt.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                1663 as uint32_t,
            );
        }
        if php_zend_type_core::flags_any_set(phpdbg_globals.flags as ::core::ffi::c_ulonglong, PHPDBG_PREVENT_INTERACTIVE)
        {
            phpdbg_print_opline(execute_data, 0 as ::core::ffi::c_int != 0);
        } else {
            if php_zend_type_core::ptr_is_present(exception.is_null()) && phpdbg_globals.handled_exception != exception
                && php_zend_type_core::flags_are_clear(phpdbg_globals.flags as ::core::ffi::c_ulonglong, PHPDBG_IN_EVAL)
            {
                let mut prev_ex: *mut zend_execute_data = execute_data;
                loop {
                    prev_ex = zend_generator_check_placeholder_frame(prev_ex);
                    if !(php_zend_type_core::ptr_is_absent((*prev_ex).func.is_null())
                        || !((*(*prev_ex).func).common.type_0 as ::core::ffi::c_int
                            != ZEND_INTERNAL_FUNCTION))
                    {
                        if phpdbg_check_caught_ex(prev_ex, exception) {
                            current_block = 7559653098390572657;
                            break;
                        }
                    }
                    prev_ex = (*prev_ex).prev_execute_data as *mut zend_execute_data;
                    if php_zend_type_core::ptr_is_absent(prev_ex.is_null()) {
                        current_block = 7175849428784450219;
                        break;
                    }
                }
                match current_block {
                    7559653098390572657 => {}
                    _ => {
                        phpdbg_globals.handled_exception = exception;
                        let mut rv: zval = _zval_struct {
                            value: _zend_value { lval: 0 },
                            u1: C2RustUnnamed_0 { type_info: 0 },
                            u2: C2RustUnnamed { next: 0 },
                        };
                        let mut file: *mut zend_string = zval_get_string(
                            zend_read_property_ex(
                                zend_get_exception_base(exception),
                                exception,
                                *zend_known_strings
                                    .offset(ZEND_STR_FILE as ::core::ffi::c_int as isize)
                                    as *mut zend_string,
                                true_0 != 0,
                                &raw mut rv,
                            ) as *mut zval,
                        );
                        let mut line: zend_long = zval_get_long(
                            zend_read_property_ex(
                                zend_get_exception_base(exception),
                                exception,
                                *zend_known_strings
                                    .offset(ZEND_STR_LINE as ::core::ffi::c_int as isize)
                                    as *mut zend_string,
                                true_0 != 0,
                                &raw mut rv,
                            ),
                        );
                        let mut msg: *mut zend_string = zval_get_string(
                            zend_read_property_ex(
                                zend_get_exception_base(exception),
                                exception,
                                *zend_known_strings
                                    .offset(ZEND_STR_MESSAGE as ::core::ffi::c_int as isize)
                                    as *mut zend_string,
                                true_0 != 0,
                                &raw mut rv,
                            ) as *mut zval,
                        );
                        phpdbg_print(
                            P_ERROR as ::core::ffi::c_int,
                            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                            b"Uncaught %s in %s on line %ld: %.*s\0" as *const u8
                                as *const ::core::ffi::c_char,
                            &raw mut (*(*(*exception).ce).name).val
                                as *mut ::core::ffi::c_char,
                            &raw mut (*file).val as *mut ::core::ffi::c_char,
                            line,
                            if (*msg).len < 80 as size_t {
                                (*msg).len as ::core::ffi::c_int
                            } else {
                                80 as ::core::ffi::c_int
                            },
                            &raw mut (*msg).val as *mut ::core::ffi::c_char,
                        );
                        zend_string_release(msg as *mut zend_string);
                        zend_string_release(file as *mut zend_string);
                        if php_zend_type_core::ptr_is_present(exception.is_null()) {
                            let mut before_ex: *const zend_op = executor_globals
                                .opline_before_exception as *const zend_op;
                            let mut backup_opline: *const zend_op = ::core::ptr::null::<
                                zend_op,
                            >();
                            if php_zend_type_core::ptr_is_present(executor_globals.current_execute_data.is_null())
                                && php_zend_type_core::ptr_is_present((*executor_globals.current_execute_data).func.is_null())
                                && (*(*executor_globals.current_execute_data).func)
                                    .common
                                    .type_0 as ::core::ffi::c_int != ZEND_INTERNAL_FUNCTION
                            {
                                backup_opline = (*executor_globals.current_execute_data)
                                    .opline as *const zend_op;
                            }
                            zend_gc_addref(&raw mut (*exception).gc);
                            zend_clear_exception();
                            list_code();
                            match phpdbg_interactive(
                                1 as ::core::ffi::c_int != 0,
                                ::core::ptr::null_mut::<::core::ffi::c_char>(),
                            ) {
                                PHPDBG_LEAVE
                                | PHPDBG_FINISH
                                | PHPDBG_UNTIL
                                | PHPDBG_NEXT => {
                                    if php_zend_type_core::ptr_is_present(backup_opline.is_null())
                                        && ((*backup_opline).opcode as ::core::ffi::c_int
                                            == ZEND_HANDLE_EXCEPTION
                                            || (*backup_opline).opcode as ::core::ffi::c_int
                                                == ZEND_CATCH)
                                    {
                                        (*executor_globals.current_execute_data).opline = backup_opline
                                            as *const zend_op;
                                        executor_globals.exception = exception;
                                    } else {
                                        zend_throw_exception_internal(exception);
                                    }
                                    executor_globals.opline_before_exception = before_ex
                                        as *const zend_op;
                                }
                                _ => {}
                            }
                        } else {
                            list_code();
                            phpdbg_interactive(
                                1 as ::core::ffi::c_int != 0,
                                ::core::ptr::null_mut::<::core::ffi::c_char>(),
                            );
                        }
                        current_block = 12763772211291961065;
                    }
                }
            } else {
                current_block = 7559653098390572657;
            }
            match current_block {
                12763772211291961065 => {}
                _ => {
                    if !(phpdbg_globals.flags as ::core::ffi::c_ulonglong
                        & (PHPDBG_IN_COND_BP | PHPDBG_IS_INITIALIZING) != 0)
                    {
                        phpdbg_print_opline(execute_data, 0 as ::core::ffi::c_int != 0);
                        if php_zend_type_core::flags_any_set(phpdbg_globals.flags as ::core::ffi::c_ulonglong, PHPDBG_SEEK_MASK)
                            && php_zend_type_core::flags_are_clear(phpdbg_globals.flags as ::core::ffi::c_ulonglong, PHPDBG_IN_EVAL)
                        {
                            let mut address: zend_ulong = (*execute_data).opline
                                as zend_ulong;
                            if phpdbg_globals.seek_ex != execute_data {
                                if php_zend_type_core::flags_any_set(phpdbg_globals.flags as ::core::ffi::c_ulonglong, PHPDBG_IS_STEPPING)
                                {
                                    current_block = 14492261565926183070;
                                } else {
                                    current_block = 12763772211291961065;
                                }
                            } else {
                                if php_zend_type_core::flags_any_set(phpdbg_globals.flags as ::core::ffi::c_ulonglong, PHPDBG_IN_UNTIL)
                                {
                                    if zend_hash_index_exists(
                                        &raw mut phpdbg_globals.seek,
                                        address,
                                    ) as ::core::ffi::c_int != 0
                                        || php_zend_type_core::ptr_is_present(exception.is_null())
                                            && phpdbg_check_caught_ex(execute_data, exception)
                                                as ::core::ffi::c_int == 0 as ::core::ffi::c_int
                                    {
                                        phpdbg_globals.flags = (phpdbg_globals.flags
                                            as ::core::ffi::c_ulonglong & !PHPDBG_IN_UNTIL) as uint64_t;
                                        zend_hash_clean(&raw mut phpdbg_globals.seek);
                                        current_block = 13763002826403452995;
                                    } else {
                                        current_block = 12763772211291961065;
                                    }
                                } else {
                                    current_block = 13763002826403452995;
                                }
                                match current_block {
                                    12763772211291961065 => {}
                                    _ => {
                                        if php_zend_type_core::flags_any_set(phpdbg_globals.flags as ::core::ffi::c_ulonglong, PHPDBG_IN_FINISH)
                                        {
                                            if zend_hash_index_exists(
                                                &raw mut phpdbg_globals.seek,
                                                address,
                                            ) as ::core::ffi::c_int != 0
                                                || php_zend_type_core::ptr_is_present(exception.is_null())
                                                    && phpdbg_check_caught_ex(execute_data, exception)
                                                        as ::core::ffi::c_int == 0 as ::core::ffi::c_int
                                            {
                                                phpdbg_globals.flags = (phpdbg_globals.flags
                                                    as ::core::ffi::c_ulonglong & !PHPDBG_IN_FINISH)
                                                    as uint64_t;
                                                zend_hash_clean(&raw mut phpdbg_globals.seek);
                                            }
                                            current_block = 12763772211291961065;
                                        } else if php_zend_type_core::flags_any_set(phpdbg_globals.flags as ::core::ffi::c_ulonglong, PHPDBG_IN_LEAVE)
                                        {
                                            if zend_hash_index_exists(
                                                &raw mut phpdbg_globals.seek,
                                                address,
                                            ) as ::core::ffi::c_int != 0
                                                || php_zend_type_core::ptr_is_present(exception.is_null())
                                                    && phpdbg_check_caught_ex(execute_data, exception)
                                                        as ::core::ffi::c_int == 0 as ::core::ffi::c_int
                                            {
                                                phpdbg_globals.flags = (phpdbg_globals.flags
                                                    as ::core::ffi::c_ulonglong & !PHPDBG_IN_LEAVE) as uint64_t;
                                                zend_hash_clean(&raw mut phpdbg_globals.seek);
                                                phpdbg_print(
                                                    P_NOTICE as ::core::ffi::c_int,
                                                    phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                                                    b"Breaking for leave at %s:%u\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    zend_get_executed_filename(),
                                                    zend_get_executed_lineno(),
                                                );
                                                if php_zend_type_core::ptr_is_present(exception.is_null()) {
                                                    let mut before_ex_0: *const zend_op = executor_globals
                                                        .opline_before_exception as *const zend_op;
                                                    let mut backup_opline_0: *const zend_op = ::core::ptr::null::<
                                                        zend_op,
                                                    >();
                                                    if php_zend_type_core::ptr_is_present(executor_globals.current_execute_data.is_null())
                                                        && php_zend_type_core::ptr_is_present((*executor_globals.current_execute_data).func.is_null())
                                                        && (*(*executor_globals.current_execute_data).func)
                                                            .common
                                                            .type_0 as ::core::ffi::c_int != ZEND_INTERNAL_FUNCTION
                                                    {
                                                        backup_opline_0 = (*executor_globals.current_execute_data)
                                                            .opline as *const zend_op;
                                                    }
                                                    zend_gc_addref(&raw mut (*exception).gc);
                                                    zend_clear_exception();
                                                    list_code();
                                                    match phpdbg_interactive(
                                                        1 as ::core::ffi::c_int != 0,
                                                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                                                    ) {
                                                        PHPDBG_LEAVE
                                                        | PHPDBG_FINISH
                                                        | PHPDBG_UNTIL
                                                        | PHPDBG_NEXT => {
                                                            if php_zend_type_core::ptr_is_present(backup_opline_0.is_null())
                                                                && ((*backup_opline_0).opcode as ::core::ffi::c_int
                                                                    == ZEND_HANDLE_EXCEPTION
                                                                    || (*backup_opline_0).opcode as ::core::ffi::c_int
                                                                        == ZEND_CATCH)
                                                            {
                                                                (*executor_globals.current_execute_data).opline = backup_opline_0
                                                                    as *const zend_op;
                                                                executor_globals.exception = exception;
                                                            } else {
                                                                zend_throw_exception_internal(exception);
                                                            }
                                                            executor_globals.opline_before_exception = before_ex_0
                                                                as *const zend_op;
                                                        }
                                                        _ => {}
                                                    }
                                                } else {
                                                    list_code();
                                                    phpdbg_interactive(
                                                        1 as ::core::ffi::c_int != 0,
                                                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                                                    );
                                                }
                                                current_block = 12763772211291961065;
                                            } else {
                                                current_block = 12763772211291961065;
                                            }
                                        } else {
                                            current_block = 9879896046554623444;
                                        }
                                    }
                                }
                            }
                        } else {
                            current_block = 9879896046554623444;
                        }
                        match current_block {
                            12763772211291961065 => {}
                            _ => {
                                match current_block {
                                    9879896046554623444 => {
                                        if php_zend_type_core::flags_any_set(phpdbg_globals.flags as ::core::ffi::c_ulonglong, PHPDBG_IS_STEPPING)
                                            && (php_zend_type_core::flags_any_set(phpdbg_globals.flags as ::core::ffi::c_ulonglong, PHPDBG_STEP_OPCODE)
                                                || (*(*execute_data).opline).lineno
                                                    != phpdbg_globals.last_line)
                                        {
                                            current_block = 14492261565926183070;
                                        } else {
                                            if phpdbg_print_changed_zvals()
                                                == SUCCESS as ::core::ffi::c_int
                                            {
                                                if php_zend_type_core::ptr_is_present(exception.is_null()) {
                                                    let mut before_ex_2: *const zend_op = executor_globals
                                                        .opline_before_exception as *const zend_op;
                                                    let mut backup_opline_2: *const zend_op = ::core::ptr::null::<
                                                        zend_op,
                                                    >();
                                                    if php_zend_type_core::ptr_is_present(executor_globals.current_execute_data.is_null())
                                                        && php_zend_type_core::ptr_is_present((*executor_globals.current_execute_data).func.is_null())
                                                        && (*(*executor_globals.current_execute_data).func)
                                                            .common
                                                            .type_0 as ::core::ffi::c_int != ZEND_INTERNAL_FUNCTION
                                                    {
                                                        backup_opline_2 = (*executor_globals.current_execute_data)
                                                            .opline as *const zend_op;
                                                    }
                                                    zend_gc_addref(&raw mut (*exception).gc);
                                                    zend_clear_exception();
                                                    list_code();
                                                    match phpdbg_interactive(
                                                        1 as ::core::ffi::c_int != 0,
                                                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                                                    ) {
                                                        PHPDBG_LEAVE
                                                        | PHPDBG_FINISH
                                                        | PHPDBG_UNTIL
                                                        | PHPDBG_NEXT => {
                                                            if php_zend_type_core::ptr_is_present(backup_opline_2.is_null())
                                                                && ((*backup_opline_2).opcode as ::core::ffi::c_int
                                                                    == ZEND_HANDLE_EXCEPTION
                                                                    || (*backup_opline_2).opcode as ::core::ffi::c_int
                                                                        == ZEND_CATCH)
                                                            {
                                                                (*executor_globals.current_execute_data).opline = backup_opline_2
                                                                    as *const zend_op;
                                                                executor_globals.exception = exception;
                                                            } else {
                                                                zend_throw_exception_internal(exception);
                                                            }
                                                            executor_globals.opline_before_exception = before_ex_2
                                                                as *const zend_op;
                                                        }
                                                        _ => {}
                                                    }
                                                } else {
                                                    list_code();
                                                    phpdbg_interactive(
                                                        1 as ::core::ffi::c_int != 0,
                                                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                                                    );
                                                }
                                            } else {
                                                let mut brake: *mut phpdbg_breakbase_t = ::core::ptr::null_mut::<
                                                    phpdbg_breakbase_t,
                                                >();
                                                if php_zend_type_core::flags_any_set(phpdbg_globals.flags as ::core::ffi::c_ulonglong, PHPDBG_BP_MASK)
                                                    && {
                                                        brake = phpdbg_find_breakpoint(execute_data);
                                                        php_zend_type_core::ptr_is_present(brake.is_null())
                                                    }
                                                    && ((*brake).type_0 as ::core::ffi::c_int
                                                        != PHPDBG_BREAK_FILE
                                                        || (*(*execute_data).opline).lineno
                                                            != phpdbg_globals.last_line)
                                                {
                                                    phpdbg_hit_breakpoint(brake, 1 as ::core::ffi::c_int != 0);
                                                    if php_zend_type_core::ptr_is_present(exception.is_null()) {
                                                        let mut before_ex_3: *const zend_op = executor_globals
                                                            .opline_before_exception as *const zend_op;
                                                        let mut backup_opline_3: *const zend_op = ::core::ptr::null::<
                                                            zend_op,
                                                        >();
                                                        if php_zend_type_core::ptr_is_present(executor_globals.current_execute_data.is_null())
                                                            && php_zend_type_core::ptr_is_present((*executor_globals.current_execute_data).func.is_null())
                                                            && (*(*executor_globals.current_execute_data).func)
                                                                .common
                                                                .type_0 as ::core::ffi::c_int != ZEND_INTERNAL_FUNCTION
                                                        {
                                                            backup_opline_3 = (*executor_globals.current_execute_data)
                                                                .opline as *const zend_op;
                                                        }
                                                        zend_gc_addref(&raw mut (*exception).gc);
                                                        zend_clear_exception();
                                                        list_code();
                                                        match phpdbg_interactive(
                                                            1 as ::core::ffi::c_int != 0,
                                                            ::core::ptr::null_mut::<::core::ffi::c_char>(),
                                                        ) {
                                                            PHPDBG_LEAVE
                                                            | PHPDBG_FINISH
                                                            | PHPDBG_UNTIL
                                                            | PHPDBG_NEXT => {
                                                                if php_zend_type_core::ptr_is_present(backup_opline_3.is_null())
                                                                    && ((*backup_opline_3).opcode as ::core::ffi::c_int
                                                                        == ZEND_HANDLE_EXCEPTION
                                                                        || (*backup_opline_3).opcode as ::core::ffi::c_int
                                                                            == ZEND_CATCH)
                                                                {
                                                                    (*executor_globals.current_execute_data).opline = backup_opline_3
                                                                        as *const zend_op;
                                                                    executor_globals.exception = exception;
                                                                } else {
                                                                    zend_throw_exception_internal(exception);
                                                                }
                                                                executor_globals.opline_before_exception = before_ex_3
                                                                    as *const zend_op;
                                                            }
                                                            _ => {}
                                                        }
                                                    } else {
                                                        list_code();
                                                        phpdbg_interactive(
                                                            1 as ::core::ffi::c_int != 0,
                                                            ::core::ptr::null_mut::<::core::ffi::c_char>(),
                                                        );
                                                    }
                                                } else if php_zend_type_core::flags_any_set(phpdbg_globals.flags as ::core::ffi::c_ulonglong, PHPDBG_IS_SIGNALED)
                                                {
                                                    phpdbg_globals.flags = (phpdbg_globals.flags
                                                        as ::core::ffi::c_ulonglong & !PHPDBG_IS_SIGNALED)
                                                        as uint64_t;
                                                    phpdbg_out_internal(
                                                        phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                                                        b"\n\0" as *const u8 as *const ::core::ffi::c_char,
                                                    );
                                                    phpdbg_print(
                                                        P_NOTICE as ::core::ffi::c_int,
                                                        phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                                                        b"Program received signal SIGINT\0" as *const u8
                                                            as *const ::core::ffi::c_char,
                                                    );
                                                    if php_zend_type_core::ptr_is_present(exception.is_null()) {
                                                        let mut before_ex_4: *const zend_op = executor_globals
                                                            .opline_before_exception as *const zend_op;
                                                        let mut backup_opline_4: *const zend_op = ::core::ptr::null::<
                                                            zend_op,
                                                        >();
                                                        if php_zend_type_core::ptr_is_present(executor_globals.current_execute_data.is_null())
                                                            && php_zend_type_core::ptr_is_present((*executor_globals.current_execute_data).func.is_null())
                                                            && (*(*executor_globals.current_execute_data).func)
                                                                .common
                                                                .type_0 as ::core::ffi::c_int != ZEND_INTERNAL_FUNCTION
                                                        {
                                                            backup_opline_4 = (*executor_globals.current_execute_data)
                                                                .opline as *const zend_op;
                                                        }
                                                        zend_gc_addref(&raw mut (*exception).gc);
                                                        zend_clear_exception();
                                                        list_code();
                                                        match phpdbg_interactive(
                                                            1 as ::core::ffi::c_int != 0,
                                                            ::core::ptr::null_mut::<::core::ffi::c_char>(),
                                                        ) {
                                                            PHPDBG_LEAVE
                                                            | PHPDBG_FINISH
                                                            | PHPDBG_UNTIL
                                                            | PHPDBG_NEXT => {
                                                                if php_zend_type_core::ptr_is_present(backup_opline_4.is_null())
                                                                    && ((*backup_opline_4).opcode as ::core::ffi::c_int
                                                                        == ZEND_HANDLE_EXCEPTION
                                                                        || (*backup_opline_4).opcode as ::core::ffi::c_int
                                                                            == ZEND_CATCH)
                                                                {
                                                                    (*executor_globals.current_execute_data).opline = backup_opline_4
                                                                        as *const zend_op;
                                                                    executor_globals.exception = exception;
                                                                } else {
                                                                    zend_throw_exception_internal(exception);
                                                                }
                                                                executor_globals.opline_before_exception = before_ex_4
                                                                    as *const zend_op;
                                                            }
                                                            _ => {}
                                                        }
                                                    } else {
                                                        list_code();
                                                        phpdbg_interactive(
                                                            1 as ::core::ffi::c_int != 0,
                                                            ::core::ptr::null_mut::<::core::ffi::c_char>(),
                                                        );
                                                    }
                                                }
                                            }
                                            current_block = 12763772211291961065;
                                        }
                                    }
                                    _ => {}
                                }
                                match current_block {
                                    12763772211291961065 => {}
                                    _ => {
                                        phpdbg_globals.flags = (phpdbg_globals.flags
                                            as ::core::ffi::c_ulonglong & !PHPDBG_IS_STEPPING)
                                            as uint64_t;
                                        if php_zend_type_core::ptr_is_present(exception.is_null()) {
                                            let mut before_ex_1: *const zend_op = executor_globals
                                                .opline_before_exception as *const zend_op;
                                            let mut backup_opline_1: *const zend_op = ::core::ptr::null::<
                                                zend_op,
                                            >();
                                            if php_zend_type_core::ptr_is_present(executor_globals.current_execute_data.is_null())
                                                && php_zend_type_core::ptr_is_present((*executor_globals.current_execute_data).func.is_null())
                                                && (*(*executor_globals.current_execute_data).func)
                                                    .common
                                                    .type_0 as ::core::ffi::c_int != ZEND_INTERNAL_FUNCTION
                                            {
                                                backup_opline_1 = (*executor_globals.current_execute_data)
                                                    .opline as *const zend_op;
                                            }
                                            zend_gc_addref(&raw mut (*exception).gc);
                                            zend_clear_exception();
                                            list_code();
                                            match phpdbg_interactive(
                                                1 as ::core::ffi::c_int != 0,
                                                ::core::ptr::null_mut::<::core::ffi::c_char>(),
                                            ) {
                                                PHPDBG_LEAVE
                                                | PHPDBG_FINISH
                                                | PHPDBG_UNTIL
                                                | PHPDBG_NEXT => {
                                                    if php_zend_type_core::ptr_is_present(backup_opline_1.is_null())
                                                        && ((*backup_opline_1).opcode as ::core::ffi::c_int
                                                            == ZEND_HANDLE_EXCEPTION
                                                            || (*backup_opline_1).opcode as ::core::ffi::c_int
                                                                == ZEND_CATCH)
                                                    {
                                                        (*executor_globals.current_execute_data).opline = backup_opline_1
                                                            as *const zend_op;
                                                        executor_globals.exception = exception;
                                                    } else {
                                                        zend_throw_exception_internal(exception);
                                                    }
                                                    executor_globals.opline_before_exception = before_ex_1
                                                        as *const zend_op;
                                                }
                                                _ => {}
                                            }
                                        } else {
                                            list_code();
                                            phpdbg_interactive(
                                                1 as ::core::ffi::c_int != 0,
                                                ::core::ptr::null_mut::<::core::ffi::c_char>(),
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
        phpdbg_globals.last_line = (*(*execute_data).opline).lineno;
        if ((*(*execute_data).opline).opcode as ::core::ffi::c_int == ZEND_DO_FCALL
            || (*(*execute_data).opline).opcode as ::core::ffi::c_int == ZEND_DO_UCALL
            || (*(*execute_data).opline).opcode as ::core::ffi::c_int
                == ZEND_DO_FCALL_BY_NAME)
            && (*(*(*execute_data).call).func).type_0 as ::core::ffi::c_int
                == ZEND_USER_FUNCTION
        {
            zend_execute_ex = Some(
                execute_ex as unsafe extern "C" fn(*mut zend_execute_data) -> (),
            ) as Option<unsafe extern "C" fn(*mut zend_execute_data) -> ()>;
        }
        phpdbg_globals.vmret = zend_vm_call_opcode_handler(execute_data);
        zend_execute_ex = Some(
            phpdbg_execute_ex as unsafe extern "C" fn(*mut zend_execute_data) -> (),
        ) as Option<unsafe extern "C" fn(*mut zend_execute_data) -> ()>;
        if phpdbg_globals.vmret != 0 as ::core::ffi::c_int {
            if phpdbg_globals.vmret < 0 as ::core::ffi::c_int {
                phpdbg_globals.in_execution = original_in_execution;
                return;
            } else {
                execute_data = executor_globals.current_execute_data
                    as *mut zend_execute_data;
            }
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_force_interruption() {
    let mut exception: *mut zend_object = executor_globals.exception;
    let mut data: *mut zend_execute_data = executor_globals.current_execute_data
        as *mut zend_execute_data;
    phpdbg_globals.flags = (phpdbg_globals.flags as ::core::ffi::c_ulonglong
        | PHPDBG_IN_SIGNAL_HANDLER) as uint64_t;
    if php_zend_type_core::ptr_is_present(data.is_null()) {
        if php_zend_type_core::ptr_is_present((*data).func.is_null()) {
            if (*(*data).func).type_0 as ::core::ffi::c_int != ZEND_INTERNAL_FUNCTION {
                phpdbg_print(
                    P_NOTICE as ::core::ffi::c_int,
                    phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                    b"Current opline: %p (op #%u) in %s:%u\0" as *const u8
                        as *const ::core::ffi::c_char,
                    (*data).opline,
                    (*data).opline.offset_from((*(*data).func).op_array.opcodes)
                        as ::core::ffi::c_long as uint32_t,
                    &raw mut (*(*(*data).func).op_array.filename).val
                        as *mut ::core::ffi::c_char,
                    (*(*data).opline).lineno,
                );
            } else if !(*(*data).func).internal_function.function_name.is_null() {
                phpdbg_print(
                    P_NOTICE as ::core::ffi::c_int,
                    phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                    b"Current opline: in internal function %s\0" as *const u8
                        as *const ::core::ffi::c_char,
                    &raw mut (*(*(*data).func).internal_function.function_name).val
                        as *mut ::core::ffi::c_char,
                );
            } else {
                phpdbg_print(
                    P_NOTICE as ::core::ffi::c_int,
                    phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                    b"Current opline: executing internal code\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
        } else {
            phpdbg_print(
                P_NOTICE as ::core::ffi::c_int,
                phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                b"Current opline: %p (op_array information unavailable)\0" as *const u8
                    as *const ::core::ffi::c_char,
                (*data).opline,
            );
        }
    } else {
        phpdbg_print(
            P_NOTICE as ::core::ffi::c_int,
            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
            b"No information available about executing context\0" as *const u8
                as *const ::core::ffi::c_char,
        );
    }
    if php_zend_type_core::ptr_is_present(exception.is_null()) {
        let mut before_ex: *const zend_op = executor_globals.opline_before_exception
            as *const zend_op;
        let mut backup_opline: *const zend_op = ::core::ptr::null::<zend_op>();
        if php_zend_type_core::ptr_is_present(executor_globals.current_execute_data.is_null())
            && php_zend_type_core::ptr_is_present((*executor_globals.current_execute_data).func.is_null())
            && (*(*executor_globals.current_execute_data).func).common.type_0
                as ::core::ffi::c_int != ZEND_INTERNAL_FUNCTION
        {
            backup_opline = (*executor_globals.current_execute_data).opline
                as *const zend_op;
        }
        zend_gc_addref(&raw mut (*exception).gc);
        zend_clear_exception();
        list_code();
        match phpdbg_interactive(
            0 as ::core::ffi::c_int != 0,
            ::core::ptr::null_mut::<::core::ffi::c_char>(),
        ) {
            PHPDBG_LEAVE | PHPDBG_FINISH | PHPDBG_UNTIL | PHPDBG_NEXT => {
                if php_zend_type_core::ptr_is_present(backup_opline.is_null())
                    && ((*backup_opline).opcode as ::core::ffi::c_int
                        == ZEND_HANDLE_EXCEPTION
                        || (*backup_opline).opcode as ::core::ffi::c_int == ZEND_CATCH)
                {
                    (*executor_globals.current_execute_data).opline = backup_opline
                        as *const zend_op;
                    executor_globals.exception = exception;
                } else {
                    zend_throw_exception_internal(exception);
                }
                executor_globals.opline_before_exception = before_ex as *const zend_op;
            }
            _ => {}
        }
    } else {
        list_code();
        phpdbg_interactive(
            0 as ::core::ffi::c_int != 0,
            ::core::ptr::null_mut::<::core::ffi::c_char>(),
        );
    }
    phpdbg_globals.flags = (phpdbg_globals.flags as ::core::ffi::c_ulonglong
        & !PHPDBG_IN_SIGNAL_HANDLER) as uint64_t;
    if php_zend_type_core::flags_any_set(phpdbg_globals.flags as ::core::ffi::c_ulonglong, PHPDBG_IS_STOPPING) {
        _zend_bailout(
            b"/home/hatch/workspace/php-src/sapi/phpdbg/phpdbg_prompt.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1859 as uint32_t,
        );
    }
}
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
pub const ZEND_MM_CHUNK_SIZE: size_t = (2 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int = 4 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t = ZEND_MM_CHUNK_SIZE
    .wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
pub const __S_IFREG: ::core::ffi::c_int = 0o100000 as ::core::ffi::c_int;
pub const __S_IFLNK: ::core::ffi::c_int = 0o120000 as ::core::ffi::c_int;
pub const PHP_CONFIG_FILE_PATH: [::core::ffi::c_char; 15] = unsafe {
    ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"/usr/local/lib\0")
};
pub const PHP_CONFIG_FILE_SCAN_DIR: [::core::ffi::c_char; 1] = unsafe {
    ::core::mem::transmute::<[u8; 1], [::core::ffi::c_char; 1]>(*b"\0")
};
unsafe extern "C" fn run_static_initializers() {
    phpdbg_prompt_commands = [
        _phpdbg_command_t {
            name: b"exec\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                .wrapping_sub(1 as size_t),
            tip: b"set execution context\0" as *const u8 as *const ::core::ffi::c_char,
            tip_len: (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as size_t)
                .wrapping_sub(1 as size_t),
            alias: 'e' as i32 as ::core::ffi::c_char,
            handler: Some(
                phpdbg_do_exec
                    as unsafe extern "C" fn(*const phpdbg_param_t) -> ::core::ffi::c_int,
            ),
            subs: ::core::ptr::null::<phpdbg_command_t>(),
            args: b"s\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            parent: ::core::ptr::null::<phpdbg_command_t>(),
            flags: 0 as ::core::ffi::c_int != 0,
        },
        _phpdbg_command_t {
            name: b"stdin\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                .wrapping_sub(1 as size_t),
            tip: b"read script from stdin\0" as *const u8 as *const ::core::ffi::c_char,
            tip_len: (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as size_t)
                .wrapping_sub(1 as size_t),
            alias: 0 as ::core::ffi::c_char,
            handler: Some(
                phpdbg_do_stdin
                    as unsafe extern "C" fn(*const phpdbg_param_t) -> ::core::ffi::c_int,
            ),
            subs: ::core::ptr::null::<phpdbg_command_t>(),
            args: b"s\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            parent: ::core::ptr::null::<phpdbg_command_t>(),
            flags: 0 as ::core::ffi::c_int != 0,
        },
        _phpdbg_command_t {
            name: b"step\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                .wrapping_sub(1 as size_t),
            tip: b"step through execution\0" as *const u8 as *const ::core::ffi::c_char,
            tip_len: (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as size_t)
                .wrapping_sub(1 as size_t),
            alias: 's' as i32 as ::core::ffi::c_char,
            handler: Some(
                phpdbg_do_step
                    as unsafe extern "C" fn(*const phpdbg_param_t) -> ::core::ffi::c_int,
            ),
            subs: ::core::ptr::null::<phpdbg_command_t>(),
            args: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            parent: ::core::ptr::null::<phpdbg_command_t>(),
            flags: 1 as ::core::ffi::c_int != 0,
        },
        _phpdbg_command_t {
            name: b"continue\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
                .wrapping_sub(1 as size_t),
            tip: b"continue execution\0" as *const u8 as *const ::core::ffi::c_char,
            tip_len: (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
                .wrapping_sub(1 as size_t),
            alias: 'c' as i32 as ::core::ffi::c_char,
            handler: Some(
                phpdbg_do_continue
                    as unsafe extern "C" fn(*const phpdbg_param_t) -> ::core::ffi::c_int,
            ),
            subs: ::core::ptr::null::<phpdbg_command_t>(),
            args: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            parent: ::core::ptr::null::<phpdbg_command_t>(),
            flags: 1 as ::core::ffi::c_int != 0,
        },
        _phpdbg_command_t {
            name: b"run\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
                .wrapping_sub(1 as size_t),
            tip: b"attempt execution\0" as *const u8 as *const ::core::ffi::c_char,
            tip_len: (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
                .wrapping_sub(1 as size_t),
            alias: 'r' as i32 as ::core::ffi::c_char,
            handler: Some(
                phpdbg_do_run
                    as unsafe extern "C" fn(*const phpdbg_param_t) -> ::core::ffi::c_int,
            ),
            subs: ::core::ptr::null::<phpdbg_command_t>(),
            args: b"|s\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            parent: ::core::ptr::null::<phpdbg_command_t>(),
            flags: 0 as ::core::ffi::c_int != 0,
        },
        _phpdbg_command_t {
            name: b"ev\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as size_t)
                .wrapping_sub(1 as size_t),
            tip: b"evaluate some code\0" as *const u8 as *const ::core::ffi::c_char,
            tip_len: (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
                .wrapping_sub(1 as size_t),
            alias: 0 as ::core::ffi::c_char,
            handler: Some(
                phpdbg_do_ev
                    as unsafe extern "C" fn(*const phpdbg_param_t) -> ::core::ffi::c_int,
            ),
            subs: ::core::ptr::null::<phpdbg_command_t>(),
            args: b"i\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            parent: ::core::ptr::null::<phpdbg_command_t>(),
            flags: 1 as ::core::ffi::c_int != 0,
        },
        _phpdbg_command_t {
            name: b"until\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                .wrapping_sub(1 as size_t),
            tip: b"continue past the current line\0" as *const u8
                as *const ::core::ffi::c_char,
            tip_len: (::core::mem::size_of::<[::core::ffi::c_char; 31]>() as size_t)
                .wrapping_sub(1 as size_t),
            alias: 'u' as i32 as ::core::ffi::c_char,
            handler: Some(
                phpdbg_do_until
                    as unsafe extern "C" fn(*const phpdbg_param_t) -> ::core::ffi::c_int,
            ),
            subs: ::core::ptr::null::<phpdbg_command_t>(),
            args: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            parent: ::core::ptr::null::<phpdbg_command_t>(),
            flags: 0 as ::core::ffi::c_int != 0,
        },
        _phpdbg_command_t {
            name: b"finish\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
                .wrapping_sub(1 as size_t),
            tip: b"continue past the end of the stack\0" as *const u8
                as *const ::core::ffi::c_char,
            tip_len: (::core::mem::size_of::<[::core::ffi::c_char; 35]>() as size_t)
                .wrapping_sub(1 as size_t),
            alias: 'F' as i32 as ::core::ffi::c_char,
            handler: Some(
                phpdbg_do_finish
                    as unsafe extern "C" fn(*const phpdbg_param_t) -> ::core::ffi::c_int,
            ),
            subs: ::core::ptr::null::<phpdbg_command_t>(),
            args: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            parent: ::core::ptr::null::<phpdbg_command_t>(),
            flags: 0 as ::core::ffi::c_int != 0,
        },
        _phpdbg_command_t {
            name: b"leave\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                .wrapping_sub(1 as size_t),
            tip: b"continue until the end of the stack\0" as *const u8
                as *const ::core::ffi::c_char,
            tip_len: (::core::mem::size_of::<[::core::ffi::c_char; 36]>() as size_t)
                .wrapping_sub(1 as size_t),
            alias: 'L' as i32 as ::core::ffi::c_char,
            handler: Some(
                phpdbg_do_leave
                    as unsafe extern "C" fn(*const phpdbg_param_t) -> ::core::ffi::c_int,
            ),
            subs: ::core::ptr::null::<phpdbg_command_t>(),
            args: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            parent: ::core::ptr::null::<phpdbg_command_t>(),
            flags: 0 as ::core::ffi::c_int != 0,
        },
        _phpdbg_command_t {
            name: b"generator\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
                .wrapping_sub(1 as size_t),
            tip: b"inspect or switch to a generator\0" as *const u8
                as *const ::core::ffi::c_char,
            tip_len: (::core::mem::size_of::<[::core::ffi::c_char; 33]>() as size_t)
                .wrapping_sub(1 as size_t),
            alias: 'g' as i32 as ::core::ffi::c_char,
            handler: Some(
                phpdbg_do_generator
                    as unsafe extern "C" fn(*const phpdbg_param_t) -> ::core::ffi::c_int,
            ),
            subs: ::core::ptr::null::<phpdbg_command_t>(),
            args: b"|n\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            parent: ::core::ptr::null::<phpdbg_command_t>(),
            flags: 0 as ::core::ffi::c_int != 0,
        },
        _phpdbg_command_t {
            name: b"print\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                .wrapping_sub(1 as size_t),
            tip: b"print something\0" as *const u8 as *const ::core::ffi::c_char,
            tip_len: (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
                .wrapping_sub(1 as size_t),
            alias: 'p' as i32 as ::core::ffi::c_char,
            handler: Some(
                phpdbg_do_print
                    as unsafe extern "C" fn(*const phpdbg_param_t) -> ::core::ffi::c_int,
            ),
            subs: &raw const phpdbg_print_commands as *const phpdbg_command_t,
            args: b"|*c\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            parent: ::core::ptr::null::<phpdbg_command_t>(),
            flags: 0 as ::core::ffi::c_int != 0,
        },
        _phpdbg_command_t {
            name: b"break\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                .wrapping_sub(1 as size_t),
            tip: b"set breakpoint\0" as *const u8 as *const ::core::ffi::c_char,
            tip_len: (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
                .wrapping_sub(1 as size_t),
            alias: 'b' as i32 as ::core::ffi::c_char,
            handler: Some(
                phpdbg_do_break
                    as unsafe extern "C" fn(*const phpdbg_param_t) -> ::core::ffi::c_int,
            ),
            subs: &raw const phpdbg_break_commands as *const phpdbg_command_t,
            args: b"|*c\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            parent: ::core::ptr::null::<phpdbg_command_t>(),
            flags: 0 as ::core::ffi::c_int != 0,
        },
        _phpdbg_command_t {
            name: b"back\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                .wrapping_sub(1 as size_t),
            tip: b"show trace\0" as *const u8 as *const ::core::ffi::c_char,
            tip_len: (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
                .wrapping_sub(1 as size_t),
            alias: 't' as i32 as ::core::ffi::c_char,
            handler: Some(
                phpdbg_do_back
                    as unsafe extern "C" fn(*const phpdbg_param_t) -> ::core::ffi::c_int,
            ),
            subs: ::core::ptr::null::<phpdbg_command_t>(),
            args: b"|n\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            parent: ::core::ptr::null::<phpdbg_command_t>(),
            flags: 1 as ::core::ffi::c_int != 0,
        },
        _phpdbg_command_t {
            name: b"frame\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                .wrapping_sub(1 as size_t),
            tip: b"switch to a frame\0" as *const u8 as *const ::core::ffi::c_char,
            tip_len: (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
                .wrapping_sub(1 as size_t),
            alias: 'f' as i32 as ::core::ffi::c_char,
            handler: Some(
                phpdbg_do_frame
                    as unsafe extern "C" fn(*const phpdbg_param_t) -> ::core::ffi::c_int,
            ),
            subs: ::core::ptr::null::<phpdbg_command_t>(),
            args: b"|n\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            parent: ::core::ptr::null::<phpdbg_command_t>(),
            flags: 1 as ::core::ffi::c_int != 0,
        },
        _phpdbg_command_t {
            name: b"list\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                .wrapping_sub(1 as size_t),
            tip: b"lists some code\0" as *const u8 as *const ::core::ffi::c_char,
            tip_len: (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
                .wrapping_sub(1 as size_t),
            alias: 'l' as i32 as ::core::ffi::c_char,
            handler: Some(
                phpdbg_do_list
                    as unsafe extern "C" fn(*const phpdbg_param_t) -> ::core::ffi::c_int,
            ),
            subs: &raw const phpdbg_list_commands as *const phpdbg_command_t,
            args: b"*\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            parent: ::core::ptr::null::<phpdbg_command_t>(),
            flags: 1 as ::core::ffi::c_int != 0,
        },
        _phpdbg_command_t {
            name: b"info\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                .wrapping_sub(1 as size_t),
            tip: b"displays some information\0" as *const u8
                as *const ::core::ffi::c_char,
            tip_len: (::core::mem::size_of::<[::core::ffi::c_char; 26]>() as size_t)
                .wrapping_sub(1 as size_t),
            alias: 'i' as i32 as ::core::ffi::c_char,
            handler: Some(
                phpdbg_do_info
                    as unsafe extern "C" fn(*const phpdbg_param_t) -> ::core::ffi::c_int,
            ),
            subs: &raw const phpdbg_info_commands as *const phpdbg_command_t,
            args: b"|s\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            parent: ::core::ptr::null::<phpdbg_command_t>(),
            flags: 1 as ::core::ffi::c_int != 0,
        },
        _phpdbg_command_t {
            name: b"clean\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                .wrapping_sub(1 as size_t),
            tip: b"clean the execution environment\0" as *const u8
                as *const ::core::ffi::c_char,
            tip_len: (::core::mem::size_of::<[::core::ffi::c_char; 32]>() as size_t)
                .wrapping_sub(1 as size_t),
            alias: 'X' as i32 as ::core::ffi::c_char,
            handler: Some(
                phpdbg_do_clean
                    as unsafe extern "C" fn(*const phpdbg_param_t) -> ::core::ffi::c_int,
            ),
            subs: ::core::ptr::null::<phpdbg_command_t>(),
            args: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            parent: ::core::ptr::null::<phpdbg_command_t>(),
            flags: 0 as ::core::ffi::c_int != 0,
        },
        _phpdbg_command_t {
            name: b"clear\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                .wrapping_sub(1 as size_t),
            tip: b"clear breakpoints\0" as *const u8 as *const ::core::ffi::c_char,
            tip_len: (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
                .wrapping_sub(1 as size_t),
            alias: 'C' as i32 as ::core::ffi::c_char,
            handler: Some(
                phpdbg_do_clear
                    as unsafe extern "C" fn(*const phpdbg_param_t) -> ::core::ffi::c_int,
            ),
            subs: ::core::ptr::null::<phpdbg_command_t>(),
            args: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            parent: ::core::ptr::null::<phpdbg_command_t>(),
            flags: 0 as ::core::ffi::c_int != 0,
        },
        _phpdbg_command_t {
            name: b"help\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                .wrapping_sub(1 as size_t),
            tip: b"show help menu\0" as *const u8 as *const ::core::ffi::c_char,
            tip_len: (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
                .wrapping_sub(1 as size_t),
            alias: 'h' as i32 as ::core::ffi::c_char,
            handler: Some(
                phpdbg_do_help
                    as unsafe extern "C" fn(*const phpdbg_param_t) -> ::core::ffi::c_int,
            ),
            subs: &raw const phpdbg_help_commands as *const phpdbg_command_t,
            args: b"|s\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            parent: ::core::ptr::null::<phpdbg_command_t>(),
            flags: 1 as ::core::ffi::c_int != 0,
        },
        _phpdbg_command_t {
            name: b"set\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
                .wrapping_sub(1 as size_t),
            tip: b"set phpdbg configuration\0" as *const u8
                as *const ::core::ffi::c_char,
            tip_len: (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as size_t)
                .wrapping_sub(1 as size_t),
            alias: 'S' as i32 as ::core::ffi::c_char,
            handler: Some(
                phpdbg_do_set
                    as unsafe extern "C" fn(*const phpdbg_param_t) -> ::core::ffi::c_int,
            ),
            subs: &raw const phpdbg_set_commands as *const phpdbg_command_t,
            args: b"s\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            parent: ::core::ptr::null::<phpdbg_command_t>(),
            flags: 1 as ::core::ffi::c_int != 0,
        },
        _phpdbg_command_t {
            name: b"register\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
                .wrapping_sub(1 as size_t),
            tip: b"register a phpdbginit function as a command alias\0" as *const u8
                as *const ::core::ffi::c_char,
            tip_len: (::core::mem::size_of::<[::core::ffi::c_char; 50]>() as size_t)
                .wrapping_sub(1 as size_t),
            alias: 'R' as i32 as ::core::ffi::c_char,
            handler: Some(
                phpdbg_do_register
                    as unsafe extern "C" fn(*const phpdbg_param_t) -> ::core::ffi::c_int,
            ),
            subs: ::core::ptr::null::<phpdbg_command_t>(),
            args: b"s\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            parent: ::core::ptr::null::<phpdbg_command_t>(),
            flags: 0 as ::core::ffi::c_int != 0,
        },
        _phpdbg_command_t {
            name: b"source\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
                .wrapping_sub(1 as size_t),
            tip: b"execute a phpdbginit\0" as *const u8 as *const ::core::ffi::c_char,
            tip_len: (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as size_t)
                .wrapping_sub(1 as size_t),
            alias: '<' as i32 as ::core::ffi::c_char,
            handler: Some(
                phpdbg_do_source
                    as unsafe extern "C" fn(*const phpdbg_param_t) -> ::core::ffi::c_int,
            ),
            subs: ::core::ptr::null::<phpdbg_command_t>(),
            args: b"s\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            parent: ::core::ptr::null::<phpdbg_command_t>(),
            flags: 0 as ::core::ffi::c_int != 0,
        },
        _phpdbg_command_t {
            name: b"export\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
                .wrapping_sub(1 as size_t),
            tip: b"export breaks to a .phpdbginit script\0" as *const u8
                as *const ::core::ffi::c_char,
            tip_len: (::core::mem::size_of::<[::core::ffi::c_char; 38]>() as size_t)
                .wrapping_sub(1 as size_t),
            alias: '>' as i32 as ::core::ffi::c_char,
            handler: Some(
                phpdbg_do_export
                    as unsafe extern "C" fn(*const phpdbg_param_t) -> ::core::ffi::c_int,
            ),
            subs: ::core::ptr::null::<phpdbg_command_t>(),
            args: b"s\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            parent: ::core::ptr::null::<phpdbg_command_t>(),
            flags: 1 as ::core::ffi::c_int != 0,
        },
        _phpdbg_command_t {
            name: b"sh\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as size_t)
                .wrapping_sub(1 as size_t),
            tip: b"shell a command\0" as *const u8 as *const ::core::ffi::c_char,
            tip_len: (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
                .wrapping_sub(1 as size_t),
            alias: 0 as ::core::ffi::c_char,
            handler: Some(
                phpdbg_do_sh
                    as unsafe extern "C" fn(*const phpdbg_param_t) -> ::core::ffi::c_int,
            ),
            subs: ::core::ptr::null::<phpdbg_command_t>(),
            args: b"i\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            parent: ::core::ptr::null::<phpdbg_command_t>(),
            flags: 0 as ::core::ffi::c_int != 0,
        },
        _phpdbg_command_t {
            name: b"quit\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                .wrapping_sub(1 as size_t),
            tip: b"exit phpdbg\0" as *const u8 as *const ::core::ffi::c_char,
            tip_len: (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
                .wrapping_sub(1 as size_t),
            alias: 'q' as i32 as ::core::ffi::c_char,
            handler: Some(
                phpdbg_do_quit
                    as unsafe extern "C" fn(*const phpdbg_param_t) -> ::core::ffi::c_int,
            ),
            subs: ::core::ptr::null::<phpdbg_command_t>(),
            args: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            parent: ::core::ptr::null::<phpdbg_command_t>(),
            flags: 1 as ::core::ffi::c_int != 0,
        },
        _phpdbg_command_t {
            name: b"watch\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                .wrapping_sub(1 as size_t),
            tip: b"set watchpoint\0" as *const u8 as *const ::core::ffi::c_char,
            tip_len: (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
                .wrapping_sub(1 as size_t),
            alias: 'w' as i32 as ::core::ffi::c_char,
            handler: Some(
                phpdbg_do_watch
                    as unsafe extern "C" fn(*const phpdbg_param_t) -> ::core::ffi::c_int,
            ),
            subs: &raw const phpdbg_watch_commands as *const phpdbg_command_t,
            args: b"|ss\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            parent: ::core::ptr::null::<phpdbg_command_t>(),
            flags: 0 as ::core::ffi::c_int != 0,
        },
        _phpdbg_command_t {
            name: b"next\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                .wrapping_sub(1 as size_t),
            tip: b"step over next line\0" as *const u8 as *const ::core::ffi::c_char,
            tip_len: (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t)
                .wrapping_sub(1 as size_t),
            alias: 'n' as i32 as ::core::ffi::c_char,
            handler: Some(
                phpdbg_do_next
                    as unsafe extern "C" fn(*const phpdbg_param_t) -> ::core::ffi::c_int,
            ),
            subs: ::core::ptr::null::<phpdbg_command_t>(),
            args: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            parent: ::core::ptr::null::<phpdbg_command_t>(),
            flags: 1 as ::core::ffi::c_int != 0,
        },
        _phpdbg_command_t {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            name_len: 0 as size_t,
            tip: ::core::ptr::null::<::core::ffi::c_char>(),
            tip_len: 0 as size_t,
            alias: '\0' as i32 as ::core::ffi::c_char,
            handler: None,
            subs: ::core::ptr::null::<phpdbg_command_t>(),
            args: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            parent: ::core::ptr::null::<phpdbg_command_t>(),
            flags: 0 as ::core::ffi::c_int != 0,
        },
    ];
}
#[used]
#[cfg_attr(target_os = "linux", link_section = ".init_array")]
#[cfg_attr(target_os = "windows", link_section = ".CRT$XIB")]
#[cfg_attr(target_os = "macos", link_section = "__DATA,__mod_init_func")]
static INIT_ARRAY: [unsafe extern "C" fn(); 1] = [run_static_initializers];

// Header static-inline zend_call_stack_position (zend_call_stack.h):
// c2rust left the calls undefined; the address of a stack slot is a
// faithful stand-in, as in the main crate (round 6/8 precedent).
unsafe extern "C" fn zend_call_stack_position() -> *mut ::core::ffi::c_void {
    let slot: u8 = 0;
    &slot as *const u8 as *mut ::core::ffi::c_void
}
