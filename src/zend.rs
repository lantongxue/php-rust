// Reuse round 4's hand-written SysV VaListImpl (zend_API.rs);
// round 8 lifts the zend_spprintf / zend_strpprintf lossy stubs
// to real variadic forwarding through it.
use crate::zend_API::VaListImpl;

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
pub struct _zend_encoding {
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

extern "C" {
    fn strtol(
        __nptr: *const ::core::ffi::c_char,
        __endptr: *mut *mut ::core::ffi::c_char,
        __base: ::core::ffi::c_int,
    ) -> ::core::ffi::c_long;
    fn strtoll(
        __nptr: *const ::core::ffi::c_char,
        __endptr: *mut *mut ::core::ffi::c_char,
        __base: ::core::ffi::c_int,
    ) -> ::core::ffi::c_longlong;
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn realloc(__ptr: *mut ::core::ffi::c_void, __size: size_t) -> *mut ::core::ffi::c_void;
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
    fn strncat(
        __dest: *mut ::core::ffi::c_char,
        __src: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> *mut ::core::ffi::c_char;
    fn strdup(__s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn strerror_r(
        __errnum: ::core::ffi::c_int,
        __buf: *mut ::core::ffi::c_char,
        __buflen: size_t,
    ) -> *mut ::core::ffi::c_char;
    fn fopen(
        __filename: *const ::core::ffi::c_char,
        __modes: *const ::core::ffi::c_char,
    ) -> *mut FILE;
    fn zend_get_recursion_guard(zobj: *mut zend_object) -> *mut uint32_t;
    fn zend_get_properties_for(obj: *mut zval, purpose: zend_prop_purpose) -> *mut HashTable;
    fn zend_unload_modules();
    fn init_compiler();
    fn shutdown_compiler();
    static mut zend_compile_file: Option<
        unsafe extern "C" fn(*mut zend_file_handle, ::core::ffi::c_int) -> *mut zend_op_array,
    >;
    static mut zend_compile_string: Option<
        unsafe extern "C" fn(
            *mut zend_string,
            *const ::core::ffi::c_char,
            zend_compile_position,
        ) -> *mut zend_op_array,
    >;
    fn startup_scanner();
    fn shutdown_scanner();
    fn zend_get_compiled_filename() -> *mut zend_string;
    fn zend_get_compiled_lineno() -> ::core::ffi::c_int;
    fn compile_file(
        file_handle: *mut zend_file_handle,
        type_0: ::core::ffi::c_int,
    ) -> *mut zend_op_array;
    fn compile_string(
        source_string: *mut zend_string,
        filename: *const ::core::ffi::c_char,
        position: zend_compile_position,
    ) -> *mut zend_op_array;
    fn destroy_op_array(op_array: *mut zend_op_array);
    fn zend_destroy_static_vars(op_array: *mut zend_op_array);
    fn zend_function_dtor(zv: *mut zval);
    fn destroy_zend_class(zv: *mut zval);
    fn zend_unmangle_property_name_ex(
        name: *const zend_string,
        class_name: *mut *const ::core::ffi::c_char,
        prop_name: *mut *const ::core::ffi::c_char,
        prop_len: *mut size_t,
    ) -> zend_result;
    fn zend_is_compiling() -> bool;
    fn zend_register_auto_global(
        name: *mut zend_string,
        jit: bool,
        auto_global_callback: zend_auto_global_callback,
    ) -> zend_result;
    static mut zend_flf_count: size_t;
    static mut zend_flf_capacity: size_t;
    static mut zend_flf_handlers: *mut *mut ::core::ffi::c_void;
    static mut zend_flf_functions: *mut *mut zend_function;
    static mut module_registry: HashTable;
    fn module_destructor(module: *mut zend_module_entry);
    fn zend_ini_startup();
    fn zend_ini_deactivate();
    fn zend_register_ini_entries_ex(
        ini_entry: *const zend_ini_entry_def,
        module_number: ::core::ffi::c_int,
        module_type: ::core::ffi::c_int,
    ) -> zend_result;
    fn zend_ini_parse_bool(str: *mut zend_string) -> bool;
    fn zend_ini_parse_quantity_warn(
        value: *mut zend_string,
        setting: *mut zend_string,
    ) -> zend_long;
    fn zend_ini_parse_uquantity_warn(
        value: *mut zend_string,
        setting: *mut zend_string,
    ) -> zend_ulong;
    fn zend_ini_boolean_displayer_cb(ini_entry: *mut zend_ini_entry, type_0: ::core::ffi::c_int);
    fn OnUpdateBool(
        entry: *mut zend_ini_entry,
        new_value: *mut zend_string,
        mh_arg1: *mut ::core::ffi::c_void,
        mh_arg2: *mut ::core::ffi::c_void,
        mh_arg3: *mut ::core::ffi::c_void,
        stage: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn zend_zval_type_name(arg: *const zval) -> *const ::core::ffi::c_char;
    fn zend_destroy_modules();
    fn zend_get_type_by_const(type_0: ::core::ffi::c_int) -> *const ::core::ffi::c_char;
    fn _call_user_function_impl(
        object: *mut zval,
        function_name: *mut zval,
        retval_ptr: *mut zval,
        param_count: uint32_t,
        params: *mut zval,
        named_params: *mut HashTable,
    ) -> zend_result;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _erealloc(ptr: *mut ::core::ffi::c_void, size: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_erealloc(
        ptr: *mut ::core::ffi::c_void,
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _safe_realloc(
        ptr: *mut ::core::ffi::c_void,
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _estrndup(s: *const ::core::ffi::c_char, length: size_t) -> *mut ::core::ffi::c_char;
    fn zend_string_init(
        str: *const ::core::ffi::c_char,
        len: size_t,
        persistent: bool,
    ) -> *mut zend_string;
    fn snprintf(
        __s: *mut ::core::ffi::c_char,
        __maxlen: size_t,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree_112(_: *mut ::core::ffi::c_void);
    fn _efree_48(_: *mut ::core::ffi::c_void);
    fn _efree_56(_: *mut ::core::ffi::c_void);
    fn _efree_64(_: *mut ::core::ffi::c_void);
    fn _efree_80(_: *mut ::core::ffi::c_void);
    fn _efree_96(_: *mut ::core::ffi::c_void);
    fn _efree_768(_: *mut ::core::ffi::c_void);
    fn _efree_128(_: *mut ::core::ffi::c_void);
    fn _efree_160(_: *mut ::core::ffi::c_void);
    fn _efree_192(_: *mut ::core::ffi::c_void);
    fn _efree_640(_: *mut ::core::ffi::c_void);
    fn _efree_512(_: *mut ::core::ffi::c_void);
    fn _efree_896(_: *mut ::core::ffi::c_void);
    fn _efree_224(_: *mut ::core::ffi::c_void);
    fn _efree_256(_: *mut ::core::ffi::c_void);
    fn _efree_1024(_: *mut ::core::ffi::c_void);
    fn _efree_1280(_: *mut ::core::ffi::c_void);
    fn _efree_1536(_: *mut ::core::ffi::c_void);
    fn _efree_1792(_: *mut ::core::ffi::c_void);
    fn _efree_8(_: *mut ::core::ffi::c_void);
    fn _efree_16(_: *mut ::core::ffi::c_void);
    fn _efree_24(_: *mut ::core::ffi::c_void);
    fn _efree_320(_: *mut ::core::ffi::c_void);
    fn _efree_384(_: *mut ::core::ffi::c_void);
    fn _efree_448(_: *mut ::core::ffi::c_void);
    fn _efree_32(_: *mut ::core::ffi::c_void);
    fn _efree_40(_: *mut ::core::ffi::c_void);
    fn _efree_2048(_: *mut ::core::ffi::c_void);
    fn _efree_2560(_: *mut ::core::ffi::c_void);
    fn _efree_3072(_: *mut ::core::ffi::c_void);
    fn _efree_large(_: *mut ::core::ffi::c_void, size: size_t);
    fn _efree_huge(_: *mut ::core::ffi::c_void, size: size_t);
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_realloc(p: *mut ::core::ffi::c_void, len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_ferealloc(
        ptr: *mut ::core::ffi::c_void,
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn start_memory_manager();
    fn zend_handle_delayed_oom();
    fn zend_mm_oom_info_dtor(info: *mut zend_oom_info);
    static mut gc_collect_cycles: Option<unsafe extern "C" fn() -> ::core::ffi::c_int>;
    fn gc_possible_root(ref_0: *mut zend_refcounted);
    fn gc_enable(enable: bool) -> bool;
    fn gc_enabled() -> bool;
    fn gc_protect(protect: bool) -> bool;
    fn zend_gc_collect_cycles() -> ::core::ffi::c_int;
    fn gc_init();
    fn gc_reset();
    static zend_empty_array: HashTable;
    fn _zend_hash_init(
        ht: *mut HashTable,
        nSize: uint32_t,
        pDestructor: dtor_func_t,
        persistent: bool,
    );
    fn zend_hash_destroy(ht: *mut HashTable);
    fn zend_hash_add_empty_element(ht: *mut HashTable, key: *mut zend_string) -> *mut zval;
    fn zend_hash_graceful_reverse_destroy(ht: *mut HashTable);
    fn zend_array_destroy(ht: *mut HashTable);
    fn zval_ptr_dtor(zval_ptr: *mut zval);
    fn zend_startup_hrtime();
    static mut zend_signal_globals: zend_signal_globals_t;
    fn zend_shutdown_strtod() -> ::core::ffi::c_int;
    fn zval_get_string_func(op: *mut zval) -> *mut zend_string;
    fn zend_binary_strcasecmp(
        s1: *const ::core::ffi::c_char,
        len1: size_t,
        s2: *const ::core::ffi::c_char,
        len2: size_t,
    ) -> ::core::ffi::c_int;
    fn __sigsetjmp(__env: *mut __jmp_buf_tag, __savemask: ::core::ffi::c_int)
        -> ::core::ffi::c_int;
    fn siglongjmp(__env: *mut __jmp_buf_tag, __val: ::core::ffi::c_int) -> !;
    static mut compiler_globals: _zend_compiler_globals;
    static mut executor_globals: zend_executor_globals;
    static mut language_scanner_globals: zend_php_scanner_globals;
    static mut ini_scanner_globals: zend_ini_scanner_globals;
    fn zend_stack_push(
        stack: *mut zend_stack,
        element: *const ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn zend_stack_top(stack: *const zend_stack) -> *mut ::core::ffi::c_void;
    fn zend_stack_del_top(stack: *mut zend_stack);
    fn zend_stack_destroy(stack: *mut zend_stack);
    fn zend_multibyte_get_functions() -> *const zend_multibyte_functions;
    fn zend_multibyte_set_script_encoding_by_string(
        new_value: *const ::core::ffi::c_char,
        new_value_length: size_t,
    ) -> zend_result;
    static mut zend_execute_ex: Option<unsafe extern "C" fn(*mut zend_execute_data) -> ()>;
    static mut zend_execute_internal:
        Option<unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> ()>;
    fn init_executor();
    fn shutdown_executor();
    fn shutdown_destructors();
    fn zend_execute(op_array: *mut zend_op_array, return_value: *mut zval);
    fn execute_ex(execute_data: *mut zend_execute_data);
    fn zend_get_executed_filename() -> *const ::core::ffi::c_char;
    fn zend_get_executed_filename_ex() -> *mut zend_string;
    fn zend_get_executed_lineno() -> uint32_t;
    fn zend_is_executing() -> bool;
    fn zend_objects_store_del(object: *mut zend_object);
    fn zend_call_stack_init();
    fn sysconf(__name: ::core::ffi::c_int) -> ::core::ffi::c_long;
    fn zend_startup_extensions_mechanism();
    fn zend_shutdown_extensions();
    fn zend_reset_internal_run_time_cache();
    fn free_zend_constant(zv: *mut zval);
    fn zend_register_standard_constants();
    fn zend_init_rsrc_plist();
    fn zend_destroy_rsrc_list(ht: *mut HashTable);
    fn zend_init_rsrc_list_dtors();
    fn zend_destroy_rsrc_list_dtors();
    static mut zend_ce_error: *mut zend_class_entry;
    static mut zend_ce_parse_error: *mut zend_class_entry;
    static mut zend_ce_type_error: *mut zend_class_entry;
    static mut zend_ce_argument_count_error: *mut zend_class_entry;
    static mut zend_ce_value_error: *mut zend_class_entry;
    fn zend_exception_restore();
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
    static mut zend_throw_exception_hook: Option<unsafe extern "C" fn(*mut zend_object) -> ()>;
    fn zend_exception_error(
        exception: *mut zend_object,
        severity: ::core::ffi::c_int,
    ) -> zend_result;
    fn zend_is_unwind_exit(ex: *const zend_object) -> bool;
    fn zend_startup_builtin_functions() -> zend_result;
    fn zend_fetch_debug_backtrace(
        return_value: *mut zval,
        skip_last: ::core::ffi::c_int,
        options: ::core::ffi::c_int,
        limit: ::core::ffi::c_int,
    );
    fn zend_vm_set_opcode_handler(opcode: *mut zend_op);
    fn zend_vm_init();
    fn zend_vm_dtor();
    fn zend_cpu_startup();
    fn zend_attributes_shutdown();
    fn smart_str_ferealloc(str: *mut smart_str, len: size_t, fallible: bool) -> bool;
    fn smart_str_frealloc(str: *mut smart_str, len: size_t, fallible: bool) -> bool;
    fn smart_str_append_double(
        str: *mut smart_str,
        num: ::core::ffi::c_double,
        precision: ::core::ffi::c_int,
        zero_fraction: bool,
    );
    static mut zend_observer_errors_observed: bool;
    fn zend_observer_activate();
    fn _zend_observer_error_notify(
        type_0: ::core::ffi::c_int,
        error_filename: *mut zend_string,
        error_lineno: uint32_t,
        message: *mut zend_string,
    );
    fn zend_optimizer_startup() -> zend_result;
    fn zend_optimizer_shutdown() -> zend_result;
    fn ap_php_snprintf(
        _: *mut ::core::ffi::c_char,
        _: size_t,
        _: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn virtual_cwd_startup();
    fn virtual_cwd_shutdown();
    fn virtual_cwd_deactivate();
    static mut zend_string_init_interned: zend_string_init_interned_func_t;
    fn zend_interned_strings_init();
    static mut zend_empty_string: *mut zend_string;
    static mut zend_known_strings: *mut *mut zend_string;
    fn zend_string_equal_val(s1: *const zend_string, s2: *const zend_string) -> bool;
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
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __uint64_t = u64;
pub type __uid_t = ::core::ffi::c_uint;
pub type __off_t = ::core::ffi::c_long;
pub type __off64_t = ::core::ffi::c_long;
pub type __pid_t = ::core::ffi::c_int;
pub type __clock_t = ::core::ffi::c_long;
pub type ssize_t = isize;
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
pub type __gnuc_va_list = __builtin_va_list;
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
pub type va_list = __gnuc_va_list;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct max_align_t {
    pub __clang_max_align_nonce1: ::core::ffi::c_longlong,
    pub __clang_max_align_nonce2: u128, // was the 128-bit float type (no f128 crate)
}
pub type zend_long = int64_t;
pub type zend_ulong = uint64_t;
pub type zend_max_align_t = max_align_t;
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
pub type HashPosition = uint32_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _HashTableIterator {
    pub ht: *mut HashTable,
    pub pos: HashPosition,
    pub next_copy: uint32_t,
}
pub type HashTableIterator = _HashTableIterator;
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
pub type zend_llist = _zend_llist;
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
pub type zend_llist_element = _zend_llist_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_llist_element {
    pub next: *mut _zend_llist_element,
    pub prev: *mut _zend_llist_element,
    pub data: [::core::ffi::c_char; 1],
}
pub type llist_dtor_func_t = Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>;
pub const ZEND_STR_PARENT: _zend_known_string_id = 65;
pub const ZEND_STR_SELF: _zend_known_string_id = 64;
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
pub type C2RustUnnamed_15 = ::core::ffi::c_uint;
pub const _SC_SIGSTKSZ: C2RustUnnamed_15 = 250;
pub const _SC_MINSIGSTKSZ: C2RustUnnamed_15 = 249;
pub const _SC_THREAD_ROBUST_PRIO_PROTECT: C2RustUnnamed_15 = 248;
pub const _SC_THREAD_ROBUST_PRIO_INHERIT: C2RustUnnamed_15 = 247;
pub const _SC_XOPEN_STREAMS: C2RustUnnamed_15 = 246;
pub const _SC_TRACE_USER_EVENT_MAX: C2RustUnnamed_15 = 245;
pub const _SC_TRACE_SYS_MAX: C2RustUnnamed_15 = 244;
pub const _SC_TRACE_NAME_MAX: C2RustUnnamed_15 = 243;
pub const _SC_TRACE_EVENT_NAME_MAX: C2RustUnnamed_15 = 242;
pub const _SC_SS_REPL_MAX: C2RustUnnamed_15 = 241;
pub const _SC_V7_LPBIG_OFFBIG: C2RustUnnamed_15 = 240;
pub const _SC_V7_LP64_OFF64: C2RustUnnamed_15 = 239;
pub const _SC_V7_ILP32_OFFBIG: C2RustUnnamed_15 = 238;
pub const _SC_V7_ILP32_OFF32: C2RustUnnamed_15 = 237;
pub const _SC_RAW_SOCKETS: C2RustUnnamed_15 = 236;
pub const _SC_IPV6: C2RustUnnamed_15 = 235;
pub const _SC_LEVEL4_CACHE_LINESIZE: C2RustUnnamed_15 = 199;
pub const _SC_LEVEL4_CACHE_ASSOC: C2RustUnnamed_15 = 198;
pub const _SC_LEVEL4_CACHE_SIZE: C2RustUnnamed_15 = 197;
pub const _SC_LEVEL3_CACHE_LINESIZE: C2RustUnnamed_15 = 196;
pub const _SC_LEVEL3_CACHE_ASSOC: C2RustUnnamed_15 = 195;
pub const _SC_LEVEL3_CACHE_SIZE: C2RustUnnamed_15 = 194;
pub const _SC_LEVEL2_CACHE_LINESIZE: C2RustUnnamed_15 = 193;
pub const _SC_LEVEL2_CACHE_ASSOC: C2RustUnnamed_15 = 192;
pub const _SC_LEVEL2_CACHE_SIZE: C2RustUnnamed_15 = 191;
pub const _SC_LEVEL1_DCACHE_LINESIZE: C2RustUnnamed_15 = 190;
pub const _SC_LEVEL1_DCACHE_ASSOC: C2RustUnnamed_15 = 189;
pub const _SC_LEVEL1_DCACHE_SIZE: C2RustUnnamed_15 = 188;
pub const _SC_LEVEL1_ICACHE_LINESIZE: C2RustUnnamed_15 = 187;
pub const _SC_LEVEL1_ICACHE_ASSOC: C2RustUnnamed_15 = 186;
pub const _SC_LEVEL1_ICACHE_SIZE: C2RustUnnamed_15 = 185;
pub const _SC_TRACE_LOG: C2RustUnnamed_15 = 184;
pub const _SC_TRACE_INHERIT: C2RustUnnamed_15 = 183;
pub const _SC_TRACE_EVENT_FILTER: C2RustUnnamed_15 = 182;
pub const _SC_TRACE: C2RustUnnamed_15 = 181;
pub const _SC_HOST_NAME_MAX: C2RustUnnamed_15 = 180;
pub const _SC_V6_LPBIG_OFFBIG: C2RustUnnamed_15 = 179;
pub const _SC_V6_LP64_OFF64: C2RustUnnamed_15 = 178;
pub const _SC_V6_ILP32_OFFBIG: C2RustUnnamed_15 = 177;
pub const _SC_V6_ILP32_OFF32: C2RustUnnamed_15 = 176;
pub const _SC_2_PBS_CHECKPOINT: C2RustUnnamed_15 = 175;
pub const _SC_STREAMS: C2RustUnnamed_15 = 174;
pub const _SC_SYMLOOP_MAX: C2RustUnnamed_15 = 173;
pub const _SC_2_PBS_TRACK: C2RustUnnamed_15 = 172;
pub const _SC_2_PBS_MESSAGE: C2RustUnnamed_15 = 171;
pub const _SC_2_PBS_LOCATE: C2RustUnnamed_15 = 170;
pub const _SC_2_PBS_ACCOUNTING: C2RustUnnamed_15 = 169;
pub const _SC_2_PBS: C2RustUnnamed_15 = 168;
pub const _SC_USER_GROUPS_R: C2RustUnnamed_15 = 167;
pub const _SC_USER_GROUPS: C2RustUnnamed_15 = 166;
pub const _SC_TYPED_MEMORY_OBJECTS: C2RustUnnamed_15 = 165;
pub const _SC_TIMEOUTS: C2RustUnnamed_15 = 164;
pub const _SC_SYSTEM_DATABASE_R: C2RustUnnamed_15 = 163;
pub const _SC_SYSTEM_DATABASE: C2RustUnnamed_15 = 162;
pub const _SC_THREAD_SPORADIC_SERVER: C2RustUnnamed_15 = 161;
pub const _SC_SPORADIC_SERVER: C2RustUnnamed_15 = 160;
pub const _SC_SPAWN: C2RustUnnamed_15 = 159;
pub const _SC_SIGNALS: C2RustUnnamed_15 = 158;
pub const _SC_SHELL: C2RustUnnamed_15 = 157;
pub const _SC_REGEX_VERSION: C2RustUnnamed_15 = 156;
pub const _SC_REGEXP: C2RustUnnamed_15 = 155;
pub const _SC_SPIN_LOCKS: C2RustUnnamed_15 = 154;
pub const _SC_READER_WRITER_LOCKS: C2RustUnnamed_15 = 153;
pub const _SC_NETWORKING: C2RustUnnamed_15 = 152;
pub const _SC_SINGLE_PROCESS: C2RustUnnamed_15 = 151;
pub const _SC_MULTI_PROCESS: C2RustUnnamed_15 = 150;
pub const _SC_MONOTONIC_CLOCK: C2RustUnnamed_15 = 149;
pub const _SC_FILE_SYSTEM: C2RustUnnamed_15 = 148;
pub const _SC_FILE_LOCKING: C2RustUnnamed_15 = 147;
pub const _SC_FILE_ATTRIBUTES: C2RustUnnamed_15 = 146;
pub const _SC_PIPE: C2RustUnnamed_15 = 145;
pub const _SC_FIFO: C2RustUnnamed_15 = 144;
pub const _SC_FD_MGMT: C2RustUnnamed_15 = 143;
pub const _SC_DEVICE_SPECIFIC_R: C2RustUnnamed_15 = 142;
pub const _SC_DEVICE_SPECIFIC: C2RustUnnamed_15 = 141;
pub const _SC_DEVICE_IO: C2RustUnnamed_15 = 140;
pub const _SC_THREAD_CPUTIME: C2RustUnnamed_15 = 139;
pub const _SC_CPUTIME: C2RustUnnamed_15 = 138;
pub const _SC_CLOCK_SELECTION: C2RustUnnamed_15 = 137;
pub const _SC_C_LANG_SUPPORT_R: C2RustUnnamed_15 = 136;
pub const _SC_C_LANG_SUPPORT: C2RustUnnamed_15 = 135;
pub const _SC_BASE: C2RustUnnamed_15 = 134;
pub const _SC_BARRIERS: C2RustUnnamed_15 = 133;
pub const _SC_ADVISORY_INFO: C2RustUnnamed_15 = 132;
pub const _SC_XOPEN_REALTIME_THREADS: C2RustUnnamed_15 = 131;
pub const _SC_XOPEN_REALTIME: C2RustUnnamed_15 = 130;
pub const _SC_XOPEN_LEGACY: C2RustUnnamed_15 = 129;
pub const _SC_XBS5_LPBIG_OFFBIG: C2RustUnnamed_15 = 128;
pub const _SC_XBS5_LP64_OFF64: C2RustUnnamed_15 = 127;
pub const _SC_XBS5_ILP32_OFFBIG: C2RustUnnamed_15 = 126;
pub const _SC_XBS5_ILP32_OFF32: C2RustUnnamed_15 = 125;
pub const _SC_NL_TEXTMAX: C2RustUnnamed_15 = 124;
pub const _SC_NL_SETMAX: C2RustUnnamed_15 = 123;
pub const _SC_NL_NMAX: C2RustUnnamed_15 = 122;
pub const _SC_NL_MSGMAX: C2RustUnnamed_15 = 121;
pub const _SC_NL_LANGMAX: C2RustUnnamed_15 = 120;
pub const _SC_NL_ARGMAX: C2RustUnnamed_15 = 119;
pub const _SC_USHRT_MAX: C2RustUnnamed_15 = 118;
pub const _SC_ULONG_MAX: C2RustUnnamed_15 = 117;
pub const _SC_UINT_MAX: C2RustUnnamed_15 = 116;
pub const _SC_UCHAR_MAX: C2RustUnnamed_15 = 115;
pub const _SC_SHRT_MIN: C2RustUnnamed_15 = 114;
pub const _SC_SHRT_MAX: C2RustUnnamed_15 = 113;
pub const _SC_SCHAR_MIN: C2RustUnnamed_15 = 112;
pub const _SC_SCHAR_MAX: C2RustUnnamed_15 = 111;
pub const _SC_SSIZE_MAX: C2RustUnnamed_15 = 110;
pub const _SC_NZERO: C2RustUnnamed_15 = 109;
pub const _SC_MB_LEN_MAX: C2RustUnnamed_15 = 108;
pub const _SC_WORD_BIT: C2RustUnnamed_15 = 107;
pub const _SC_LONG_BIT: C2RustUnnamed_15 = 106;
pub const _SC_INT_MIN: C2RustUnnamed_15 = 105;
pub const _SC_INT_MAX: C2RustUnnamed_15 = 104;
pub const _SC_CHAR_MIN: C2RustUnnamed_15 = 103;
pub const _SC_CHAR_MAX: C2RustUnnamed_15 = 102;
pub const _SC_CHAR_BIT: C2RustUnnamed_15 = 101;
pub const _SC_XOPEN_XPG4: C2RustUnnamed_15 = 100;
pub const _SC_XOPEN_XPG3: C2RustUnnamed_15 = 99;
pub const _SC_XOPEN_XPG2: C2RustUnnamed_15 = 98;
pub const _SC_2_UPE: C2RustUnnamed_15 = 97;
pub const _SC_2_C_VERSION: C2RustUnnamed_15 = 96;
pub const _SC_2_CHAR_TERM: C2RustUnnamed_15 = 95;
pub const _SC_XOPEN_SHM: C2RustUnnamed_15 = 94;
pub const _SC_XOPEN_ENH_I18N: C2RustUnnamed_15 = 93;
pub const _SC_XOPEN_CRYPT: C2RustUnnamed_15 = 92;
pub const _SC_XOPEN_UNIX: C2RustUnnamed_15 = 91;
pub const _SC_XOPEN_XCU_VERSION: C2RustUnnamed_15 = 90;
pub const _SC_XOPEN_VERSION: C2RustUnnamed_15 = 89;
pub const _SC_PASS_MAX: C2RustUnnamed_15 = 88;
pub const _SC_ATEXIT_MAX: C2RustUnnamed_15 = 87;
pub const _SC_AVPHYS_PAGES: C2RustUnnamed_15 = 86;
pub const _SC_PHYS_PAGES: C2RustUnnamed_15 = 85;
pub const _SC_NPROCESSORS_ONLN: C2RustUnnamed_15 = 84;
pub const _SC_NPROCESSORS_CONF: C2RustUnnamed_15 = 83;
pub const _SC_THREAD_PROCESS_SHARED: C2RustUnnamed_15 = 82;
pub const _SC_THREAD_PRIO_PROTECT: C2RustUnnamed_15 = 81;
pub const _SC_THREAD_PRIO_INHERIT: C2RustUnnamed_15 = 80;
pub const _SC_THREAD_PRIORITY_SCHEDULING: C2RustUnnamed_15 = 79;
pub const _SC_THREAD_ATTR_STACKSIZE: C2RustUnnamed_15 = 78;
pub const _SC_THREAD_ATTR_STACKADDR: C2RustUnnamed_15 = 77;
pub const _SC_THREAD_THREADS_MAX: C2RustUnnamed_15 = 76;
pub const _SC_THREAD_STACK_MIN: C2RustUnnamed_15 = 75;
pub const _SC_THREAD_KEYS_MAX: C2RustUnnamed_15 = 74;
pub const _SC_THREAD_DESTRUCTOR_ITERATIONS: C2RustUnnamed_15 = 73;
pub const _SC_TTY_NAME_MAX: C2RustUnnamed_15 = 72;
pub const _SC_LOGIN_NAME_MAX: C2RustUnnamed_15 = 71;
pub const _SC_GETPW_R_SIZE_MAX: C2RustUnnamed_15 = 70;
pub const _SC_GETGR_R_SIZE_MAX: C2RustUnnamed_15 = 69;
pub const _SC_THREAD_SAFE_FUNCTIONS: C2RustUnnamed_15 = 68;
pub const _SC_THREADS: C2RustUnnamed_15 = 67;
pub const _SC_T_IOV_MAX: C2RustUnnamed_15 = 66;
pub const _SC_PII_OSI_M: C2RustUnnamed_15 = 65;
pub const _SC_PII_OSI_CLTS: C2RustUnnamed_15 = 64;
pub const _SC_PII_OSI_COTS: C2RustUnnamed_15 = 63;
pub const _SC_PII_INTERNET_DGRAM: C2RustUnnamed_15 = 62;
pub const _SC_PII_INTERNET_STREAM: C2RustUnnamed_15 = 61;
pub const _SC_IOV_MAX: C2RustUnnamed_15 = 60;
pub const _SC_UIO_MAXIOV: C2RustUnnamed_15 = 60;
pub const _SC_SELECT: C2RustUnnamed_15 = 59;
pub const _SC_POLL: C2RustUnnamed_15 = 58;
pub const _SC_PII_OSI: C2RustUnnamed_15 = 57;
pub const _SC_PII_INTERNET: C2RustUnnamed_15 = 56;
pub const _SC_PII_SOCKET: C2RustUnnamed_15 = 55;
pub const _SC_PII_XTI: C2RustUnnamed_15 = 54;
pub const _SC_PII: C2RustUnnamed_15 = 53;
pub const _SC_2_LOCALEDEF: C2RustUnnamed_15 = 52;
pub const _SC_2_SW_DEV: C2RustUnnamed_15 = 51;
pub const _SC_2_FORT_RUN: C2RustUnnamed_15 = 50;
pub const _SC_2_FORT_DEV: C2RustUnnamed_15 = 49;
pub const _SC_2_C_DEV: C2RustUnnamed_15 = 48;
pub const _SC_2_C_BIND: C2RustUnnamed_15 = 47;
pub const _SC_2_VERSION: C2RustUnnamed_15 = 46;
pub const _SC_CHARCLASS_NAME_MAX: C2RustUnnamed_15 = 45;
pub const _SC_RE_DUP_MAX: C2RustUnnamed_15 = 44;
pub const _SC_LINE_MAX: C2RustUnnamed_15 = 43;
pub const _SC_EXPR_NEST_MAX: C2RustUnnamed_15 = 42;
pub const _SC_EQUIV_CLASS_MAX: C2RustUnnamed_15 = 41;
pub const _SC_COLL_WEIGHTS_MAX: C2RustUnnamed_15 = 40;
pub const _SC_BC_STRING_MAX: C2RustUnnamed_15 = 39;
pub const _SC_BC_SCALE_MAX: C2RustUnnamed_15 = 38;
pub const _SC_BC_DIM_MAX: C2RustUnnamed_15 = 37;
pub const _SC_BC_BASE_MAX: C2RustUnnamed_15 = 36;
pub const _SC_TIMER_MAX: C2RustUnnamed_15 = 35;
pub const _SC_SIGQUEUE_MAX: C2RustUnnamed_15 = 34;
pub const _SC_SEM_VALUE_MAX: C2RustUnnamed_15 = 33;
pub const _SC_SEM_NSEMS_MAX: C2RustUnnamed_15 = 32;
pub const _SC_RTSIG_MAX: C2RustUnnamed_15 = 31;
pub const _SC_PAGESIZE: C2RustUnnamed_15 = 30;
pub const _SC_VERSION: C2RustUnnamed_15 = 29;
pub const _SC_MQ_PRIO_MAX: C2RustUnnamed_15 = 28;
pub const _SC_MQ_OPEN_MAX: C2RustUnnamed_15 = 27;
pub const _SC_DELAYTIMER_MAX: C2RustUnnamed_15 = 26;
pub const _SC_AIO_PRIO_DELTA_MAX: C2RustUnnamed_15 = 25;
pub const _SC_AIO_MAX: C2RustUnnamed_15 = 24;
pub const _SC_AIO_LISTIO_MAX: C2RustUnnamed_15 = 23;
pub const _SC_SHARED_MEMORY_OBJECTS: C2RustUnnamed_15 = 22;
pub const _SC_SEMAPHORES: C2RustUnnamed_15 = 21;
pub const _SC_MESSAGE_PASSING: C2RustUnnamed_15 = 20;
pub const _SC_MEMORY_PROTECTION: C2RustUnnamed_15 = 19;
pub const _SC_MEMLOCK_RANGE: C2RustUnnamed_15 = 18;
pub const _SC_MEMLOCK: C2RustUnnamed_15 = 17;
pub const _SC_MAPPED_FILES: C2RustUnnamed_15 = 16;
pub const _SC_FSYNC: C2RustUnnamed_15 = 15;
pub const _SC_SYNCHRONIZED_IO: C2RustUnnamed_15 = 14;
pub const _SC_PRIORITIZED_IO: C2RustUnnamed_15 = 13;
pub const _SC_ASYNCHRONOUS_IO: C2RustUnnamed_15 = 12;
pub const _SC_TIMERS: C2RustUnnamed_15 = 11;
pub const _SC_PRIORITY_SCHEDULING: C2RustUnnamed_15 = 10;
pub const _SC_REALTIME_SIGNALS: C2RustUnnamed_15 = 9;
pub const _SC_SAVED_IDS: C2RustUnnamed_15 = 8;
pub const _SC_JOB_CONTROL: C2RustUnnamed_15 = 7;
pub const _SC_TZNAME_MAX: C2RustUnnamed_15 = 6;
pub const _SC_STREAM_MAX: C2RustUnnamed_15 = 5;
pub const _SC_OPEN_MAX: C2RustUnnamed_15 = 4;
pub const _SC_NGROUPS_MAX: C2RustUnnamed_15 = 3;
pub const _SC_CLK_TCK: C2RustUnnamed_15 = 2;
pub const _SC_CHILD_MAX: C2RustUnnamed_15 = 1;
pub const _SC_ARG_MAX: C2RustUnnamed_15 = 0;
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
pub type zend_stream_fsizer_t = Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> size_t>;
pub type zend_stream_reader_t = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_char, size_t) -> ssize_t,
>;
pub type zend_stream_closer_t = Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct smart_str {
    pub s: *mut zend_string,
    pub a: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct smart_string {
    pub c: *mut ::core::ffi::c_char,
    pub len: size_t,
    pub a: size_t,
}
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
#[derive(Copy, Clone)]
#[repr(C)]
pub union zend_random_bytes_insecure_state {
    pub align: zend_max_align_t,
    pub opaque: [uint64_t; 5],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_utility_functions {
    pub error_function: Option<
        unsafe extern "C" fn(
            ::core::ffi::c_int,
            *mut zend_string,
            uint32_t,
            *mut zend_string,
        ) -> (),
    >,
    pub printf_function: Option<unsafe extern "C" fn(*const ::core::ffi::c_char, ...) -> size_t>,
    pub write_function: Option<unsafe extern "C" fn(*const ::core::ffi::c_char, size_t) -> size_t>,
    pub fopen_function:
        Option<unsafe extern "C" fn(*mut zend_string, *mut *mut zend_string) -> *mut FILE>,
    pub message_handler: Option<unsafe extern "C" fn(zend_long, *const ::core::ffi::c_void) -> ()>,
    pub get_configuration_directive: Option<unsafe extern "C" fn(*mut zend_string) -> *mut zval>,
    pub ticks_function: Option<unsafe extern "C" fn(::core::ffi::c_int) -> ()>,
    pub on_timeout: Option<unsafe extern "C" fn(::core::ffi::c_int) -> ()>,
    pub stream_open_function: Option<unsafe extern "C" fn(*mut zend_file_handle) -> zend_result>,
    pub printf_to_smart_string_function: Option<
        unsafe extern "C" fn(
            *mut smart_string,
            *const ::core::ffi::c_char,
            ::core::ffi::VaList,
        ) -> (),
    >,
    pub printf_to_smart_str_function: Option<
        unsafe extern "C" fn(*mut smart_str, *const ::core::ffi::c_char, ::core::ffi::VaList) -> (),
    >,
    pub getenv_function: Option<
        unsafe extern "C" fn(*const ::core::ffi::c_char, size_t) -> *mut ::core::ffi::c_char,
    >,
    pub resolve_path_function: Option<unsafe extern "C" fn(*mut zend_string) -> *mut zend_string>,
    pub random_bytes_function: Option<
        unsafe extern "C" fn(
            *mut ::core::ffi::c_void,
            size_t,
            *mut ::core::ffi::c_char,
            size_t,
        ) -> zend_result,
    >,
    pub random_bytes_insecure_function: Option<
        unsafe extern "C" fn(
            *mut zend_random_bytes_insecure_state,
            *mut ::core::ffi::c_void,
            size_t,
        ) -> (),
    >,
}
pub type zend_utility_functions = _zend_utility_functions;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_utility_values {
    pub html_errors: bool,
}
pub type zend_utility_values = _zend_utility_values;
pub type zend_write_func_t =
    Option<unsafe extern "C" fn(*const ::core::ffi::c_char, size_t) -> size_t>;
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
pub type sigjmp_buf = [__jmp_buf_tag; 1];
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __jmp_buf_tag {
    pub __jmpbuf: __jmp_buf,
    pub __mask_was_saved: ::core::ffi::c_int,
    pub __saved_mask: __sigset_t,
}
pub type __jmp_buf = [::core::ffi::c_long; 8];
pub type zend_auto_global_callback = Option<unsafe extern "C" fn(*mut zend_string) -> bool>;
pub type zend_php_scanner_globals = _zend_php_scanner_globals;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_php_scanner_globals {
    pub yy_in: *mut zend_file_handle,
    pub yy_out: *mut zend_file_handle,
    pub yy_leng: ::core::ffi::c_uint,
    pub yy_start: *mut ::core::ffi::c_uchar,
    pub yy_text: *mut ::core::ffi::c_uchar,
    pub yy_cursor: *mut ::core::ffi::c_uchar,
    pub yy_marker: *mut ::core::ffi::c_uchar,
    pub yy_limit: *mut ::core::ffi::c_uchar,
    pub yy_state: ::core::ffi::c_int,
    pub state_stack: zend_stack,
    pub heredoc_label_stack: zend_ptr_stack,
    pub nest_location_stack: zend_stack,
    pub heredoc_scan_ahead: bool,
    pub heredoc_indentation: ::core::ffi::c_int,
    pub heredoc_indentation_uses_spaces: bool,
    pub script_org: *mut ::core::ffi::c_uchar,
    pub script_org_size: size_t,
    pub script_filtered: *mut ::core::ffi::c_uchar,
    pub script_filtered_size: size_t,
    pub input_filter: zend_encoding_filter,
    pub output_filter: zend_encoding_filter,
    pub script_encoding: *const zend_encoding,
    pub scanned_string_len: ::core::ffi::c_int,
    pub on_event: Option<
        unsafe extern "C" fn(
            zend_php_scanner_event,
            ::core::ffi::c_int,
            ::core::ffi::c_int,
            *const ::core::ffi::c_char,
            size_t,
            *mut ::core::ffi::c_void,
        ) -> (),
    >,
    pub on_event_context: *mut ::core::ffi::c_void,
}
pub type zend_php_scanner_event = ::core::ffi::c_uint;
pub const ON_STOP: zend_php_scanner_event = 2;
pub const ON_FEEDBACK: zend_php_scanner_event = 1;
pub const ON_TOKEN: zend_php_scanner_event = 0;
pub type zend_encoding_filter = Option<
    unsafe extern "C" fn(
        *mut *mut ::core::ffi::c_uchar,
        *mut size_t,
        *const ::core::ffi::c_uchar,
        size_t,
    ) -> size_t,
>;
pub type zend_ptr_stack = _zend_ptr_stack;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_ptr_stack {
    pub top: ::core::ffi::c_int,
    pub max: ::core::ffi::c_int,
    pub elements: *mut *mut ::core::ffi::c_void,
    pub top_element: *mut *mut ::core::ffi::c_void,
    pub persistent: bool,
}
pub type zend_ini_scanner_globals = _zend_ini_scanner_globals;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_ini_scanner_globals {
    pub yy_in: *mut zend_file_handle,
    pub yy_out: *mut zend_file_handle,
    pub yy_leng: ::core::ffi::c_uint,
    pub yy_start: *const ::core::ffi::c_uchar,
    pub yy_text: *const ::core::ffi::c_uchar,
    pub yy_cursor: *const ::core::ffi::c_uchar,
    pub yy_marker: *const ::core::ffi::c_uchar,
    pub yy_limit: *const ::core::ffi::c_uchar,
    pub yy_state: ::core::ffi::c_int,
    pub state_stack: zend_stack,
    pub filename: *mut zend_string,
    pub lineno: ::core::ffi::c_int,
    pub scanner_mode: ::core::ffi::c_int,
}
pub type zend_compile_position = _zend_compile_position;
pub type _zend_compile_position = ::core::ffi::c_uint;
pub const ZEND_COMPILE_POSITION_AFTER_OPEN_TAG: _zend_compile_position = 2;
pub const ZEND_COMPILE_POSITION_AT_OPEN_TAG: _zend_compile_position = 1;
pub const ZEND_COMPILE_POSITION_AT_SHEBANG: _zend_compile_position = 0;
pub type zend_multibyte_functions = _zend_multibyte_functions;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_multibyte_functions {
    pub provider_name: *const ::core::ffi::c_char,
    pub encoding_fetcher: zend_encoding_fetcher,
    pub encoding_name_getter: zend_encoding_name_getter,
    pub lexer_compatibility_checker: zend_encoding_lexer_compatibility_checker,
    pub encoding_detector: zend_encoding_detector,
    pub encoding_converter: zend_encoding_converter,
    pub encoding_list_parser: zend_encoding_list_parser,
    pub internal_encoding_getter: zend_encoding_internal_encoding_getter,
    pub internal_encoding_setter: zend_encoding_internal_encoding_setter,
}
pub type zend_encoding_internal_encoding_setter =
    Option<unsafe extern "C" fn(*const zend_encoding) -> zend_result>;
pub type zend_encoding_internal_encoding_getter =
    Option<unsafe extern "C" fn() -> *const zend_encoding>;
pub type zend_encoding_list_parser = Option<
    unsafe extern "C" fn(
        *const ::core::ffi::c_char,
        size_t,
        *mut *mut *const zend_encoding,
        *mut size_t,
        bool,
    ) -> zend_result,
>;
pub type zend_encoding_converter = Option<
    unsafe extern "C" fn(
        *mut *mut ::core::ffi::c_uchar,
        *mut size_t,
        *const ::core::ffi::c_uchar,
        size_t,
        *const zend_encoding,
        *const zend_encoding,
    ) -> size_t,
>;
pub type zend_encoding_detector = Option<
    unsafe extern "C" fn(
        *const ::core::ffi::c_uchar,
        size_t,
        *mut *const zend_encoding,
        size_t,
    ) -> *const zend_encoding,
>;
pub type zend_encoding_lexer_compatibility_checker =
    Option<unsafe extern "C" fn(*const zend_encoding) -> bool>;
pub type zend_encoding_name_getter =
    Option<unsafe extern "C" fn(*const zend_encoding) -> *const ::core::ffi::c_char>;
pub type zend_encoding_fetcher =
    Option<unsafe extern "C" fn(*const ::core::ffi::c_char) -> *const zend_encoding>;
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
#[inline]
unsafe extern "C" fn atoi(mut __nptr: *const ::core::ffi::c_char) -> ::core::ffi::c_int {
    return strtol(
        __nptr,
        NULL as *mut *mut ::core::ffi::c_char,
        10 as ::core::ffi::c_int,
    ) as ::core::ffi::c_int;
}
#[inline]
unsafe extern "C" fn atoll(mut __nptr: *const ::core::ffi::c_char) -> ::core::ffi::c_longlong {
    return strtoll(
        __nptr,
        NULL as *mut *mut ::core::ffi::c_char,
        10 as ::core::ffi::c_int,
    );
}
pub const ZEND_ALLOCA_MAX_SIZE: ::core::ffi::c_int =
    32 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_atomic_load_acquire_32(mut ptr: *const uint32_t) -> uint32_t {
    // Stable equivalent of the atomic_load_acquire intrinsic
    // (nightly-only); AtomicU32::from_ptr is stable since 1.83.
    return ::core::sync::atomic::AtomicU32::from_ptr(ptr as *mut u32)
        .load(::core::sync::atomic::Ordering::Acquire);
}
pub const IS_UNDEF: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_FALSE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const IS_LONG: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const IS_DOUBLE: ::core::ffi::c_int = 5;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const IS_OBJECT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const IS_REFERENCE: ::core::ffi::c_int = 10;
pub const IS_INDIRECT: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
pub const ZEND_GUARD_RECURSION_DEBUG: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int;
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
pub const IS_TYPE_COLLECTABLE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const IS_INTERNED_STRING_EX: ::core::ffi::c_int = IS_STRING;
pub const IS_STRING_EX: ::core::ffi::c_int = IS_STRING | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT;
pub const IS_OBJECT_EX: ::core::ffi::c_int = IS_OBJECT
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT
    | IS_TYPE_COLLECTABLE << Z_TYPE_FLAGS_SHIFT;
pub const IS_STR_CLASS_NAME_MAP_PTR: ::core::ffi::c_int = GC_PROTECTED;
pub const IS_STR_INTERNED: ::core::ffi::c_int = GC_IMMUTABLE;
pub const IS_STR_PERSISTENT: ::core::ffi::c_int = GC_PERSISTENT;
pub const IS_STR_PERMANENT: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int;
pub const IS_ARRAY_IMMUTABLE: ::core::ffi::c_int = GC_IMMUTABLE;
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
pub const DEBUG_BACKTRACE_IGNORE_ARGS: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const ZEND_ACC_ENUM: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 28 as ::core::ffi::c_int;
pub const BP_VAR_IS: ::core::ffi::c_int = 3;
pub const BP_VAR_UNSET: ::core::ffi::c_int = 5;
pub const ZEND_INTERNAL_FUNCTION: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_EVAL: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const ZEND_REQUIRE: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int;
pub const ZEND_COMPILE_HANDLE_OP_ARRAY: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
pub const ZEND_COMPILE_DEFAULT: ::core::ffi::c_int = ZEND_COMPILE_HANDLE_OP_ARRAY;
pub const ZEND_INCLUDE_OR_EVAL: ::core::ffi::c_int = 73 as ::core::ffi::c_int;
pub const ZEND_HANDLE_EXCEPTION: ::core::ffi::c_int = 149 as ::core::ffi::c_int;
pub const ZEND_CALL_TRAMPOLINE: ::core::ffi::c_int = 158 as ::core::ffi::c_int;
pub const MODULE_PERSISTENT: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_INI_STAGE_STARTUP: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const ZEND_INI_STAGE_SHUTDOWN: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const ZEND_MAX_ALLOWED_STACK_SIZE_UNCHECKED: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
static mut global_map_ptr_last: size_t = 0 as size_t;
static mut startup_done: bool = false_0 != 0;
#[no_mangle]
pub static mut zend_uv: zend_utility_values = _zend_utility_values { html_errors: false };
#[no_mangle]
pub static mut zend_dtrace_enabled: bool = false;
pub static mut zend_version_info: *mut ::core::ffi::c_char =
    ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char;
pub static mut zend_version_info_length: uint32_t = 0;
pub const ZEND_CORE_VERSION_INFO: [::core::ffi::c_char; 58] = unsafe {
    ::core::mem::transmute::<[u8; 58], [::core::ffi::c_char; 58]>(
        *b"Zend Engine v4.5.14-dev, Copyright (c) Zend Technologies\n\0",
    )
};
pub const PRINT_ZVAL_INDENT: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
#[no_mangle]
pub static mut zend_standard_class_def: *mut zend_class_entry =
    ::core::ptr::null::<zend_class_entry>() as *mut zend_class_entry;
#[no_mangle]
pub static mut zend_printf: Option<
    unsafe extern "C" fn(*const ::core::ffi::c_char, ...) -> size_t,
> = None;
#[no_mangle]
pub static mut zend_write: zend_write_func_t = None;
#[no_mangle]
pub static mut zend_fopen: Option<
    unsafe extern "C" fn(*mut zend_string, *mut *mut zend_string) -> *mut FILE,
> = None;
#[no_mangle]
pub static mut zend_stream_open_function: Option<
    unsafe extern "C" fn(*mut zend_file_handle) -> zend_result,
> = None;
#[no_mangle]
pub static mut zend_ticks_function: Option<unsafe extern "C" fn(::core::ffi::c_int) -> ()> = None;
#[no_mangle]
pub static mut zend_interrupt_function: Option<unsafe extern "C" fn(*mut zend_execute_data) -> ()> =
    None;
#[no_mangle]
pub static mut zend_error_cb: Option<
    unsafe extern "C" fn(::core::ffi::c_int, *mut zend_string, uint32_t, *mut zend_string) -> (),
> = Some(zend_error_cb_default);
#[no_mangle]
pub static mut zend_printf_to_smart_string: Option<
    unsafe extern "C" fn(*mut smart_string, *const ::core::ffi::c_char, ::core::ffi::VaList) -> (),
> = None;
#[no_mangle]
pub static mut zend_printf_to_smart_str: Option<
    unsafe extern "C" fn(*mut smart_str, *const ::core::ffi::c_char, ::core::ffi::VaList) -> (),
> = None;
#[no_mangle]
pub static mut zend_getenv: Option<
    unsafe extern "C" fn(*const ::core::ffi::c_char, size_t) -> *mut ::core::ffi::c_char,
> = None;
#[no_mangle]
pub static mut zend_resolve_path: Option<
    unsafe extern "C" fn(*mut zend_string) -> *mut zend_string,
> = None;
#[no_mangle]
pub static mut zend_post_startup_cb: Option<unsafe extern "C" fn() -> zend_result> = None;
#[no_mangle]
pub static mut zend_post_shutdown_cb: Option<unsafe extern "C" fn() -> ()> = None;
#[no_mangle]
pub static mut zend_accel_schedule_restart_hook: Option<
    unsafe extern "C" fn(::core::ffi::c_int) -> (),
> = None;
#[no_mangle]
pub static mut zend_random_bytes: Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        size_t,
        *mut ::core::ffi::c_char,
        size_t,
    ) -> zend_result,
> = None;
#[no_mangle]
pub static mut zend_random_bytes_insecure: Option<
    unsafe extern "C" fn(
        *mut zend_random_bytes_insecure_state,
        *mut ::core::ffi::c_void,
        size_t,
    ) -> (),
> = Some(zend_random_bytes_insecure_impl);
#[no_mangle]
pub static mut zend_on_timeout: Option<unsafe extern "C" fn(::core::ffi::c_int) -> ()> = None;
// Round 18: made pub — the harness wires this to
// php_message_handler_for_zend (the zend_startup equivalent,
// Zend/zend.c:968), so ZMSG_FAILED_HIGHLIGHT_FOPEN /
// ZMSG_FAILED_INCLUDE_FOPEN produce their warnings.
pub static mut zend_message_dispatcher_p: Option<
    unsafe extern "C" fn(zend_long, *const ::core::ffi::c_void) -> (),
> = None;
pub static mut zend_get_configuration_directive_p: Option<
    unsafe extern "C" fn(*mut zend_string) -> *mut zval,
> = None;
unsafe extern "C" fn OnUpdateErrorReporting(
    mut entry: *mut zend_ini_entry,
    mut new_value: *mut zend_string,
    mut mh_arg1: *mut ::core::ffi::c_void,
    mut mh_arg2: *mut ::core::ffi::c_void,
    mut mh_arg3: *mut ::core::ffi::c_void,
    mut stage: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    if crate::zend_type_core::ptr_is_absent(new_value.is_null()) {
        executor_globals.error_reporting = E_ALL;
    } else {
        executor_globals.error_reporting =
            atoi(&raw mut (*new_value).val as *mut ::core::ffi::c_char);
    }
    return SUCCESS as ::core::ffi::c_int;
}
unsafe extern "C" fn OnUpdateGCEnabled(
    mut entry: *mut zend_ini_entry,
    mut new_value: *mut zend_string,
    mut mh_arg1: *mut ::core::ffi::c_void,
    mut mh_arg2: *mut ::core::ffi::c_void,
    mut mh_arg3: *mut ::core::ffi::c_void,
    mut stage: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut val: bool = false;
    val = zend_ini_parse_bool(new_value);
    gc_enable(val);
    return SUCCESS as ::core::ffi::c_int;
}
unsafe extern "C" fn zend_gc_enabled_displayer_cb(
    mut ini_entry: *mut zend_ini_entry,
    mut type_0: ::core::ffi::c_int,
) {
    if gc_enabled() {
        zend_write.expect("non-null function pointer")(
            b"On\0" as *const u8 as *const ::core::ffi::c_char,
            strlen(b"On\0" as *const u8 as *const ::core::ffi::c_char),
        );
    } else {
        zend_write.expect("non-null function pointer")(
            b"Off\0" as *const u8 as *const ::core::ffi::c_char,
            strlen(b"Off\0" as *const u8 as *const ::core::ffi::c_char),
        );
    };
}
unsafe extern "C" fn OnUpdateScriptEncoding(
    mut entry: *mut zend_ini_entry,
    mut new_value: *mut zend_string,
    mut mh_arg1: *mut ::core::ffi::c_void,
    mut mh_arg2: *mut ::core::ffi::c_void,
    mut mh_arg3: *mut ::core::ffi::c_void,
    mut stage: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    if !compiler_globals.multibyte {
        return FAILURE as ::core::ffi::c_int;
    }
    if zend_multibyte_get_functions().is_null() {
        return SUCCESS as ::core::ffi::c_int;
    }
    return zend_multibyte_set_script_encoding_by_string(
        if crate::zend_type_core::ptr_is_present(new_value.is_null()) {
            &raw mut (*new_value).val as *mut ::core::ffi::c_char
        } else {
            ::core::ptr::null_mut::<::core::ffi::c_char>()
        },
        if crate::zend_type_core::ptr_is_present(new_value.is_null()) {
            (*new_value).len
        } else {
            0 as size_t
        },
    ) as ::core::ffi::c_int;
}
unsafe extern "C" fn OnUpdateAssertions(
    mut entry: *mut zend_ini_entry,
    mut new_value: *mut zend_string,
    mut mh_arg1: *mut ::core::ffi::c_void,
    mut mh_arg2: *mut ::core::ffi::c_void,
    mut mh_arg3: *mut ::core::ffi::c_void,
    mut stage: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut p: *mut zend_long =
        (mh_arg2 as *mut ::core::ffi::c_char).offset(mh_arg1 as size_t as isize) as *mut zend_long;
    let mut val: zend_long = zend_ini_parse_quantity_warn(new_value, (*entry).name);
    if stage != ZEND_INI_STAGE_STARTUP
        && stage != ZEND_INI_STAGE_SHUTDOWN
        && *p != val
        && (*p < 0 as zend_long || crate::zend_type_core::value_is_negative(val))
    {
        zend_error(
            E_WARNING,
            b"zend.assertions may be completely enabled or disabled only in php.ini\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return FAILURE as ::core::ffi::c_int;
    }
    *p = val;
    return SUCCESS as ::core::ffi::c_int;
}
unsafe extern "C" fn OnSetExceptionStringParamMaxLen(
    mut entry: *mut zend_ini_entry,
    mut new_value: *mut zend_string,
    mut mh_arg1: *mut ::core::ffi::c_void,
    mut mh_arg2: *mut ::core::ffi::c_void,
    mut mh_arg3: *mut ::core::ffi::c_void,
    mut stage: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut i: zend_long =
        atoll(&raw mut (*new_value).val as *mut ::core::ffi::c_char) as zend_long;
    if crate::zend_type_core::value_is_nonnegative(i) && i <= 1000000 as zend_long {
        executor_globals.exception_string_param_max_len = i;
        return SUCCESS as ::core::ffi::c_int;
    } else {
        return FAILURE as ::core::ffi::c_int;
    };
}
unsafe extern "C" fn OnUpdateMaxAllowedStackSize(
    mut entry: *mut zend_ini_entry,
    mut new_value: *mut zend_string,
    mut mh_arg1: *mut ::core::ffi::c_void,
    mut mh_arg2: *mut ::core::ffi::c_void,
    mut mh_arg3: *mut ::core::ffi::c_void,
    mut stage: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut size: zend_long = zend_ini_parse_quantity_warn(new_value, (*entry).name);
    if size < ZEND_MAX_ALLOWED_STACK_SIZE_UNCHECKED as zend_long {
        zend_error(
            E_WARNING,
            b"Invalid \"%s\" setting. Value must be >= %d, but got %ld\0" as *const u8
                as *const ::core::ffi::c_char,
            &raw mut (*(*entry).name).val as *mut ::core::ffi::c_char,
            ZEND_MAX_ALLOWED_STACK_SIZE_UNCHECKED,
            size,
        );
        return FAILURE as ::core::ffi::c_int;
    }
    executor_globals.max_allowed_stack_size = size;
    return SUCCESS as ::core::ffi::c_int;
}
unsafe extern "C" fn OnUpdateReservedStackSize(
    mut entry: *mut zend_ini_entry,
    mut new_value: *mut zend_string,
    mut mh_arg1: *mut ::core::ffi::c_void,
    mut mh_arg2: *mut ::core::ffi::c_void,
    mut mh_arg3: *mut ::core::ffi::c_void,
    mut stage: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut size: zend_ulong = zend_ini_parse_uquantity_warn(new_value, (*entry).name);
    let mut min: zend_ulong = (ZEND_ALLOCA_MAX_SIZE
        + 16 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int)
        as zend_ulong;
    // Round 18: c2rust baked in the `min *= 10` branch, which C only
    // takes under __SANITIZE_ADDRESS__/__has_feature(memory_sanitizer)
    // — the transpile ran with -fsanitize=memory, so the feature test
    // was true at transpile time. The Rust build is not MSAN/ASAN
    // instrumented, so the production value applies: min = 48 KiB,
    // matching the oracle's 8339456-byte stack limit (8 MiB - 48 KiB).
    // With the *10 the limit would be 7897088 instead.
    if crate::zend_type_core::value_is_zero(size) {
        size = min;
    } else if size < min {
        zend_error(
            E_WARNING,
            b"Invalid \"%s\" setting. Value must be >= %lu, but got %lu\n\0" as *const u8
                as *const ::core::ffi::c_char,
            &raw mut (*(*entry).name).val as *mut ::core::ffi::c_char,
            min,
            size,
        );
        return FAILURE as ::core::ffi::c_int;
    }
    executor_globals.reserved_stack_size = size;
    return SUCCESS as ::core::ffi::c_int;
}
unsafe extern "C" fn OnUpdateFiberStackSize(
    mut entry: *mut zend_ini_entry,
    mut new_value: *mut zend_string,
    mut mh_arg1: *mut ::core::ffi::c_void,
    mut mh_arg2: *mut ::core::ffi::c_void,
    mut mh_arg3: *mut ::core::ffi::c_void,
    mut stage: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    if crate::zend_type_core::ptr_is_present(new_value.is_null()) {
        let mut tmp: zend_long = zend_ini_parse_quantity_warn(new_value, (*entry).name);
        if crate::zend_type_core::value_is_negative(tmp) {
            zend_error(
                E_WARNING,
                b"fiber.stack_size must be a positive number\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return FAILURE as ::core::ffi::c_int;
        }
        executor_globals.fiber_stack_size = tmp as size_t;
    } else {
        executor_globals.fiber_stack_size = (4096 as ::core::ffi::c_int
            * (if (::core::mem::size_of::<*mut ::core::ffi::c_void>() as usize) < 8 as usize {
                256 as ::core::ffi::c_int
            } else {
                512 as ::core::ffi::c_int
            })) as size_t;
    }
    return SUCCESS as ::core::ffi::c_int;
}
static mut ini_entries: [zend_ini_entry_def; 14] = [_zend_ini_entry_def {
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
}; 14];
#[no_mangle]
pub unsafe extern "C" fn zend_vspprintf(
    mut pbuf: *mut *mut ::core::ffi::c_char,
    mut max_len: size_t,
    mut format: *const ::core::ffi::c_char,
    mut ap: ::core::ffi::VaList,
) -> size_t {
    let mut buf: smart_string = smart_string {
        c: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        len: 0,
        a: 0,
    };
    if crate::zend_type_core::ptr_is_absent(pbuf.is_null()) {
        return 0 as size_t;
    }
    zend_printf_to_smart_string.expect("non-null function pointer")(
        &raw mut buf,
        format,
        ap,
    );
    if max_len != 0 && buf.len > max_len {
        buf.len = max_len;
    }
    smart_string_0(&raw mut buf);
    if crate::zend_type_core::ptr_is_present(buf.c.is_null()) {
        *pbuf = buf.c;
        return buf.len;
    } else {
        *pbuf = _estrndup(
            b"\0" as *const u8 as *const ::core::ffi::c_char,
            0 as size_t,
        );
        return 0 as size_t;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zend_spprintf(
    mut message: *mut *mut ::core::ffi::c_char,
    mut max_len: size_t,
    mut format: *const ::core::ffi::c_char,
    mut args: ...
) -> size_t {
    // NOTE (round 8): the round-3 lossy version (raw format string as
    // the message) is lifted — VaListImpl now exists (round 4), so the
    // variadic arguments forward into zend_vspprintf for real.
    let mut arg = VaListImpl::from_va_list(args.clone());
    zend_vspprintf(message, max_len, format, arg.as_va_list())
}
#[no_mangle]
pub unsafe extern "C" fn zend_spprintf_unchecked(
    mut message: *mut *mut ::core::ffi::c_char,
    mut max_len: size_t,
    mut format: *const ::core::ffi::c_char,
    mut args: ...
) -> size_t {
    // NOTE (round 8): the round-3 lossy version (raw format string as
    // the message) is lifted — VaListImpl now exists (round 4), so the
    // variadic arguments forward into zend_vspprintf for real.
    let mut arg = VaListImpl::from_va_list(args.clone());
    zend_vspprintf(message, max_len, format, arg.as_va_list())
}
#[no_mangle]
pub unsafe extern "C" fn zend_vstrpprintf(
    mut max_len: size_t,
    mut format: *const ::core::ffi::c_char,
    mut ap: ::core::ffi::VaList,
) -> *mut zend_string {
    // NOTE (round 14): if the printf hook was never wired (minimal
    // unit tests that never call request_startup — e.g.
    // test_zend_object_handlers, whose dynamic-property write calls
    // zend_error for the deprecation), fall back to the raw format
    // string instead of panicking on the None expect. In the harness
    // and in real PHP the hook is always set by module startup, so
    // this only degrades the unwired unit-test context.
    if zend_printf_to_smart_str.is_none() {
        return zend_string_init(format, strlen(format), false);
    }
    let mut buf: smart_str = smart_str {
        s: ::core::ptr::null_mut::<zend_string>(),
        a: 0,
    };
    zend_printf_to_smart_str.expect("non-null function pointer")(
        &raw mut buf,
        format,
        ap,
    );
    if crate::zend_type_core::ptr_is_absent(buf.s.is_null()) {
        return zend_empty_string as *mut zend_string;
    }
    if max_len != 0 && (*buf.s).len > max_len {
        (*buf.s).len = max_len;
    }
    return smart_str_extract(&raw mut buf);
}
#[no_mangle]
pub unsafe extern "C" fn zend_strpprintf(
    mut max_len: size_t,
    mut format: *const ::core::ffi::c_char,
    mut args: ...
) -> *mut zend_string {
    // NOTE (round 8): lifted like zend_spprintf above — forwards into
    // zend_vstrpprintf for real via VaListImpl.
    let mut arg = VaListImpl::from_va_list(args.clone());
    zend_vstrpprintf(max_len, format, arg.as_va_list())
}
#[no_mangle]
pub unsafe extern "C" fn zend_strpprintf_unchecked(
    mut max_len: size_t,
    mut format: *const ::core::ffi::c_char,
    mut args: ...
) -> *mut zend_string {
    // NOTE (round 8): lifted like zend_spprintf above — forwards into
    // zend_vstrpprintf for real via VaListImpl.
    let mut arg = VaListImpl::from_va_list(args.clone());
    zend_vstrpprintf(max_len, format, arg.as_va_list())
}
unsafe extern "C" fn print_hash(
    mut buf: *mut smart_str,
    mut ht: *mut HashTable,
    mut indent: ::core::ffi::c_int,
    mut is_object: bool,
) {
    let mut tmp: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut string_key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut num_key: zend_ulong = 0;
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i < indent {
        smart_str_appendc(buf, ' ' as i32 as ::core::ffi::c_char);
        i += 1;
    }
    smart_str_appends(
        buf,
        crate::zend_print_core::print_hash_open().as_ptr() as *const ::core::ffi::c_char,
    );
    indent += PRINT_ZVAL_INDENT;
    let mut __ht: *const HashTable = ht;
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
            if 1 as ::core::ffi::c_int != 0
                && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT
            {
                _z = (*_z).value.zv as *mut zval;
            }
        }
        if !((crate::zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0)
        {
            num_key = __h;
            string_key = __key;
            tmp = _z;
            i = 0 as ::core::ffi::c_int;
            while i < indent {
                smart_str_appendc(buf, ' ' as i32 as ::core::ffi::c_char);
                i += 1;
            }
            smart_str_appendc(buf, '[' as i32 as ::core::ffi::c_char);
            let key_kind =
                crate::zend_print_core::print_hash_key(crate::zend_type_core::ptr_is_absent(string_key.is_null()), is_object);
            if key_kind != crate::zend_print_core::PrintHashKey::NumericKey {
                if key_kind == crate::zend_print_core::PrintHashKey::ObjectProperty {
                    let mut prop_name: *const ::core::ffi::c_char =
                        ::core::ptr::null::<::core::ffi::c_char>();
                    let mut class_name: *const ::core::ffi::c_char =
                        ::core::ptr::null::<::core::ffi::c_char>();
                    let mut prop_len: size_t = 0;
                    let mut mangled: ::core::ffi::c_int = zend_unmangle_property_name_ex(
                        string_key,
                        &raw mut class_name,
                        &raw mut prop_name,
                        &raw mut prop_len,
                    )
                        as ::core::ffi::c_int;
                    smart_str_appendl(buf, prop_name, prop_len);
                    let vis = crate::zend_print_core::print_visibility(
                        crate::zend_type_core::ptr_is_absent(class_name.is_null()),
                        mangled == SUCCESS as ::core::ffi::c_int,
                        if crate::zend_type_core::ptr_is_absent(class_name.is_null()) {
                            0
                        } else {
                            *class_name.offset(0 as ::core::ffi::c_int as isize) as u8
                        },
                    );
                    if vis == crate::zend_print_core::PrintVisibility::Protected {
                        smart_str_appends(
                            buf,
                            crate::zend_print_core::print_visibility_literal(vis).as_ptr()
                                as *const ::core::ffi::c_char,
                        );
                    } else if vis == crate::zend_print_core::PrintVisibility::Private {
                        smart_str_appends(
                            buf,
                            crate::zend_print_core::print_hash_colon().as_ptr()
                                as *const ::core::ffi::c_char,
                        );
                        smart_str_appends(buf, class_name);
                        smart_str_appends(
                            buf,
                            crate::zend_print_core::print_visibility_literal(vis).as_ptr()
                                as *const ::core::ffi::c_char,
                        );
                    }
                } else {
                    smart_str_append(buf, string_key);
                }
            } else {
                smart_str_append_long(buf, num_key as zend_long);
            }
            smart_str_appends(
                buf,
                crate::zend_print_core::print_hash_arrow().as_ptr()
                    as *const ::core::ffi::c_char,
            );
            zend_print_zval_r_to_buf(buf, tmp, indent + PRINT_ZVAL_INDENT);
            smart_str_appends(
                buf,
                crate::zend_print_core::print_hash_newline().as_ptr()
                    as *const ::core::ffi::c_char,
            );
        }
        _count = _count.wrapping_sub(1);
    }
    indent -= PRINT_ZVAL_INDENT;
    i = 0 as ::core::ffi::c_int;
    while i < indent {
        smart_str_appendc(buf, ' ' as i32 as ::core::ffi::c_char);
        i += 1;
    }
    smart_str_appends(
        buf,
        crate::zend_print_core::print_hash_close().as_ptr() as *const ::core::ffi::c_char,
    );
}
unsafe extern "C" fn print_flat_hash(mut buf: *mut smart_str, mut ht: *mut HashTable) {
    let mut tmp: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut string_key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut num_key: zend_ulong = 0;
    let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut __ht: *const HashTable = ht;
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
            if 1 as ::core::ffi::c_int != 0
                && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT
            {
                _z = (*_z).value.zv as *mut zval;
            }
        }
        if !((crate::zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0)
        {
            num_key = __h;
            string_key = __key;
            tmp = _z;
            let fresh1 = i;
            i = i + 1;
            if crate::zend_print_core::print_flat_separator(fresh1) {
                smart_str_appendc(buf, ',' as i32 as ::core::ffi::c_char);
            }
            smart_str_appendc(buf, '[' as i32 as ::core::ffi::c_char);
            if crate::zend_type_core::ptr_is_present(string_key.is_null()) {
                smart_str_append(buf, string_key);
            } else {
                smart_str_append_unsigned(buf, num_key);
            }
            smart_str_appends(
                buf,
                crate::zend_print_core::print_hash_arrow().as_ptr()
                    as *const ::core::ffi::c_char,
            );
            zend_print_flat_zval_r_to_buf(buf, tmp);
        }
        _count = _count.wrapping_sub(1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_make_printable_zval(
    mut expr: *mut zval,
    mut expr_copy: *mut zval,
) -> bool {
    if !crate::zend_print_core::printable_needs_copy(zval_get_type(expr) as i32) {
        return 0 as ::core::ffi::c_int != 0;
    } else {
        let mut __z: *mut zval = expr_copy;
        let mut __s: *mut zend_string = zval_get_string_func(expr as *mut zval);
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info =
            (if crate::zend_print_core::printable_copy_interned(
                crate::zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t),
            ) {
                IS_INTERNED_STRING_EX
            } else {
                IS_STRING_EX
            }) as uint32_t;
        return 1 as ::core::ffi::c_int != 0;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zend_print_zval(
    mut expr: *mut zval,
    mut indent: ::core::ffi::c_int,
) -> size_t {
    let mut tmp_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut str: *mut zend_string = zval_get_tmp_string(expr as *mut zval, &raw mut tmp_str);
    let mut len: size_t = (*str).len;
    if crate::zend_type_core::value_is_nonzero(len) {
        zend_write.expect("non-null function pointer")(
            &raw mut (*str).val as *mut ::core::ffi::c_char,
            len,
        );
    }
    zend_tmp_string_release(tmp_str);
    return len;
}
#[no_mangle]
pub unsafe extern "C" fn zend_print_flat_zval_r_to_buf(
    mut buf: *mut smart_str,
    mut expr: *mut zval,
) {
    match crate::zend_print_core::print_flat_kind(zval_get_type(expr) as i32) {
        crate::zend_print_core::PrintFlatKind::Array => {
            smart_str_appends(
                buf,
                crate::zend_print_core::print_flat_array_header().as_ptr()
                    as *const ::core::ffi::c_char,
            );
            if crate::zend_type_core::flags_are_clear(zval_gc_flags((*(*expr).value.arr).gc.u.type_info), GC_IMMUTABLE as uint32_t) {
                if crate::zend_type_core::flags_any_set(zval_gc_flags((*(*expr).value.arr).gc.u.type_info), GC_PROTECTED as uint32_t)
                {
                    smart_str_appends(
                        buf,
                        crate::zend_print_core::print_recursion_marker().as_ptr()
                            as *const ::core::ffi::c_char,
                    );
                    return;
                }
                (*(*expr).value.arr).gc.u.type_info |=
                    (((1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int) << GC_FLAGS_SHIFT)
                        as uint32_t;
            }
            print_flat_hash(buf, (*expr).value.arr as *mut HashTable);
            smart_str_appendc(buf, ')' as i32 as ::core::ffi::c_char);
            if crate::zend_type_core::flags_are_clear(zval_gc_flags((*(*expr).value.arr).gc.u.type_info), GC_IMMUTABLE as uint32_t) {
                (*(*expr).value.arr).gc.u.type_info &=
                    !(((1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int) << GC_FLAGS_SHIFT)
                        as uint32_t;
            }
        }
        crate::zend_print_core::PrintFlatKind::Object => {
            let mut properties: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
            let mut class_name: *mut zend_string =
                (*(*(*expr).value.obj).handlers)
                    .get_class_name
                    .expect("non-null function pointer")((*expr).value.obj);
            smart_str_append(buf, class_name);
            smart_str_appends(
                buf,
                crate::zend_print_core::print_flat_object_suffix().as_ptr()
                    as *const ::core::ffi::c_char,
            );
            zend_string_release_ex(class_name as *mut zend_string, 0 as ::core::ffi::c_int != 0);
            if crate::zend_type_core::flags_any_set(zval_gc_flags((*(*expr).value.counted).gc.u.type_info), GC_PROTECTED as uint32_t)
            {
                smart_str_appends(
                    buf,
                    crate::zend_print_core::print_recursion_marker().as_ptr()
                        as *const ::core::ffi::c_char,
                );
                return;
            }
            properties = (*(*(*expr).value.obj).handlers)
                .get_properties
                .expect("non-null function pointer")(
                (*expr).value.obj as *mut zend_object
            );
            if crate::zend_type_core::ptr_is_present(properties.is_null()) {
                (*(*expr).value.obj).gc.u.type_info |=
                    (((1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int) << GC_FLAGS_SHIFT)
                        as uint32_t;
                print_flat_hash(buf, properties);
                (*(*expr).value.obj).gc.u.type_info &=
                    !(((1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int) << GC_FLAGS_SHIFT)
                        as uint32_t;
            }
            smart_str_appendc(buf, ')' as i32 as ::core::ffi::c_char);
        }
        crate::zend_print_core::PrintFlatKind::Reference => {
            zend_print_flat_zval_r_to_buf(buf, &raw mut (*(*expr).value.ref_0).val);
        }
        crate::zend_print_core::PrintFlatKind::String => {
            smart_str_append(buf, (*expr).value.str_0);
        }
        crate::zend_print_core::PrintFlatKind::Other => {
            let mut str: *mut zend_string = zval_get_string_func(expr as *mut zval);
            smart_str_append(buf, str);
            zend_string_release_ex(str as *mut zend_string, 0 as ::core::ffi::c_int != 0);
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn zend_print_flat_zval_r(mut expr: *mut zval) {
    let mut buf: smart_str = smart_str {
        s: ::core::ptr::null_mut::<zend_string>(),
        a: 0,
    };
    zend_print_flat_zval_r_to_buf(&raw mut buf, expr);
    smart_str_0(&raw mut buf);
    zend_write.expect("non-null function pointer")(
        &raw mut (*buf.s).val as *mut ::core::ffi::c_char,
        (*buf.s).len,
    );
    smart_str_free(&raw mut buf);
}
unsafe extern "C" fn zend_print_zval_r_to_buf(
    mut buf: *mut smart_str,
    mut expr: *mut zval,
    mut indent: ::core::ffi::c_int,
) {
    match crate::zend_print_core::print_kind(zval_get_type(expr) as i32) {
        crate::zend_print_core::PrintKind::Array => {
            smart_str_appends(
                buf,
                crate::zend_print_core::print_array_header().as_ptr()
                    as *const ::core::ffi::c_char,
            );
            if crate::zend_type_core::flags_are_clear(zval_gc_flags((*(*expr).value.arr).gc.u.type_info), GC_IMMUTABLE as uint32_t) {
                if crate::zend_type_core::flags_any_set(zval_gc_flags((*(*expr).value.arr).gc.u.type_info), GC_PROTECTED as uint32_t)
                {
                    smart_str_appends(
                        buf,
                        crate::zend_print_core::print_recursion_marker().as_ptr()
                            as *const ::core::ffi::c_char,
                    );
                    return;
                }
                (*(*expr).value.arr).gc.u.type_info |=
                    (((1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int) << GC_FLAGS_SHIFT)
                        as uint32_t;
            }
            print_hash(
                buf,
                (*expr).value.arr as *mut HashTable,
                indent,
                0 as ::core::ffi::c_int != 0,
            );
            if crate::zend_type_core::flags_are_clear(zval_gc_flags((*(*expr).value.arr).gc.u.type_info), GC_IMMUTABLE as uint32_t) {
                (*(*expr).value.arr).gc.u.type_info &=
                    !(((1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int) << GC_FLAGS_SHIFT)
                        as uint32_t;
            }
        }
        crate::zend_print_core::PrintKind::Object => {
            let mut properties: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
            let mut zobj: *mut zend_object = (*expr).value.obj as *mut zend_object;
            let mut guard: *mut uint32_t = zend_get_recursion_guard(zobj);
            let mut class_name: *mut zend_string =
                (*(*(*expr).value.obj).handlers)
                    .get_class_name
                    .expect("non-null function pointer")(zobj);
            smart_str_appends(buf, &raw mut (*class_name).val as *mut ::core::ffi::c_char);
            zend_string_release_ex(class_name as *mut zend_string, 0 as ::core::ffi::c_int != 0);
            let suffix = crate::zend_print_core::print_object_suffix(
                crate::zend_type_core::flags_any_set((*(*zobj).ce).ce_flags, ZEND_ACC_ENUM as uint32_t),
                (*(*zobj).ce).enum_backing_type,
            );
            if suffix == crate::zend_print_core::PrintObjectSuffix::Object {
                smart_str_appends(
                    buf,
                    crate::zend_print_core::print_object_suffix_literal(suffix).as_ptr()
                        as *const ::core::ffi::c_char,
                );
            } else {
                smart_str_appends(
                    buf,
                    crate::zend_print_core::print_object_suffix_literal(suffix).as_ptr()
                        as *const ::core::ffi::c_char,
                );
                if suffix == crate::zend_print_core::PrintObjectSuffix::EnumBacked {
                    smart_str_appendc(buf, ':' as i32 as ::core::ffi::c_char);
                    smart_str_appends(
                        buf,
                        zend_get_type_by_const(
                            (*(*zobj).ce).enum_backing_type as ::core::ffi::c_int,
                        ),
                    );
                }
                smart_str_appendc(buf, '\n' as i32 as ::core::ffi::c_char);
            }
            if if crate::zend_type_core::ptr_is_present(guard.is_null()) {
                (crate::zend_type_core::flags_any_set(*guard, ZEND_GUARD_RECURSION_DEBUG as uint32_t))
                    as ::core::ffi::c_int as uint32_t
            } else {
                zval_gc_flags((*zobj).gc.u.type_info) & GC_PROTECTED as uint32_t
            } != 0
            {
                smart_str_appends(
                    buf,
                    crate::zend_print_core::print_recursion_marker().as_ptr()
                            as *const ::core::ffi::c_char,
                );
                return;
            }
            properties = zend_get_properties_for(expr as *mut zval, ZEND_PROP_PURPOSE_DEBUG);
            if crate::zend_type_core::ptr_is_absent(properties.is_null()) {
                print_hash(
                    buf,
                    &raw const zend_empty_array as *mut HashTable,
                    indent,
                    1 as ::core::ffi::c_int != 0,
                );
            } else {
                if crate::zend_type_core::ptr_is_present(guard.is_null()) {
                    *guard |= ZEND_GUARD_RECURSION_DEBUG as uint32_t;
                } else {
                    (*zobj).gc.u.type_info |=
                        (((1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int) << GC_FLAGS_SHIFT)
                            as uint32_t;
                }
                print_hash(buf, properties, indent, 1 as ::core::ffi::c_int != 0);
                if crate::zend_type_core::ptr_is_present(guard.is_null()) {
                    *guard &= !ZEND_GUARD_RECURSION_DEBUG as uint32_t;
                } else {
                    (*zobj).gc.u.type_info &=
                        !(((1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int) << GC_FLAGS_SHIFT)
                            as uint32_t;
                }
                if crate::zend_type_core::ptr_is_present(properties.is_null()) {
                    zend_array_release(properties as *mut zend_array);
                }
            }
        }
        crate::zend_print_core::PrintKind::Long => {
            smart_str_append_long(buf, (*expr).value.lval);
        }
        crate::zend_print_core::PrintKind::Double => {
            smart_str_append_double(
                buf,
                (*expr).value.dval,
                executor_globals.precision as ::core::ffi::c_int,
                false_0 != 0,
            );
        }
        crate::zend_print_core::PrintKind::Reference => {
            zend_print_zval_r_to_buf(buf, &raw mut (*(*expr).value.ref_0).val, indent);
        }
        crate::zend_print_core::PrintKind::String => {
            smart_str_append(buf, (*expr).value.str_0);
        }
        crate::zend_print_core::PrintKind::Other => {
            let mut str: *mut zend_string = zval_get_string_func(expr as *mut zval);
            smart_str_append(buf, str);
            zend_string_release_ex(str as *mut zend_string, 0 as ::core::ffi::c_int != 0);
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn zend_print_zval_r_to_str(
    mut expr: *mut zval,
    mut indent: ::core::ffi::c_int,
) -> *mut zend_string {
    let mut buf: smart_str = smart_str {
        s: ::core::ptr::null_mut::<zend_string>(),
        a: 0,
    };
    zend_print_zval_r_to_buf(&raw mut buf, expr, indent);
    smart_str_0(&raw mut buf);
    return buf.s;
}
#[no_mangle]
pub unsafe extern "C" fn zend_print_zval_r(mut expr: *mut zval, mut indent: ::core::ffi::c_int) {
    let mut str: *mut zend_string = zend_print_zval_r_to_str(expr, indent);
    zend_write.expect("non-null function pointer")(
        &raw mut (*str).val as *mut ::core::ffi::c_char,
        (*str).len,
    );
    zend_string_release_ex(str as *mut zend_string, 0 as ::core::ffi::c_int != 0);
}
unsafe extern "C" fn zend_fopen_wrapper(
    mut filename: *mut zend_string,
    mut opened_path: *mut *mut zend_string,
) -> *mut FILE {
    if crate::zend_type_core::ptr_is_present(opened_path.is_null()) {
        *opened_path = zend_string_copy(filename as *mut zend_string) as *mut zend_string;
    }
    return fopen(
        &raw mut (*filename).val as *mut ::core::ffi::c_char,
        b"rb\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut FILE;
}
pub const short_tags_default: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const compiler_options_default: ::core::ffi::c_int = ZEND_COMPILE_DEFAULT;
unsafe extern "C" fn zend_set_default_compile_time_values() {
    compiler_globals.short_tags = short_tags_default != 0;
    compiler_globals.compiler_options = compiler_options_default as uint32_t;
    compiler_globals.rtd_key_counter = 0 as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zend_init_exception_op() {
    memset(
        &raw mut executor_globals.exception_op as *mut zend_op as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<[zend_op; 3]>() as size_t,
    );
    executor_globals.exception_op[0 as ::core::ffi::c_int as usize].opcode =
        ZEND_HANDLE_EXCEPTION as uint8_t;
    zend_vm_set_opcode_handler(&raw mut executor_globals.exception_op as *mut zend_op);
    executor_globals.exception_op[1 as ::core::ffi::c_int as usize].opcode =
        ZEND_HANDLE_EXCEPTION as uint8_t;
    zend_vm_set_opcode_handler(
        (&raw mut executor_globals.exception_op as *mut zend_op)
            .offset(1 as ::core::ffi::c_int as isize),
    );
    executor_globals.exception_op[2 as ::core::ffi::c_int as usize].opcode =
        ZEND_HANDLE_EXCEPTION as uint8_t;
    zend_vm_set_opcode_handler(
        (&raw mut executor_globals.exception_op as *mut zend_op)
            .offset(2 as ::core::ffi::c_int as isize),
    );
}
pub unsafe extern "C" fn zend_init_call_trampoline_op() {
    memset(
        &raw mut executor_globals.call_trampoline_op as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<zend_op>() as size_t,
    );
    executor_globals.call_trampoline_op.opcode = ZEND_CALL_TRAMPOLINE as uint8_t;
    zend_vm_set_opcode_handler(&raw mut executor_globals.call_trampoline_op);
}
unsafe extern "C" fn auto_global_dtor(mut zv: *mut zval) {
    free((*zv).value.ptr);
}
unsafe extern "C" fn ini_scanner_globals_ctor(
    mut scanner_globals_p: *mut zend_ini_scanner_globals,
) {
    memset(
        scanner_globals_p as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<zend_ini_scanner_globals>() as size_t,
    );
}
unsafe extern "C" fn php_scanner_globals_ctor(
    mut scanner_globals_p: *mut zend_php_scanner_globals,
) {
    memset(
        scanner_globals_p as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<zend_php_scanner_globals>() as size_t,
    );
}
unsafe extern "C" fn module_destructor_zval(mut zv: *mut zval) {
    let mut module: *mut zend_module_entry = (*zv).value.ptr as *mut zend_module_entry;
    module_destructor(module);
}
unsafe extern "C" fn php_auto_globals_create_globals(mut name: *mut zend_string) -> bool {
    return 0 as ::core::ffi::c_int != 0;
}
#[no_mangle]
pub unsafe extern "C" fn zend_startup(mut utility_functions: *mut zend_utility_functions) {
    extern "C" {
        #[link_name = "ini_scanner_globals"]
        static mut ini_scanner_globals_0: zend_ini_scanner_globals;
    }
    extern "C" {
        #[link_name = "language_scanner_globals"]
        static mut language_scanner_globals_0: zend_php_scanner_globals;
    }
    zend_cpu_startup();
    zend_random_bytes = (*utility_functions).random_bytes_function;
    zend_random_bytes_insecure = (*utility_functions).random_bytes_insecure_function;
    start_memory_manager();
    virtual_cwd_startup();
    zend_startup_hrtime();
    zend_startup_extensions_mechanism();
    zend_error_cb = (*utility_functions).error_function;
    zend_printf = (*utility_functions).printf_function;
    zend_write = (*utility_functions).write_function as zend_write_func_t;
    zend_fopen = (*utility_functions).fopen_function;
    if zend_fopen.is_none() {
        zend_fopen = Some(
            zend_fopen_wrapper
                as unsafe extern "C" fn(*mut zend_string, *mut *mut zend_string) -> *mut FILE,
        )
            as Option<unsafe extern "C" fn(*mut zend_string, *mut *mut zend_string) -> *mut FILE>;
    }
    zend_stream_open_function = (*utility_functions).stream_open_function;
    zend_message_dispatcher_p = (*utility_functions).message_handler;
    zend_get_configuration_directive_p = (*utility_functions).get_configuration_directive
        as Option<unsafe extern "C" fn(*mut zend_string) -> *mut zval>;
    zend_ticks_function = (*utility_functions).ticks_function;
    zend_on_timeout = (*utility_functions).on_timeout;
    zend_printf_to_smart_string = (*utility_functions).printf_to_smart_string_function;
    zend_printf_to_smart_str = (*utility_functions).printf_to_smart_str_function;
    zend_getenv = (*utility_functions).getenv_function;
    zend_resolve_path = (*utility_functions).resolve_path_function;
    zend_interrupt_function = None;
    zend_compile_file = Some(
        compile_file
            as unsafe extern "C" fn(
                *mut zend_file_handle,
                ::core::ffi::c_int,
            ) -> *mut zend_op_array,
    )
        as Option<
            unsafe extern "C" fn(*mut zend_file_handle, ::core::ffi::c_int) -> *mut zend_op_array,
        >;
    zend_execute_ex = Some(execute_ex as unsafe extern "C" fn(*mut zend_execute_data) -> ())
        as Option<unsafe extern "C" fn(*mut zend_execute_data) -> ()>;
    zend_execute_internal = None;
    zend_compile_string = Some(
        compile_string
            as unsafe extern "C" fn(
                *mut zend_string,
                *const ::core::ffi::c_char,
                zend_compile_position,
            ) -> *mut zend_op_array,
    )
        as Option<
            unsafe extern "C" fn(
                *mut zend_string,
                *const ::core::ffi::c_char,
                zend_compile_position,
            ) -> *mut zend_op_array,
        >;
    zend_throw_exception_hook = None;
    gc_collect_cycles = Some(zend_gc_collect_cycles as unsafe extern "C" fn() -> ::core::ffi::c_int)
        as Option<unsafe extern "C" fn() -> ::core::ffi::c_int>;
    zend_vm_init();
    zend_version_info = strdup(ZEND_CORE_VERSION_INFO.as_ptr());
    zend_version_info_length = (::core::mem::size_of::<[::core::ffi::c_char; 58]>() as usize)
        .wrapping_sub(1 as usize) as uint32_t;
    compiler_globals.function_table =
        malloc(::core::mem::size_of::<HashTable>() as size_t) as *mut HashTable;
    compiler_globals.class_table =
        malloc(::core::mem::size_of::<HashTable>() as size_t) as *mut HashTable;
    compiler_globals.auto_globals =
        malloc(::core::mem::size_of::<HashTable>() as size_t) as *mut HashTable;
    executor_globals.zend_constants =
        malloc(::core::mem::size_of::<HashTable>() as size_t) as *mut HashTable;
    _zend_hash_init(
        compiler_globals.function_table,
        1024 as uint32_t,
        Some(zend_function_dtor as unsafe extern "C" fn(*mut zval) -> ()),
        1 as ::core::ffi::c_int != 0,
    );
    _zend_hash_init(
        compiler_globals.class_table,
        64 as uint32_t,
        Some(destroy_zend_class as unsafe extern "C" fn(*mut zval) -> ()),
        1 as ::core::ffi::c_int != 0,
    );
    _zend_hash_init(
        compiler_globals.auto_globals,
        8 as uint32_t,
        Some(auto_global_dtor as unsafe extern "C" fn(*mut zval) -> ()),
        1 as ::core::ffi::c_int != 0,
    );
    _zend_hash_init(
        executor_globals.zend_constants,
        128 as uint32_t,
        Some(free_zend_constant as unsafe extern "C" fn(*mut zval) -> ()),
        1 as ::core::ffi::c_int != 0,
    );
    _zend_hash_init(
        &raw mut module_registry,
        32 as uint32_t,
        Some(module_destructor_zval as unsafe extern "C" fn(*mut zval) -> ()),
        1 as ::core::ffi::c_int != 0,
    );
    zend_init_rsrc_list_dtors();
    ini_scanner_globals_ctor(&raw mut ini_scanner_globals);
    php_scanner_globals_ctor(&raw mut language_scanner_globals);
    zend_set_default_compile_time_values();
    compiler_globals.map_ptr_real_base = NULL_0;
    compiler_globals.map_ptr_base = (::core::ptr::null_mut::<::core::ffi::c_void>() as uintptr_t)
        .wrapping_add(
            (zend_map_ptr_static_size as uintptr_t)
                .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_void>() as uintptr_t),
        )
        .wrapping_sub(1 as ::core::ffi::c_int as uintptr_t)
        as *mut ::core::ffi::c_void;
    compiler_globals.map_ptr_size = 0 as size_t;
    compiler_globals.map_ptr_last = 0 as size_t;
    executor_globals.error_reporting = E_ALL & !E_NOTICE;
    executor_globals.fatal_error_backtrace_on = false_0 != 0;
    executor_globals.last_fatal_error_backtrace.u1.type_info = IS_UNDEF as uint32_t;
    zend_interned_strings_init();
    zend_startup_builtin_functions();
    zend_register_standard_constants();
    zend_register_auto_global(
        zend_string_init_interned.expect("non-null function pointer")(
            b"GLOBALS\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
                .wrapping_sub(1 as size_t),
            1 as ::core::ffi::c_int != 0,
        ) as *mut zend_string,
        1 as ::core::ffi::c_int != 0,
        Some(php_auto_globals_create_globals as unsafe extern "C" fn(*mut zend_string) -> bool),
    );
    zend_init_rsrc_plist();
    zend_init_exception_op();
    zend_init_call_trampoline_op();
    zend_ini_startup();
    zend_optimizer_startup();
}
#[no_mangle]
pub unsafe extern "C" fn zend_register_standard_ini_entries() {
    zend_register_ini_entries_ex(
        &raw const ini_entries as *const zend_ini_entry_def,
        0 as ::core::ffi::c_int,
        MODULE_PERSISTENT,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zend_post_startup() -> zend_result {
    startup_done = true_0 != 0;
    if zend_post_startup_cb.is_some() {
        let mut cb: Option<unsafe extern "C" fn() -> zend_result> = zend_post_startup_cb;
        zend_post_startup_cb = None;
        if cb.expect("non-null function pointer")() as ::core::ffi::c_int
            != SUCCESS as ::core::ffi::c_int
        {
            return FAILURE;
        }
    }
    global_map_ptr_last = compiler_globals.map_ptr_last;
    zend_call_stack_init();
    gc_init();
    return SUCCESS;
}
// Round 510 (harness): the two zend_post_startup effects the
// harness needs without calling zend_post_startup itself (its
// gc_init / zend_call_stack_init run elsewhere in the harness):
// startup_done, which makes zend_alloc_ce_cache refuse new slots
// for permanent interned strings after module startup (a slot
// allocated then would no longer be valid on the next request),
// and global_map_ptr_last, the fixed map_ptr high-water mark
// zend_deactivate's zend_map_ptr_reset restores. The harness
// calls this once, when its first module-startup region ends.
pub unsafe fn php_harness_post_startup_map_ptr(base: size_t) {
    startup_done = true;
    global_map_ptr_last = base;
}
// Round 557 (harness): zend_post_startup sets startup_done=true
// BEFORE dispatching the post-startup cb (Zend/zend.c), i.e.
// before the OPcache preload cycle runs. The harness only set it
// at the per-request boundary, after the cycle, so during
// preloading zend_alloc_ce_cache allocated map_ptr slots for
// permanent interned class-name strings starting at the
// pre-preload map_ptr_last — the same indices accel_preload's
// persist step then allocated for preloaded classes'
// static-members tables after resetting map_ptr_last. The
// ce-cache slot and the static-members slot collided, and
// S::$x read the class entry pointer as the statics table
// (measured segfault). Set it before the cb, like C; the
// boundary call above still records the final base.
pub unsafe fn php_harness_set_startup_done() {
    startup_done = true;
}
#[no_mangle]
pub unsafe extern "C" fn zend_shutdown() {
    zend_vm_dtor();
    zend_destroy_rsrc_list(&raw mut executor_globals.persistent_list);
    zend_destroy_modules();
    virtual_cwd_deactivate();
    virtual_cwd_shutdown();
    zend_hash_destroy(compiler_globals.function_table);
    zend_hash_graceful_reverse_destroy(compiler_globals.class_table);
    zend_flf_capacity = 0 as size_t;
    zend_flf_count = 0 as size_t;
    free(zend_flf_functions as *mut ::core::ffi::c_void);
    free(zend_flf_handlers as *mut ::core::ffi::c_void);
    zend_flf_functions = ::core::ptr::null_mut::<*mut zend_function>();
    zend_flf_handlers = ::core::ptr::null_mut::<*mut ::core::ffi::c_void>();
    zend_hash_destroy(compiler_globals.auto_globals);
    free(compiler_globals.auto_globals as *mut ::core::ffi::c_void);
    zend_shutdown_extensions();
    free(zend_version_info as *mut ::core::ffi::c_void);
    free(compiler_globals.function_table as *mut ::core::ffi::c_void);
    free(compiler_globals.class_table as *mut ::core::ffi::c_void);
    zend_hash_destroy(executor_globals.zend_constants);
    free(executor_globals.zend_constants as *mut ::core::ffi::c_void);
    zend_shutdown_strtod();
    zend_attributes_shutdown();
    if crate::zend_type_core::ptr_is_present(compiler_globals.map_ptr_real_base.is_null()) {
        free(compiler_globals.map_ptr_real_base);
        compiler_globals.map_ptr_real_base = NULL_0;
        compiler_globals.map_ptr_base = (::core::ptr::null_mut::<::core::ffi::c_void>()
            as uintptr_t)
            .wrapping_add(
                (zend_map_ptr_static_size as uintptr_t)
                    .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_void>() as uintptr_t),
            )
            .wrapping_sub(1 as ::core::ffi::c_int as uintptr_t)
            as *mut ::core::ffi::c_void;
        compiler_globals.map_ptr_size = 0 as size_t;
    }
    if crate::zend_type_core::ptr_is_present(compiler_globals.script_encoding_list.is_null()) {
        free(compiler_globals.script_encoding_list as *mut ::core::ffi::c_void);
        compiler_globals.script_encoding_list = ::core::ptr::null_mut::<*const zend_encoding>();
        compiler_globals.script_encoding_list_size = 0 as size_t;
    }
    if crate::zend_type_core::ptr_is_present(compiler_globals.internal_run_time_cache.is_null()) {
        if 1 as ::core::ffi::c_int != 0 {
            free(compiler_globals.internal_run_time_cache);
        } else {
            _efree(compiler_globals.internal_run_time_cache);
        };
        compiler_globals.internal_run_time_cache = NULL_0;
    }
    zend_map_ptr_static_last = 0 as size_t;
    zend_map_ptr_static_size = 0 as size_t;
    global_map_ptr_last = 0 as size_t;
    zend_destroy_rsrc_list_dtors();
    zend_unload_modules();
    zend_optimizer_shutdown();
    startup_done = false_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn zend_set_utility_values(mut utility_values: *mut zend_utility_values) {
    zend_uv = *utility_values;
}
#[no_mangle]
pub unsafe extern "C" fn zenderror(mut error: *const ::core::ffi::c_char) {
    compiler_globals.parse_error = 0 as uint8_t;
    if !crate::zend_type_core::zenderror_throws(
        crate::zend_type_core::ptr_is_present(executor_globals.exception.is_null()),
    ) {
        return;
    }
    zend_throw_exception(zend_ce_parse_error, error, 0 as zend_long);
}
#[no_mangle]
pub unsafe extern "C" fn _zend_bailout(
    mut filename: *const ::core::ffi::c_char,
    mut lineno: uint32_t,
) -> ! {
    if crate::zend_type_core::bailout_without_address(
        crate::zend_type_core::ptr_is_present(executor_globals.bailout.is_null()),
    ) {
        zend_output_debug_string(
            1 as ::core::ffi::c_int != 0,
            crate::zend_type_core::bailout_no_address_format().as_ptr()
                as *const ::core::ffi::c_char,
            filename,
            lineno,
        );
        exit(crate::zend_type_core::bailout_exit_code());
    }
    gc_protect(1 as ::core::ffi::c_int != 0);
    compiler_globals.unclean_shutdown = 1 as ::core::ffi::c_int != 0;
    compiler_globals.active_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
    compiler_globals.in_compilation = 0 as ::core::ffi::c_int != 0;
    compiler_globals.memoize_mode = ZEND_MEMOIZE_NONE;
    executor_globals.current_execute_data = ::core::ptr::null_mut::<_zend_execute_data>();
    siglongjmp(
        &raw mut *executor_globals.bailout as *mut __jmp_buf_tag,
        FAILURE as ::core::ffi::c_int,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zend_get_page_size() -> size_t {
    return sysconf(_SC_PAGESIZE as ::core::ffi::c_int) as size_t;
}
#[no_mangle]
pub unsafe extern "C" fn zend_append_version_info(mut extension: *const zend_extension) {
    let mut new_info: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut new_info_length: uint32_t = 0;
    new_info_length = crate::zend_type_core::version_info_length(
        strlen((*extension).name) as usize,
        strlen((*extension).version) as usize,
        strlen((*extension).copyright) as usize,
        strlen((*extension).author) as usize,
    );
    new_info =
        malloc(new_info_length.wrapping_add(1 as uint32_t) as size_t) as *mut ::core::ffi::c_char;
    ap_php_snprintf(
        new_info,
        new_info_length as size_t,
        crate::zend_type_core::version_info_format().as_ptr()
            as *const ::core::ffi::c_char,
        (*extension).name,
        (*extension).version,
        (*extension).copyright,
        (*extension).author,
    );
    zend_version_info = realloc(
        zend_version_info as *mut ::core::ffi::c_void,
        zend_version_info_length
            .wrapping_add(new_info_length)
            .wrapping_add(1 as uint32_t) as size_t,
    ) as *mut ::core::ffi::c_char;
    strncat(zend_version_info, new_info, new_info_length as size_t);
    zend_version_info_length = zend_version_info_length.wrapping_add(new_info_length);
    free(new_info as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn get_zend_version() -> *const ::core::ffi::c_char {
    return zend_version_info;
}
#[no_mangle]
pub unsafe extern "C" fn zend_activate() {
    gc_reset();
    init_compiler();
    init_executor();
    startup_scanner();
    if crate::zend_type_core::activate_clear_map_ptr(
        compiler_globals.map_ptr_last,
    ) {
        memset(
            (compiler_globals.map_ptr_real_base as *mut *mut ::core::ffi::c_void)
                .offset(zend_map_ptr_static_size as isize) as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            compiler_globals
                .map_ptr_last
                .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t),
        );
    }
    zend_reset_internal_run_time_cache();
    zend_observer_activate();
}
#[no_mangle]
pub unsafe extern "C" fn zend_call_destructors() {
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
        shutdown_destructors();
    }
    executor_globals.bailout = __orig_bailout;
}
#[no_mangle]
pub unsafe extern "C" fn zend_deactivate() {
    executor_globals.current_execute_data = ::core::ptr::null_mut::<_zend_execute_data>();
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
        shutdown_scanner();
    }
    executor_globals.bailout = __orig_bailout;
    shutdown_executor();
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
        zend_ini_deactivate();
    }
    executor_globals.bailout = __orig_bailout_0;
    let mut __orig_bailout_1: *mut sigjmp_buf = executor_globals.bailout;
    let mut __bailout_1: sigjmp_buf = [__jmp_buf_tag {
        __jmpbuf: [0; 8],
        __mask_was_saved: 0,
        __saved_mask: __sigset_t { __val: [0; 16] },
    }; 1];
    executor_globals.bailout = &raw mut __bailout_1;
    if __sigsetjmp(
        &raw mut __bailout_1 as *mut __jmp_buf_tag,
        0 as ::core::ffi::c_int,
    ) == 0 as ::core::ffi::c_int
    {
        shutdown_compiler();
    }
    executor_globals.bailout = __orig_bailout_1;
    zend_destroy_rsrc_list(&raw mut executor_globals.regular_list);
    if zend_hash_num_elements(&raw mut compiler_globals.interned_strings) > 0 as uint32_t {
        zend_map_ptr_reset();
    }
    zend_mm_oom_info_dtor(&raw mut executor_globals.delayed_oom);
}
#[no_mangle]
pub unsafe extern "C" fn zend_message_dispatcher(
    mut message: zend_long,
    mut data: *const ::core::ffi::c_void,
) {
    if zend_message_dispatcher_p.is_some() {
        zend_message_dispatcher_p.expect("non-null function pointer")(message, data);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_get_configuration_directive(mut name: *mut zend_string) -> *mut zval {
    if zend_get_configuration_directive_p.is_some() {
        return zend_get_configuration_directive_p.expect("non-null function pointer")(name)
            as *mut zval;
    } else {
        return ::core::ptr::null_mut::<zval>();
    };
}
#[no_mangle]
pub unsafe extern "C" fn zend_error_zstr_at(
    mut orig_type: ::core::ffi::c_int,
    mut error_filename: *mut zend_string,
    mut error_lineno: uint32_t,
    mut message: *mut zend_string,
) {
    let mut params: [zval; 4] = [_zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    }; 4];
    let mut retval: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut orig_user_error_handler: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut in_compilation: bool = false;
    let mut saved_class_entry: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
    let mut loop_var_stack: zend_stack = _zend_stack {
        size: 0,
        top: 0,
        max: 0,
        elements: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
    };
    let mut delayed_oplines_stack: zend_stack = _zend_stack {
        size: 0,
        top: 0,
        max: 0,
        elements: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
    };
    let mut type_0: ::core::ffi::c_int =
        crate::zend_type_core::error_type_masked(orig_type);
    let mut orig_record_errors: bool = false;
    let mut orig_num_errors: uint32_t = 0;
    let mut orig_errors: *mut *mut zend_error_info =
        ::core::ptr::null_mut::<*mut zend_error_info>();
    let mut res: zend_result = SUCCESS;
    if executor_globals.capture_warnings_during_sccp != 0 {
        executor_globals.capture_warnings_during_sccp += 1;
        return;
    }
    if crate::zend_type_core::error_flush_recorded(
        type_0,
        crate::zend_type_core::flags_any_set(type_0, E_DONT_BAIL),
        executor_globals.num_errors,
    ) {
        let mut num_errors: uint32_t = executor_globals.num_errors;
        let mut errors: *mut *mut zend_error_info = executor_globals.errors;
        executor_globals.num_errors = 0 as uint32_t;
        executor_globals.errors = ::core::ptr::null_mut::<*mut zend_error_info>();
        let mut orig_record_errors_0: bool = executor_globals.record_errors;
        executor_globals.record_errors = false_0 != 0;
        let mut orig_user_error_handler_error_reporting: ::core::ffi::c_int =
            executor_globals.user_error_handler_error_reporting;
        executor_globals.user_error_handler_error_reporting = 0 as ::core::ffi::c_int;
        zend_emit_recorded_errors_ex(num_errors, errors);
        executor_globals.user_error_handler_error_reporting =
            orig_user_error_handler_error_reporting;
        executor_globals.record_errors = orig_record_errors_0;
        executor_globals.num_errors = num_errors;
        executor_globals.errors = errors;
    }
    if executor_globals.record_errors {
        let mut info: *mut zend_error_info = (if 0 != 0 {
            if ::core::mem::size_of::<zend_error_info>() as usize <= 8 as usize {
                _emalloc_8()
            } else if ::core::mem::size_of::<zend_error_info>() as usize <= 16 as usize {
                _emalloc_16()
            } else if ::core::mem::size_of::<zend_error_info>() as usize <= 24 as usize {
                _emalloc_24()
            } else if ::core::mem::size_of::<zend_error_info>() as usize <= 32 as usize {
                _emalloc_32()
            } else if ::core::mem::size_of::<zend_error_info>() as usize <= 40 as usize {
                _emalloc_40()
            } else if ::core::mem::size_of::<zend_error_info>() as usize <= 48 as usize {
                _emalloc_48()
            } else if ::core::mem::size_of::<zend_error_info>() as usize <= 56 as usize {
                _emalloc_56()
            } else if ::core::mem::size_of::<zend_error_info>() as usize <= 64 as usize {
                _emalloc_64()
            } else if ::core::mem::size_of::<zend_error_info>() as usize <= 80 as usize {
                _emalloc_80()
            } else if ::core::mem::size_of::<zend_error_info>() as usize <= 96 as usize {
                _emalloc_96()
            } else if ::core::mem::size_of::<zend_error_info>() as usize <= 112 as usize {
                _emalloc_112()
            } else if ::core::mem::size_of::<zend_error_info>() as usize <= 128 as usize {
                _emalloc_128()
            } else if ::core::mem::size_of::<zend_error_info>() as usize <= 160 as usize {
                _emalloc_160()
            } else if ::core::mem::size_of::<zend_error_info>() as usize <= 192 as usize {
                _emalloc_192()
            } else if ::core::mem::size_of::<zend_error_info>() as usize <= 224 as usize {
                _emalloc_224()
            } else if ::core::mem::size_of::<zend_error_info>() as usize <= 256 as usize {
                _emalloc_256()
            } else if ::core::mem::size_of::<zend_error_info>() as usize <= 320 as usize {
                _emalloc_320()
            } else if ::core::mem::size_of::<zend_error_info>() as usize <= 384 as usize {
                _emalloc_384()
            } else if ::core::mem::size_of::<zend_error_info>() as usize <= 448 as usize {
                _emalloc_448()
            } else if ::core::mem::size_of::<zend_error_info>() as usize <= 512 as usize {
                _emalloc_512()
            } else if ::core::mem::size_of::<zend_error_info>() as usize <= 640 as usize {
                _emalloc_640()
            } else if ::core::mem::size_of::<zend_error_info>() as usize <= 768 as usize {
                _emalloc_768()
            } else if ::core::mem::size_of::<zend_error_info>() as usize <= 896 as usize {
                _emalloc_896()
            } else if ::core::mem::size_of::<zend_error_info>() as usize <= 1024 as usize {
                _emalloc_1024()
            } else if ::core::mem::size_of::<zend_error_info>() as usize <= 1280 as usize {
                _emalloc_1280()
            } else if ::core::mem::size_of::<zend_error_info>() as usize <= 1536 as usize {
                _emalloc_1536()
            } else if ::core::mem::size_of::<zend_error_info>() as usize <= 1792 as usize {
                _emalloc_1792()
            } else if ::core::mem::size_of::<zend_error_info>() as usize <= 2048 as usize {
                _emalloc_2048()
            } else if ::core::mem::size_of::<zend_error_info>() as usize <= 2560 as usize {
                _emalloc_2560()
            } else if ::core::mem::size_of::<zend_error_info>() as usize <= 3072 as usize {
                _emalloc_3072()
            } else if ::core::mem::size_of::<zend_error_info>() as usize <= ZEND_MM_MAX_LARGE_SIZE {
                _emalloc_large(::core::mem::size_of::<zend_error_info>() as size_t)
            } else {
                _emalloc_huge(::core::mem::size_of::<zend_error_info>() as size_t)
            }
        } else {
            _emalloc(::core::mem::size_of::<zend_error_info>() as size_t)
        }) as *mut zend_error_info;
        (*info).type_0 = type_0;
        (*info).lineno = error_lineno;
        (*info).filename = zend_string_copy(error_filename as *mut zend_string) as *mut zend_string;
        (*info).message = zend_string_copy(message as *mut zend_string) as *mut zend_string;
        let mut new_num_errors: uint32_t = executor_globals.num_errors.wrapping_add(1 as uint32_t);
        executor_globals.errors = _safe_erealloc(
            executor_globals.errors as *mut ::core::ffi::c_void,
            new_num_errors as size_t,
            ::core::mem::size_of::<*mut zend_error_info>() as size_t,
            0 as size_t,
        ) as *mut *mut zend_error_info;
        let ref mut fresh0 = *executor_globals
            .errors
            .offset(executor_globals.num_errors as isize);
        *fresh0 = info;
        executor_globals.num_errors = new_num_errors;
        if crate::zend_type_core::error_recorded_return(
            type_0,
            crate::zend_type_core::flags_any_set(type_0, E_DONT_BAIL),
        ) {
            return;
        }
    }
    if executor_globals.active {
        zval_ptr_dtor(&raw mut executor_globals.last_fatal_error_backtrace);
    }
    executor_globals.last_fatal_error_backtrace.u1.type_info = IS_UNDEF as uint32_t;
    if crate::zend_type_core::error_pending_exception(
        crate::zend_type_core::ptr_is_present(executor_globals.exception.is_null()),
        executor_globals.delayed_oom.state as ::core::ffi::c_int,
    ) {
        let mut ex: *mut zend_execute_data = ::core::ptr::null_mut::<zend_execute_data>();
        let mut opline: *const zend_op = ::core::ptr::null::<zend_op>();
        if crate::zend_type_core::error_is_fatal(type_0) {
            ex = executor_globals.current_execute_data as *mut zend_execute_data;
            opline = ::core::ptr::null::<zend_op>();
            while crate::zend_type_core::ptr_is_present(ex.is_null())
                && (crate::zend_type_core::ptr_is_absent((*ex).func.is_null())
                    || !((*(*ex).func).type_0 as ::core::ffi::c_int != ZEND_INTERNAL_FUNCTION))
            {
                ex = (*ex).prev_execute_data as *mut zend_execute_data;
            }
            if crate::zend_type_core::ptr_is_present(ex.is_null())
                && (*(*ex).opline).opcode as ::core::ffi::c_int == ZEND_HANDLE_EXCEPTION
                && crate::zend_type_core::ptr_is_present(executor_globals.opline_before_exception.is_null())
            {
                opline = executor_globals.opline_before_exception as *const zend_op;
            }
            zend_exception_error(executor_globals.exception, E_WARNING);
            executor_globals.exception = ::core::ptr::null_mut::<zend_object>();
            if crate::zend_type_core::ptr_is_present(opline.is_null()) {
                (*ex).opline = opline as *const zend_op;
            }
        }
    } else if crate::zend_type_core::error_fatal_backtrace(
        crate::zend_type_core::value_is_nonzero(executor_globals.fatal_error_backtrace_on as ::core::ffi::c_int),
        type_0,
    ) {
        if executor_globals.active {
            zend_fetch_debug_backtrace(
                &raw mut executor_globals.last_fatal_error_backtrace,
                0 as ::core::ffi::c_int,
                crate::zend_type_core::error_backtrace_options(
                    crate::zend_type_core::value_is_nonzero(executor_globals.exception_ignore_args as ::core::ffi::c_int),
                ),
                0 as ::core::ffi::c_int,
            );
        }
    }
    zend_observer_error_notify(type_0, error_filename, error_lineno, message);
    if crate::zend_type_core::error_use_default_cb(
        zval_get_type(&raw mut executor_globals.user_error_handler) as ::core::ffi::c_int,
        executor_globals.user_error_handler_error_reporting,
        type_0,
        executor_globals.error_handling as ::core::ffi::c_int,
    ) {
        zend_error_cb.expect("non-null function pointer")(
            orig_type,
            error_filename,
            error_lineno,
            message,
        );
    } else {
        match crate::zend_type_core::error_bypasses_user_handler(type_0) {
            true => {
                zend_error_cb.expect("non-null function pointer")(
                    orig_type,
                    error_filename,
                    error_lineno,
                    message,
                );
            }
            false => {
                let mut __z: *mut zval = (&raw mut params as *mut zval)
                    .offset(1 as ::core::ffi::c_int as isize)
                    as *mut zval;
                let mut __s: *mut zend_string = message;
                (*__z).value.str_0 = __s as *mut zend_string;
                if crate::zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
                    (*__z).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
                } else {
                    zend_gc_addref(&raw mut (*__s).gc);
                    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
                }
                let mut __z_0: *mut zval = (&raw mut params as *mut zval)
                    .offset(0 as ::core::ffi::c_int as isize)
                    as *mut zval;
                (*__z_0).value.lval = type_0 as zend_long;
                (*__z_0).u1.type_info = IS_LONG as uint32_t;
                if crate::zend_type_core::ptr_is_present(error_filename.is_null()) {
                    let mut __z_1: *mut zval = (&raw mut params as *mut zval)
                        .offset(2 as ::core::ffi::c_int as isize)
                        as *mut zval;
                    let mut __s_0: *mut zend_string = error_filename;
                    (*__z_1).value.str_0 = __s_0 as *mut zend_string;
                    if crate::zend_type_core::flags_any_set(zval_gc_flags((*__s_0).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
                        (*__z_1).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
                    } else {
                        zend_gc_addref(&raw mut (*__s_0).gc);
                        (*__z_1).u1.type_info = IS_STRING_EX as uint32_t;
                    }
                } else {
                    params[2 as ::core::ffi::c_int as usize].u1.type_info = IS_NULL as uint32_t;
                }
                let mut __z_2: *mut zval = (&raw mut params as *mut zval)
                    .offset(3 as ::core::ffi::c_int as isize)
                    as *mut zval;
                (*__z_2).value.lval = error_lineno as zend_long;
                (*__z_2).u1.type_info = IS_LONG as uint32_t;
                let mut _z1: *mut zval = &raw mut orig_user_error_handler;
                let mut _z2: *const zval = &raw mut executor_globals.user_error_handler;
                let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
                let mut _t: uint32_t = (*_z2).u1.type_info;
                (*_z1).value.counted = _gc;
                (*_z1).u1.type_info = _t;
                executor_globals.user_error_handler.u1.type_info = IS_UNDEF as uint32_t;
                in_compilation = compiler_globals.in_compilation;
                if in_compilation {
                    saved_class_entry = compiler_globals.active_class_entry;
                    compiler_globals.active_class_entry =
                        ::core::ptr::null_mut::<zend_class_entry>();
                    if compiler_globals.loop_var_stack.top != 0 {
                        memcpy(
                            &raw mut loop_var_stack as *mut ::core::ffi::c_void,
                            &raw mut compiler_globals.loop_var_stack as *const ::core::ffi::c_void,
                            ::core::mem::size_of::<zend_stack>() as size_t,
                        );
                        compiler_globals.loop_var_stack.max = 0 as ::core::ffi::c_int;
                        compiler_globals.loop_var_stack.top = compiler_globals.loop_var_stack.max;
                        compiler_globals.loop_var_stack.elements = NULL_0;
                    } else {
                        loop_var_stack.top = 0 as ::core::ffi::c_int;
                    }
                    if compiler_globals.delayed_oplines_stack.top != 0 {
                        memcpy(
                            &raw mut delayed_oplines_stack as *mut ::core::ffi::c_void,
                            &raw mut compiler_globals.delayed_oplines_stack
                                as *const ::core::ffi::c_void,
                            ::core::mem::size_of::<zend_stack>() as size_t,
                        );
                        compiler_globals.delayed_oplines_stack.max = 0 as ::core::ffi::c_int;
                        compiler_globals.delayed_oplines_stack.top =
                            compiler_globals.delayed_oplines_stack.max;
                        compiler_globals.delayed_oplines_stack.elements = NULL_0;
                    } else {
                        delayed_oplines_stack.top = 0 as ::core::ffi::c_int;
                    }
                    compiler_globals.in_compilation = 0 as ::core::ffi::c_int != 0;
                }
                orig_record_errors = executor_globals.record_errors;
                orig_num_errors = executor_globals.num_errors;
                orig_errors = executor_globals.errors;
                executor_globals.record_errors = false_0 != 0;
                executor_globals.num_errors = 0 as uint32_t;
                executor_globals.errors = ::core::ptr::null_mut::<*mut zend_error_info>();
                res = _call_user_function_impl(
                    ::core::ptr::null_mut::<zval>(),
                    &raw mut orig_user_error_handler,
                    &raw mut retval,
                    4 as uint32_t,
                    &raw mut params as *mut zval,
                    ::core::ptr::null_mut::<HashTable>(),
                );
                executor_globals.record_errors = orig_record_errors;
                executor_globals.num_errors = orig_num_errors;
                executor_globals.errors = orig_errors;
                if res as ::core::ffi::c_int == SUCCESS as ::core::ffi::c_int {
                    if zval_get_type(&raw mut retval) as ::core::ffi::c_int != IS_UNDEF {
                        if crate::zend_type_core::error_handler_fell_through(
                            zval_get_type(&raw mut retval) as ::core::ffi::c_int,
                        ) {
                            zend_error_cb.expect("non-null function pointer")(
                                orig_type,
                                error_filename,
                                error_lineno,
                                message,
                            );
                        }
                        zval_ptr_dtor(&raw mut retval);
                    }
                } else if crate::zend_type_core::error_handler_failed_cb(
                    crate::zend_type_core::ptr_is_present(executor_globals.exception.is_null()),
                ) {
                    zend_error_cb.expect("non-null function pointer")(
                        orig_type,
                        error_filename,
                        error_lineno,
                        message,
                    );
                }
                if in_compilation {
                    compiler_globals.active_class_entry = saved_class_entry;
                    if loop_var_stack.top != 0 {
                        zend_stack_destroy(&raw mut compiler_globals.loop_var_stack);
                        memcpy(
                            &raw mut compiler_globals.loop_var_stack as *mut ::core::ffi::c_void,
                            &raw mut loop_var_stack as *const ::core::ffi::c_void,
                            ::core::mem::size_of::<zend_stack>() as size_t,
                        );
                    }
                    if delayed_oplines_stack.top != 0 {
                        zend_stack_destroy(&raw mut compiler_globals.delayed_oplines_stack);
                        memcpy(
                            &raw mut compiler_globals.delayed_oplines_stack
                                as *mut ::core::ffi::c_void,
                            &raw mut delayed_oplines_stack as *const ::core::ffi::c_void,
                            ::core::mem::size_of::<zend_stack>() as size_t,
                        );
                    }
                    compiler_globals.in_compilation = 1 as ::core::ffi::c_int != 0;
                }
                zval_ptr_dtor(
                    (&raw mut params as *mut zval).offset(2 as ::core::ffi::c_int as isize)
                        as *mut zval,
                );
                zval_ptr_dtor(
                    (&raw mut params as *mut zval).offset(1 as ::core::ffi::c_int as isize)
                        as *mut zval,
                );
                if crate::zend_type_core::error_restore_handler(
                    zval_get_type(&raw mut executor_globals.user_error_handler)
                        as ::core::ffi::c_int,
                ) {
                    let mut _z1_0: *mut zval = &raw mut executor_globals.user_error_handler;
                    let mut _z2_0: *const zval = &raw mut orig_user_error_handler;
                    let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
                    let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
                    (*_z1_0).value.counted = _gc_0;
                    (*_z1_0).u1.type_info = _t_0;
                } else {
                    zval_ptr_dtor(&raw mut orig_user_error_handler);
                }
            }
        }
    }
    if crate::zend_type_core::error_parse_sets_exit(
        type_0,
        crate::zend_type_core::error_in_eval(
            crate::zend_type_core::ptr_is_present(executor_globals.current_execute_data.is_null()),
            crate::zend_type_core::ptr_is_present(executor_globals.current_execute_data.is_null())
                && crate::zend_type_core::ptr_is_present((*executor_globals.current_execute_data).func.is_null()),
            if crate::zend_type_core::ptr_is_absent(executor_globals.current_execute_data.is_null())
                || crate::zend_type_core::ptr_is_absent((*executor_globals.current_execute_data).func.is_null())
            {
                ZEND_INTERNAL_FUNCTION
            } else {
                (*(*executor_globals.current_execute_data).func).type_0 as ::core::ffi::c_int
            },
            if crate::zend_type_core::ptr_is_absent(executor_globals.current_execute_data.is_null())
                || crate::zend_type_core::ptr_is_absent((*executor_globals.current_execute_data).func.is_null())
            {
                0
            } else {
                (*(*executor_globals.current_execute_data).opline).opcode as ::core::ffi::c_int
            },
            if crate::zend_type_core::ptr_is_absent(executor_globals.current_execute_data.is_null())
                || crate::zend_type_core::ptr_is_absent((*executor_globals.current_execute_data).func.is_null())
            {
                0
            } else {
                (*(*executor_globals.current_execute_data).opline).extended_value
            },
        ),
    ) {
        executor_globals.exit_status = 255 as ::core::ffi::c_int;
    }
}
unsafe extern "C" fn zend_error_va_list(
    mut orig_type: ::core::ffi::c_int,
    mut error_filename: *mut zend_string,
    mut error_lineno: uint32_t,
    mut format: *const ::core::ffi::c_char,
    mut args: ::core::ffi::VaList,
) {
    let mut message: *mut zend_string = zend_vstrpprintf(0 as size_t, format, args);
    zend_error_zstr_at(orig_type, error_filename, error_lineno, message);
    zend_string_release(message as *mut zend_string);
}
unsafe extern "C" fn get_filename_lineno(
    mut type_0: ::core::ffi::c_int,
    mut filename: *mut *mut zend_string,
    mut lineno: *mut uint32_t,
) {
    match crate::zend_type_core::error_location(
        type_0,
        zend_is_compiling(),
        zend_is_executing(),
    ) {
        crate::zend_type_core::ErrorLocation::Compiled => {
            *filename = zend_get_compiled_filename();
            *lineno = zend_get_compiled_lineno() as uint32_t;
        }
        crate::zend_type_core::ErrorLocation::Executed => {
            *filename = zend_get_executed_filename_ex();
            *lineno = zend_get_executed_lineno();
        }
        crate::zend_type_core::ErrorLocation::None => {
            *filename = ::core::ptr::null_mut::<zend_string>();
            *lineno = 0 as uint32_t;
        }
    }
    if crate::zend_type_core::ptr_is_absent((*filename).is_null()) {
        *filename = *zend_known_strings
            .offset(ZEND_STR_UNKNOWN_CAPITALIZED as ::core::ffi::c_int as isize)
            as *mut zend_string;
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_error_at(
    mut type_0: ::core::ffi::c_int,
    mut filename: *mut zend_string,
    mut lineno: uint32_t,
    mut format: *const ::core::ffi::c_char,
    mut args: ...
) {
    // NOTE (round 14): lifted like zend_throw_error in round 9 —
    // forward the variadic arguments into zend_vstrpprintf for real
    // via VaListImpl (see zend_error_va_list), instead of using the
    // raw format string as the message (round-3 lossy version).
    if crate::zend_type_core::ptr_is_absent(filename.is_null()) {
        let mut dummy_lineno: uint32_t = 0;
        get_filename_lineno(type_0, &raw mut filename, &raw mut dummy_lineno);
    }
    let mut va = VaListImpl::from_va_list(args.clone());
    zend_error_va_list(type_0, filename, lineno, format, va.as_va_list());
}
#[no_mangle]
pub unsafe extern "C" fn zend_error(
    mut type_0: ::core::ffi::c_int,
    mut format: *const ::core::ffi::c_char,
    mut args: ...
) {
    // NOTE (round 14): lifted like zend_throw_error in round 9 —
    // forward the variadic arguments into zend_vstrpprintf for real
    // via VaListImpl (see zend_error_va_list), instead of using the
    // raw format string as the message (round-3 lossy version).
    let mut filename: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut lineno: uint32_t = 0;
    get_filename_lineno(type_0, &raw mut filename, &raw mut lineno);
    let mut va = VaListImpl::from_va_list(args.clone());
    zend_error_va_list(type_0, filename, lineno, format, va.as_va_list());
}
#[no_mangle]
pub unsafe extern "C" fn zend_error_unchecked(
    mut type_0: ::core::ffi::c_int,
    mut format: *const ::core::ffi::c_char,
    mut args: ...
) {
    // NOTE (round 14): lifted like zend_throw_error in round 9 —
    // forward the variadic arguments into zend_vstrpprintf for real
    // via VaListImpl (see zend_error_va_list), instead of using the
    // raw format string as the message (round-3 lossy version).
    let mut filename: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut lineno: uint32_t = 0;
    get_filename_lineno(type_0, &raw mut filename, &raw mut lineno);
    let mut va = VaListImpl::from_va_list(args.clone());
    zend_error_va_list(type_0, filename, lineno, format, va.as_va_list());
}
#[no_mangle]
pub unsafe extern "C" fn zend_error_at_noreturn(
    mut type_0: ::core::ffi::c_int,
    mut filename: *mut zend_string,
    mut lineno: uint32_t,
    mut format: *const ::core::ffi::c_char,
    mut args: ...
) -> ! {
    // NOTE (round 14): lifted like zend_throw_error in round 9 —
    // forward the variadic arguments into zend_vstrpprintf for real
    // via VaListImpl (see zend_error_va_list), instead of using the
    // raw format string as the message (round-3 lossy version).
    if crate::zend_type_core::ptr_is_absent(filename.is_null()) {
        let mut dummy_lineno: uint32_t = 0;
        get_filename_lineno(type_0, &raw mut filename, &raw mut dummy_lineno);
    }
    let mut va = VaListImpl::from_va_list(args.clone());
    zend_error_va_list(type_0, filename, lineno, format, va.as_va_list());
    abort();
}
#[no_mangle]
pub unsafe extern "C" fn zend_error_noreturn(
    mut type_0: ::core::ffi::c_int,
    mut format: *const ::core::ffi::c_char,
    mut args: ...
) -> ! {
    // NOTE (round 14): lifted like zend_throw_error in round 9 —
    // forward the variadic arguments into zend_vstrpprintf for real
    // via VaListImpl (see zend_error_va_list), instead of using the
    // raw format string as the message (round-3 lossy version).
    let mut filename: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut lineno: uint32_t = 0;
    get_filename_lineno(type_0, &raw mut filename, &raw mut lineno);
    let mut va = VaListImpl::from_va_list(args.clone());
    zend_error_va_list(type_0, filename, lineno, format, va.as_va_list());
    abort();
}
#[no_mangle]
pub unsafe extern "C" fn zend_error_noreturn_unchecked(
    mut type_0: ::core::ffi::c_int,
    mut format: *const ::core::ffi::c_char,
    mut args: ...
) -> ! {
    // NOTE (round 14): lifted like zend_throw_error in round 9 —
    // forward the variadic arguments into zend_vstrpprintf for real
    // via VaListImpl (see zend_error_va_list), instead of using the
    // raw format string as the message (round-3 lossy version).
    let mut filename: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut lineno: uint32_t = 0;
    get_filename_lineno(type_0, &raw mut filename, &raw mut lineno);
    let mut va = VaListImpl::from_va_list(args.clone());
    zend_error_va_list(type_0, filename, lineno, format, va.as_va_list());
    abort();
}
#[no_mangle]
pub unsafe extern "C" fn zend_strerror_noreturn(
    mut type_0: ::core::ffi::c_int,
    mut errn: ::core::ffi::c_int,
    mut message: *const ::core::ffi::c_char,
) -> ! {
    let mut b: [::core::ffi::c_char; 1024] = [0; 1024];
    let mut buf: *mut ::core::ffi::c_char = strerror_r(
        errn,
        &raw mut b as *mut ::core::ffi::c_char,
        ::core::mem::size_of::<[::core::ffi::c_char; 1024]>() as size_t,
    );
    // NOTE (round 14): the C code forwards (message, buf, errn) into
    // the "%s: %s (%d)" format directly; the snprintf pre-format here
    // was an adaptation to the round-3 lossy zend_error_noreturn
    // (now lifted to real VaListImpl formatting, same as above).
    zend_error_noreturn(
        type_0,
        b"%s: %s (%d)\0" as *const u8 as *const ::core::ffi::c_char,
        message,
        buf,
        errn,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zend_error_zstr(
    mut type_0: ::core::ffi::c_int,
    mut message: *mut zend_string,
) {
    let mut filename: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut lineno: uint32_t = 0;
    get_filename_lineno(type_0, &raw mut filename, &raw mut lineno);
    zend_error_zstr_at(type_0, filename, lineno, message);
}
#[no_mangle]
pub unsafe extern "C" fn zend_begin_record_errors() {
    executor_globals.record_errors = true_0 != 0;
    executor_globals.num_errors = 0 as uint32_t;
    executor_globals.errors = ::core::ptr::null_mut::<*mut zend_error_info>();
}
#[no_mangle]
pub unsafe extern "C" fn zend_emit_recorded_errors_ex(
    mut num_errors: uint32_t,
    mut errors: *mut *mut zend_error_info,
) {
    let mut i: uint32_t = 0 as uint32_t;
    while i < num_errors {
        let mut error: *mut zend_error_info = *errors.offset(i as isize);
        zend_error_zstr_at(
            (*error).type_0,
            (*error).filename,
            (*error).lineno,
            (*error).message,
        );
        i = i.wrapping_add(1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_emit_recorded_errors() {
    executor_globals.record_errors = false_0 != 0;
    zend_emit_recorded_errors_ex(executor_globals.num_errors, executor_globals.errors);
}
#[no_mangle]
pub unsafe extern "C" fn zend_free_recorded_errors() {
    if crate::zend_type_core::value_is_zero(executor_globals.num_errors) {
        return;
    }
    let mut i: uint32_t = 0 as uint32_t;
    while i < executor_globals.num_errors {
        let mut info: *mut zend_error_info = *executor_globals.errors.offset(i as isize);
        zend_string_release((*info).filename as *mut zend_string);
        zend_string_release((*info).message as *mut zend_string);
        _efree(info as *mut ::core::ffi::c_void);
        i = i.wrapping_add(1);
    }
    _efree(executor_globals.errors as *mut ::core::ffi::c_void);
    executor_globals.errors = ::core::ptr::null_mut::<*mut zend_error_info>();
    executor_globals.num_errors = 0 as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zend_throw_error(
    mut exception_ce: *mut zend_class_entry,
    mut format: *const ::core::ffi::c_char,
    mut args: ...
) {
    // NOTE (round 9): lifted like zend_spprintf/zend_strpprintf in
    // round 8 — forward the variadic arguments into
    // zend_vstrpprintf for real via VaListImpl, instead of using the
    // raw format string as the message (round-3 lossy version).
    // Without this, TypeError messages (e.g. from
    // zend_argument_error_variadic) are unreadable: the exception
    // message is the literal "%s(): Argument #%d%s%s%s %s".
    if crate::zend_type_core::throw_error_default_ce(crate::zend_type_core::ptr_is_absent(exception_ce.is_null())) {
        exception_ce = zend_ce_error;
    }
    if crate::zend_type_core::throw_error_suppressed(
        executor_globals.exception
            == -(1 as ::core::ffi::c_int) as uintptr_t as *mut ::core::ffi::c_void
                as *mut zend_object,
    ) {
        return;
    }
    let mut va = VaListImpl::from_va_list(args.clone());
    let mut message: *mut zend_string = zend_vstrpprintf(0 as size_t, format, va.as_va_list());
    if crate::zend_type_core::throw_error_throws(
        crate::zend_type_core::ptr_is_present(executor_globals.current_execute_data.is_null()),
        compiler_globals.in_compilation,
    ) {
        // Round 25: C (Zend/zend.c:1849-1852) uses "%S" here "so that
        // the message can contain null bytes" — the old code passed
        // (*message).val to the C-string zend_throw_exception, which
        // truncated the message at the first NUL (gh22905
        // Reflection_getAttributes: `Class "foo` instead of
        // `Class "foo\0bar" not found`).
        zend_throw_exception_ex(
            exception_ce,
            0 as zend_long,
            b"%S\0".as_ptr() as *const ::core::ffi::c_char,
            message,
        );
    } else {
        // C (Zend/zend.c:1854) passes "%s" with ZSTR_VAL(message) —
        // the compile-time path truncates at a NUL in the oracle too;
        // the old code passed the message as the FORMAT, which would
        // also interpret any % in it as a specifier.
        zend_error_noreturn(
            E_ERROR,
            b"%s\0".as_ptr() as *const ::core::ffi::c_char,
            &raw mut (*message).val as *mut ::core::ffi::c_char,
        );
    }
    zend_string_release(message as *mut zend_string);
}
#[no_mangle]
pub unsafe extern "C" fn zend_illegal_container_offset(
    mut container: *const zend_string,
    mut offset: *const zval,
    mut type_0: ::core::ffi::c_int,
) {
    match crate::zend_type_core::illegal_offset_kind(
        type_0,
        zend_string_equals(
            container as *const zend_string,
            *zend_known_strings.offset(ZEND_STR_STRING as ::core::ffi::c_int as isize),
        ),
    ) {
        crate::zend_type_core::IllegalOffset::Isset => {
            zend_type_error(
                crate::zend_type_core::illegal_offset_isset_format().as_ptr()
                    as *const ::core::ffi::c_char,
                zend_zval_type_name(offset as *const zval),
            );
            return;
        }
        crate::zend_type_core::IllegalOffset::UnsetString => {
            zend_throw_error(
                ::core::ptr::null_mut::<zend_class_entry>(),
                crate::zend_type_core::illegal_offset_unset_string_literal().as_ptr()
                    as *const ::core::ffi::c_char,
            );
            return;
        }
        crate::zend_type_core::IllegalOffset::Unset => {
            zend_type_error(
                crate::zend_type_core::illegal_offset_unset_format().as_ptr()
                    as *const ::core::ffi::c_char,
                zend_zval_type_name(offset as *const zval),
                &raw const (*container).val as *const ::core::ffi::c_char,
            );
            return;
        }
        crate::zend_type_core::IllegalOffset::Access => {
            zend_type_error(
                crate::zend_type_core::illegal_offset_access_format().as_ptr()
                    as *const ::core::ffi::c_char,
                zend_zval_type_name(offset as *const zval),
                &raw const (*container).val as *const ::core::ffi::c_char,
            );
            return;
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn zend_type_error(mut format: *const ::core::ffi::c_char, mut args: ...) {
    // NOTE (round 14): lifted like zend_throw_error in round 9 —
    // forward the variadic arguments into zend_vstrpprintf for real
    // via VaListImpl, instead of using the raw format string as the
    // message (round-3 lossy version).
    let mut va = VaListImpl::from_va_list(args.clone());
    let mut message: *mut zend_string = zend_vstrpprintf(0 as size_t, format, va.as_va_list());
    zend_throw_exception(zend_ce_type_error, &raw mut (*message).val as *mut ::core::ffi::c_char, 0 as zend_long);
    zend_string_release(message as *mut zend_string);
}
#[no_mangle]
pub unsafe extern "C" fn zend_argument_count_error(
    mut format: *const ::core::ffi::c_char,
    mut args: ...
) {
    // NOTE (round 14): lifted like zend_throw_error in round 9 —
    // forward the variadic arguments into zend_vstrpprintf for real
    // via VaListImpl, instead of using the raw format string as the
    // message (round-3 lossy version).
    let mut va = VaListImpl::from_va_list(args.clone());
    let mut message: *mut zend_string = zend_vstrpprintf(0 as size_t, format, va.as_va_list());
    zend_throw_exception(zend_ce_argument_count_error, &raw mut (*message).val as *mut ::core::ffi::c_char, 0 as zend_long);
    zend_string_release(message as *mut zend_string);
}
#[no_mangle]
pub unsafe extern "C" fn zend_value_error(mut format: *const ::core::ffi::c_char, mut args: ...) {
    // NOTE (round 14): lifted like zend_throw_error in round 9 —
    // forward the variadic arguments into zend_vstrpprintf for real
    // via VaListImpl, instead of using the raw format string as the
    // message (round-3 lossy version).
    let mut va = VaListImpl::from_va_list(args.clone());
    let mut message: *mut zend_string = zend_vstrpprintf(0 as size_t, format, va.as_va_list());
    zend_throw_exception(zend_ce_value_error, &raw mut (*message).val as *mut ::core::ffi::c_char, 0 as zend_long);
    zend_string_release(message as *mut zend_string);
}
#[no_mangle]
pub unsafe extern "C" fn zend_output_debug_string(
    mut trigger_break: bool,
    mut format: *const ::core::ffi::c_char,
    mut args: ...
) {
}
#[no_mangle]
pub unsafe extern "C" fn zend_user_exception_handler() {
    let mut orig_user_exception_handler: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut params: [zval; 1] = [_zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    }; 1];
    let mut retval2: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut old_exception: *mut zend_object = ::core::ptr::null_mut::<zend_object>();
    if crate::zend_type_core::user_exception_handler_skip(zend_is_unwind_exit(
        executor_globals.exception,
    )) {
        return;
    }
    old_exception = executor_globals.exception;
    executor_globals.exception = ::core::ptr::null_mut::<zend_object>();
    let mut __z: *mut zval =
        (&raw mut params as *mut zval).offset(0 as ::core::ffi::c_int as isize) as *mut zval;
    (*__z).value.obj = old_exception as *mut zend_object;
    (*__z).u1.type_info = IS_OBJECT_EX as uint32_t;
    let mut _z1: *mut zval = &raw mut orig_user_exception_handler;
    let mut _z2: *const zval = &raw mut executor_globals.user_exception_handler;
    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
    let mut _t: uint32_t = (*_z2).u1.type_info;
    (*_z1).value.counted = _gc;
    (*_z1).u1.type_info = _t;
    zend_stack_push(
        &raw mut executor_globals.user_exception_handlers,
        &raw mut orig_user_exception_handler as *const ::core::ffi::c_void,
    );
    executor_globals.user_exception_handler.u1.type_info = IS_UNDEF as uint32_t;
    if _call_user_function_impl(
        ::core::ptr::null_mut::<zval>(),
        &raw mut orig_user_exception_handler,
        &raw mut retval2,
        1 as uint32_t,
        &raw mut params as *mut zval,
        ::core::ptr::null_mut::<HashTable>(),
    ) as ::core::ffi::c_int
        == SUCCESS as ::core::ffi::c_int
    {
        zval_ptr_dtor(&raw mut retval2);
        if crate::zend_type_core::user_exception_handler_release_new(
            crate::zend_type_core::ptr_is_present(executor_globals.exception.is_null()),
        ) {
            zend_object_release(executor_globals.exception);
            executor_globals.exception = ::core::ptr::null_mut::<zend_object>();
        }
        zend_object_release(old_exception);
    } else {
        executor_globals.exception = old_exception;
    }
    {
        let mut tmp: *mut zval =
            zend_stack_top(&raw mut executor_globals.user_exception_handlers) as *mut zval;
        if crate::zend_type_core::user_exception_handler_restore_stack(
            zval_get_type(&raw mut executor_globals.user_exception_handler)
                as ::core::ffi::c_int,
            crate::zend_type_core::ptr_is_present(tmp.is_null()),
        ) {
            let mut _z1_0: *mut zval = &raw mut executor_globals.user_exception_handler;
            let mut _z2_0: *const zval = tmp;
            let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
            let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
            (*_z1_0).value.counted = _gc_0;
            (*_z1_0).u1.type_info = _t_0;
            zend_stack_del_top(&raw mut executor_globals.user_exception_handlers);
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_execute_script(
    mut type_0: ::core::ffi::c_int,
    mut retval: *mut zval,
    mut file_handle: *mut zend_file_handle,
) -> zend_result {
    let mut op_array: *mut zend_op_array =
        zend_compile_file.expect("non-null function pointer")(file_handle, type_0);
    if crate::zend_type_core::execute_script_record_included(
        crate::zend_type_core::ptr_is_present((*file_handle).opened_path.is_null()),
    ) {
        zend_hash_add_empty_element(
            &raw mut executor_globals.included_files,
            (*file_handle).opened_path,
        );
    }
    let mut ret: zend_result = SUCCESS;
    if crate::zend_type_core::ptr_is_present(op_array.is_null()) {
        zend_execute(op_array, retval as *mut zval);
        if crate::zend_type_core::execute_script_handle_oom(
            executor_globals.delayed_oom.state as ::core::ffi::c_int,
        ) {
            zend_handle_delayed_oom();
        }
        zend_exception_restore();
        if crate::zend_type_core::execute_script_report(
            crate::zend_type_core::ptr_is_present(executor_globals.exception.is_null()),
        ) {
            if crate::zend_type_core::execute_script_user_handler(
                crate::zend_type_core::ptr_is_present(executor_globals.exception.is_null()),
                zval_get_type(&raw mut executor_globals.user_exception_handler)
                    as ::core::ffi::c_int,
            ) {
                zend_user_exception_handler();
            }
            if crate::zend_type_core::execute_script_report(
                crate::zend_type_core::ptr_is_present(executor_globals.exception.is_null()),
            ) {
                ret = zend_exception_error(executor_globals.exception, E_ERROR);
            }
        }
        zend_destroy_static_vars(op_array);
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
            } else if ::core::mem::size_of::<zend_op_array>() as usize <= ZEND_MM_MAX_LARGE_SIZE {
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
    } else if crate::zend_type_core::execute_script_require_failed(type_0) {
        ret = FAILURE;
    }
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn zend_execute_scripts(
    mut _type_0: ::core::ffi::c_int,
    mut _retval: *mut zval,
    mut _file_count: ::core::ffi::c_int,
    mut _args: ...
) -> zend_result {
    // NOTE (round 3): the C version reads `file_count` zend_file_handle*
    // arguments from the variadic list and executes each script. Stable
    // Rust cannot read variadic arguments, and executing a script needs
    // the compiler (zend_compile.c, not translated yet) anyway, so this
    // reports success without executing anything. Revisit when the
    // compiler and VM land.
    SUCCESS
}
pub const COMPILED_STRING_DESCRIPTION_FORMAT: [::core::ffi::c_char; 12] =
    unsafe { ::core::mem::transmute::<[u8; 12], [::core::ffi::c_char; 12]>(*b"%s(%d) : %s\0") };
#[no_mangle]
pub unsafe extern "C" fn zend_make_compiled_string_description(
    mut name: *const ::core::ffi::c_char,
) -> *mut ::core::ffi::c_char {
    let mut cur_filename: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut cur_lineno: ::core::ffi::c_int = 0;
    let mut compiled_string_description: *mut ::core::ffi::c_char =
        ::core::ptr::null_mut::<::core::ffi::c_char>();
    if zend_is_compiling() {
        cur_filename = &raw mut (*(zend_get_compiled_filename
            as unsafe extern "C" fn() -> *mut zend_string)())
        .val as *mut ::core::ffi::c_char;
        cur_lineno = zend_get_compiled_lineno();
    } else if zend_is_executing() {
        cur_filename = zend_get_executed_filename();
        cur_lineno = zend_get_executed_lineno() as ::core::ffi::c_int;
    } else {
        cur_filename = b"Unknown\0" as *const u8 as *const ::core::ffi::c_char;
        cur_lineno = 0 as ::core::ffi::c_int;
    }
    zend_spprintf(
        &raw mut compiled_string_description,
        0 as size_t,
        COMPILED_STRING_DESCRIPTION_FORMAT.as_ptr(),
        cur_filename,
        cur_lineno,
        name,
    );
    return compiled_string_description;
}
#[no_mangle]
pub unsafe extern "C" fn free_estring(mut str_p: *mut *mut ::core::ffi::c_char) {
    _efree(*str_p as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub static mut zend_map_ptr_static_size: size_t = 0;
#[no_mangle]
pub static mut zend_map_ptr_static_last: size_t = 0;
#[no_mangle]
pub unsafe extern "C" fn zend_map_ptr_reset() {
    compiler_globals.map_ptr_last = global_map_ptr_last;
}
#[no_mangle]
pub unsafe extern "C" fn zend_map_ptr_new() -> *mut ::core::ffi::c_void {
    let mut ptr: *mut *mut ::core::ffi::c_void =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_void>();
    if compiler_globals.map_ptr_last >= compiler_globals.map_ptr_size {
        compiler_globals.map_ptr_size = compiler_globals
            .map_ptr_last
            .wrapping_add(1 as size_t)
            .wrapping_add((4096 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
            & !(4096 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t;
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
        compiler_globals.map_ptr_base = (compiler_globals.map_ptr_real_base as uintptr_t)
            .wrapping_add(
                (zend_map_ptr_static_size as uintptr_t)
                    .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_void>() as uintptr_t),
            )
            .wrapping_sub(1 as ::core::ffi::c_int as uintptr_t)
            as *mut ::core::ffi::c_void;
    }
    ptr = (compiler_globals.map_ptr_real_base as *mut *mut ::core::ffi::c_void)
        .offset(zend_map_ptr_static_size as isize)
        .offset(compiler_globals.map_ptr_last as isize);
    *ptr = NULL_0;
    compiler_globals.map_ptr_last = compiler_globals.map_ptr_last.wrapping_add(1);
    return (ptr as *mut ::core::ffi::c_char)
        .offset_from(compiler_globals.map_ptr_base as *mut ::core::ffi::c_char)
        as ::core::ffi::c_long as *mut ::core::ffi::c_void;
}
#[no_mangle]
pub unsafe extern "C" fn zend_map_ptr_new_static() -> *mut ::core::ffi::c_void {
    let mut ptr: *mut *mut ::core::ffi::c_void =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_void>();
    if zend_map_ptr_static_last >= zend_map_ptr_static_size {
        zend_map_ptr_static_size = zend_map_ptr_static_size.wrapping_add(4096 as size_t);
        let mut new_base: *mut ::core::ffi::c_void = if 1 as ::core::ffi::c_int != 0 {
            __zend_malloc(
                zend_map_ptr_static_size
                    .wrapping_add(compiler_globals.map_ptr_size)
                    .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t),
            )
        } else if 0 != 0 {
            if zend_map_ptr_static_size
                .wrapping_add(compiler_globals.map_ptr_size)
                .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t)
                <= 8 as size_t
            {
                _emalloc_8()
            } else if zend_map_ptr_static_size
                .wrapping_add(compiler_globals.map_ptr_size)
                .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t)
                <= 16 as size_t
            {
                _emalloc_16()
            } else if zend_map_ptr_static_size
                .wrapping_add(compiler_globals.map_ptr_size)
                .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t)
                <= 24 as size_t
            {
                _emalloc_24()
            } else if zend_map_ptr_static_size
                .wrapping_add(compiler_globals.map_ptr_size)
                .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t)
                <= 32 as size_t
            {
                _emalloc_32()
            } else if zend_map_ptr_static_size
                .wrapping_add(compiler_globals.map_ptr_size)
                .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t)
                <= 40 as size_t
            {
                _emalloc_40()
            } else if zend_map_ptr_static_size
                .wrapping_add(compiler_globals.map_ptr_size)
                .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t)
                <= 48 as size_t
            {
                _emalloc_48()
            } else if zend_map_ptr_static_size
                .wrapping_add(compiler_globals.map_ptr_size)
                .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t)
                <= 56 as size_t
            {
                _emalloc_56()
            } else if zend_map_ptr_static_size
                .wrapping_add(compiler_globals.map_ptr_size)
                .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t)
                <= 64 as size_t
            {
                _emalloc_64()
            } else if zend_map_ptr_static_size
                .wrapping_add(compiler_globals.map_ptr_size)
                .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t)
                <= 80 as size_t
            {
                _emalloc_80()
            } else if zend_map_ptr_static_size
                .wrapping_add(compiler_globals.map_ptr_size)
                .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t)
                <= 96 as size_t
            {
                _emalloc_96()
            } else if zend_map_ptr_static_size
                .wrapping_add(compiler_globals.map_ptr_size)
                .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t)
                <= 112 as size_t
            {
                _emalloc_112()
            } else if zend_map_ptr_static_size
                .wrapping_add(compiler_globals.map_ptr_size)
                .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t)
                <= 128 as size_t
            {
                _emalloc_128()
            } else if zend_map_ptr_static_size
                .wrapping_add(compiler_globals.map_ptr_size)
                .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t)
                <= 160 as size_t
            {
                _emalloc_160()
            } else if zend_map_ptr_static_size
                .wrapping_add(compiler_globals.map_ptr_size)
                .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t)
                <= 192 as size_t
            {
                _emalloc_192()
            } else if zend_map_ptr_static_size
                .wrapping_add(compiler_globals.map_ptr_size)
                .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t)
                <= 224 as size_t
            {
                _emalloc_224()
            } else if zend_map_ptr_static_size
                .wrapping_add(compiler_globals.map_ptr_size)
                .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t)
                <= 256 as size_t
            {
                _emalloc_256()
            } else if zend_map_ptr_static_size
                .wrapping_add(compiler_globals.map_ptr_size)
                .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t)
                <= 320 as size_t
            {
                _emalloc_320()
            } else if zend_map_ptr_static_size
                .wrapping_add(compiler_globals.map_ptr_size)
                .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t)
                <= 384 as size_t
            {
                _emalloc_384()
            } else if zend_map_ptr_static_size
                .wrapping_add(compiler_globals.map_ptr_size)
                .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t)
                <= 448 as size_t
            {
                _emalloc_448()
            } else if zend_map_ptr_static_size
                .wrapping_add(compiler_globals.map_ptr_size)
                .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t)
                <= 512 as size_t
            {
                _emalloc_512()
            } else if zend_map_ptr_static_size
                .wrapping_add(compiler_globals.map_ptr_size)
                .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t)
                <= 640 as size_t
            {
                _emalloc_640()
            } else if zend_map_ptr_static_size
                .wrapping_add(compiler_globals.map_ptr_size)
                .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t)
                <= 768 as size_t
            {
                _emalloc_768()
            } else if zend_map_ptr_static_size
                .wrapping_add(compiler_globals.map_ptr_size)
                .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t)
                <= 896 as size_t
            {
                _emalloc_896()
            } else if zend_map_ptr_static_size
                .wrapping_add(compiler_globals.map_ptr_size)
                .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t)
                <= 1024 as size_t
            {
                _emalloc_1024()
            } else if zend_map_ptr_static_size
                .wrapping_add(compiler_globals.map_ptr_size)
                .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t)
                <= 1280 as size_t
            {
                _emalloc_1280()
            } else if zend_map_ptr_static_size
                .wrapping_add(compiler_globals.map_ptr_size)
                .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t)
                <= 1536 as size_t
            {
                _emalloc_1536()
            } else if zend_map_ptr_static_size
                .wrapping_add(compiler_globals.map_ptr_size)
                .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t)
                <= 1792 as size_t
            {
                _emalloc_1792()
            } else if zend_map_ptr_static_size
                .wrapping_add(compiler_globals.map_ptr_size)
                .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t)
                <= 2048 as size_t
            {
                _emalloc_2048()
            } else if zend_map_ptr_static_size
                .wrapping_add(compiler_globals.map_ptr_size)
                .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t)
                <= 2560 as size_t
            {
                _emalloc_2560()
            } else if zend_map_ptr_static_size
                .wrapping_add(compiler_globals.map_ptr_size)
                .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t)
                <= 3072 as size_t
            {
                _emalloc_3072()
            } else if zend_map_ptr_static_size
                .wrapping_add(compiler_globals.map_ptr_size)
                .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t)
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(
                    zend_map_ptr_static_size
                        .wrapping_add(compiler_globals.map_ptr_size)
                        .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t),
                )
            } else {
                _emalloc_huge(
                    zend_map_ptr_static_size
                        .wrapping_add(compiler_globals.map_ptr_size)
                        .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t),
                )
            }
        } else {
            _emalloc(
                zend_map_ptr_static_size
                    .wrapping_add(compiler_globals.map_ptr_size)
                    .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t),
            )
        };
        if crate::zend_type_core::ptr_is_present(compiler_globals.map_ptr_real_base.is_null()) {
            memcpy(
                (new_base as *mut *mut ::core::ffi::c_void)
                    .offset(4096 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_void,
                compiler_globals.map_ptr_real_base,
                compiler_globals
                    .map_ptr_last
                    .wrapping_add(zend_map_ptr_static_size)
                    .wrapping_sub(4096 as size_t)
                    .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t),
            );
            if 1 as ::core::ffi::c_int != 0 {
                free(compiler_globals.map_ptr_real_base);
            } else {
                _efree(compiler_globals.map_ptr_real_base);
            };
        }
        compiler_globals.map_ptr_real_base = new_base;
        compiler_globals.map_ptr_base = (new_base as uintptr_t)
            .wrapping_add(
                (zend_map_ptr_static_size as uintptr_t)
                    .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_void>() as uintptr_t),
            )
            .wrapping_sub(1 as ::core::ffi::c_int as uintptr_t)
            as *mut ::core::ffi::c_void;
    }
    ptr = (compiler_globals.map_ptr_real_base as *mut *mut ::core::ffi::c_void)
        .offset((zend_map_ptr_static_last & 4095 as size_t) as isize);
    *ptr = NULL_0;
    zend_map_ptr_static_last = zend_map_ptr_static_last.wrapping_add(1);
    return (ptr as *mut ::core::ffi::c_char)
        .offset_from(compiler_globals.map_ptr_base as *mut ::core::ffi::c_char)
        as ::core::ffi::c_long as *mut ::core::ffi::c_void;
}
#[no_mangle]
pub unsafe extern "C" fn zend_map_ptr_extend(mut last: size_t) {
    if last > compiler_globals.map_ptr_last {
        let mut ptr: *mut *mut ::core::ffi::c_void =
            ::core::ptr::null_mut::<*mut ::core::ffi::c_void>();
        if last >= compiler_globals.map_ptr_size {
            compiler_globals.map_ptr_size = last
                .wrapping_add((4096 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                & !(4096 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t;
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
            compiler_globals.map_ptr_base =
                (compiler_globals.map_ptr_real_base as uintptr_t)
                    .wrapping_add((zend_map_ptr_static_size as uintptr_t).wrapping_mul(
                        ::core::mem::size_of::<*mut ::core::ffi::c_void>() as uintptr_t,
                    ))
                    .wrapping_sub(1 as ::core::ffi::c_int as uintptr_t)
                    as *mut ::core::ffi::c_void;
        }
        ptr = (compiler_globals.map_ptr_real_base as *mut *mut ::core::ffi::c_void)
            .offset(zend_map_ptr_static_size as isize)
            .offset(compiler_globals.map_ptr_last as isize);
        memset(
            ptr as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            last.wrapping_sub(compiler_globals.map_ptr_last)
                .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t),
        );
        compiler_globals.map_ptr_last = last;
    }
}
pub const HASH_FLAG_PACKED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_hash_num_elements(mut ht: *const HashTable) -> uint32_t {
    return (*ht).nNumOfElements;
}
#[inline(always)]
unsafe extern "C" fn zend_array_release(mut array: *mut zend_array) {
    if crate::zend_type_core::flags_are_clear(zval_gc_flags((*array).gc.u.type_info), IS_ARRAY_IMMUTABLE as uint32_t) {
        if zend_gc_delref(&raw mut (*array).gc) == 0 as uint32_t {
            zend_array_destroy(array as *mut HashTable);
        }
    }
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
unsafe extern "C" fn smart_string_0(mut str: *mut smart_string) {
    if crate::zend_type_core::ptr_is_present((*str).c.is_null()) {
        *(*str).c.offset((*str).len as isize) = '\0' as i32 as ::core::ffi::c_char;
    }
}
#[inline(always)]
unsafe extern "C" fn smart_str_falloc(
    mut str: *mut smart_str,
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> size_t {
    let mut current_block_11: u64;
    if crate::zend_type_core::ptr_is_absent((*str).s.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        current_block_11 = 6497933093201310745;
    } else {
        len = len.wrapping_add((*(*str).s).len);
        if (len >= (*str).a) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            current_block_11 = 6497933093201310745;
        } else {
            current_block_11 = 11050875288958768710;
        }
    }
    match current_block_11 {
        6497933093201310745 => {
            if persistent {
                let mut success: bool = smart_str_frealloc(str, len, fallible);
                if (if 0 != 0 {
                    fallible as ::core::ffi::c_int
                } else {
                    1 as ::core::ffi::c_int
                }) != 0
                    && !success
                {
                    return -(1 as ::core::ffi::c_int) as size_t;
                }
            } else {
                let mut success_0: bool = smart_str_ferealloc(str, len, fallible);
                if (if 0 != 0 {
                    fallible as ::core::ffi::c_int
                } else {
                    1 as ::core::ffi::c_int
                }) != 0
                    && !success_0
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
unsafe extern "C" fn smart_str_alloc(
    mut str: *mut smart_str,
    mut len: size_t,
    mut persistent: bool,
) -> size_t {
    let mut result: size_t = smart_str_falloc(str, len, persistent, false_0 != 0);
    return result;
}
#[inline(always)]
unsafe extern "C" fn smart_str_free_ex(mut str: *mut smart_str, mut persistent: bool) {
    if crate::zend_type_core::ptr_is_present((*str).s.is_null()) {
        zend_string_release_ex((*str).s as *mut zend_string, persistent);
        (*str).s = ::core::ptr::null_mut::<zend_string>();
    }
    (*str).a = 0 as size_t;
}
#[inline(always)]
unsafe extern "C" fn smart_str_free(mut str: *mut smart_str) {
    smart_str_free_ex(str, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn smart_str_0(mut str: *mut smart_str) {
    if crate::zend_type_core::ptr_is_present((*str).s.is_null()) {
        *(&raw mut (*(*str).s).val as *mut ::core::ffi::c_char).offset((*(*str).s).len as isize) =
            '\0' as i32 as ::core::ffi::c_char;
    }
}
#[inline(always)]
unsafe extern "C" fn smart_str_trim_to_size_ex(mut str: *mut smart_str, mut persistent: bool) {
    if crate::zend_type_core::ptr_is_present((*str).s.is_null()) && (*str).a > (*(*str).s).len {
        (*str).s = zend_string_realloc((*str).s as *mut zend_string, (*(*str).s).len, persistent)
            as *mut zend_string;
        (*str).a = (*(*str).s).len;
    }
}
#[inline(always)]
unsafe extern "C" fn smart_str_extract_ex(
    mut str: *mut smart_str,
    mut persistent: bool,
) -> *mut zend_string {
    if crate::zend_type_core::ptr_is_present((*str).s.is_null()) {
        let mut res: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        smart_str_0(str);
        smart_str_trim_to_size_ex(str, persistent);
        res = (*str).s;
        (*str).s = ::core::ptr::null_mut::<zend_string>();
        return res;
    } else {
        return zend_empty_string as *mut zend_string;
    };
}
#[inline(always)]
unsafe extern "C" fn smart_str_extract(mut dest: *mut smart_str) -> *mut zend_string {
    return smart_str_extract_ex(dest, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn smart_str_appendc_ex(
    mut dest: *mut smart_str,
    mut ch: ::core::ffi::c_char,
    mut persistent: bool,
) {
    let mut new_len: size_t = smart_str_alloc(dest, 1 as size_t, persistent);
    *(&raw mut (*(*dest).s).val as *mut ::core::ffi::c_char)
        .offset(new_len.wrapping_sub(1 as size_t) as isize) = ch;
    (*(*dest).s).len = new_len;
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
    if (if 0 != 0 {
        fallible as ::core::ffi::c_int
    } else {
        1 as ::core::ffi::c_int
    }) != 0
        && new_len == -(1 as ::core::ffi::c_int) as size_t
    {
        return false_0 != 0;
    }
    memcpy(
        (&raw mut (*(*dest).s).val as *mut ::core::ffi::c_char).offset((*(*dest).s).len as isize)
            as *mut ::core::ffi::c_void,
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
unsafe extern "C" fn smart_str_append_ex(
    mut dest: *mut smart_str,
    mut src: *const zend_string,
    mut persistent: bool,
) {
    smart_str_appendl_ex(
        dest,
        &raw const (*src).val as *const ::core::ffi::c_char,
        (*src).len,
        persistent,
    );
}
#[inline(always)]
unsafe extern "C" fn smart_str_append_long_ex(
    mut dest: *mut smart_str,
    mut num: zend_long,
    mut persistent: bool,
) {
    let mut buf: [::core::ffi::c_char; 32] = [0; 32];
    let mut result: *mut ::core::ffi::c_char = zend_print_long_to_buf(
        (&raw mut buf as *mut ::core::ffi::c_char)
            .offset(::core::mem::size_of::<[::core::ffi::c_char; 32]>() as usize as isize)
            .offset(-(1 as ::core::ffi::c_int as isize)),
        num,
    );
    smart_str_appendl_ex(
        dest,
        result,
        (&raw mut buf as *mut ::core::ffi::c_char)
            .offset(::core::mem::size_of::<[::core::ffi::c_char; 32]>() as usize as isize)
            .offset(-(1 as ::core::ffi::c_int as isize))
            .offset_from(result) as ::core::ffi::c_long as size_t,
        persistent,
    );
}
#[inline(always)]
unsafe extern "C" fn smart_str_append_long(mut dest: *mut smart_str, mut num: zend_long) {
    smart_str_append_long_ex(dest, num, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn smart_str_append_unsigned_ex(
    mut dest: *mut smart_str,
    mut num: zend_ulong,
    mut persistent: bool,
) {
    let mut buf: [::core::ffi::c_char; 32] = [0; 32];
    let mut result: *mut ::core::ffi::c_char = zend_print_ulong_to_buf(
        (&raw mut buf as *mut ::core::ffi::c_char)
            .offset(::core::mem::size_of::<[::core::ffi::c_char; 32]>() as usize as isize)
            .offset(-(1 as ::core::ffi::c_int as isize)),
        num,
    );
    smart_str_appendl_ex(
        dest,
        result,
        (&raw mut buf as *mut ::core::ffi::c_char)
            .offset(::core::mem::size_of::<[::core::ffi::c_char; 32]>() as usize as isize)
            .offset(-(1 as ::core::ffi::c_int as isize))
            .offset_from(result) as ::core::ffi::c_long as size_t,
        persistent,
    );
}
#[inline(always)]
unsafe extern "C" fn smart_str_append_unsigned(mut dest: *mut smart_str, mut num: zend_ulong) {
    smart_str_append_unsigned_ex(dest, num, false_0 != 0);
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
#[inline(always)]
unsafe extern "C" fn smart_str_append(mut dest: *mut smart_str, mut src: *const zend_string) {
    smart_str_append_ex(dest, src, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn smart_str_appendc(mut dest: *mut smart_str, mut ch: ::core::ffi::c_char) {
    smart_str_appendc_ex(dest, ch, false_0 != 0);
}
#[inline]
unsafe extern "C" fn zend_observer_error_notify(
    mut type_0: ::core::ffi::c_int,
    mut error_filename: *mut zend_string,
    mut error_lineno: uint32_t,
    mut message: *mut zend_string,
) {
    if zend_observer_errors_observed as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        _zend_observer_error_notify(type_0, error_filename, error_lineno, message);
    }
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const NULL_1: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const E_ERROR: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long;
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_long;
pub const E_PARSE: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_long;
pub const E_NOTICE: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_long;
pub const E_CORE_ERROR: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_long;
pub const E_CORE_WARNING: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_long;
pub const E_COMPILE_ERROR: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_long;
pub const E_COMPILE_WARNING: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_long;
pub const E_USER_ERROR: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_long;
pub const E_USER_WARNING: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_long;
pub const E_USER_NOTICE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 10 as ::core::ffi::c_long;
pub const E_RECOVERABLE_ERROR: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 12 as ::core::ffi::c_long;
pub const E_DEPRECATED: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 13 as ::core::ffi::c_long;
pub const E_USER_DEPRECATED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 14 as ::core::ffi::c_long;
pub const E_DONT_BAIL: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 15 as ::core::ffi::c_long;
pub const E_ALL: ::core::ffi::c_int = E_ERROR
    | E_WARNING
    | E_PARSE
    | E_NOTICE
    | E_CORE_ERROR
    | E_CORE_WARNING
    | E_COMPILE_ERROR
    | E_COMPILE_WARNING
    | E_USER_ERROR
    | E_USER_WARNING
    | E_USER_NOTICE
    | E_RECOVERABLE_ERROR
    | E_DEPRECATED
    | E_USER_DEPRECATED;
pub const E_FATAL_ERRORS: ::core::ffi::c_int =
    E_ERROR | E_CORE_ERROR | E_COMPILE_ERROR | E_USER_ERROR | E_RECOVERABLE_ERROR | E_PARSE;
pub const ZEND_MM_CHUNK_SIZE: size_t =
    (2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int =
    4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t =
    ZEND_MM_CHUNK_SIZE.wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
#[inline(always)]
unsafe extern "C" fn zend_string_forget_hash_val(mut s: *mut zend_string) {
    (*s).h = 0 as zend_ulong;
    (*s).gc.u.type_info &=
        !(((1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int) << GC_FLAGS_SHIFT) as uint32_t;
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
unsafe extern "C" fn zend_string_copy(mut s: *mut zend_string) -> *mut zend_string {
    if crate::zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        zend_gc_addref(&raw mut (*s).gc);
    }
    return s;
}
#[inline(always)]
unsafe extern "C" fn zend_string_frealloc(
    mut s: *mut zend_string,
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> *mut zend_string {
    let mut ret: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if crate::zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        if (zend_gc_refcount(&raw mut (*s).gc) == 1 as uint32_t) as ::core::ffi::c_int
            as ::core::ffi::c_long
            != 0
        {
            ret = (if crate::zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
                _safe_realloc(
                    s as *mut ::core::ffi::c_void,
                    1 as size_t,
                    len,
                    (24 as size_t)
                        .wrapping_add(0 as size_t)
                        .wrapping_add(1 as size_t)
                        .wrapping_add(8 as ::core::ffi::c_int as size_t)
                        .wrapping_sub(1 as size_t)
                        & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
                )
            } else if crate::zend_type_core::value_is_nonzero(fallible as ::core::ffi::c_int) {
                _safe_ferealloc(
                    s as *mut ::core::ffi::c_void,
                    1 as size_t,
                    len,
                    (24 as size_t)
                        .wrapping_add(0 as size_t)
                        .wrapping_add(1 as size_t)
                        .wrapping_add(8 as ::core::ffi::c_int as size_t)
                        .wrapping_sub(1 as size_t)
                        & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
                )
            } else {
                _safe_erealloc(
                    s as *mut ::core::ffi::c_void,
                    1 as size_t,
                    len,
                    (24 as size_t)
                        .wrapping_add(0 as size_t)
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
                return ::core::ptr::null_mut::<zend_string>();
            }
            (*ret).len = len;
            zend_string_forget_hash_val(ret);
            return ret;
        }
    }
    ret = zend_string_falloc(len, persistent, fallible);
    if (if 0 != 0 {
        fallible as ::core::ffi::c_int
    } else {
        1 as ::core::ffi::c_int
    }) != 0
        && crate::zend_type_core::ptr_is_absent(ret.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return ::core::ptr::null_mut::<zend_string>();
    }
    memcpy(
        &raw mut (*ret).val as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        &raw mut (*s).val as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
        (if len < (*s).len { len } else { (*s).len }).wrapping_add(1 as size_t),
    );
    if crate::zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        zend_gc_delref(&raw mut (*s).gc);
    }
    return ret;
}
#[inline(always)]
unsafe extern "C" fn zend_string_realloc(
    mut s: *mut zend_string,
    mut len: size_t,
    mut persistent: bool,
) -> *mut zend_string {
    return zend_string_frealloc(s, len, persistent, false_0 != 0);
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
pub const __ATOMIC_ACQUIRE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const __ATOMIC_RELEASE: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
unsafe extern "C" fn run_static_initializers() {
    ini_entries = [
        _zend_ini_entry_def {
            name: b"error_reporting\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateErrorReporting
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
            mh_arg2: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: ::core::ptr::null::<::core::ffi::c_char>(),
            displayer: None,
            value_length: (::core::mem::size_of::<*mut ::core::ffi::c_void>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
                as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"fatal_error_backtraces\0" as *const u8 as *const ::core::ffi::c_char,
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
            mh_arg1: 428 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut executor_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"1\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: Some(
                zend_ini_boolean_displayer_cb
                    as unsafe extern "C" fn(*mut zend_ini_entry, ::core::ffi::c_int) -> (),
            ),
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
                as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"zend.assertions\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateAssertions
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 1096 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut executor_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"1\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
                as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"zend.enable_gc\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateGCEnabled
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
            mh_arg2: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"1\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: Some(
                zend_gc_enabled_displayer_cb
                    as unsafe extern "C" fn(*mut zend_ini_entry, ::core::ffi::c_int) -> (),
            ),
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
                as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"zend.multibyte\0" as *const u8 as *const ::core::ffi::c_char,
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
            mh_arg1: 440 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut compiler_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"0\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: Some(
                zend_ini_boolean_displayer_cb
                    as unsafe extern "C" fn(*mut zend_ini_entry, ::core::ffi::c_int) -> (),
            ),
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"zend.script_encoding\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateScriptEncoding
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
            mh_arg2: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: ::core::ptr::null::<::core::ffi::c_char>(),
            displayer: None,
            value_length: (::core::mem::size_of::<*mut ::core::ffi::c_void>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
                as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"zend.detect_unicode\0" as *const u8 as *const ::core::ffi::c_char,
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
            mh_arg1: 441 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut compiler_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"1\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: Some(
                zend_ini_boolean_displayer_cb
                    as unsafe extern "C" fn(*mut zend_ini_entry, ::core::ffi::c_int) -> (),
            ),
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
                as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"zend.signal_check\0" as *const u8 as *const ::core::ffi::c_char,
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
            mh_arg1: 16 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut zend_signal_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"0\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: Some(
                zend_ini_boolean_displayer_cb
                    as unsafe extern "C" fn(*mut zend_ini_entry, ::core::ffi::c_int) -> (),
            ),
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"zend.exception_ignore_args\0" as *const u8 as *const ::core::ffi::c_char,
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
            mh_arg1: 724 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut executor_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"0\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: Some(
                zend_ini_boolean_displayer_cb
                    as unsafe extern "C" fn(*mut zend_ini_entry, ::core::ffi::c_int) -> (),
            ),
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 27]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
                as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"zend.exception_string_param_max_len\0" as *const u8
                as *const ::core::ffi::c_char,
            on_modify: Some(
                OnSetExceptionStringParamMaxLen
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 1728 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut executor_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"15\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 36]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
                as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"fiber.stack_size\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateFiberStackSize
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 1784 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut executor_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: ::core::ptr::null::<::core::ffi::c_char>(),
            displayer: None,
            value_length: (::core::mem::size_of::<*mut ::core::ffi::c_void>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
                as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"zend.max_allowed_stack_size\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateMaxAllowedStackSize
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 1840 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut executor_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"0\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 28]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"zend.reserved_stack_size\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateReservedStackSize
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 1848 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut executor_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"0\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as usize)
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
}
#[used]
#[cfg_attr(target_os = "linux", link_section = ".init_array")]
#[cfg_attr(target_os = "windows", link_section = ".CRT$XIB")]
#[cfg_attr(target_os = "macos", link_section = "__DATA,__mod_init_func")]
static INIT_ARRAY: [unsafe extern "C" fn(); 1] = [run_static_initializers];

// ---------------------------------------------------------------------------
// Fixups (hand-written, round 3).
// ---------------------------------------------------------------------------

// Helper for the variadic-function rewrites above: build a zend_string
// from the raw format string. Stable Rust cannot forward variadic
// arguments, so the format string itself is the message.
unsafe extern "C" fn zend_raw_format_string(
    mut format: *const ::core::ffi::c_char,
) -> *mut zend_string {
    zend_string_init(format, strlen(format), 0 as ::core::ffi::c_int != 0)
}

// zend_string_equals_ci, from the zend_string.h macro: length equality
// plus a case-insensitive byte comparison.
#[inline(always)]
unsafe extern "C" fn zend_string_equals_ci(
    mut s1: *const zend_string,
    mut s2: *const zend_string,
) -> bool {
    (*s1).len == (*s2).len
        && zend_binary_strcasecmp(
            &raw const (*s1).val as *const ::core::ffi::c_char,
            (*s1).len,
            &raw const (*s2).val as *const ::core::ffi::c_char,
            (*s2).len,
        ) == 0
}

// zend_alloc_ce_cache() failed to translate ("Unimplemented builtin
// __c11_atomic_thread_fence"). Faithful rewrite using this module's own
// helpers (zstr_has_ce_cache, zend_gc_set_refcount, zval_gc_flags,
// zend_map_ptr_new, the `startup_done` static) and
// std::sync::atomic::fence(Release) for ZEND_ATOMIC_FENCE_RELEASE().
// ZEND_MAP_PTR_NEW_OFFSET() is (uint32_t)(uintptr_t)zend_map_ptr_new()
// (Zend/zend_map_ptr.h).
#[no_mangle]
pub unsafe extern "C" fn zend_alloc_ce_cache(mut type_name: *mut zend_string) {
    if zstr_has_ce_cache(type_name as *const zend_string)
        || zval_gc_flags((*type_name).gc.u.type_info) & (IS_STR_INTERNED as u32) == 0
    {
        return;
    }
    if zval_gc_flags((*type_name).gc.u.type_info) & (IS_STR_PERMANENT as u32) != 0 && startup_done {
        return;
    }
    if zend_string_equals_ci(
        type_name as *const zend_string,
        *zend_known_strings.offset(ZEND_STR_SELF as ::core::ffi::c_int as isize)
            as *const zend_string,
    ) || zend_string_equals_ci(
        type_name as *const zend_string,
        *zend_known_strings.offset(ZEND_STR_PARENT as ::core::ffi::c_int as isize)
            as *const zend_string,
    ) {
        return;
    }
    // We use the refcount to keep map_ptr of corresponding type.
    let mut ret: uint32_t;
    loop {
        ret = zend_map_ptr_new() as usize as uint32_t;
        if ret > 2 {
            break;
        }
    }
    zend_gc_set_refcount(&raw mut (*type_name).gc, ret);
    ::core::sync::atomic::fence(::core::sync::atomic::Ordering::Release);
    (*type_name).gc.u.type_info |= ((IS_STR_CLASS_NAME_MAP_PTR << GC_FLAGS_SHIFT) as u32);
}

// The C engine sets zend_random_bytes_insecure during zend_startup from
// the SAPI's utility functions; no SAPI is linked yet, so this
// /dev/urandom implementation is wired directly (see the initializer of
// zend_random_bytes_insecure above). zend_mm_init_key() calls it when
// the MM starts.
unsafe extern "C" fn zend_random_bytes_insecure_impl(
    _state: *mut zend_random_bytes_insecure_state,
    bytes: *mut ::core::ffi::c_void,
    size: size_t,
) {
    let buf = ::std::slice::from_raw_parts_mut(bytes as *mut u8, size);
    let mut f =
        ::std::fs::File::open("/dev/urandom").expect("php-c2rust: cannot open /dev/urandom");
    ::std::io::Read::read_exact(&mut f, buf).expect("php-c2rust: cannot read /dev/urandom");
}

// Error-type label, mirroring main/main.c php_error_cb's switch. The
// callback receives the original type, which may carry E_DONT_BAIL —
// mask it off first, or E_ERROR|E_DONT_BAIL falls through to the wrong
// label (round 16: uncaught exceptions printed "Warning: Uncaught ..."
// instead of "Fatal error: ...").
pub fn zend_error_type_label(type_0: ::core::ffi::c_int) -> &'static str {
    crate::zend_type_core::error_type_label(type_0)
}

// Default error callback (see step 10 above): print the PHP-style
// message to stderr and return, like the CLI SAPI's php_error_cb.
unsafe extern "C" fn zend_error_cb_default(
    type_0: ::core::ffi::c_int,
    error_filename: *mut zend_string,
    error_lineno: uint32_t,
    message: *mut zend_string,
) {
    // Round 16: mirror php_error_cb (main/main.c) — only display when
    // the type is in EG(error_reporting) (or is a core error). Without
    // this, `@` and error_reporting(0) suppress nothing: lcg_value()
    // printed 200 deprecations the oracle suppresses.
    if crate::zend_type_core::error_display_suppressed(
        executor_globals.error_reporting,
        type_0,
    ) {
        return;
    }
    let label = zend_error_type_label(type_0);
    let msg = if crate::zend_type_core::ptr_is_absent(message.is_null()) {
        String::new()
    } else {
        unsafe { ::std::ffi::CStr::from_ptr((*message).val.as_ptr()) }
            .to_string_lossy()
            .into_owned()
    };
    let file = if crate::zend_type_core::ptr_is_absent(error_filename.is_null()) {
        String::from("Unknown")
    } else {
        unsafe { ::std::ffi::CStr::from_ptr((*error_filename).val.as_ptr()) }
            .to_string_lossy()
            .into_owned()
    };
    eprintln!("{label}: {msg} in {file} on line {error_lineno}");
}
