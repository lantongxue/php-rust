// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct _zend_ini_entry {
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
pub struct _zend_ini_parser_param {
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
    fn snprintf(
        __s: *mut ::core::ffi::c_char,
        __maxlen: size_t,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn write(__fd: ::core::ffi::c_int, __buf: *const ::core::ffi::c_void, __n: size_t) -> ssize_t;
    fn _exit(__status: ::core::ffi::c_int) -> !;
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
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn _zend_bailout(filename: *const ::core::ffi::c_char, lineno: uint32_t) -> !;
    fn zend_vspprintf(
        pbuf: *mut *mut ::core::ffi::c_char,
        max_len: size_t,
        format: *const ::core::ffi::c_char,
        ap: ::core::ffi::VaList,
    ) -> size_t;
    static mut zend_interrupt_function: Option<unsafe extern "C" fn(*mut zend_execute_data) -> ()>;
    static mut zend_on_timeout: Option<unsafe extern "C" fn(::core::ffi::c_int) -> ()>;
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
    static mut zend_compile_string: Option<
        unsafe extern "C" fn(
            *mut zend_string,
            *const ::core::ffi::c_char,
            zend_compile_position,
        ) -> *mut zend_op_array,
    >;
    fn zend_get_compiled_filename() -> *mut zend_string;
    fn zend_get_compiled_lineno() -> ::core::ffi::c_int;
    fn destroy_op_array(op_array: *mut zend_op_array);
    fn zend_destroy_static_vars(op_array: *mut zend_op_array);
    fn zend_cleanup_mutable_class_data(ce: *mut zend_class_entry);
    fn zend_cleanup_internal_class_data(ce: *mut zend_class_entry);
    fn zend_create_member_string(
        class_name: *mut zend_string,
        member_name: *mut zend_string,
    ) -> *mut zend_string;
    fn destroy_zend_class(zv: *mut zval);
    fn zend_is_compiling() -> bool;
    fn zend_get_class_fetch_type(name: *const zend_string) -> uint32_t;
    fn zend_lazy_objects_init(store: *mut zend_lazy_objects_store);
    fn zend_lazy_objects_destroy(store: *mut zend_lazy_objects_store);
    fn zend_ast_evaluate_ex(
        result: *mut zval,
        ast: *mut zend_ast,
        scope: *mut zend_class_entry,
        short_circuited_ptr: *mut bool,
        ctx: *mut zend_ast_evaluate_ctx,
    ) -> zend_result;
    static mut zend_flf_functions: *mut *mut zend_function;
    fn zend_release_fcall_info_cache(fcc: *mut zend_fcall_info_cache);
    fn zend_get_callable_name_ex(callable: *mut zval, object: *mut zend_object)
        -> *mut zend_string;
    fn zend_is_callable_ex(
        callable: *mut zval,
        object: *mut zend_object,
        check_flags: uint32_t,
        callable_name: *mut *mut zend_string,
        fcc: *mut zend_fcall_info_cache,
        error: *mut *mut ::core::ffi::c_char,
    ) -> bool;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree_112(_: *mut ::core::ffi::c_void);
    fn _efree_96(_: *mut ::core::ffi::c_void);
    fn _efree_48(_: *mut ::core::ffi::c_void);
    fn _efree_128(_: *mut ::core::ffi::c_void);
    fn _efree_160(_: *mut ::core::ffi::c_void);
    fn _efree_192(_: *mut ::core::ffi::c_void);
    fn _efree_56(_: *mut ::core::ffi::c_void);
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
    fn _efree_2048(_: *mut ::core::ffi::c_void);
    fn _efree_2560(_: *mut ::core::ffi::c_void);
    fn _efree_3072(_: *mut ::core::ffi::c_void);
    fn _efree_64(_: *mut ::core::ffi::c_void);
    fn _efree_80(_: *mut ::core::ffi::c_void);
    fn _efree_8(_: *mut ::core::ffi::c_void);
    fn _efree_16(_: *mut ::core::ffi::c_void);
    fn _efree_24(_: *mut ::core::ffi::c_void);
    fn _efree_32(_: *mut ::core::ffi::c_void);
    fn _efree_40(_: *mut ::core::ffi::c_void);
    fn _efree_large(_: *mut ::core::ffi::c_void, size: size_t);
    fn _efree_huge(_: *mut ::core::ffi::c_void, size: size_t);
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn is_zend_mm() -> bool;
    fn zend_handle_delayed_oom();
    fn zend_llist_apply(l: *mut zend_llist, func: llist_apply_func_t);
    fn zend_stream_shutdown();
    fn zend_signal(
        signo: ::core::ffi::c_int,
        handler: Option<unsafe extern "C" fn(::core::ffi::c_int) -> ()>,
    );
    fn zend_string_hash_func(str: *mut zend_string) -> zend_ulong;
    fn zend_hash_func(str: *const ::core::ffi::c_char, len: size_t) -> zend_ulong;
    fn zend_string_concat3(
        str1: *const ::core::ffi::c_char,
        str1_len: size_t,
        str2: *const ::core::ffi::c_char,
        str2_len: size_t,
        str3: *const ::core::ffi::c_char,
        str3_len: size_t,
    ) -> *mut zend_string;
    fn zend_string_equal_val(s1: *const zend_string, s2: *const zend_string) -> bool;
    fn zend_str_tolower_copy(
        dest: *mut ::core::ffi::c_char,
        source: *const ::core::ffi::c_char,
        length: size_t,
    ) -> *mut ::core::ffi::c_char;
    fn zend_string_tolower_ex(str: *mut zend_string, persistent: bool) -> *mut zend_string;
    fn __sigsetjmp(__env: *mut __jmp_buf_tag, __savemask: ::core::ffi::c_int)
        -> ::core::ffi::c_int;
    pub static mut compiler_globals: _zend_compiler_globals;
    pub static mut executor_globals: zend_executor_globals;
    fn zend_stack_init(stack: *mut zend_stack, size: ::core::ffi::c_int);
    fn zend_stack_destroy(stack: *mut zend_stack);
    fn zend_stack_clean(
        stack: *mut zend_stack,
        func: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
        free_elements: bool,
    );
    fn zend_init_func_execute_data(
        execute_data: *mut zend_execute_data,
        op_array: *mut zend_op_array,
        return_value: *mut zval,
    );
    fn zend_execute(op_array: *mut zend_op_array, return_value: *mut zval);
    fn zend_deprecated_function(fbc: *const zend_function);
    fn zend_param_must_be_ref(func: *const zend_function, arg_num: uint32_t);
    fn zend_vm_stack_init();
    fn zend_vm_stack_destroy();
    fn zend_vm_stack_extend(size: size_t) -> *mut ::core::ffi::c_void;
    fn zend_vm_stack_copy_call_frame(
        call: *mut zend_execute_data,
        passed_args: uint32_t,
        additional_args: uint32_t,
    ) -> *mut zend_execute_data;
    fn zend_free_extra_named_params(extra_named_params: *mut zend_array);
    fn zend_handle_named_arg(
        call_ptr: *mut *mut zend_execute_data,
        arg_name: *mut zend_string,
        arg_num_ptr: *mut uint32_t,
        cache_slot: *mut *mut ::core::ffi::c_void,
    ) -> *mut zval;
    fn zend_handle_undef_args(call: *mut zend_execute_data) -> zend_result;
    fn zend_objects_store_init(objects: *mut zend_objects_store, init_size: uint32_t);
    fn zend_objects_store_call_destructors(objects: *mut zend_objects_store);
    fn zend_objects_store_mark_destructed(objects: *mut zend_objects_store);
    fn zend_objects_store_free_object_storage(
        objects: *mut zend_objects_store,
        fast_shutdown: bool,
    );
    fn zend_objects_store_destroy(objects: *mut zend_objects_store);
    fn zend_objects_store_del(object: *mut zend_object);
    fn zend_fiber_init();
    fn zend_fiber_shutdown();
    fn gc_possible_root(ref_0: *mut zend_refcounted);
    fn zend_init_fpu();
    fn zend_shutdown_fpu();
    fn zend_get_constant_ex(
        name: *mut zend_string,
        scope: *mut zend_class_entry,
        flags: uint32_t,
    ) -> *mut zval;
    fn _zend_hash_init(
        ht: *mut HashTable,
        nSize: uint32_t,
        pDestructor: dtor_func_t,
        persistent: bool,
    );
    fn zend_hash_destroy(ht: *mut HashTable);
    fn zend_hash_real_init_mixed(ht: *mut HashTable);
    fn zend_hash_extend(ht: *mut HashTable, nSize: uint32_t, packed: bool);
    fn zend_hash_discard(ht: *mut HashTable, nNumUsed: uint32_t);
    fn zend_hash_update(ht: *mut HashTable, key: *mut zend_string, pData: *mut zval) -> *mut zval;
    fn zend_hash_update_ind(
        ht: *mut HashTable,
        key: *mut zend_string,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_add_new(ht: *mut HashTable, key: *mut zend_string, pData: *mut zval) -> *mut zval;
    fn zend_hash_str_update(
        ht: *mut HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_str_update_ind(
        ht: *mut HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_index_add_empty_element(ht: *mut HashTable, h: zend_ulong) -> *mut zval;
    fn zend_hash_add_empty_element(ht: *mut HashTable, key: *mut zend_string) -> *mut zval;
    fn zend_hash_graceful_reverse_destroy(ht: *mut HashTable);
    fn zend_hash_reverse_apply(ht: *mut HashTable, apply_func: apply_func_t);
    fn zend_hash_del(ht: *mut HashTable, key: *mut zend_string) -> zend_result;
    fn zend_hash_del_ind(ht: *mut HashTable, key: *mut zend_string) -> zend_result;
    fn zend_hash_find(ht: *const HashTable, key: *mut zend_string) -> *mut zval;
    fn zend_hash_find_known_hash(ht: *const HashTable, key: *const zend_string) -> *mut zval;
    fn _zend_new_array_0() -> *mut HashTable;
    fn _zend_new_array(size: uint32_t) -> *mut HashTable;
    fn zend_array_destroy(ht: *mut HashTable);
    fn zend_close_rsrc_list(ht: *mut HashTable);
    static mut zend_extensions: zend_llist;
    static mut zend_observer_fcall_op_array_extension: ::core::ffi::c_int;
    fn zend_observer_fcall_begin(execute_data: *mut zend_execute_data);
    fn zend_observer_fcall_end_prechecked(
        execute_data: *mut zend_execute_data,
        return_value: *mut zval,
    );
    fn rc_dtor_func(p: *mut zend_refcounted);
    fn zval_copy_ctor_func(zvalue: *mut zval);
    fn zval_ptr_dtor(zval_ptr: *mut zval);
    fn zend_weakrefs_init();
    fn zend_weakrefs_shutdown();
    fn zend_exception_save();
    fn zend_exception_restore();
    fn zend_throw_exception_internal(exception: *mut zend_object);
    fn zend_exception_error(
        exception: *mut zend_object,
        severity: ::core::ffi::c_int,
    ) -> zend_result;
    fn zend_exception_uncaught_error(prefix: *const ::core::ffi::c_char, ...) -> !;
    fn setitimer(
        __which: __itimer_which_t,
        __new: *const itimerval,
        __old: *mut itimerval,
    ) -> ::core::ffi::c_int;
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
pub type __gnuc_va_list = __builtin_va_list;
pub type __uint8_t = u8;
pub type __uint16_t = u16;
pub type __int32_t = i32;
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __uint64_t = u64;
pub type __time_t = ::core::ffi::c_long;
pub type __suseconds_t = ::core::ffi::c_long;
pub type __ssize_t = ::core::ffi::c_long;
pub type __intptr_t = ::core::ffi::c_long;
pub type va_list = __gnuc_va_list;
pub type ssize_t = __ssize_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __sigset_t {
    pub __val: [::core::ffi::c_ulong; 16],
}
pub type intptr_t = __intptr_t;
pub type int32_t = __int32_t;
pub type int64_t = __int64_t;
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
pub type llist_apply_func_t = Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>;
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
pub type apply_func_t = Option<unsafe extern "C" fn(*mut zval) -> ::core::ffi::c_int>;
pub type _zend_ast_kind = ::core::ffi::c_uint;
pub const ZEND_AST_PARAM: _zend_ast_kind = 1536;
pub const ZEND_AST_PROP_ELEM: _zend_ast_kind = 1027;
pub const ZEND_AST_ENUM_CASE: _zend_ast_kind = 1026;
pub const ZEND_AST_FOREACH: _zend_ast_kind = 1025;
pub const ZEND_AST_FOR: _zend_ast_kind = 1024;
pub const ZEND_AST_CONST_ENUM_INIT: _zend_ast_kind = 777;
pub const ZEND_AST_CLASS_CONST_GROUP: _zend_ast_kind = 776;
pub const ZEND_AST_CONST_ELEM: _zend_ast_kind = 775;
pub const ZEND_AST_PROP_GROUP: _zend_ast_kind = 774;
pub const ZEND_AST_CATCH: _zend_ast_kind = 773;
pub const ZEND_AST_TRY: _zend_ast_kind = 772;
pub const ZEND_AST_CONDITIONAL: _zend_ast_kind = 771;
pub const ZEND_AST_STATIC_CALL: _zend_ast_kind = 770;
pub const ZEND_AST_NULLSAFE_METHOD_CALL: _zend_ast_kind = 769;
pub const ZEND_AST_METHOD_CALL: _zend_ast_kind = 768;
pub const ZEND_AST_PIPE: _zend_ast_kind = 551;
pub const ZEND_AST_PARENT_PROPERTY_HOOK_CALL: _zend_ast_kind = 550;
pub const ZEND_AST_NAMED_ARG: _zend_ast_kind = 549;
pub const ZEND_AST_MATCH_ARM: _zend_ast_kind = 548;
pub const ZEND_AST_MATCH: _zend_ast_kind = 547;
pub const ZEND_AST_ATTRIBUTE: _zend_ast_kind = 546;
pub const ZEND_AST_GROUP_USE: _zend_ast_kind = 545;
pub const ZEND_AST_TRAIT_ALIAS: _zend_ast_kind = 544;
pub const ZEND_AST_USE_ELEM: _zend_ast_kind = 543;
pub const ZEND_AST_NAMESPACE: _zend_ast_kind = 542;
pub const ZEND_AST_METHOD_REFERENCE: _zend_ast_kind = 541;
pub const ZEND_AST_TRAIT_PRECEDENCE: _zend_ast_kind = 540;
pub const ZEND_AST_USE_TRAIT: _zend_ast_kind = 539;
pub const ZEND_AST_DECLARE: _zend_ast_kind = 538;
pub const ZEND_AST_SWITCH_CASE: _zend_ast_kind = 537;
pub const ZEND_AST_SWITCH: _zend_ast_kind = 536;
pub const ZEND_AST_IF_ELEM: _zend_ast_kind = 535;
pub const ZEND_AST_DO_WHILE: _zend_ast_kind = 534;
pub const ZEND_AST_WHILE: _zend_ast_kind = 533;
pub const ZEND_AST_STATIC: _zend_ast_kind = 532;
pub const ZEND_AST_ASSIGN_COALESCE: _zend_ast_kind = 531;
pub const ZEND_AST_COALESCE: _zend_ast_kind = 530;
pub const ZEND_AST_YIELD: _zend_ast_kind = 529;
pub const ZEND_AST_INSTANCEOF: _zend_ast_kind = 528;
pub const ZEND_AST_NEW: _zend_ast_kind = 527;
pub const ZEND_AST_ARRAY_ELEM: _zend_ast_kind = 526;
pub const ZEND_AST_OR: _zend_ast_kind = 525;
pub const ZEND_AST_AND: _zend_ast_kind = 524;
pub const ZEND_AST_GREATER_EQUAL: _zend_ast_kind = 523;
pub const ZEND_AST_GREATER: _zend_ast_kind = 522;
pub const ZEND_AST_BINARY_OP: _zend_ast_kind = 521;
pub const ZEND_AST_ASSIGN_OP: _zend_ast_kind = 520;
pub const ZEND_AST_ASSIGN_REF: _zend_ast_kind = 519;
pub const ZEND_AST_ASSIGN: _zend_ast_kind = 518;
pub const ZEND_AST_CLASS_CONST: _zend_ast_kind = 517;
pub const ZEND_AST_CALL: _zend_ast_kind = 516;
pub const ZEND_AST_STATIC_PROP: _zend_ast_kind = 515;
pub const ZEND_AST_NULLSAFE_PROP: _zend_ast_kind = 514;
pub const ZEND_AST_PROP: _zend_ast_kind = 513;
pub const ZEND_AST_DIM: _zend_ast_kind = 512;
pub const ZEND_AST_PROPERTY_HOOK_SHORT_BODY: _zend_ast_kind = 287;
pub const ZEND_AST_CONTINUE: _zend_ast_kind = 286;
pub const ZEND_AST_BREAK: _zend_ast_kind = 285;
pub const ZEND_AST_GOTO: _zend_ast_kind = 284;
pub const ZEND_AST_THROW: _zend_ast_kind = 283;
pub const ZEND_AST_ECHO: _zend_ast_kind = 282;
pub const ZEND_AST_HALT_COMPILER: _zend_ast_kind = 281;
pub const ZEND_AST_REF: _zend_ast_kind = 280;
pub const ZEND_AST_LABEL: _zend_ast_kind = 279;
pub const ZEND_AST_RETURN: _zend_ast_kind = 278;
pub const ZEND_AST_UNSET: _zend_ast_kind = 277;
pub const ZEND_AST_GLOBAL: _zend_ast_kind = 276;
pub const ZEND_AST_CLASS_NAME: _zend_ast_kind = 275;
pub const ZEND_AST_YIELD_FROM: _zend_ast_kind = 274;
pub const ZEND_AST_POST_DEC: _zend_ast_kind = 273;
pub const ZEND_AST_POST_INC: _zend_ast_kind = 272;
pub const ZEND_AST_PRE_DEC: _zend_ast_kind = 271;
pub const ZEND_AST_PRE_INC: _zend_ast_kind = 270;
pub const ZEND_AST_UNARY_OP: _zend_ast_kind = 269;
pub const ZEND_AST_INCLUDE_OR_EVAL: _zend_ast_kind = 268;
pub const ZEND_AST_PRINT: _zend_ast_kind = 267;
pub const ZEND_AST_SHELL_EXEC: _zend_ast_kind = 266;
pub const ZEND_AST_SILENCE: _zend_ast_kind = 265;
pub const ZEND_AST_ISSET: _zend_ast_kind = 264;
pub const ZEND_AST_EMPTY: _zend_ast_kind = 263;
pub const ZEND_AST_CAST_VOID: _zend_ast_kind = 262;
pub const ZEND_AST_CAST: _zend_ast_kind = 261;
pub const ZEND_AST_UNARY_MINUS: _zend_ast_kind = 260;
pub const ZEND_AST_UNARY_PLUS: _zend_ast_kind = 259;
pub const ZEND_AST_UNPACK: _zend_ast_kind = 258;
pub const ZEND_AST_CONST: _zend_ast_kind = 257;
pub const ZEND_AST_VAR: _zend_ast_kind = 256;
pub const ZEND_AST_CALLABLE_CONVERT: _zend_ast_kind = 3;
pub const ZEND_AST_CONSTANT_CLASS: _zend_ast_kind = 2;
pub const ZEND_AST_TYPE: _zend_ast_kind = 1;
pub const ZEND_AST_MAGIC_CONST: _zend_ast_kind = 0;
pub const ZEND_AST_MODIFIER_LIST: _zend_ast_kind = 149;
pub const ZEND_AST_MATCH_ARM_LIST: _zend_ast_kind = 148;
pub const ZEND_AST_ATTRIBUTE_GROUP: _zend_ast_kind = 147;
pub const ZEND_AST_ATTRIBUTE_LIST: _zend_ast_kind = 146;
pub const ZEND_AST_TYPE_INTERSECTION: _zend_ast_kind = 145;
pub const ZEND_AST_TYPE_UNION: _zend_ast_kind = 144;
pub const ZEND_AST_USE: _zend_ast_kind = 143;
pub const ZEND_AST_TRAIT_ADAPTATIONS: _zend_ast_kind = 142;
pub const ZEND_AST_NAME_LIST: _zend_ast_kind = 141;
pub const ZEND_AST_CLASS_CONST_DECL: _zend_ast_kind = 140;
pub const ZEND_AST_CONST_DECL: _zend_ast_kind = 139;
pub const ZEND_AST_PROP_DECL: _zend_ast_kind = 138;
pub const ZEND_AST_CLOSURE_USES: _zend_ast_kind = 137;
pub const ZEND_AST_PARAM_LIST: _zend_ast_kind = 136;
pub const ZEND_AST_CATCH_LIST: _zend_ast_kind = 135;
pub const ZEND_AST_SWITCH_LIST: _zend_ast_kind = 134;
pub const ZEND_AST_IF: _zend_ast_kind = 133;
pub const ZEND_AST_STMT_LIST: _zend_ast_kind = 132;
pub const ZEND_AST_EXPR_LIST: _zend_ast_kind = 131;
pub const ZEND_AST_ENCAPS_LIST: _zend_ast_kind = 130;
pub const ZEND_AST_ARRAY: _zend_ast_kind = 129;
pub const ZEND_AST_ARG_LIST: _zend_ast_kind = 128;
pub const ZEND_AST_PROPERTY_HOOK: _zend_ast_kind = 73;
pub const ZEND_AST_ARROW_FUNC: _zend_ast_kind = 72;
pub const ZEND_AST_CLASS: _zend_ast_kind = 71;
pub const ZEND_AST_METHOD: _zend_ast_kind = 70;
pub const ZEND_AST_CLOSURE: _zend_ast_kind = 69;
pub const ZEND_AST_FUNC_DECL: _zend_ast_kind = 68;
pub const ZEND_AST_ZNODE: _zend_ast_kind = 67;
pub const ZEND_AST_OP_ARRAY: _zend_ast_kind = 66;
pub const ZEND_AST_CONSTANT: _zend_ast_kind = 65;
pub const ZEND_AST_ZVAL: _zend_ast_kind = 64;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_ast_zval {
    pub kind: zend_ast_kind,
    pub attr: zend_ast_attr,
    pub val: zval,
}
pub type zend_ast_zval = _zend_ast_zval;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct zend_ast_evaluate_ctx {
    pub had_side_effects: bool,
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
pub type zend_ini_entry = _zend_ini_entry;
pub type zend_executor_globals = _zend_executor_globals;
pub type _zend_compile_position = ::core::ffi::c_uint;
pub const ZEND_COMPILE_POSITION_AFTER_OPEN_TAG: _zend_compile_position = 2;
pub const ZEND_COMPILE_POSITION_AT_OPEN_TAG: _zend_compile_position = 1;
pub const ZEND_COMPILE_POSITION_AT_SHEBANG: _zend_compile_position = 0;
pub type zend_compile_position = _zend_compile_position;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_constant {
    pub value: zval,
    pub name: *mut zend_string,
    pub filename: *mut zend_string,
    pub attributes: *mut HashTable,
}
pub type zend_constant = _zend_constant;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct itimerval {
    pub it_interval: timeval,
    pub it_value: timeval,
}
pub type __itimer_which_t = __itimer_which;
pub type __itimer_which = ::core::ffi::c_uint;
pub const ITIMER_PROF: __itimer_which = 2;
pub const ITIMER_VIRTUAL: __itimer_which = 1;
pub const ITIMER_REAL: __itimer_which = 0;
#[inline(always)]
unsafe extern "C" fn zend_atomic_bool_exchange_ex(
    mut obj: *mut zend_atomic_bool,
    mut desired: bool,
) -> bool {
    // Stable equivalent of core::intrinsics::atomic_xchg_seqcst
    // (nightly-only); AtomicBool::from_ptr is stable since 1.83.
    return ::core::sync::atomic::AtomicBool::from_ptr(&raw mut (*obj).value)
        .swap(desired, ::core::sync::atomic::Ordering::SeqCst);
}
#[inline(always)]
unsafe extern "C" fn zend_atomic_bool_load_ex(mut obj: *const zend_atomic_bool) -> bool {
    // Stable equivalent of core::intrinsics::atomic_load_seqcst
    // (nightly-only); AtomicBool::from_ptr is stable since 1.83.
    return ::core::sync::atomic::AtomicBool::from_ptr(
        &raw mut (*(obj as *mut zend_atomic_bool)).value as *mut bool,
    )
    .load(::core::sync::atomic::Ordering::SeqCst);
}
#[inline(always)]
unsafe extern "C" fn zend_atomic_bool_store_ex(mut obj: *mut zend_atomic_bool, mut desired: bool) {
    // Stable equivalent of core::intrinsics::atomic_store_seqcst
    // (nightly-only); AtomicBool::from_ptr is stable since 1.83.
    ::core::sync::atomic::AtomicBool::from_ptr(&raw mut (*obj).value)
        .store(desired, ::core::sync::atomic::Ordering::SeqCst);
}
#[inline(always)]
unsafe extern "C" fn zend_atomic_load_acquire_32(mut ptr: *const uint32_t) -> uint32_t {
    // Stable equivalent of core::intrinsics::atomic_load_acquire
    // (nightly-only); AtomicU32::from_ptr is stable since 1.83.
    return ::core::sync::atomic::AtomicU32::from_ptr(ptr as *mut u32)
        .load(::core::sync::atomic::Ordering::Acquire);
}
pub const HT_MIN_SIZE: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const IS_UNDEF: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_OBJECT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const IS_REFERENCE: ::core::ffi::c_int = 10;
pub const IS_CONSTANT_AST: ::core::ffi::c_int = 11 as ::core::ffi::c_int;
pub const IS_INDIRECT: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
pub const _IS_ERROR: ::core::ffi::c_int = 15 as ::core::ffi::c_int;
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
pub const IS_OBJECT_EX: ::core::ffi::c_int = IS_OBJECT
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT
    | IS_TYPE_COLLECTABLE << Z_TYPE_FLAGS_SHIFT;
pub const IS_REFERENCE_EX: ::core::ffi::c_int = IS_REFERENCE
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT
    | IS_TYPE_COLLECTABLE << Z_TYPE_FLAGS_SHIFT;
pub const IS_STR_CLASS_NAME_MAP_PTR: ::core::ffi::c_int = GC_PROTECTED;
pub const IS_STR_INTERNED: ::core::ffi::c_int = GC_IMMUTABLE;
pub const IS_STR_PERSISTENT: ::core::ffi::c_int = GC_PERSISTENT;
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
pub const ZEND_ACC_STATIC: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int;
pub const ZEND_ACC_IMMUTABLE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int;
pub const ZEND_HAS_STATIC_IN_METHODS: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 14 as ::core::ffi::c_int;
pub const ZEND_ACC_NEARLY_LINKED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 20 as ::core::ffi::c_int;
pub const ZEND_ACC_CALL_VIA_TRAMPOLINE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 18 as ::core::ffi::c_int;
pub const ZEND_ACC_FAKE_CLOSURE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int;
pub const ZEND_ACC_USER_ARG_INFO: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 26 as ::core::ffi::c_int;
pub const ZEND_PROPERTY_HOOK_COUNT: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const ZEND_CALL_HAS_THIS: ::core::ffi::c_int = IS_OBJECT_EX;
pub const ZEND_CALL_FUNCTION: ::core::ffi::c_int =
    (0 as ::core::ffi::c_int) << 16 as ::core::ffi::c_int;
pub const ZEND_CALL_TOP: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 17 as ::core::ffi::c_int;
pub const ZEND_CALL_ALLOCATED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 18 as ::core::ffi::c_int;
pub const ZEND_CALL_HAS_SYMBOL_TABLE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 20 as ::core::ffi::c_int;
pub const ZEND_CALL_CLOSURE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int;
pub const ZEND_CALL_FAKE_CLOSURE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int;
pub const ZEND_CALL_DYNAMIC: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int;
pub const ZEND_CALL_HAS_EXTRA_NAMED_PARAMS: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 27 as ::core::ffi::c_int;
pub const ZEND_CALL_TOP_FUNCTION: ::core::ffi::c_int = ZEND_CALL_TOP | ZEND_CALL_FUNCTION;
pub const ZEND_CALL_FRAME_SLOT: ::core::ffi::c_int =
    (::core::mem::size_of::<zend_execute_data>() as usize)
        .wrapping_add(::core::mem::size_of::<zval>() as usize)
        .wrapping_sub(1 as usize)
        .wrapping_div(::core::mem::size_of::<zval>() as usize) as ::core::ffi::c_int;
pub const ZEND_FETCH_CLASS_SELF: uint32_t = 1 as uint32_t;
pub const ZEND_FETCH_CLASS_PARENT: uint32_t = 2 as uint32_t;
pub const ZEND_FETCH_CLASS_STATIC: uint32_t = 3 as uint32_t;
pub const ZEND_FETCH_CLASS_AUTO: uint32_t = 4 as uint32_t;
pub const ZEND_FETCH_CLASS_INTERFACE: ::core::ffi::c_int = 5 as ::core::ffi::c_int;
pub const ZEND_FETCH_CLASS_TRAIT: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const ZEND_FETCH_CLASS_MASK: ::core::ffi::c_int = 0xf as ::core::ffi::c_int;
pub const ZEND_FETCH_CLASS_NO_AUTOLOAD: ::core::ffi::c_int = 0x80 as ::core::ffi::c_int;
pub const ZEND_FETCH_CLASS_SILENT: ::core::ffi::c_int = 0x100 as ::core::ffi::c_int;
pub const ZEND_FETCH_CLASS_EXCEPTION: ::core::ffi::c_int = 0x200 as ::core::ffi::c_int;
pub const ZEND_FETCH_CLASS_ALLOW_UNLINKED: ::core::ffi::c_int = 0x400 as ::core::ffi::c_int;
pub const ZEND_FETCH_CLASS_ALLOW_NEARLY_LINKED: ::core::ffi::c_int = 0x800 as ::core::ffi::c_int;
pub const ZEND_INTERNAL_FUNCTION: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_USER_FUNCTION: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const ZEND_INTERNAL_CLASS: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_USER_CLASS: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const ZEND_SEND_BY_REF: ::core::ffi::c_uint = 1 as ::core::ffi::c_uint;
pub const ZEND_SEND_PREFER_REF: ::core::ffi::c_uint = 2 as ::core::ffi::c_uint;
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
pub const ZEND_COMPILE_DEFAULT_FOR_EVAL: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_ast_get_constant_name(mut ast: *mut zend_ast) -> *mut zend_string {
    return (*(ast as *mut zend_ast_zval)).val.value.str_0 as *mut zend_string;
}
pub const ZEND_HANDLE_EXCEPTION: ::core::ffi::c_int = 149 as ::core::ffi::c_int;
pub const ZEND_FRAMELESS_ICALL_0: ::core::ffi::c_int = 204 as ::core::ffi::c_int;
pub const ZEND_FRAMELESS_ICALL_3: ::core::ffi::c_int = 207 as ::core::ffi::c_int;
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
        & ((1 as ::core::ffi::c_int) << 18 as ::core::ffi::c_int) as uint32_t
        != 0) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        func = (if 0 != 0 {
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
            } else if ::core::mem::size_of::<zend_function>() as usize <= ZEND_MM_MAX_LARGE_SIZE {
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
unsafe extern "C" fn zend_string_tolower(mut str: *mut zend_string) -> *mut zend_string {
    return zend_string_tolower_ex(str, false_0 != 0);
}
pub const SYMTABLE_CACHE_SIZE: ::core::ffi::c_int = 32 as ::core::ffi::c_int;
pub const EG_FLAGS_INITIAL: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const EG_FLAGS_IN_RESOURCE_SHUTDOWN: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_vm_init_call_frame(
    mut call: *mut zend_execute_data,
    mut call_info: uint32_t,
    mut func: *mut zend_function,
    mut num_args: uint32_t,
    mut object_or_called_scope: *mut ::core::ffi::c_void,
) {
    (*call).func = func;
    (*call).This.value.ptr = object_or_called_scope;
    (*call).This.u1.type_info = call_info;
    (*call).This.u2.num_args = num_args;
}
#[inline(always)]
unsafe extern "C" fn zend_vm_stack_push_call_frame_ex(
    mut used_stack: uint32_t,
    mut call_info: uint32_t,
    mut func: *mut zend_function,
    mut num_args: uint32_t,
    mut object_or_called_scope: *mut ::core::ffi::c_void,
) -> *mut zend_execute_data {
    let mut call: *mut zend_execute_data = executor_globals.vm_stack_top as *mut zend_execute_data;
    if crate::zend_type_core::vm_stack_extend_needed(
        used_stack,
        (executor_globals.vm_stack_end as *mut ::core::ffi::c_char)
            .offset_from(call as *mut ::core::ffi::c_char)
            as uint32_t,
    ) {
        call = zend_vm_stack_extend(used_stack as size_t) as *mut zend_execute_data;
        zend_vm_init_call_frame(
            call,
            call_info | ZEND_CALL_ALLOCATED as uint32_t,
            func,
            num_args,
            object_or_called_scope,
        );
        return call;
    } else {
        executor_globals.vm_stack_top =
            (call as *mut ::core::ffi::c_char).offset(used_stack as isize) as *mut zval;
        zend_vm_init_call_frame(call, call_info, func, num_args, object_or_called_scope);
        return call;
    };
}
#[inline(always)]
unsafe extern "C" fn zend_vm_calc_used_stack(
    mut num_args: uint32_t,
    mut func: *mut zend_function,
) -> uint32_t {
    let mut used_stack: uint32_t =
        crate::zend_type_core::vm_calc_used_slots(
            ZEND_CALL_FRAME_SLOT as uint32_t,
            num_args,
            (*func).common.T,
            (*func).type_0 as ::core::ffi::c_int,
            if crate::zend_type_core::value_is_not_one((*func).type_0 as ::core::ffi::c_int) {
                (*func).op_array.last_var as uint32_t
            } else {
                0 as uint32_t
            },
            if crate::zend_type_core::value_is_not_one((*func).type_0 as ::core::ffi::c_int) {
                (*func).op_array.num_args
            } else {
                0 as uint32_t
            },
        );
    return (used_stack as usize).wrapping_mul(::core::mem::size_of::<zval>() as usize) as uint32_t;
}
#[inline(always)]
unsafe extern "C" fn zend_vm_stack_push_call_frame(
    mut call_info: uint32_t,
    mut func: *mut zend_function,
    mut num_args: uint32_t,
    mut object_or_called_scope: *mut ::core::ffi::c_void,
) -> *mut zend_execute_data {
    let mut used_stack: uint32_t = zend_vm_calc_used_stack(num_args, func);
    return zend_vm_stack_push_call_frame_ex(
        used_stack,
        call_info,
        func,
        num_args,
        object_or_called_scope,
    );
}
#[inline(always)]
unsafe extern "C" fn zend_vm_stack_free_args(mut call: *mut zend_execute_data) {
    let mut num_args: uint32_t = (*call).This.u2.num_args;
    if crate::zend_type_core::vm_free_args_applies(
        num_args,
    ) {
        let mut p: *mut zval = (call as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (1 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        loop {
            zval_ptr_dtor_nogc(p as *mut zval);
            p = p.offset(1);
            num_args = num_args.wrapping_sub(1);
            if !(crate::zend_type_core::value_is_nonzero(num_args)) {
                break;
            }
        }
    }
}
#[inline(always)]
unsafe extern "C" fn zend_vm_stack_free_call_frame_ex(
    mut call_info: uint32_t,
    mut call: *mut zend_execute_data,
) {
    if crate::zend_type_core::vm_frame_allocated(
        call_info,
    ) {
        let mut p: zend_vm_stack = executor_globals.vm_stack;
        let mut prev: zend_vm_stack = (*p).prev;
        executor_globals.vm_stack_top = (*prev).top;
        executor_globals.vm_stack_end = (*prev).end;
        executor_globals.vm_stack = prev;
        _efree(p as *mut ::core::ffi::c_void);
    } else {
        executor_globals.vm_stack_top = call as *mut zval;
    };
}
#[inline(always)]
unsafe extern "C" fn zend_vm_stack_free_call_frame(mut call: *mut zend_execute_data) {
    zend_vm_stack_free_call_frame_ex((*call).This.u1.type_info, call);
}
#[inline(always)]
unsafe extern "C" fn zend_vm_stack_extend_call_frame(
    mut call: *mut *mut zend_execute_data,
    mut passed_args: uint32_t,
    mut additional_args: uint32_t,
) {
    if crate::zend_type_core::vm_extend_frame_fits(
        executor_globals
            .vm_stack_end
            .offset_from(executor_globals.vm_stack_top)
            as uint32_t,
        additional_args,
    ) {
        executor_globals.vm_stack_top = executor_globals
            .vm_stack_top
            .offset(additional_args as isize);
    } else {
        *call = zend_vm_stack_copy_call_frame(*call, passed_args, additional_args);
    };
}
#[inline(always)]
unsafe extern "C" fn zend_active_function() -> *mut zend_function {
    let mut func: *mut zend_function = (*executor_globals.current_execute_data).func;
    if !crate::zend_type_core::active_function_internal(
        (*func).type_0 as ::core::ffi::c_int,
    ) {
        return zend_active_function_ex(
            executor_globals.current_execute_data as *mut zend_execute_data,
        );
    } else {
        return func;
    };
}
#[inline(always)]
unsafe extern "C" fn zend_object_release(mut obj: *mut zend_object) {
    if crate::zend_type_core::object_release_destroy(
        zend_gc_delref(&raw mut (*obj).gc),
    ) {
        zend_objects_store_del(obj);
    } else if crate::zend_type_core::gc_possible_root_applies(
        (*(obj as *mut zend_refcounted)).gc.u.type_info,
    ) {
        gc_possible_root(obj as *mut zend_refcounted);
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
    if crate::zend_type_core::gc_possible_root_applies(
        (*ref_0).gc.u.type_info,
    ) {
        gc_possible_root(ref_0);
    }
}
pub const CONST_PERSISTENT: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const HASH_FLAG_PACKED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
pub const HASH_FLAG_STATIC_KEYS: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int;
pub const ZEND_HASH_APPLY_KEEP: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZEND_HASH_APPLY_REMOVE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_hash_num_elements(mut ht: *const HashTable) -> uint32_t {
    return (*ht).nNumOfElements;
}
#[inline(always)]
unsafe extern "C" fn zend_array_release(mut array: *mut zend_array) {
    if crate::zend_type_core::array_release_applies(
        zval_gc_flags((*array).gc.u.type_info),
    ) {
        if crate::zend_type_core::object_release_destroy(
            zend_gc_delref(&raw mut (*array).gc),
        ) {
            zend_array_destroy(array as *mut HashTable);
        }
    }
}
#[inline(always)]
unsafe extern "C" fn zend_hash_release(mut array: *mut zend_array) {
    if crate::zend_type_core::array_release_applies(
        zval_gc_flags((*array).gc.u.type_info),
    ) {
        if crate::zend_type_core::object_release_destroy(
            zend_gc_delref(&raw mut (*array).gc),
        ) {
            zend_hash_destroy(array as *mut HashTable);
            if crate::zend_type_core::hash_release_persistent(
                zval_gc_flags((*array).gc.u.type_info),
            ) {
                free(array as *mut ::core::ffi::c_void);
            } else {
                _efree(array as *mut ::core::ffi::c_void);
            };
        }
    }
}
#[inline(always)]
unsafe extern "C" fn _zend_hash_append_ind(
    mut ht: *mut HashTable,
    mut key: *mut zend_string,
    mut ptr: *mut zval,
) {
    let fresh0 = (*ht).nNumUsed;
    (*ht).nNumUsed = (*ht).nNumUsed.wrapping_add(1);
    let mut idx: uint32_t = fresh0;
    let mut nIndex: uint32_t = 0;
    let mut p: *mut Bucket = (*ht).c2rust_unnamed.arData.offset(idx as isize);
    (*p).val.value.zv = ptr;
    (*p).val.u1.type_info = IS_INDIRECT as uint32_t;
    if crate::zend_type_core::flags_are_clear(zval_gc_flags((*key).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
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
}
#[no_mangle]
pub static mut zend_execute_ex: Option<unsafe extern "C" fn(*mut zend_execute_data) -> ()> = None;
#[no_mangle]
pub static mut zend_execute_internal: Option<
    unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
> = None;
#[no_mangle]
pub static mut zend_autoload: Option<
    unsafe extern "C" fn(*mut zend_string, *mut zend_string) -> *mut zend_class_entry,
> = None;
unsafe extern "C" fn zend_extension_activator(mut extension: *mut zend_extension) {
    if (*extension).activate.is_some() {
        (*extension).activate.expect("non-null function pointer")();
    }
}
unsafe extern "C" fn zend_extension_deactivator(mut extension: *mut zend_extension) {
    if (*extension).deactivate.is_some() {
        (*extension).deactivate.expect("non-null function pointer")();
    }
}
unsafe extern "C" fn clean_non_persistent_constant_full(mut zv: *mut zval) -> ::core::ffi::c_int {
    let mut c: *mut zend_constant = (*zv).value.ptr as *mut zend_constant;
    return crate::zend_type_core::clean_constant_keep(
        (*c).value.u2.constant_flags,
    );
}
unsafe extern "C" fn clean_non_persistent_function_full(mut zv: *mut zval) -> ::core::ffi::c_int {
    let mut function: *mut zend_function = (*zv).value.ptr as *mut zend_function;
    return crate::zend_type_core::clean_function_keep(
        (*function).type_0 as ::core::ffi::c_int,
    );
}
unsafe extern "C" fn clean_non_persistent_class_full(mut zv: *mut zval) -> ::core::ffi::c_int {
    let mut ce: *mut zend_class_entry = (*zv).value.ptr as *mut zend_class_entry;
    return crate::zend_type_core::clean_class_keep(
        (*ce).type_0 as ::core::ffi::c_int,
    );
}
#[no_mangle]
pub unsafe extern "C" fn init_executor() {
    zend_init_fpu();
    executor_globals.uninitialized_zval.u1.type_info = IS_NULL as uint32_t;
    executor_globals.error_zval.u1.type_info = _IS_ERROR as uint32_t;
    executor_globals.last_fatal_error_backtrace.u1.type_info = IS_UNDEF as uint32_t;
    executor_globals.symtable_cache_ptr =
        &raw mut executor_globals.symtable_cache as *mut *mut zend_array;
    executor_globals.symtable_cache_limit = (&raw mut executor_globals.symtable_cache
        as *mut *mut zend_array)
        .offset(SYMTABLE_CACHE_SIZE as isize);
    executor_globals.no_extensions = 0 as ::core::ffi::c_int != 0;
    executor_globals.function_table = compiler_globals.function_table;
    executor_globals.class_table = compiler_globals.class_table;
    executor_globals.in_autoload = ::core::ptr::null_mut::<HashTable>();
    executor_globals.error_handling = EH_NORMAL;
    executor_globals.flags = EG_FLAGS_INITIAL as uint8_t;
    zend_vm_stack_init();
    _zend_hash_init(
        &raw mut executor_globals.symbol_table,
        64 as uint32_t,
        Some(zval_ptr_dtor as unsafe extern "C" fn(*mut zval) -> ()),
        0 as ::core::ffi::c_int != 0,
    );
    zend_llist_apply(
        &raw mut zend_extensions,
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut zend_extension) -> ()>,
            llist_apply_func_t,
        >(Some(
            zend_extension_activator as unsafe extern "C" fn(*mut zend_extension) -> (),
        )),
    );
    _zend_hash_init(
        &raw mut executor_globals.included_files,
        8 as uint32_t,
        None,
        0 as ::core::ffi::c_int != 0,
    );
    executor_globals.ticks_count = 0 as ::core::ffi::c_int;
    executor_globals.user_error_handler.u1.type_info = IS_UNDEF as uint32_t;
    executor_globals.user_exception_handler.u1.type_info = IS_UNDEF as uint32_t;
    executor_globals.current_execute_data = ::core::ptr::null_mut::<_zend_execute_data>();
    zend_stack_init(
        &raw mut executor_globals.user_error_handlers_error_reporting,
        ::core::mem::size_of::<::core::ffi::c_int>() as ::core::ffi::c_int,
    );
    zend_stack_init(
        &raw mut executor_globals.user_error_handlers,
        ::core::mem::size_of::<zval>() as ::core::ffi::c_int,
    );
    zend_stack_init(
        &raw mut executor_globals.user_exception_handlers,
        ::core::mem::size_of::<zval>() as ::core::ffi::c_int,
    );
    zend_objects_store_init(&raw mut executor_globals.objects_store, 1024 as uint32_t);
    zend_lazy_objects_init(&raw mut executor_globals.lazy_objects_store);
    executor_globals.full_tables_cleanup = 0 as ::core::ffi::c_int != 0;
    *&raw mut executor_globals.vm_interrupt.value = 0 as ::core::ffi::c_int != 0;
    *&raw mut executor_globals.timed_out.value = 0 as ::core::ffi::c_int != 0;
    executor_globals.exception = ::core::ptr::null_mut::<zend_object>();
    executor_globals.prev_exception = ::core::ptr::null_mut::<zend_object>();
    executor_globals.fake_scope = ::core::ptr::null::<zend_class_entry>();
    executor_globals.trampoline.common.function_name = ::core::ptr::null_mut::<zend_string>();
    executor_globals.ht_iterators_count =
        (::core::mem::size_of::<[HashTableIterator; 16]>() as usize)
            .wrapping_div(::core::mem::size_of::<HashTableIterator>() as usize) as uint32_t;
    executor_globals.ht_iterators_used = 0 as uint32_t;
    executor_globals.ht_iterators =
        &raw mut executor_globals.ht_iterators_slots as *mut HashTableIterator;
    memset(
        executor_globals.ht_iterators as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<[HashTableIterator; 16]>() as size_t,
    );
    executor_globals.persistent_constants_count = (*executor_globals.zend_constants).nNumUsed;
    executor_globals.persistent_functions_count = (*executor_globals.function_table).nNumUsed;
    executor_globals.persistent_classes_count = (*executor_globals.class_table).nNumUsed;
    executor_globals.get_gc_buffer.cur = ::core::ptr::null_mut::<zval>();
    executor_globals.get_gc_buffer.end = executor_globals.get_gc_buffer.cur;
    executor_globals.get_gc_buffer.start = executor_globals.get_gc_buffer.end;
    executor_globals.record_errors = false_0 != 0;
    executor_globals.num_errors = 0 as uint32_t;
    executor_globals.errors = ::core::ptr::null_mut::<*mut zend_error_info>();
    executor_globals.filename_override = ::core::ptr::null_mut::<zend_string>();
    executor_globals.lineno_override = -(1 as ::core::ffi::c_int) as zend_long;
    zend_fiber_init();
    zend_weakrefs_init();
    executor_globals.active = 1 as ::core::ffi::c_int != 0;
}
unsafe extern "C" fn zval_call_destructor(mut zv: *mut zval) -> ::core::ffi::c_int {
    if crate::zend_type_core::dtor_deref_indirect(
        zval_get_type(zv) as ::core::ffi::c_int,
    ) {
        zv = (*zv).value.zv as *mut zval;
    }
    return crate::zend_type_core::call_destructor_apply(
        zval_get_type(zv) as ::core::ffi::c_int,
        if zval_get_type(zv) as ::core::ffi::c_int == IS_OBJECT {
            zval_refcount_p(zv)
        } else {
            0 as uint32_t
        },
    );
}
unsafe extern "C" fn zend_unclean_zval_ptr_dtor(mut zv: *mut zval) {
    if crate::zend_type_core::dtor_deref_indirect(
        zval_get_type(zv) as ::core::ffi::c_int,
    ) {
        zv = (*zv).value.zv as *mut zval;
    }
    i_zval_ptr_dtor(zv as *mut zval);
}
// NOTE (round 3): the C version formats `format` with the variadic
// arguments via zend_vspprintf. Stable Rust cannot forward a variadic
// argument list (the forwarding type does not exist on stable), so this
// passes the raw format string as the message instead. The throw-vs-fatal
// control flow is preserved; only the %s substitutions are lost. Revisit
// when the VM lands and throw paths become observable.
unsafe extern "C" fn zend_throw_or_error(
    mut fetch_type: ::core::ffi::c_int,
    mut exception_ce: *mut zend_class_entry,
    mut format: *const ::core::ffi::c_char,
    mut args: ...
) {
    // NOTE (round 17): lifted like zend_throw_exception_ex in round 14.
    // The c2rust version forwarded only (exception_ce, format) to
    // zend_throw_error / zend_error_noreturn, dropping the variadic
    // arguments. The callee then read the caller's leftover registers
    // as its first va_arg, so every class-fetch error rendered as
    // `Class "Class "%s" not found" not found`. C formats the message
    // first with zend_vspprintf, then throws "%s" (zend_execute_API.c).
    let mut va = crate::zend_API::VaListImpl::from_va_list(args.clone());
    let mut message: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
    crate::zend::zend_vspprintf(&raw mut message, 0, format, va.as_va_list());
    if crate::zend_type_core::throw_or_error_throws(
        fetch_type,
    ) {
        zend_throw_error(
            exception_ce as *mut zend_class_entry,
            crate::zend_type_core::percent_s_format().as_ptr()
                as *const ::core::ffi::c_char,
            message,
        );
    } else {
        zend_error_noreturn(
            E_ERROR,
            crate::zend_type_core::percent_s_format().as_ptr()
                as *const ::core::ffi::c_char,
            message,
        );
    }
    crate::zend_alloc::_efree(message as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn shutdown_destructors() {
    if compiler_globals.unclean_shutdown {
        executor_globals.symbol_table.pDestructor =
            Some(zend_unclean_zval_ptr_dtor as unsafe extern "C" fn(*mut zval) -> ())
                as dtor_func_t;
    }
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
        let mut symbols: uint32_t = 0;
        loop {
            symbols = zend_hash_num_elements(&raw mut executor_globals.symbol_table);
            zend_hash_reverse_apply(
                &raw mut executor_globals.symbol_table,
                ::core::mem::transmute::<
                    Option<unsafe extern "C" fn(*mut zval) -> ::core::ffi::c_int>,
                    apply_func_t,
                >(Some(
                    zval_call_destructor as unsafe extern "C" fn(*mut zval) -> ::core::ffi::c_int,
                )),
            );
            if !crate::zend_type_core::shutdown_destructors_repeat(
                symbols,
                zend_hash_num_elements(&raw mut executor_globals.symbol_table),
            ) {
                break;
            }
        }
        zend_objects_store_call_destructors(&raw mut executor_globals.objects_store);
    } else {
        executor_globals.bailout = __orig_bailout;
        zend_objects_store_mark_destructed(&raw mut executor_globals.objects_store);
    }
    executor_globals.bailout = __orig_bailout;
}
#[no_mangle]
pub unsafe extern "C" fn zend_shutdown_executor_values(mut fast_shutdown: bool) {
    let mut key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    executor_globals.flags =
        crate::zend_type_core::eg_flags_resource_shutdown(
            executor_globals.flags,
        );
    zend_close_rsrc_list(&raw mut executor_globals.regular_list);
    executor_globals.active = 0 as ::core::ffi::c_int != 0;
    if crate::zend_type_core::shutdown_values_applies(
        fast_shutdown,
    ) {
        zend_hash_graceful_reverse_destroy(&raw mut executor_globals.symbol_table);
        if executor_globals.full_tables_cleanup {
            zend_hash_reverse_apply(
                executor_globals.zend_constants,
                Some(
                    clean_non_persistent_constant_full
                        as unsafe extern "C" fn(*mut zval) -> ::core::ffi::c_int,
                ),
            );
        } else {
            let mut __ht: *mut HashTable = executor_globals.zend_constants;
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
                    key = (*_p).key as *mut zend_string;
                    zv = _z;
                    let mut c: *mut zend_constant = (*zv).value.ptr as *mut zend_constant;
                    if crate::zend_type_core::persistent_boundary(
                        _idx,
                        executor_globals.persistent_constants_count,
                    ) {
                        break;
                    }
                    zval_ptr_dtor_nogc(&raw mut (*c).value);
                    if crate::zend_type_core::ptr_is_present((*c).name.is_null()) {
                        zend_string_release_ex(
                            (*c).name as *mut zend_string,
                            0 as ::core::ffi::c_int != 0,
                        );
                    }
                    if crate::zend_type_core::ptr_is_present((*c).filename.is_null()) {
                        zend_string_release_ex(
                            (*c).filename as *mut zend_string,
                            0 as ::core::ffi::c_int != 0,
                        );
                    }
                    if crate::zend_type_core::ptr_is_present((*c).attributes.is_null()) {
                        zend_hash_release((*c).attributes as *mut zend_array);
                    }
                    _efree(c as *mut ::core::ffi::c_void);
                    zend_string_release_ex(key as *mut zend_string, 0 as ::core::ffi::c_int != 0);
                    (*__ht).nNumOfElements = (*__ht).nNumOfElements.wrapping_sub(1);
                    let mut j: uint32_t = _idx.wrapping_sub(1 as uint32_t);
                    let mut nIndex: uint32_t =
                        ((*_p).h | (*__ht).nTableMask as zend_ulong) as uint32_t;
                    let mut i: uint32_t = *(*__ht)
                        .c2rust_unnamed
                        .arHash
                        .offset(nIndex as int32_t as isize);
                    if crate::zend_type_core::table_compact_move(j, i) {
                        let mut prev: *mut Bucket =
                            (*__ht).c2rust_unnamed.arData.offset(i as isize);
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
        zval_ptr_dtor(&raw mut executor_globals.last_fatal_error_backtrace);
        executor_globals.last_fatal_error_backtrace.u1.type_info = IS_UNDEF as uint32_t;
        let mut __ht_0: *mut HashTable = executor_globals.function_table;
        let mut _idx_0: uint32_t = (*__ht_0).nNumUsed;
        let mut _p_0: *mut Bucket = (*__ht_0).c2rust_unnamed.arData.offset(_idx_0 as isize);
        let mut _z_0: *mut zval = ::core::ptr::null_mut::<zval>();
        _idx_0 = (*__ht_0).nNumUsed;
        while crate::zend_type_core::value_is_positive(_idx_0) {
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
                zv = _z_0;
                let mut op_array: *mut zend_op_array = (*zv).value.ptr as *mut zend_op_array;
                if (*op_array).type_0 as ::core::ffi::c_int == ZEND_INTERNAL_FUNCTION {
                    break;
                }
                if crate::zend_type_core::ptr_is_present((*op_array).static_variables_ptr__ptr.is_null()) {
                    let mut ht: *mut HashTable = (if (*op_array).static_variables_ptr__ptr
                        as uintptr_t
                        & 1 as ::core::ffi::c_long as uintptr_t
                        != 0
                    {
                        *((compiler_globals.map_ptr_base as *mut ::core::ffi::c_char)
                            .offset((*op_array).static_variables_ptr__ptr as intptr_t as isize)
                            as *mut *mut ::core::ffi::c_void)
                    } else {
                        (*op_array).static_variables_ptr__ptr as *mut ::core::ffi::c_void
                    }) as *mut HashTable;
                    if crate::zend_type_core::ptr_is_present(ht.is_null()) {
                        zend_array_destroy(ht);
                        if (*op_array).static_variables_ptr__ptr as uintptr_t
                            & 1 as ::core::ffi::c_long as uintptr_t
                            != 0
                        {
                            let mut __p: *mut *mut ::core::ffi::c_void =
                                (compiler_globals.map_ptr_base as *mut ::core::ffi::c_char).offset(
                                    (*op_array).static_variables_ptr__ptr as intptr_t as isize,
                                ) as *mut *mut ::core::ffi::c_void;
                            *__p = ::core::ptr::null_mut::<::core::ffi::c_void>();
                        } else {
                            (*op_array).static_variables_ptr__ptr =
                                ::core::ptr::null_mut::<HashTable>();
                        }
                    }
                }
            }
            _idx_0 = _idx_0.wrapping_sub(1);
        }
        let mut __ht_1: *mut HashTable = executor_globals.class_table;
        let mut _idx_1: uint32_t = (*__ht_1).nNumUsed;
        let mut _p_1: *mut Bucket = (*__ht_1).c2rust_unnamed.arData.offset(_idx_1 as isize);
        let mut _z_1: *mut zval = ::core::ptr::null_mut::<zval>();
        _idx_1 = (*__ht_1).nNumUsed;
        while crate::zend_type_core::value_is_positive(_idx_1) {
            _p_1 = _p_1.offset(-1);
            _z_1 = &raw mut (*_p_1).val as *mut zval;
            if 0 as ::core::ffi::c_int != 0
                && zval_get_type(_z_1) as ::core::ffi::c_int == IS_INDIRECT
            {
                _z_1 = (*_z_1).value.zv as *mut zval;
            }
            if !((crate::zend_type_core::value_is_zero(zval_get_type(_z_1) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0)
            {
                zv = _z_1;
                let mut ce: *mut zend_class_entry = (*zv).value.ptr as *mut zend_class_entry;
                if crate::zend_type_core::value_is_nonzero((*ce).default_static_members_count) {
                    zend_cleanup_internal_class_data(ce);
                }
                if crate::zend_type_core::ptr_is_present((*ce).mutable_data__ptr.is_null()) {
                    if !(*((compiler_globals.map_ptr_base as *mut ::core::ffi::c_char)
                        .offset((*ce).mutable_data__ptr as intptr_t as isize)
                        as *mut *mut ::core::ffi::c_void))
                        .is_null()
                    {
                        zend_cleanup_mutable_class_data(ce);
                    }
                } else if (*ce).type_0 as ::core::ffi::c_int == ZEND_USER_CLASS
                    && crate::zend_type_core::flags_are_clear((*ce).ce_flags, ZEND_ACC_IMMUTABLE as uint32_t)
                {
                    let mut c_0: *mut zend_class_constant =
                        ::core::ptr::null_mut::<zend_class_constant>();
                    let mut __ht_2: *const HashTable = &raw mut (*ce).constants_table;
                    let mut _p_2: *mut Bucket = (*__ht_2)
                        .c2rust_unnamed
                        .arData
                        .offset(0 as ::core::ffi::c_int as isize);
                    let mut _end: *const Bucket = (*__ht_2)
                        .c2rust_unnamed
                        .arData
                        .offset((*__ht_2).nNumUsed as isize);
                    while _p_2 != _end as *mut Bucket {
                        let mut _z_2: *mut zval = &raw mut (*_p_2).val;
                        if 0 as ::core::ffi::c_int != 0
                            && zval_get_type(_z_2) as ::core::ffi::c_int == IS_INDIRECT
                        {
                            _z_2 = (*_z_2).value.zv as *mut zval;
                        }
                        if !((crate::zend_type_core::value_is_zero(zval_get_type(_z_2) as ::core::ffi::c_int))
                            as ::core::ffi::c_int
                            as ::core::ffi::c_long
                            != 0)
                        {
                            c_0 = (*_z_2).value.ptr as *mut zend_class_constant;
                            if (*c_0).ce == ce {
                                zval_ptr_dtor_nogc(&raw mut (*c_0).value);
                                (*c_0).value.u1.type_info = IS_UNDEF as uint32_t;
                            }
                        }
                        _p_2 = _p_2.offset(1);
                    }
                    if crate::zend_type_core::ptr_is_present((*ce).default_properties_table.is_null()) {
                        let mut p: *mut zval = (*ce).default_properties_table as *mut zval;
                        let mut end: *mut zval = p.offset((*ce).default_properties_count as isize);
                        while p != end {
                            i_zval_ptr_dtor(p as *mut zval);
                            (*p).u1.type_info = IS_UNDEF as uint32_t;
                            p = p.offset(1);
                        }
                    }
                }
                if (*ce).type_0 as ::core::ffi::c_int == ZEND_USER_CLASS
                    && crate::zend_type_core::ptr_is_present((*ce).backed_enum_table.is_null())
                {
                    zend_hash_release((*ce).backed_enum_table as *mut zend_array);
                    (*ce).backed_enum_table = ::core::ptr::null_mut::<HashTable>();
                }
                if crate::zend_type_core::flags_any_set((*ce).ce_flags, ZEND_HAS_STATIC_IN_METHODS as uint32_t) {
                    let mut op_array_0: *mut zend_op_array =
                        ::core::ptr::null_mut::<zend_op_array>();
                    let mut __ht_3: *const HashTable = &raw mut (*ce).function_table;
                    let mut _p_3: *mut Bucket = (*__ht_3)
                        .c2rust_unnamed
                        .arData
                        .offset(0 as ::core::ffi::c_int as isize);
                    let mut _end_0: *const Bucket = (*__ht_3)
                        .c2rust_unnamed
                        .arData
                        .offset((*__ht_3).nNumUsed as isize);
                    while _p_3 != _end_0 as *mut Bucket {
                        let mut _z_3: *mut zval = &raw mut (*_p_3).val;
                        if 0 as ::core::ffi::c_int != 0
                            && zval_get_type(_z_3) as ::core::ffi::c_int == IS_INDIRECT
                        {
                            _z_3 = (*_z_3).value.zv as *mut zval;
                        }
                        if !((crate::zend_type_core::value_is_zero(zval_get_type(_z_3) as ::core::ffi::c_int))
                            as ::core::ffi::c_int
                            as ::core::ffi::c_long
                            != 0)
                        {
                            op_array_0 = (*_z_3).value.ptr as *mut zend_op_array;
                            if (*op_array_0).type_0 as ::core::ffi::c_int == ZEND_USER_FUNCTION {
                                if crate::zend_type_core::ptr_is_present((*op_array_0).static_variables_ptr__ptr.is_null()) {
                                    let mut ht_0: *mut HashTable = (if (*op_array_0)
                                        .static_variables_ptr__ptr
                                        as uintptr_t
                                        & 1 as ::core::ffi::c_long as uintptr_t
                                        != 0
                                    {
                                        *((compiler_globals.map_ptr_base
                                            as *mut ::core::ffi::c_char)
                                            .offset(
                                                (*op_array_0).static_variables_ptr__ptr as intptr_t
                                                    as isize,
                                            )
                                            as *mut *mut ::core::ffi::c_void)
                                    } else {
                                        (*op_array_0).static_variables_ptr__ptr
                                            as *mut ::core::ffi::c_void
                                    })
                                        as *mut HashTable;
                                    if crate::zend_type_core::ptr_is_present(ht_0.is_null()) {
                                        zend_array_destroy(ht_0);
                                        if (*op_array_0).static_variables_ptr__ptr as uintptr_t
                                            & 1 as ::core::ffi::c_long as uintptr_t
                                            != 0
                                        {
                                            let mut __p_0: *mut *mut ::core::ffi::c_void =
                                                (compiler_globals.map_ptr_base
                                                    as *mut ::core::ffi::c_char)
                                                    .offset(
                                                        (*op_array_0).static_variables_ptr__ptr
                                                            as intptr_t
                                                            as isize,
                                                    )
                                                    as *mut *mut ::core::ffi::c_void;
                                            *__p_0 = ::core::ptr::null_mut::<::core::ffi::c_void>();
                                        } else {
                                            (*op_array_0).static_variables_ptr__ptr =
                                                ::core::ptr::null_mut::<HashTable>();
                                        }
                                    }
                                }
                            }
                        }
                        _p_3 = _p_3.offset(1);
                    }
                    if crate::zend_type_core::value_is_nonzero((*ce).num_hooked_props) {
                        let mut prop_info: *mut zend_property_info =
                            ::core::ptr::null_mut::<zend_property_info>();
                        let mut __ht_4: *const HashTable = &raw mut (*ce).properties_info;
                        let mut _p_4: *mut Bucket = (*__ht_4)
                            .c2rust_unnamed
                            .arData
                            .offset(0 as ::core::ffi::c_int as isize);
                        let mut _end_1: *const Bucket = (*__ht_4)
                            .c2rust_unnamed
                            .arData
                            .offset((*__ht_4).nNumUsed as isize);
                        while _p_4 != _end_1 as *mut Bucket {
                            let mut _z_4: *mut zval = &raw mut (*_p_4).val;
                            if 0 as ::core::ffi::c_int != 0
                                && zval_get_type(_z_4) as ::core::ffi::c_int == IS_INDIRECT
                            {
                                _z_4 = (*_z_4).value.zv as *mut zval;
                            }
                            if !((zval_get_type(_z_4) as ::core::ffi::c_int
                                == 0 as ::core::ffi::c_int)
                                as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0)
                            {
                                prop_info = (*_z_4).value.ptr as *mut zend_property_info;
                                if (*prop_info).ce == ce {
                                    if crate::zend_type_core::ptr_is_present((*prop_info).hooks.is_null()) {
                                        let mut i_0: uint32_t = 0 as uint32_t;
                                        while i_0 < ZEND_PROPERTY_HOOK_COUNT as uint32_t {
                                            if !(*(*prop_info).hooks.offset(i_0 as isize)).is_null()
                                            {
                                                op_array_0 = &raw mut (**(*prop_info)
                                                    .hooks
                                                    .offset(i_0 as isize))
                                                .op_array;
                                                if !(*op_array_0)
                                                    .static_variables_ptr__ptr
                                                    .is_null()
                                                {
                                                    let mut ht_1: *mut HashTable = (if (*op_array_0)
                                                        .static_variables_ptr__ptr
                                                        as uintptr_t
                                                        & 1 as ::core::ffi::c_long as uintptr_t
                                                        != 0
                                                    {
                                                        *((compiler_globals.map_ptr_base
                                                            as *mut ::core::ffi::c_char)
                                                            .offset(
                                                                (*op_array_0)
                                                                    .static_variables_ptr__ptr
                                                                    as intptr_t
                                                                    as isize,
                                                            )
                                                            as *mut *mut ::core::ffi::c_void)
                                                    } else {
                                                        (*op_array_0).static_variables_ptr__ptr
                                                            as *mut ::core::ffi::c_void
                                                    })
                                                        as *mut HashTable;
                                                    if crate::zend_type_core::ptr_is_present(ht_1.is_null()) {
                                                        zend_array_destroy(ht_1);
                                                        if (*op_array_0).static_variables_ptr__ptr
                                                            as uintptr_t
                                                            & 1 as ::core::ffi::c_long as uintptr_t
                                                            != 0
                                                        {
                                                            let mut __p_1: *mut *mut ::core::ffi::c_void = (compiler_globals
                                                                .map_ptr_base as *mut ::core::ffi::c_char)
                                                                .offset(
                                                                    (*op_array_0).static_variables_ptr__ptr as intptr_t as isize,
                                                                ) as *mut *mut ::core::ffi::c_void;
                                                            *__p_1 = ::core::ptr::null_mut::<
                                                                ::core::ffi::c_void,
                                                            >(
                                                            );
                                                        } else {
                                                            (*op_array_0)
                                                                .static_variables_ptr__ptr =
                                                                ::core::ptr::null_mut::<HashTable>(
                                                                );
                                                        }
                                                    }
                                                }
                                            }
                                            i_0 = i_0.wrapping_add(1);
                                        }
                                    }
                                }
                            }
                            _p_4 = _p_4.offset(1);
                        }
                    }
                }
            }
            _idx_1 = _idx_1.wrapping_sub(1);
        }
        if zval_get_type(&raw mut executor_globals.user_error_handler) as ::core::ffi::c_int
            != IS_UNDEF
        {
            zval_ptr_dtor(&raw mut executor_globals.user_error_handler);
            executor_globals.user_error_handler.u1.type_info = IS_UNDEF as uint32_t;
        }
        if zval_get_type(&raw mut executor_globals.user_exception_handler) as ::core::ffi::c_int
            != IS_UNDEF
        {
            zval_ptr_dtor(&raw mut executor_globals.user_exception_handler);
            executor_globals.user_exception_handler.u1.type_info = IS_UNDEF as uint32_t;
        }
        zend_stack_clean(
            &raw mut executor_globals.user_error_handlers_error_reporting,
            None,
            1 as ::core::ffi::c_int != 0,
        );
        zend_stack_clean(
            &raw mut executor_globals.user_error_handlers,
            ::core::mem::transmute::<
                Option<unsafe extern "C" fn(*mut zval) -> ()>,
                Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
            >(Some(zval_ptr_dtor as unsafe extern "C" fn(*mut zval) -> ())),
            1 as ::core::ffi::c_int != 0,
        );
        zend_stack_clean(
            &raw mut executor_globals.user_exception_handlers,
            ::core::mem::transmute::<
                Option<unsafe extern "C" fn(*mut zval) -> ()>,
                Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
            >(Some(zval_ptr_dtor as unsafe extern "C" fn(*mut zval) -> ())),
            1 as ::core::ffi::c_int != 0,
        );
    } else {
        executor_globals.user_error_handler.u1.type_info = IS_UNDEF as uint32_t;
        executor_globals.user_exception_handler.u1.type_info = IS_UNDEF as uint32_t;
        memset(
            &raw mut executor_globals.user_error_handlers_error_reporting
                as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<zend_stack>() as size_t,
        );
        memset(
            &raw mut executor_globals.user_error_handlers as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<zend_stack>() as size_t,
        );
        memset(
            &raw mut executor_globals.user_exception_handlers as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<zend_stack>() as size_t,
        );
        zend_hash_discard(
            executor_globals.zend_constants,
            executor_globals.persistent_constants_count,
        );
    }
    zend_objects_store_free_object_storage(&raw mut executor_globals.objects_store, fast_shutdown);
    executor_globals.last_fatal_error_backtrace.u1.type_info = IS_UNDEF as uint32_t;
    executor_globals.record_errors = false_0 != 0;
    executor_globals.num_errors = 0 as uint32_t;
    executor_globals.errors = ::core::ptr::null_mut::<*mut zend_error_info>();
    executor_globals.error_handling = EH_NORMAL;
    executor_globals.exception = ::core::ptr::null_mut::<zend_object>();
}
#[no_mangle]
pub unsafe extern "C" fn shutdown_executor() {
    let mut key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut fast_shutdown: bool =
        crate::zend_type_core::fast_shutdown_decision(
            is_zend_mm(),
            executor_globals.full_tables_cleanup,
        );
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
        zend_stream_shutdown();
    }
    executor_globals.bailout = __orig_bailout;
    zend_shutdown_executor_values(fast_shutdown);
    zend_weakrefs_shutdown();
    zend_fiber_shutdown();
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
        zend_llist_apply(
            &raw mut zend_extensions,
            ::core::mem::transmute::<
                Option<unsafe extern "C" fn(*mut zend_extension) -> ()>,
                llist_apply_func_t,
            >(Some(
                zend_extension_deactivator as unsafe extern "C" fn(*mut zend_extension) -> (),
            )),
        );
    }
    executor_globals.bailout = __orig_bailout_0;
    if fast_shutdown {
        zend_hash_discard(
            executor_globals.function_table,
            executor_globals.persistent_functions_count,
        );
        zend_hash_discard(
            executor_globals.class_table,
            executor_globals.persistent_classes_count,
        );
        executor_globals.objects_store.object_buckets = ::core::ptr::null_mut::<*mut zend_object>();
        executor_globals.objects_store.top = 1 as uint32_t;
    } else {
        zend_vm_stack_destroy();
        if executor_globals.full_tables_cleanup {
            zend_hash_reverse_apply(
                executor_globals.function_table,
                Some(
                    clean_non_persistent_function_full
                        as unsafe extern "C" fn(*mut zval) -> ::core::ffi::c_int,
                ),
            );
            zend_hash_reverse_apply(
                executor_globals.class_table,
                Some(
                    clean_non_persistent_class_full
                        as unsafe extern "C" fn(*mut zval) -> ::core::ffi::c_int,
                ),
            );
        } else {
            let mut __ht: *mut HashTable = executor_globals.function_table;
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
                    key = (*_p).key as *mut zend_string;
                    zv = _z;
                    let mut func: *mut zend_function = (*zv).value.ptr as *mut zend_function;
                    if crate::zend_type_core::persistent_boundary(
                        _idx,
                        executor_globals.persistent_functions_count,
                    ) {
                        break;
                    }
                    destroy_op_array(&raw mut (*func).op_array);
                    zend_string_release_ex(key as *mut zend_string, 0 as ::core::ffi::c_int != 0);
                    (*__ht).nNumOfElements = (*__ht).nNumOfElements.wrapping_sub(1);
                    let mut j: uint32_t = _idx.wrapping_sub(1 as uint32_t);
                    let mut nIndex: uint32_t =
                        ((*_p).h | (*__ht).nTableMask as zend_ulong) as uint32_t;
                    let mut i: uint32_t = *(*__ht)
                        .c2rust_unnamed
                        .arHash
                        .offset(nIndex as int32_t as isize);
                    if crate::zend_type_core::table_compact_move(j, i) {
                        let mut prev: *mut Bucket =
                            (*__ht).c2rust_unnamed.arData.offset(i as isize);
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
            let mut __ht_0: *mut HashTable = executor_globals.class_table;
            let mut _idx_0: uint32_t = (*__ht_0).nNumUsed;
            let mut _p_0: *mut Bucket = (*__ht_0).c2rust_unnamed.arData.offset(_idx_0 as isize);
            let mut _z_0: *mut zval = ::core::ptr::null_mut::<zval>();
            _idx_0 = (*__ht_0).nNumUsed;
            while crate::zend_type_core::value_is_positive(_idx_0) {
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
                    if crate::zend_type_core::persistent_boundary(
                        _idx_0,
                        executor_globals.persistent_classes_count,
                    ) {
                        break;
                    }
                    destroy_zend_class(zv);
                    zend_string_release_ex(key as *mut zend_string, 0 as ::core::ffi::c_int != 0);
                    (*__ht_0).nNumOfElements = (*__ht_0).nNumOfElements.wrapping_sub(1);
                    let mut j_0: uint32_t = _idx_0.wrapping_sub(1 as uint32_t);
                    let mut nIndex_0: uint32_t =
                        ((*_p_0).h | (*__ht_0).nTableMask as zend_ulong) as uint32_t;
                    let mut i_0: uint32_t = *(*__ht_0)
                        .c2rust_unnamed
                        .arHash
                        .offset(nIndex_0 as int32_t as isize);
                    if crate::zend_type_core::table_compact_move(j_0, i_0) {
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
        while executor_globals.symtable_cache_ptr
            > &raw mut executor_globals.symtable_cache as *mut *mut zend_array
        {
            executor_globals.symtable_cache_ptr = executor_globals.symtable_cache_ptr.offset(-1);
            zend_hash_destroy(*executor_globals.symtable_cache_ptr);
            if 0 != 0 {
                if ::core::mem::size_of::<HashTable>() as usize <= 8 as usize {
                    _efree_8(*executor_globals.symtable_cache_ptr as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 16 as usize {
                    _efree_16(*executor_globals.symtable_cache_ptr as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 24 as usize {
                    _efree_24(*executor_globals.symtable_cache_ptr as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 32 as usize {
                    _efree_32(*executor_globals.symtable_cache_ptr as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 40 as usize {
                    _efree_40(*executor_globals.symtable_cache_ptr as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 48 as usize {
                    _efree_48(*executor_globals.symtable_cache_ptr as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 56 as usize {
                    _efree_56(*executor_globals.symtable_cache_ptr as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 64 as usize {
                    _efree_64(*executor_globals.symtable_cache_ptr as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 80 as usize {
                    _efree_80(*executor_globals.symtable_cache_ptr as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 96 as usize {
                    _efree_96(*executor_globals.symtable_cache_ptr as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 112 as usize {
                    _efree_112(*executor_globals.symtable_cache_ptr as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 128 as usize {
                    _efree_128(*executor_globals.symtable_cache_ptr as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 160 as usize {
                    _efree_160(*executor_globals.symtable_cache_ptr as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 192 as usize {
                    _efree_192(*executor_globals.symtable_cache_ptr as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 224 as usize {
                    _efree_224(*executor_globals.symtable_cache_ptr as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 256 as usize {
                    _efree_256(*executor_globals.symtable_cache_ptr as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 320 as usize {
                    _efree_320(*executor_globals.symtable_cache_ptr as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 384 as usize {
                    _efree_384(*executor_globals.symtable_cache_ptr as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 448 as usize {
                    _efree_448(*executor_globals.symtable_cache_ptr as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 512 as usize {
                    _efree_512(*executor_globals.symtable_cache_ptr as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 640 as usize {
                    _efree_640(*executor_globals.symtable_cache_ptr as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 768 as usize {
                    _efree_768(*executor_globals.symtable_cache_ptr as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 896 as usize {
                    _efree_896(*executor_globals.symtable_cache_ptr as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 1024 as usize {
                    _efree_1024(*executor_globals.symtable_cache_ptr as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 1280 as usize {
                    _efree_1280(*executor_globals.symtable_cache_ptr as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 1536 as usize {
                    _efree_1536(*executor_globals.symtable_cache_ptr as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 1792 as usize {
                    _efree_1792(*executor_globals.symtable_cache_ptr as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 2048 as usize {
                    _efree_2048(*executor_globals.symtable_cache_ptr as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 2560 as usize {
                    _efree_2560(*executor_globals.symtable_cache_ptr as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 3072 as usize {
                    _efree_3072(*executor_globals.symtable_cache_ptr as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= ZEND_MM_MAX_LARGE_SIZE {
                    _efree_large(
                        *executor_globals.symtable_cache_ptr as *mut ::core::ffi::c_void,
                        ::core::mem::size_of::<HashTable>() as size_t,
                    );
                } else {
                    _efree_huge(
                        *executor_globals.symtable_cache_ptr as *mut ::core::ffi::c_void,
                        ::core::mem::size_of::<HashTable>() as size_t,
                    );
                }
            } else {
                _efree(*executor_globals.symtable_cache_ptr as *mut ::core::ffi::c_void);
            }
        }
        zend_hash_destroy(&raw mut executor_globals.included_files);
        zend_stack_destroy(&raw mut executor_globals.user_error_handlers_error_reporting);
        zend_stack_destroy(&raw mut executor_globals.user_error_handlers);
        zend_stack_destroy(&raw mut executor_globals.user_exception_handlers);
        zend_lazy_objects_destroy(&raw mut executor_globals.lazy_objects_store);
        zend_objects_store_destroy(&raw mut executor_globals.objects_store);
        if crate::zend_type_core::ptr_is_present(executor_globals.in_autoload.is_null()) {
            zend_hash_destroy(executor_globals.in_autoload);
            if 0 != 0 {
                if ::core::mem::size_of::<HashTable>() as usize <= 8 as usize {
                    _efree_8(executor_globals.in_autoload as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 16 as usize {
                    _efree_16(executor_globals.in_autoload as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 24 as usize {
                    _efree_24(executor_globals.in_autoload as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 32 as usize {
                    _efree_32(executor_globals.in_autoload as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 40 as usize {
                    _efree_40(executor_globals.in_autoload as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 48 as usize {
                    _efree_48(executor_globals.in_autoload as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 56 as usize {
                    _efree_56(executor_globals.in_autoload as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 64 as usize {
                    _efree_64(executor_globals.in_autoload as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 80 as usize {
                    _efree_80(executor_globals.in_autoload as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 96 as usize {
                    _efree_96(executor_globals.in_autoload as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 112 as usize {
                    _efree_112(executor_globals.in_autoload as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 128 as usize {
                    _efree_128(executor_globals.in_autoload as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 160 as usize {
                    _efree_160(executor_globals.in_autoload as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 192 as usize {
                    _efree_192(executor_globals.in_autoload as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 224 as usize {
                    _efree_224(executor_globals.in_autoload as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 256 as usize {
                    _efree_256(executor_globals.in_autoload as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 320 as usize {
                    _efree_320(executor_globals.in_autoload as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 384 as usize {
                    _efree_384(executor_globals.in_autoload as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 448 as usize {
                    _efree_448(executor_globals.in_autoload as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 512 as usize {
                    _efree_512(executor_globals.in_autoload as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 640 as usize {
                    _efree_640(executor_globals.in_autoload as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 768 as usize {
                    _efree_768(executor_globals.in_autoload as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 896 as usize {
                    _efree_896(executor_globals.in_autoload as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 1024 as usize {
                    _efree_1024(executor_globals.in_autoload as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 1280 as usize {
                    _efree_1280(executor_globals.in_autoload as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 1536 as usize {
                    _efree_1536(executor_globals.in_autoload as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 1792 as usize {
                    _efree_1792(executor_globals.in_autoload as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 2048 as usize {
                    _efree_2048(executor_globals.in_autoload as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 2560 as usize {
                    _efree_2560(executor_globals.in_autoload as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= 3072 as usize {
                    _efree_3072(executor_globals.in_autoload as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<HashTable>() as usize <= ZEND_MM_MAX_LARGE_SIZE {
                    _efree_large(
                        executor_globals.in_autoload as *mut ::core::ffi::c_void,
                        ::core::mem::size_of::<HashTable>() as size_t,
                    );
                } else {
                    _efree_huge(
                        executor_globals.in_autoload as *mut ::core::ffi::c_void,
                        ::core::mem::size_of::<HashTable>() as size_t,
                    );
                }
            } else {
                _efree(executor_globals.in_autoload as *mut ::core::ffi::c_void);
            }
        }
        if executor_globals.ht_iterators
            != &raw mut executor_globals.ht_iterators_slots as *mut HashTableIterator
        {
            _efree(executor_globals.ht_iterators as *mut ::core::ffi::c_void);
        }
    }
    executor_globals.ht_iterators_used = 0 as uint32_t;
    zend_shutdown_fpu();
}
#[no_mangle]
pub unsafe extern "C" fn get_active_class_name(
    mut space: *mut *const ::core::ffi::c_char,
) -> *const ::core::ffi::c_char {
    let mut func: *mut zend_function = ::core::ptr::null_mut::<zend_function>();
    if !zend_is_executing() {
        if crate::zend_type_core::ptr_is_present(space.is_null()) {
            *space = crate::zend_type_core::active_empty_literal()
                .as_ptr() as *const ::core::ffi::c_char;
        }
        return crate::zend_type_core::active_empty_literal()
            .as_ptr() as *const ::core::ffi::c_char;
    }
    func = zend_active_function();
    if crate::zend_type_core::active_class_applies(
        (*func).type_0 as ::core::ffi::c_int,
    ) {
            let mut ce: *mut zend_class_entry = (*func).common.scope;
            if crate::zend_type_core::ptr_is_present(space.is_null()) {
                *space = crate::zend_type_core::active_class_space_literal(
                    crate::zend_type_core::ptr_is_present(ce.is_null()),
                )
                .as_ptr() as *const ::core::ffi::c_char;
            }
            return if crate::zend_type_core::ptr_is_present(ce.is_null()) {
                &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char as *const ::core::ffi::c_char
            } else {
                crate::zend_type_core::active_empty_literal().as_ptr()
                    as *const ::core::ffi::c_char
            };
    } else {
            if crate::zend_type_core::ptr_is_present(space.is_null()) {
                *space = crate::zend_type_core::active_empty_literal()
                    .as_ptr() as *const ::core::ffi::c_char;
            }
            return crate::zend_type_core::active_empty_literal()
                .as_ptr() as *const ::core::ffi::c_char;
    }
}
#[no_mangle]
pub unsafe extern "C" fn get_active_function_name() -> *const ::core::ffi::c_char {
    let mut func: *mut zend_function = ::core::ptr::null_mut::<zend_function>();
    if !zend_is_executing() {
        return ::core::ptr::null::<::core::ffi::c_char>();
    }
    func = zend_active_function();
    match crate::zend_type_core::active_function_name_decision(
        (*func).type_0 as ::core::ffi::c_int,
        crate::zend_type_core::ptr_is_present((*func).common.function_name.is_null()),
    ) {
        crate::zend_type_core::ActiveFunctionName::Name => {
            return &raw mut (*(*func).common.function_name).val as *mut ::core::ffi::c_char;
        }
        crate::zend_type_core::ActiveFunctionName::Main => {
            return crate::zend_type_core::active_main_literal().as_ptr()
                as *const ::core::ffi::c_char;
        }
        crate::zend_type_core::ActiveFunctionName::Null => {
            return ::core::ptr::null::<::core::ffi::c_char>();
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn zend_active_function_ex(
    mut execute_data: *mut zend_execute_data,
) -> *mut zend_function {
    let mut func: *mut zend_function = (*execute_data).func;
    if (*func).type_0 as ::core::ffi::c_int != ZEND_INTERNAL_FUNCTION {
        let mut op: *const zend_op = (*execute_data).opline as *const zend_op;
        if crate::zend_type_core::frameless_icall_opcode(
            (*op).opcode as ::core::ffi::c_int,
        ) {
            func = *zend_flf_functions.offset((*op).extended_value as isize);
        }
    }
    return func;
}
#[no_mangle]
pub unsafe extern "C" fn get_active_function_or_method_name() -> *mut zend_string {
    return get_function_or_method_name(zend_active_function());
}
#[no_mangle]
pub unsafe extern "C" fn get_function_or_method_name(
    mut func: *const zend_function,
) -> *mut zend_string {
    match crate::zend_type_core::function_or_method_name_decision(
        crate::zend_type_core::ptr_is_present((*func).common.scope.is_null()),
        crate::zend_type_core::ptr_is_present((*func).common.function_name.is_null()),
    ) {
        crate::zend_type_core::FunctionOrMethodName::Member => {
            return zend_create_member_string(
                (*(*func).common.scope).name,
                (*func).common.function_name,
            );
        }
        crate::zend_type_core::FunctionOrMethodName::Name => {
            return zend_string_copy((*func).common.function_name as *mut zend_string)
                as *mut zend_string;
        }
        crate::zend_type_core::FunctionOrMethodName::Main => {
            return zend_string_init(
                crate::zend_type_core::active_main_literal().as_ptr()
                    as *const ::core::ffi::c_char,
                strlen(
                    crate::zend_type_core::active_main_literal().as_ptr()
                        as *const ::core::ffi::c_char,
                ),
                0 as ::core::ffi::c_int != 0,
            ) as *mut zend_string;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn get_active_function_arg_name(
    mut arg_num: uint32_t,
) -> *const ::core::ffi::c_char {
    if !zend_is_executing() {
        return ::core::ptr::null::<::core::ffi::c_char>();
    }
    let mut func: *mut zend_function = zend_active_function();
    return get_function_arg_name(func, arg_num);
}
#[no_mangle]
pub unsafe extern "C" fn get_function_arg_name(
    mut func: *const zend_function,
    mut arg_num: uint32_t,
) -> *const ::core::ffi::c_char {
    if crate::zend_type_core::arg_name_rejected(
        crate::zend_type_core::ptr_is_absent(func.is_null()),
        arg_num,
        if crate::zend_type_core::ptr_is_absent(func.is_null()) {
            0 as uint32_t
        } else {
            (*func).common.num_args
        },
    ) {
        return ::core::ptr::null::<::core::ffi::c_char>();
    }
    if crate::zend_type_core::arg_name_user_info(
        (*func).type_0 as ::core::ffi::c_int,
        (*func).common.fn_flags,
    ) {
        return &raw mut (*(*(*func)
            .common
            .arg_info
            .offset(arg_num.wrapping_sub(1 as uint32_t) as isize))
        .name)
            .val as *mut ::core::ffi::c_char;
    } else {
        return (*((*func).common.arg_info as *mut zend_internal_arg_info)
            .offset(arg_num.wrapping_sub(1 as uint32_t) as isize))
        .name;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zend_get_executed_filename() -> *const ::core::ffi::c_char {
    let mut filename: *mut zend_string = zend_get_executed_filename_ex();
    return if crate::zend_type_core::ptr_is_present(filename.is_null()) {
        &raw mut (*filename).val as *mut ::core::ffi::c_char as *const ::core::ffi::c_char
    } else {
        crate::zend_type_core::executed_no_file_literal().as_ptr()
            as *const ::core::ffi::c_char
    };
}
#[no_mangle]
pub unsafe extern "C" fn zend_get_executed_filename_ex() -> *mut zend_string {
    let mut filename_override: *mut zend_string = executor_globals.filename_override;
    if crate::zend_type_core::ptr_is_present(filename_override.is_null()) {
        return filename_override;
    }
    let mut ex: *mut zend_execute_data =
        executor_globals.current_execute_data as *mut zend_execute_data;
    while crate::zend_type_core::ptr_is_present(ex.is_null())
        && crate::zend_type_core::executed_frame_skip(
            crate::zend_type_core::ptr_is_absent((*ex).func.is_null()),
            if crate::zend_type_core::ptr_is_absent((*ex).func.is_null()) {
                0 as ::core::ffi::c_int
            } else {
                (*(*ex).func).type_0 as ::core::ffi::c_int
            },
        )
    {
        ex = (*ex).prev_execute_data as *mut zend_execute_data;
    }
    if crate::zend_type_core::ptr_is_present(ex.is_null()) {
        return (*(*ex).func).op_array.filename;
    } else {
        return ::core::ptr::null_mut::<zend_string>();
    };
}
#[no_mangle]
pub unsafe extern "C" fn zend_get_executed_lineno() -> uint32_t {
    let mut lineno_override: zend_long = executor_globals.lineno_override;
    if crate::zend_type_core::lineno_override_applies(
        lineno_override,
    ) {
        return lineno_override as uint32_t;
    }
    let mut ex: *mut zend_execute_data =
        executor_globals.current_execute_data as *mut zend_execute_data;
    while crate::zend_type_core::ptr_is_present(ex.is_null())
        && crate::zend_type_core::executed_frame_skip(
            crate::zend_type_core::ptr_is_absent((*ex).func.is_null()),
            if crate::zend_type_core::ptr_is_absent((*ex).func.is_null()) {
                0 as ::core::ffi::c_int
            } else {
                (*(*ex).func).type_0 as ::core::ffi::c_int
            },
        )
    {
        ex = (*ex).prev_execute_data as *mut zend_execute_data;
    }
    if crate::zend_type_core::ptr_is_present(ex.is_null()) {
        if crate::zend_type_core::ptr_is_absent((*ex).opline.is_null()) {
            return (*(*(*ex).func)
                .op_array
                .opcodes
                .offset(0 as ::core::ffi::c_int as isize))
            .lineno;
        }
        if crate::zend_type_core::lineno_use_before_exception(
            crate::zend_type_core::ptr_is_present(executor_globals.exception.is_null()),
            (*(*ex).opline).opcode as ::core::ffi::c_int,
            (*(*ex).opline).lineno,
            crate::zend_type_core::ptr_is_present(executor_globals.opline_before_exception.is_null()),
        ) {
            return (*executor_globals.opline_before_exception).lineno;
        }
        return (*(*ex).opline).lineno;
    } else {
        return 0 as uint32_t;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zend_get_executed_scope() -> *mut zend_class_entry {
    let mut ex: *mut zend_execute_data =
        executor_globals.current_execute_data as *mut zend_execute_data;
    loop {
        match crate::zend_type_core::executed_scope_decision(
            crate::zend_type_core::ptr_is_absent(ex.is_null()),
            crate::zend_type_core::ptr_is_absent(ex.is_null()) || crate::zend_type_core::ptr_is_absent((*ex).func.is_null()),
            if crate::zend_type_core::ptr_is_absent(ex.is_null()) || crate::zend_type_core::ptr_is_absent((*ex).func.is_null()) {
                0 as ::core::ffi::c_int
            } else {
                (*(*ex).func).type_0 as ::core::ffi::c_int
            },
            crate::zend_type_core::ptr_is_present(ex.is_null())
                && crate::zend_type_core::ptr_is_present((*ex).func.is_null())
                && !(*(*ex).func).common.scope.is_null(),
        ) {
            crate::zend_type_core::ExecutedScope::Null => {
                return ::core::ptr::null_mut::<zend_class_entry>();
            }
            crate::zend_type_core::ExecutedScope::Return => {
                return (*(*ex).func).common.scope;
            }
            crate::zend_type_core::ExecutedScope::Walk => {}
        }
        ex = (*ex).prev_execute_data as *mut zend_execute_data;
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_is_executing() -> bool {
    return crate::zend_type_core::is_executing_decision(
        crate::zend_type_core::ptr_is_present(executor_globals.current_execute_data.is_null()),
    );
}
#[no_mangle]
pub unsafe extern "C" fn zval_update_constant_with_ctx(
    mut p: *mut zval,
    mut scope: *mut zend_class_entry,
    mut ctx: *mut zend_ast_evaluate_ctx,
) -> zend_result {
    if crate::zend_type_core::constant_ast_applies(
        zval_get_type(p) as ::core::ffi::c_int,
    ) {
        let mut ast: *mut zend_ast = ((*p).value.ast as *mut ::core::ffi::c_char)
            .offset(::core::mem::size_of::<zend_ast_ref>() as usize as isize)
            as *mut zend_ast;
        if crate::zend_type_core::constant_ast_plain(
            (*ast).kind as ::core::ffi::c_int,
        ) {
            let mut name: *mut zend_string = zend_ast_get_constant_name(ast) as *mut zend_string;
            let mut zv: *mut zval = zend_get_constant_ex(name, scope, (*ast).attr as uint32_t);
            if crate::zend_type_core::ptr_is_absent(zv.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                return FAILURE;
            }
            zval_ptr_dtor_nogc(p as *mut zval);
            let mut _z1: *mut zval = p;
            let mut _z2: *const zval = zv;
            let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
            let mut _t: uint32_t = (*_z2).u1.type_info;
            (*_z1).value.counted = _gc;
            (*_z1).u1.type_info = _t;
            if crate::zend_type_core::constant_copy_addref(
                _t,
                if crate::zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
                    zval_gc_flags((*_gc).gc.u.type_info)
                } else {
                    0 as uint32_t
                },
                if crate::zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
                    zval_gc_type((*_gc).gc.u.type_info) as ::core::ffi::c_int
                } else {
                    0 as ::core::ffi::c_int
                },
            ) {
                zend_gc_addref(&raw mut (*_gc).gc);
            } else if crate::zend_type_core::constant_copy_ctor(
                _t,
                if crate::zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
                    zval_gc_flags((*_gc).gc.u.type_info)
                } else {
                    0 as uint32_t
                },
                if crate::zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
                    zval_gc_type((*_gc).gc.u.type_info) as ::core::ffi::c_int
                } else {
                    0 as ::core::ffi::c_int
                },
            ) {
                zval_copy_ctor_func(_z1 as *mut zval);
            }
        } else {
            let mut tmp: zval = _zval_struct {
                value: _zend_value { lval: 0 },
                u1: C2RustUnnamed_0 { type_info: 0 },
                u2: C2RustUnnamed { next: 0 },
            };
            let mut short_circuited: bool = false;
            let mut ast_ref: *mut zend_ast_ref = (*p).value.ast;
            let mut ast_is_refcounted: bool =
                crate::zend_type_core::ast_refcounted(
                    zval_gc_flags((*ast_ref).gc.u.type_info),
                );
            if ast_is_refcounted {
                zend_gc_addref(&raw mut (*ast_ref).gc);
            }
            let mut result: zend_result = (zend_ast_evaluate_ex(
                &raw mut tmp,
                ast,
                scope as *mut zend_class_entry,
                &raw mut short_circuited,
                ctx,
            ) as ::core::ffi::c_int
                != SUCCESS as ::core::ffi::c_int)
                as ::core::ffi::c_int as zend_result;
            if crate::zend_type_core::value_is_nonzero(ast_is_refcounted as ::core::ffi::c_int)
                && zend_gc_delref(&raw mut (*ast_ref).gc) == 0
            {
                rc_dtor_func(ast_ref as *mut zend_refcounted);
            }
            if crate::zend_type_core::constant_eval_failed(
                result as ::core::ffi::c_int,
            ) {
                return FAILURE;
            }
            zval_ptr_dtor_nogc(p as *mut zval);
            let mut _z1_0: *mut zval = p;
            let mut _z2_0: *const zval = &raw mut tmp;
            let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
            let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
            (*_z1_0).value.counted = _gc_0;
            (*_z1_0).u1.type_info = _t_0;
        }
    }
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn zval_update_constant_ex(
    mut p: *mut zval,
    mut scope: *mut zend_class_entry,
) -> zend_result {
    let mut ctx: zend_ast_evaluate_ctx = zend_ast_evaluate_ctx {
        had_side_effects: 0 as ::core::ffi::c_int != 0,
    };
    return zval_update_constant_with_ctx(p, scope, &raw mut ctx);
}
#[no_mangle]
pub unsafe extern "C" fn zval_update_constant(mut pp: *mut zval) -> zend_result {
    return zval_update_constant_ex(
        pp,
        if crate::zend_type_core::ptr_is_present(executor_globals.current_execute_data.is_null()) {
            zend_get_executed_scope()
        } else {
            compiler_globals.active_class_entry
        },
    );
}
#[no_mangle]
pub unsafe extern "C" fn _call_user_function_impl(
    mut object: *mut zval,
    mut function_name: *mut zval,
    mut retval_ptr: *mut zval,
    mut param_count: uint32_t,
    mut params: *mut zval,
    mut named_params: *mut HashTable,
) -> zend_result {
    let mut fci: zend_fcall_info = _zend_fcall_info {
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
    fci.size = ::core::mem::size_of::<zend_fcall_info>() as usize as size_t;
    if crate::zend_type_core::ptr_is_present(object.is_null()) {
        fci.object = (*object).value.obj as *mut zend_object;
    } else {
        fci.object = ::core::ptr::null_mut::<zend_object>();
    }
    let mut _z1: *mut zval = &raw mut fci.function_name;
    let mut _z2: *const zval = function_name;
    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
    let mut _t: uint32_t = (*_z2).u1.type_info;
    (*_z1).value.counted = _gc;
    (*_z1).u1.type_info = _t;
    fci.retval = retval_ptr;
    fci.param_count = param_count;
    fci.params = params as *mut zval;
    fci.named_params = named_params;
    return zend_call_function(
        &raw mut fci,
        ::core::ptr::null_mut::<zend_fcall_info_cache>(),
    );
}
#[no_mangle]
pub unsafe extern "C" fn zend_call_function(
    mut fci: *mut zend_fcall_info,
    mut fci_cache: *mut zend_fcall_info_cache,
) -> zend_result {
    let mut param: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut must_wrap: bool = false;
    let mut current_block: u64;
    let mut i: uint32_t = 0;
    let mut call: *mut zend_execute_data = ::core::ptr::null_mut::<zend_execute_data>();
    let mut fci_cache_local: zend_fcall_info_cache = _zend_fcall_info_cache {
        function_handler: ::core::ptr::null_mut::<zend_function>(),
        calling_scope: ::core::ptr::null_mut::<zend_class_entry>(),
        called_scope: ::core::ptr::null_mut::<zend_class_entry>(),
        object: ::core::ptr::null_mut::<zend_object>(),
        closure: ::core::ptr::null_mut::<zend_object>(),
    };
    let mut func: *mut zend_function = ::core::ptr::null_mut::<zend_function>();
    let mut call_info: uint32_t = 0;
    let mut object_or_called_scope: *mut ::core::ffi::c_void =
        ::core::ptr::null_mut::<::core::ffi::c_void>();
    (*(*fci).retval).u1.type_info = IS_UNDEF as uint32_t;
    if crate::zend_type_core::call_inactive(
        executor_globals.active,
    ) {
        return FAILURE;
    }
    if crate::zend_type_core::delayed_oom_pending(
        executor_globals.delayed_oom.state as ::core::ffi::c_uint,
    ) {
        zend_handle_delayed_oom();
        if crate::zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
            return FAILURE;
        }
    }
    if crate::zend_type_core::call_pending_exception(
        crate::zend_type_core::ptr_is_present(executor_globals.exception.is_null()),
    ) {
        if crate::zend_type_core::ptr_is_present(fci_cache.is_null()) {
            zend_release_fcall_info_cache(fci_cache);
        }
        return SUCCESS;
    }
    if crate::zend_type_core::call_cache_missing(
        crate::zend_type_core::ptr_is_absent(fci_cache.is_null()),
        crate::zend_type_core::ptr_is_absent(fci_cache.is_null())
            || crate::zend_type_core::ptr_is_absent((*fci_cache).function_handler.is_null()),
    ) {
        let mut error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
        if crate::zend_type_core::ptr_is_absent(fci_cache.is_null()) {
            fci_cache = &raw mut fci_cache_local;
        }
        if !zend_is_callable_ex(
            &raw mut (*fci).function_name,
            (*fci).object,
            0 as uint32_t,
            ::core::ptr::null_mut::<*mut zend_string>(),
            fci_cache,
            &raw mut error,
        ) {
            if crate::zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
                if crate::zend_type_core::ptr_is_present(error.is_null()) {
                    _efree(error as *mut ::core::ffi::c_void);
                }
                return SUCCESS;
            }
            let mut callable_name: *mut zend_string =
                zend_get_callable_name_ex(&raw mut (*fci).function_name, (*fci).object);
            zend_throw_error(
                ::core::ptr::null_mut::<zend_class_entry>(),
                crate::zend_type_core::invalid_callback_format()
                    .as_ptr() as *const ::core::ffi::c_char,
                &raw mut (*callable_name).val as *mut ::core::ffi::c_char,
                error,
            );
            _efree(error as *mut ::core::ffi::c_void);
            zend_string_release_ex(
                callable_name as *mut zend_string,
                0 as ::core::ffi::c_int != 0,
            );
            return SUCCESS;
        }
    }
    func = (*fci_cache).function_handler;
    if crate::zend_type_core::call_object_decision(
        (*func).common.fn_flags,
        crate::zend_type_core::ptr_is_absent((*fci_cache).object.is_null()),
    ) == crate::zend_type_core::CallObject::CalledScope
    {
        object_or_called_scope = (*fci_cache).called_scope as *mut ::core::ffi::c_void;
        call_info = (ZEND_CALL_TOP_FUNCTION | ZEND_CALL_DYNAMIC) as uint32_t;
    } else {
        object_or_called_scope = (*fci_cache).object as *mut ::core::ffi::c_void;
        call_info = (ZEND_CALL_TOP_FUNCTION | ZEND_CALL_DYNAMIC | ZEND_CALL_HAS_THIS) as uint32_t;
    }
    call =
        zend_vm_stack_push_call_frame(call_info, func, (*fci).param_count, object_or_called_scope)
            as *mut zend_execute_data;
    if crate::zend_type_core::call_deprecated(
        (*func).common.fn_flags,
    ) {
        zend_deprecated_function(func);
        if crate::zend_type_core::ptr_is_present(executor_globals.exception.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            zend_vm_stack_free_call_frame(call as *mut zend_execute_data);
            zend_release_fcall_info_cache(fci_cache);
            return SUCCESS;
        }
    }
    i = 0 as uint32_t;
    loop {
        if i < (*fci).param_count {
            param = (call as *mut zval).offset(
                (ZEND_CALL_FRAME_SLOT
                    + (i.wrapping_add(1 as uint32_t) as ::core::ffi::c_int
                        - 1 as ::core::ffi::c_int)) as isize,
            );
            arg = (*fci).params.offset(i as isize) as *mut zval;
            must_wrap = 0 as ::core::ffi::c_int != 0;
            if (crate::zend_type_core::value_is_zero(zval_get_type(arg) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                (*param).u1.type_info = IS_UNDEF as uint32_t;
                (*call).This.u1.type_info |=
                    ((1 as ::core::ffi::c_int) << 26 as ::core::ffi::c_int) as uint32_t;
            } else {
                if zend_check_arg_send_type(
                    func,
                    i.wrapping_add(1 as uint32_t),
                    ZEND_SEND_BY_REF as uint32_t | ZEND_SEND_PREFER_REF as uint32_t,
                ) {
                    if !(zval_get_type(arg) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
                        as ::core::ffi::c_int as ::core::ffi::c_long
                        != 0
                    {
                        if !zend_check_arg_send_type(
                            func,
                            i.wrapping_add(1 as uint32_t),
                            ZEND_SEND_PREFER_REF as uint32_t,
                        ) {
                            zend_param_must_be_ref(func, i.wrapping_add(1 as uint32_t));
                            must_wrap = 1 as ::core::ffi::c_int != 0;
                            if crate::zend_type_core::ptr_is_present(executor_globals.exception.is_null()) as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                (*call).This.u2.num_args = i;
                                current_block = 5626876826010587169;
                                break;
                            }
                        }
                    }
                } else if zval_get_type(arg) as ::core::ffi::c_int == IS_REFERENCE
                    && crate::zend_type_core::flags_are_clear((*func).common.fn_flags, ZEND_ACC_CALL_VIA_TRAMPOLINE as uint32_t)
                {
                    arg = &raw mut (*(*arg).value.ref_0).val as *mut zval;
                }
                if !must_wrap as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                    let mut _z1: *mut zval = param;
                    let mut _z2: *const zval = arg;
                    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
                    let mut _t: uint32_t = (*_z2).u1.type_info;
                    (*_z1).value.counted = _gc;
                    (*_z1).u1.type_info = _t;
                    if crate::zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
                        zend_gc_addref(&raw mut (*_gc).gc);
                    }
                } else {
                    let mut _pz: *mut zval = arg;
                    if crate::zend_type_core::value_is_nonzero((*_pz).u1.v.type_flags as ::core::ffi::c_int) {
                        zval_addref_p(_pz as *mut zval);
                    }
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
                        } else if ::core::mem::size_of::<zend_reference>() as usize <= 112 as usize
                        {
                            _emalloc_112()
                        } else if ::core::mem::size_of::<zend_reference>() as usize <= 128 as usize
                        {
                            _emalloc_128()
                        } else if ::core::mem::size_of::<zend_reference>() as usize <= 160 as usize
                        {
                            _emalloc_160()
                        } else if ::core::mem::size_of::<zend_reference>() as usize <= 192 as usize
                        {
                            _emalloc_192()
                        } else if ::core::mem::size_of::<zend_reference>() as usize <= 224 as usize
                        {
                            _emalloc_224()
                        } else if ::core::mem::size_of::<zend_reference>() as usize <= 256 as usize
                        {
                            _emalloc_256()
                        } else if ::core::mem::size_of::<zend_reference>() as usize <= 320 as usize
                        {
                            _emalloc_320()
                        } else if ::core::mem::size_of::<zend_reference>() as usize <= 384 as usize
                        {
                            _emalloc_384()
                        } else if ::core::mem::size_of::<zend_reference>() as usize <= 448 as usize
                        {
                            _emalloc_448()
                        } else if ::core::mem::size_of::<zend_reference>() as usize <= 512 as usize
                        {
                            _emalloc_512()
                        } else if ::core::mem::size_of::<zend_reference>() as usize <= 640 as usize
                        {
                            _emalloc_640()
                        } else if ::core::mem::size_of::<zend_reference>() as usize <= 768 as usize
                        {
                            _emalloc_768()
                        } else if ::core::mem::size_of::<zend_reference>() as usize <= 896 as usize
                        {
                            _emalloc_896()
                        } else if ::core::mem::size_of::<zend_reference>() as usize <= 1024 as usize
                        {
                            _emalloc_1024()
                        } else if ::core::mem::size_of::<zend_reference>() as usize <= 1280 as usize
                        {
                            _emalloc_1280()
                        } else if ::core::mem::size_of::<zend_reference>() as usize <= 1536 as usize
                        {
                            _emalloc_1536()
                        } else if ::core::mem::size_of::<zend_reference>() as usize <= 1792 as usize
                        {
                            _emalloc_1792()
                        } else if ::core::mem::size_of::<zend_reference>() as usize <= 2048 as usize
                        {
                            _emalloc_2048()
                        } else if ::core::mem::size_of::<zend_reference>() as usize <= 2560 as usize
                        {
                            _emalloc_2560()
                        } else if ::core::mem::size_of::<zend_reference>() as usize <= 3072 as usize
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
                    })
                        as *mut zend_reference;
                    zend_gc_set_refcount(&raw mut (*_ref).gc, 1 as uint32_t);
                    (*_ref).gc.u.type_info = GC_REFERENCE as uint32_t;
                    let mut _z1_0: *mut zval = &raw mut (*_ref).val;
                    let mut _z2_0: *const zval = arg;
                    let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
                    let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
                    (*_z1_0).value.counted = _gc_0;
                    (*_z1_0).u1.type_info = _t_0;
                    (*_ref).sources.ptr = ::core::ptr::null_mut::<_zend_property_info>();
                    (*param).value.ref_0 = _ref;
                    (*param).u1.type_info = IS_REFERENCE_EX as uint32_t;
                }
            }
            i = i.wrapping_add(1);
        } else if crate::zend_type_core::ptr_is_present((*fci).named_params.is_null()) {
            current_block = 1765866445182206997;
            break;
        } else {
            current_block = 4127803603908737533;
            break;
        }
    }
    match current_block {
        1765866445182206997 => {
            let mut name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
            let mut arg_0: *mut zval = ::core::ptr::null_mut::<zval>();
            let mut arg_num: uint32_t = (*call).This.u2.num_args.wrapping_add(1 as uint32_t);
            let mut have_named_params: bool = 0 as ::core::ffi::c_int != 0;
            let mut __ht: *const HashTable = (*fci).named_params;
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
            loop {
                if !(crate::zend_type_core::value_is_positive(_count)) {
                    current_block = 4127803603908737533;
                    break;
                }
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
                    name = __key;
                    arg_0 = _z;
                    let mut must_wrap_0: bool = 0 as ::core::ffi::c_int != 0;
                    let mut target: *mut zval = ::core::ptr::null_mut::<zval>();
                    if crate::zend_type_core::ptr_is_present(name.is_null()) {
                        let mut cache_slot: [*mut ::core::ffi::c_void; 2] = [NULL, NULL];
                        have_named_params = 1 as ::core::ffi::c_int != 0;
                        target = zend_handle_named_arg(
                            &raw mut call,
                            name,
                            &raw mut arg_num,
                            &raw mut cache_slot as *mut *mut ::core::ffi::c_void,
                        );
                        if crate::zend_type_core::ptr_is_absent(target.is_null()) {
                            current_block = 5626876826010587169;
                            break;
                        }
                    } else if have_named_params {
                        zend_throw_error(
                            ::core::ptr::null_mut::<zend_class_entry>(),
                            b"Cannot use positional argument after named argument\0" as *const u8
                                as *const ::core::ffi::c_char,
                        );
                        current_block = 5626876826010587169;
                        break;
                    } else {
                        zend_vm_stack_extend_call_frame(
                            &raw mut call,
                            arg_num.wrapping_sub(1 as uint32_t),
                            1 as uint32_t,
                        );
                        target = (call as *mut zval).offset(
                            (ZEND_CALL_FRAME_SLOT
                                + (arg_num as ::core::ffi::c_int - 1 as ::core::ffi::c_int))
                                as isize,
                        );
                    }
                    if zend_check_arg_send_type(
                        func,
                        arg_num,
                        ZEND_SEND_BY_REF as uint32_t | ZEND_SEND_PREFER_REF as uint32_t,
                    ) {
                        if !(zval_get_type(arg_0) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
                            as ::core::ffi::c_int as ::core::ffi::c_long
                            != 0
                        {
                            if !zend_check_arg_send_type(
                                func,
                                arg_num,
                                ZEND_SEND_PREFER_REF as uint32_t,
                            ) {
                                zend_param_must_be_ref(func, arg_num);
                                must_wrap_0 = 1 as ::core::ffi::c_int != 0;
                                if crate::zend_type_core::ptr_is_present(executor_globals.exception.is_null()) as ::core::ffi::c_int
                                    as ::core::ffi::c_long
                                    != 0
                                {
                                    current_block = 5626876826010587169;
                                    break;
                                }
                            }
                        }
                    } else if zval_get_type(arg_0) as ::core::ffi::c_int == IS_REFERENCE
                        && crate::zend_type_core::flags_are_clear((*func).common.fn_flags, ZEND_ACC_CALL_VIA_TRAMPOLINE as uint32_t)
                    {
                        arg_0 = &raw mut (*(*arg_0).value.ref_0).val as *mut zval;
                    }
                    if !must_wrap_0 as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                        let mut _z1_1: *mut zval = target;
                        let mut _z2_1: *const zval = arg_0;
                        let mut _gc_1: *mut zend_refcounted = (*_z2_1).value.counted;
                        let mut _t_1: uint32_t = (*_z2_1).u1.type_info;
                        (*_z1_1).value.counted = _gc_1;
                        (*_z1_1).u1.type_info = _t_1;
                        if crate::zend_type_core::flags_any_set(_t_1, Z_TYPE_FLAGS_MASK as uint32_t) {
                            zend_gc_addref(&raw mut (*_gc_1).gc);
                        }
                    } else {
                        let mut _pz_0: *mut zval = arg_0;
                        if crate::zend_type_core::value_is_nonzero((*_pz_0).u1.v.type_flags as ::core::ffi::c_int)
                        {
                            zval_addref_p(_pz_0 as *mut zval);
                        }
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
                        })
                            as *mut zend_reference;
                        zend_gc_set_refcount(&raw mut (*_ref_0).gc, 1 as uint32_t);
                        (*_ref_0).gc.u.type_info = GC_REFERENCE as uint32_t;
                        let mut _z1_2: *mut zval = &raw mut (*_ref_0).val;
                        let mut _z2_2: *const zval = arg_0;
                        let mut _gc_2: *mut zend_refcounted = (*_z2_2).value.counted;
                        let mut _t_2: uint32_t = (*_z2_2).u1.type_info;
                        (*_z1_2).value.counted = _gc_2;
                        (*_z1_2).u1.type_info = _t_2;
                        (*_ref_0).sources.ptr = ::core::ptr::null_mut::<_zend_property_info>();
                        (*target).value.ref_0 = _ref_0;
                        (*target).u1.type_info = IS_REFERENCE_EX as uint32_t;
                    }
                    if crate::zend_type_core::ptr_is_absent(name.is_null()) {
                        (*call).This.u2.num_args = (*call).This.u2.num_args.wrapping_add(1);
                        arg_num = arg_num.wrapping_add(1);
                    }
                }
                _count = _count.wrapping_sub(1);
            }
        }
        _ => {}
    }
    match current_block {
        4127803603908737533 => {
            if ((*call).This.u1.type_info
                & ((1 as ::core::ffi::c_int) << 26 as ::core::ffi::c_int) as uint32_t
                != 0) as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                (*call).prev_execute_data = ::core::ptr::null_mut::<zend_execute_data>();
                if zend_handle_undef_args(call as *mut zend_execute_data) as ::core::ffi::c_int
                    == FAILURE as ::core::ffi::c_int
                {
                    zend_vm_stack_free_args(call as *mut zend_execute_data);
                    zend_vm_stack_free_call_frame(call as *mut zend_execute_data);
                    zend_release_fcall_info_cache(fci_cache);
                    return SUCCESS;
                }
            }
            if ((*func).op_array.fn_flags
                & ((1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int) as uint32_t
                != 0) as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                let mut call_info_0: uint32_t = 0;
                zend_gc_addref(
                    &raw mut (*((func as *mut ::core::ffi::c_char)
                        .offset(-(::core::mem::size_of::<zend_object>() as usize as isize))
                        as *mut zend_object))
                        .gc,
                );
                call_info_0 = ZEND_CALL_CLOSURE as uint32_t;
                if crate::zend_type_core::flags_any_set((*func).common.fn_flags, ZEND_ACC_FAKE_CLOSURE as uint32_t) {
                    call_info_0 |= ZEND_CALL_FAKE_CLOSURE as uint32_t;
                }
                (*call).This.u1.type_info |= call_info_0;
            }
            if crate::zend_type_core::flags_any_set((*func).common.fn_flags, ZEND_ACC_CALL_VIA_TRAMPOLINE as uint32_t) {
                (*fci_cache).function_handler = ::core::ptr::null_mut::<zend_function>();
            }
            let mut orig_fake_scope: *const zend_class_entry = executor_globals.fake_scope;
            executor_globals.fake_scope = ::core::ptr::null::<zend_class_entry>();
            if (*func).type_0 as ::core::ffi::c_int == ZEND_USER_FUNCTION {
                let mut orig_jit_trace_num: uint32_t = executor_globals.jit_trace_num;
                zend_init_func_execute_data(
                    call as *mut zend_execute_data,
                    &raw mut (*func).op_array,
                    (*fci).retval,
                );
                if zend_observer_fcall_op_array_extension != -(1 as ::core::ffi::c_int) {
                    zend_observer_fcall_begin(call);
                }
                zend_execute_ex.expect("non-null function pointer")(call);
                executor_globals.jit_trace_num = orig_jit_trace_num;
            } else {
                (*(*fci).retval).u1.type_info = IS_NULL as uint32_t;
                (*call).prev_execute_data =
                    executor_globals.current_execute_data as *mut zend_execute_data;
                executor_globals.current_execute_data = call as *mut _zend_execute_data;
                if zend_observer_fcall_op_array_extension != -(1 as ::core::ffi::c_int) {
                    zend_observer_fcall_begin(call);
                }
                if zend_execute_internal.is_none() as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    (*func)
                        .internal_function
                        .handler
                        .expect("non-null function pointer")(
                        call as *mut zend_execute_data,
                        (*fci).retval,
                    );
                } else {
                    zend_execute_internal.expect("non-null function pointer")(call, (*fci).retval);
                }
                if zend_observer_fcall_op_array_extension != -(1 as ::core::ffi::c_int) {
                    zend_observer_fcall_end(call, (*fci).retval);
                }
                executor_globals.current_execute_data =
                    (*call).prev_execute_data as *mut _zend_execute_data;
                zend_vm_stack_free_args(call as *mut zend_execute_data);
                if ((*call).This.u1.type_info
                    & ((1 as ::core::ffi::c_int) << 27 as ::core::ffi::c_int) as uint32_t
                    != 0) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    zend_array_release((*call).extra_named_params as *mut zend_array);
                }
                if crate::zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
                    zval_ptr_dtor((*fci).retval as *mut zval);
                    (*(*fci).retval).u1.type_info = IS_UNDEF as uint32_t;
                }
            }
            if zend_atomic_bool_exchange_ex(
                &raw mut executor_globals.vm_interrupt,
                0 as ::core::ffi::c_int != 0,
            ) as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                if zend_atomic_bool_load_ex(&raw mut executor_globals.timed_out) {
                    zend_timeout();
                } else if (executor_globals.delayed_oom.state as ::core::ffi::c_uint
                    != ZEND_OOM_STATE_NONE as ::core::ffi::c_int as ::core::ffi::c_uint)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    zend_handle_delayed_oom();
                    zval_ptr_dtor((*fci).retval as *mut zval);
                    (*(*fci).retval).u1.type_info = IS_UNDEF as uint32_t;
                } else if zend_interrupt_function.is_some() {
                    zend_interrupt_function.expect("non-null function pointer")(
                        executor_globals.current_execute_data as *mut zend_execute_data,
                    );
                }
            }
            if ((*call).This.u1.type_info
                & ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int) as uint32_t
                != 0) as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                zend_object_release((*call).This.value.obj as *mut zend_object);
            }
            executor_globals.fake_scope = orig_fake_scope;
            zend_vm_stack_free_call_frame(call as *mut zend_execute_data);
            if crate::zend_type_core::ptr_is_present(executor_globals.exception.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                if crate::zend_type_core::ptr_is_absent(executor_globals.current_execute_data.is_null()) as ::core::ffi::c_int
                    as ::core::ffi::c_long
                    != 0
                {
                    zend_throw_exception_internal(::core::ptr::null_mut::<zend_object>());
                } else if crate::zend_type_core::ptr_is_present((*executor_globals.current_execute_data).func.is_null())
                    && (*(*executor_globals.current_execute_data).func)
                        .common
                        .type_0 as ::core::ffi::c_int
                        != ZEND_INTERNAL_FUNCTION
                {
                    zend_rethrow_exception(
                        executor_globals.current_execute_data as *mut zend_execute_data,
                    );
                }
            }
            return SUCCESS;
        }
        _ => {
            zend_vm_stack_free_args(call as *mut zend_execute_data);
            if crate::zend_type_core::flags_any_set((*call).This.u1.type_info, ZEND_CALL_HAS_EXTRA_NAMED_PARAMS as uint32_t) {
                zend_free_extra_named_params((*call).extra_named_params);
            }
            zend_vm_stack_free_call_frame(call as *mut zend_execute_data);
            zend_release_fcall_info_cache(fci_cache);
            return SUCCESS;
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn zend_call_known_function(
    mut fn_0: *mut zend_function,
    mut object: *mut zend_object,
    mut called_scope: *mut zend_class_entry,
    mut retval_ptr: *mut zval,
    mut param_count: uint32_t,
    mut params: *mut zval,
    mut named_params: *mut HashTable,
) {
    let mut retval: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut fci: zend_fcall_info = _zend_fcall_info {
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
    let mut fcic: zend_fcall_info_cache = _zend_fcall_info_cache {
        function_handler: ::core::ptr::null_mut::<zend_function>(),
        calling_scope: ::core::ptr::null_mut::<zend_class_entry>(),
        called_scope: ::core::ptr::null_mut::<zend_class_entry>(),
        object: ::core::ptr::null_mut::<zend_object>(),
        closure: ::core::ptr::null_mut::<zend_object>(),
    };
    fci.size = ::core::mem::size_of::<zend_fcall_info>() as usize as size_t;
    fci.object = object;
    fci.retval = if crate::zend_type_core::ptr_is_present(retval_ptr.is_null()) {
        retval_ptr
    } else {
        &raw mut retval
    };
    fci.param_count = param_count;
    fci.params = params;
    fci.named_params = named_params;
    fci.function_name.u1.type_info = IS_UNDEF as uint32_t;
    fcic.function_handler = fn_0;
    fcic.object = object;
    fcic.called_scope = called_scope;
    let mut result: zend_result = zend_call_function(&raw mut fci, &raw mut fcic);
    if crate::zend_type_core::known_call_failed(
        result as ::core::ffi::c_int,
    ) {
        if crate::zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
            zend_error_noreturn(
                E_CORE_ERROR,
                crate::zend_type_core::couldnt_execute_format()
                    .as_ptr() as *const ::core::ffi::c_char,
                if crate::zend_type_core::ptr_is_present((*fn_0).common.scope.is_null()) {
                    &raw mut (*(*(*fn_0).common.scope).name).val as *mut ::core::ffi::c_char
                        as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
                crate::zend_type_core::known_scope_separator(
                    crate::zend_type_core::ptr_is_present((*fn_0).common.scope.is_null()),
                )
                .as_ptr() as *const ::core::ffi::c_char,
                &raw mut (*(*fn_0).common.function_name).val as *mut ::core::ffi::c_char,
            );
        }
    }
    if crate::zend_type_core::ptr_is_absent(retval_ptr.is_null()) {
        zval_ptr_dtor(&raw mut retval);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_call_known_instance_method_with_2_params(
    mut fn_0: *mut zend_function,
    mut object: *mut zend_object,
    mut retval_ptr: *mut zval,
    mut param1: *mut zval,
    mut param2: *mut zval,
) {
    let mut params: [zval; 2] = [_zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    }; 2];
    let mut _z1: *mut zval =
        (&raw mut params as *mut zval).offset(0 as ::core::ffi::c_int as isize) as *mut zval;
    let mut _z2: *const zval = param1;
    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
    let mut _t: uint32_t = (*_z2).u1.type_info;
    (*_z1).value.counted = _gc;
    (*_z1).u1.type_info = _t;
    let mut _z1_0: *mut zval =
        (&raw mut params as *mut zval).offset(1 as ::core::ffi::c_int as isize) as *mut zval;
    let mut _z2_0: *const zval = param2;
    let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
    let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
    (*_z1_0).value.counted = _gc_0;
    (*_z1_0).u1.type_info = _t_0;
    zend_call_known_instance_method(
        fn_0,
        object,
        retval_ptr,
        2 as uint32_t,
        &raw mut params as *mut zval,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zend_call_method_if_exists(
    mut object: *mut zend_object,
    mut method_name: *mut zend_string,
    mut retval: *mut zval,
    mut param_count: uint32_t,
    mut params: *mut zval,
) -> zend_result {
    let mut zval_method: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut fcc: zend_fcall_info_cache = _zend_fcall_info_cache {
        function_handler: ::core::ptr::null_mut::<zend_function>(),
        calling_scope: ::core::ptr::null_mut::<zend_class_entry>(),
        called_scope: ::core::ptr::null_mut::<zend_class_entry>(),
        object: ::core::ptr::null_mut::<zend_object>(),
        closure: ::core::ptr::null_mut::<zend_object>(),
    };
    let mut __z: *mut zval = &raw mut zval_method;
    let mut __s: *mut zend_string = method_name;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info =
        crate::zend_type_core::method_string_type_info(
            zval_gc_flags((*__s).gc.u.type_info),
        );
    if !zend_is_callable_ex(
        &raw mut zval_method,
        object,
        crate::zend_type_core::method_if_exists_flags(),
        ::core::ptr::null_mut::<*mut zend_string>(),
        &raw mut fcc,
        ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
    ) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        (*retval).u1.type_info = IS_UNDEF as uint32_t;
        return FAILURE;
    }
    zend_call_known_fcc(
        &raw mut fcc,
        retval,
        param_count,
        params,
        ::core::ptr::null_mut::<HashTable>(),
    );
    zend_release_fcall_info_cache(&raw mut fcc);
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn zend_is_valid_class_name(mut name: *mut zend_string) -> bool {
    let mut i: size_t = 0 as size_t;
    while i < (*name).len {
        let mut c: ::core::ffi::c_uchar = *(&raw mut (*name).val as *mut ::core::ffi::c_char)
            .offset(i as isize) as ::core::ffi::c_uchar;
        if !crate::zend_type_core::class_name_char_valid(c) {
            return 0 as ::core::ffi::c_int != 0;
        }
        i = i.wrapping_add(1);
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[no_mangle]
pub unsafe extern "C" fn zend_lookup_class_ex(
    mut name: *mut zend_string,
    mut key: *mut zend_string,
    mut flags: uint32_t,
) -> *mut zend_class_entry {
    let mut ce: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut lc_name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut autoload_name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut ce_cache: uint32_t = 0 as uint32_t;
    if crate::zend_type_core::lookup_cache_usable(
        zstr_has_ce_cache(name),
        zend_gc_refcount(&raw mut (*name).gc),
        ::core::mem::size_of::<*mut ::core::ffi::c_void>(),
        compiler_globals.map_ptr_last,
    ) {
        ce_cache = zend_gc_refcount(&raw mut (*name).gc);
        ce = *((compiler_globals.map_ptr_base as *mut ::core::ffi::c_char).offset(ce_cache as isize)
            as *mut *mut ::core::ffi::c_void as *mut *mut zend_class_entry);
        if crate::zend_type_core::ptr_is_present(ce.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            return ce;
        }
    }
    match crate::zend_type_core::lookup_name_decision(
        crate::zend_type_core::ptr_is_present(key.is_null()),
        (*name).len,
        if crate::zend_type_core::value_is_zero((*name).len) {
            0 as uint8_t
        } else {
            *(&raw mut (*name).val as *mut ::core::ffi::c_char)
                .offset(0 as ::core::ffi::c_int as isize)
                as uint8_t
        },
    ) {
        crate::zend_type_core::LookupName::Key => {
            lc_name = key;
        }
        crate::zend_type_core::LookupName::Empty
        | crate::zend_type_core::LookupName::BackslashOnly => {
            return ::core::ptr::null_mut::<zend_class_entry>();
        }
        crate::zend_type_core::LookupName::StripBackslash => {
            lc_name = zend_string_alloc(
                (*name).len.wrapping_sub(1 as size_t),
                0 as ::core::ffi::c_int != 0,
            ) as *mut zend_string;
            zend_str_tolower_copy(
                &raw mut (*lc_name).val as *mut ::core::ffi::c_char,
                (&raw mut (*name).val as *mut ::core::ffi::c_char)
                    .offset(1 as ::core::ffi::c_int as isize),
                (*name).len.wrapping_sub(1 as size_t),
            );
        }
        crate::zend_type_core::LookupName::Tolower => {
            lc_name = zend_string_tolower(name);
        }
    }
    zv = zend_hash_find(executor_globals.class_table, lc_name as *mut zend_string) as *mut zval;
    if crate::zend_type_core::ptr_is_present(zv.is_null()) {
        if crate::zend_type_core::ptr_is_absent(key.is_null()) {
            zend_string_release_ex(lc_name as *mut zend_string, 0 as ::core::ffi::c_int != 0);
        }
        ce = (*zv).value.ptr as *mut zend_class_entry;
        if ((*ce).ce_flags & ((1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int) as uint32_t
            == 0) as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            if crate::zend_type_core::lookup_unlinked_allowed(
                flags,
                (*ce).ce_flags,
            ) {
                if crate::zend_type_core::ptr_is_absent(compiler_globals.unlinked_uses.is_null()) {
                    compiler_globals.unlinked_uses = (if 0 != 0 {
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
                        compiler_globals.unlinked_uses,
                        0 as uint32_t,
                        None,
                        0 as ::core::ffi::c_int != 0,
                    );
                }
                zend_hash_index_add_empty_element(
                    compiler_globals.unlinked_uses,
                    ce as uintptr_t as zend_long as zend_ulong,
                );
                return ce;
            }
            return ::core::ptr::null_mut::<zend_class_entry>();
        }
        if crate::zend_type_core::lookup_ce_cache_store(
            ce_cache,
            compiler_globals.in_compilation,
            (*ce).ce_flags,
        ) {
            let ref mut fresh1 = *((compiler_globals.map_ptr_base as *mut ::core::ffi::c_char)
                .offset(ce_cache as isize)
                as *mut *mut ::core::ffi::c_void
                as *mut *mut zend_class_entry);
            *fresh1 = ce;
        }
        return ce;
    }
    if crate::zend_type_core::lookup_no_autoload(
        flags,
        zend_is_compiling(),
    ) {
        if crate::zend_type_core::ptr_is_absent(key.is_null()) {
            zend_string_release_ex(lc_name as *mut zend_string, 0 as ::core::ffi::c_int != 0);
        }
        return ::core::ptr::null_mut::<zend_class_entry>();
    }
    if zend_autoload.is_none() {
        if crate::zend_type_core::ptr_is_absent(key.is_null()) {
            zend_string_release_ex(lc_name as *mut zend_string, 0 as ::core::ffi::c_int != 0);
        }
        return ::core::ptr::null_mut::<zend_class_entry>();
    }
    if crate::zend_type_core::lookup_invalid_name_rejected(
        crate::zend_type_core::ptr_is_present(key.is_null()),
        zstr_has_ce_cache(name),
        zend_is_valid_class_name(name),
    ) {
        zend_string_release_ex(lc_name as *mut zend_string, 0 as ::core::ffi::c_int != 0);
        return ::core::ptr::null_mut::<zend_class_entry>();
    }
    if crate::zend_type_core::ptr_is_absent(executor_globals.in_autoload.is_null()) {
        executor_globals.in_autoload = (if 0 != 0 {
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
            executor_globals.in_autoload,
            8 as uint32_t,
            None,
            0 as ::core::ffi::c_int != 0,
        );
    }
    if zend_hash_add_empty_element(executor_globals.in_autoload, lc_name as *mut zend_string)
        .is_null()
    {
        if crate::zend_type_core::ptr_is_absent(key.is_null()) {
            zend_string_release_ex(lc_name as *mut zend_string, 0 as ::core::ffi::c_int != 0);
        }
        return ::core::ptr::null_mut::<zend_class_entry>();
    }
    if *(&raw mut (*name).val as *mut ::core::ffi::c_char).offset(0 as ::core::ffi::c_int as isize)
        as ::core::ffi::c_int
        == '\\' as i32
    {
        autoload_name = zend_string_init(
            (&raw mut (*name).val as *mut ::core::ffi::c_char)
                .offset(1 as ::core::ffi::c_int as isize),
            (*name).len.wrapping_sub(1 as size_t),
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
    } else {
        autoload_name = zend_string_copy(name as *mut zend_string) as *mut zend_string;
    }
    let mut previous_filename: *mut zend_string = executor_globals.filename_override;
    let mut previous_lineno: zend_long = executor_globals.lineno_override;
    executor_globals.filename_override = ::core::ptr::null_mut::<zend_string>();
    executor_globals.lineno_override = -(1 as ::core::ffi::c_int) as zend_long;
    zend_exception_save();
    ce = zend_autoload.expect("non-null function pointer")(autoload_name, lc_name);
    zend_exception_restore();
    executor_globals.filename_override = previous_filename;
    executor_globals.lineno_override = previous_lineno;
    zend_string_release_ex(
        autoload_name as *mut zend_string,
        0 as ::core::ffi::c_int != 0,
    );
    zend_hash_del(executor_globals.in_autoload, lc_name as *mut zend_string);
    if crate::zend_type_core::ptr_is_absent(key.is_null()) {
        zend_string_release_ex(lc_name as *mut zend_string, 0 as ::core::ffi::c_int != 0);
    }
    if crate::zend_type_core::ptr_is_present(ce.is_null()) {
        if crate::zend_type_core::value_is_nonzero(ce_cache) {
            let ref mut fresh2 = *((compiler_globals.map_ptr_base as *mut ::core::ffi::c_char)
                .offset(ce_cache as isize)
                as *mut *mut ::core::ffi::c_void
                as *mut *mut zend_class_entry);
            *fresh2 = ce;
        }
    }
    return ce;
}
#[no_mangle]
pub unsafe extern "C" fn zend_lookup_class(mut name: *mut zend_string) -> *mut zend_class_entry {
    return zend_lookup_class_ex(name, ::core::ptr::null_mut::<zend_string>(), 0 as uint32_t);
}
#[no_mangle]
pub unsafe extern "C" fn zend_get_called_scope(
    mut ex: *mut zend_execute_data,
) -> *mut zend_class_entry {
    while crate::zend_type_core::ptr_is_present(ex.is_null()) {
        match crate::zend_type_core::called_scope_decision(
            zval_get_type(&raw mut (*ex).This) as ::core::ffi::c_int,
            crate::zend_type_core::ptr_is_present((*ex).This.value.ce.is_null()),
            crate::zend_type_core::ptr_is_absent((*ex).func.is_null()),
            if crate::zend_type_core::ptr_is_absent((*ex).func.is_null()) {
                0 as ::core::ffi::c_int
            } else {
                (*(*ex).func).type_0 as ::core::ffi::c_int
            },
            crate::zend_type_core::ptr_is_present((*ex).func.is_null())
                && !(*(*ex).func).common.scope.is_null(),
        ) {
            crate::zend_type_core::CalledScopePick::ObjectCe => {
                return (*(*ex).This.value.obj).ce as *mut zend_class_entry;
            }
            crate::zend_type_core::CalledScopePick::Ce => {
                return (*ex).This.value.ce as *mut zend_class_entry;
            }
            crate::zend_type_core::CalledScopePick::Null => {
                return ::core::ptr::null_mut::<zend_class_entry>();
            }
            crate::zend_type_core::CalledScopePick::Walk => {}
        }
        ex = (*ex).prev_execute_data as *mut zend_execute_data;
    }
    return ::core::ptr::null_mut::<zend_class_entry>();
}
#[no_mangle]
pub unsafe extern "C" fn zend_get_this_object(mut ex: *mut zend_execute_data) -> *mut zend_object {
    while crate::zend_type_core::ptr_is_present(ex.is_null()) {
        match crate::zend_type_core::this_object_decision(
            zval_get_type(&raw mut (*ex).This) as ::core::ffi::c_int,
            crate::zend_type_core::ptr_is_absent((*ex).func.is_null()),
            if crate::zend_type_core::ptr_is_absent((*ex).func.is_null()) {
                0 as ::core::ffi::c_int
            } else {
                (*(*ex).func).type_0 as ::core::ffi::c_int
            },
            crate::zend_type_core::ptr_is_present((*ex).func.is_null())
                && !(*(*ex).func).common.scope.is_null(),
        ) {
            crate::zend_type_core::ThisObjectPick::Object => {
                return (*ex).This.value.obj as *mut zend_object;
            }
            crate::zend_type_core::ThisObjectPick::Null => {
                return ::core::ptr::null_mut::<zend_object>();
            }
            crate::zend_type_core::ThisObjectPick::Walk => {}
        }
        ex = (*ex).prev_execute_data as *mut zend_execute_data;
    }
    return ::core::ptr::null_mut::<zend_object>();
}
#[no_mangle]
pub unsafe extern "C" fn zend_eval_stringl(
    mut str: *const ::core::ffi::c_char,
    mut str_len: size_t,
    mut retval_ptr: *mut zval,
    mut string_name: *const ::core::ffi::c_char,
) -> zend_result {
    let mut new_op_array: *mut zend_op_array = ::core::ptr::null_mut::<zend_op_array>();
    let mut original_compiler_options: uint32_t = 0;
    let mut retval: zend_result = SUCCESS;
    let mut code_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if crate::zend_type_core::eval_wrap_return(
        crate::zend_type_core::ptr_is_absent(retval_ptr.is_null()),
    ) {
        code_str = zend_string_concat3(
            crate::zend_type_core::eval_return_prefix().as_ptr()
                as *const ::core::ffi::c_char,
            (crate::zend_type_core::eval_return_prefix().len() as size_t)
                .wrapping_sub(1 as size_t),
            str,
            str_len,
            crate::zend_type_core::eval_return_suffix().as_ptr()
                as *const ::core::ffi::c_char,
            (crate::zend_type_core::eval_return_suffix().len() as size_t)
                .wrapping_sub(1 as size_t),
        ) as *mut zend_string;
    } else {
        code_str = zend_string_init(str, str_len, 0 as ::core::ffi::c_int != 0) as *mut zend_string;
    }
    original_compiler_options = compiler_globals.compiler_options;
    compiler_globals.compiler_options = ZEND_COMPILE_DEFAULT_FOR_EVAL as uint32_t;
    new_op_array = zend_compile_string.expect("non-null function pointer")(
        code_str,
        string_name,
        ZEND_COMPILE_POSITION_AFTER_OPEN_TAG,
    );
    compiler_globals.compiler_options = original_compiler_options;
    if crate::zend_type_core::ptr_is_present(new_op_array.is_null()) {
        let mut local_retval: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        executor_globals.no_extensions = 1 as ::core::ffi::c_int != 0;
        (*new_op_array).scope = zend_get_executed_scope();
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
            local_retval.u1.type_info = IS_UNDEF as uint32_t;
            zend_execute(new_op_array, &raw mut local_retval);
        } else {
            executor_globals.bailout = __orig_bailout;
            destroy_op_array(new_op_array);
            if 0 != 0 {
                if ::core::mem::size_of::<zend_op_array>() as usize <= 8 as usize {
                    _efree_8(new_op_array as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 16 as usize {
                    _efree_16(new_op_array as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 24 as usize {
                    _efree_24(new_op_array as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 32 as usize {
                    _efree_32(new_op_array as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 40 as usize {
                    _efree_40(new_op_array as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 48 as usize {
                    _efree_48(new_op_array as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 56 as usize {
                    _efree_56(new_op_array as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 64 as usize {
                    _efree_64(new_op_array as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 80 as usize {
                    _efree_80(new_op_array as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 96 as usize {
                    _efree_96(new_op_array as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 112 as usize {
                    _efree_112(new_op_array as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 128 as usize {
                    _efree_128(new_op_array as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 160 as usize {
                    _efree_160(new_op_array as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 192 as usize {
                    _efree_192(new_op_array as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 224 as usize {
                    _efree_224(new_op_array as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 256 as usize {
                    _efree_256(new_op_array as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 320 as usize {
                    _efree_320(new_op_array as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 384 as usize {
                    _efree_384(new_op_array as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 448 as usize {
                    _efree_448(new_op_array as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 512 as usize {
                    _efree_512(new_op_array as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 640 as usize {
                    _efree_640(new_op_array as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 768 as usize {
                    _efree_768(new_op_array as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 896 as usize {
                    _efree_896(new_op_array as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 1024 as usize {
                    _efree_1024(new_op_array as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 1280 as usize {
                    _efree_1280(new_op_array as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 1536 as usize {
                    _efree_1536(new_op_array as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 1792 as usize {
                    _efree_1792(new_op_array as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 2048 as usize {
                    _efree_2048(new_op_array as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 2560 as usize {
                    _efree_2560(new_op_array as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 3072 as usize {
                    _efree_3072(new_op_array as *mut ::core::ffi::c_void);
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= ZEND_MM_MAX_LARGE_SIZE
                {
                    _efree_large(
                        new_op_array as *mut ::core::ffi::c_void,
                        ::core::mem::size_of::<zend_op_array>() as size_t,
                    );
                } else {
                    _efree_huge(
                        new_op_array as *mut ::core::ffi::c_void,
                        ::core::mem::size_of::<zend_op_array>() as size_t,
                    );
                }
            } else {
                _efree(new_op_array as *mut ::core::ffi::c_void);
            }
            _zend_bailout(
                b"/home/hatch/workspace/php-src/Zend/zend_execute_API.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1405 as uint32_t,
            );
        }
        executor_globals.bailout = __orig_bailout;
        if zval_get_type(&raw mut local_retval) as ::core::ffi::c_int != IS_UNDEF {
            if crate::zend_type_core::ptr_is_present(retval_ptr.is_null()) {
                let mut _z1: *mut zval = retval_ptr;
                let mut _z2: *const zval = &raw mut local_retval;
                let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
                let mut _t: uint32_t = (*_z2).u1.type_info;
                (*_z1).value.counted = _gc;
                (*_z1).u1.type_info = _t;
            } else {
                zval_ptr_dtor(&raw mut local_retval);
            }
        } else if crate::zend_type_core::ptr_is_present(retval_ptr.is_null()) {
            (*retval_ptr).u1.type_info = IS_NULL as uint32_t;
        }
        executor_globals.no_extensions = 0 as ::core::ffi::c_int != 0;
        zend_destroy_static_vars(new_op_array);
        destroy_op_array(new_op_array);
        if 0 != 0 {
            if ::core::mem::size_of::<zend_op_array>() as usize <= 8 as usize {
                _efree_8(new_op_array as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_op_array>() as usize <= 16 as usize {
                _efree_16(new_op_array as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_op_array>() as usize <= 24 as usize {
                _efree_24(new_op_array as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_op_array>() as usize <= 32 as usize {
                _efree_32(new_op_array as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_op_array>() as usize <= 40 as usize {
                _efree_40(new_op_array as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_op_array>() as usize <= 48 as usize {
                _efree_48(new_op_array as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_op_array>() as usize <= 56 as usize {
                _efree_56(new_op_array as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_op_array>() as usize <= 64 as usize {
                _efree_64(new_op_array as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_op_array>() as usize <= 80 as usize {
                _efree_80(new_op_array as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_op_array>() as usize <= 96 as usize {
                _efree_96(new_op_array as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_op_array>() as usize <= 112 as usize {
                _efree_112(new_op_array as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_op_array>() as usize <= 128 as usize {
                _efree_128(new_op_array as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_op_array>() as usize <= 160 as usize {
                _efree_160(new_op_array as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_op_array>() as usize <= 192 as usize {
                _efree_192(new_op_array as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_op_array>() as usize <= 224 as usize {
                _efree_224(new_op_array as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_op_array>() as usize <= 256 as usize {
                _efree_256(new_op_array as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_op_array>() as usize <= 320 as usize {
                _efree_320(new_op_array as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_op_array>() as usize <= 384 as usize {
                _efree_384(new_op_array as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_op_array>() as usize <= 448 as usize {
                _efree_448(new_op_array as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_op_array>() as usize <= 512 as usize {
                _efree_512(new_op_array as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_op_array>() as usize <= 640 as usize {
                _efree_640(new_op_array as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_op_array>() as usize <= 768 as usize {
                _efree_768(new_op_array as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_op_array>() as usize <= 896 as usize {
                _efree_896(new_op_array as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_op_array>() as usize <= 1024 as usize {
                _efree_1024(new_op_array as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_op_array>() as usize <= 1280 as usize {
                _efree_1280(new_op_array as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_op_array>() as usize <= 1536 as usize {
                _efree_1536(new_op_array as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_op_array>() as usize <= 1792 as usize {
                _efree_1792(new_op_array as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_op_array>() as usize <= 2048 as usize {
                _efree_2048(new_op_array as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_op_array>() as usize <= 2560 as usize {
                _efree_2560(new_op_array as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_op_array>() as usize <= 3072 as usize {
                _efree_3072(new_op_array as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<zend_op_array>() as usize <= ZEND_MM_MAX_LARGE_SIZE {
                _efree_large(
                    new_op_array as *mut ::core::ffi::c_void,
                    ::core::mem::size_of::<zend_op_array>() as size_t,
                );
            } else {
                _efree_huge(
                    new_op_array as *mut ::core::ffi::c_void,
                    ::core::mem::size_of::<zend_op_array>() as size_t,
                );
            }
        } else {
            _efree(new_op_array as *mut ::core::ffi::c_void);
        }
        retval = SUCCESS;
    } else {
        retval = FAILURE;
    }
    zend_string_release(code_str as *mut zend_string);
    return retval;
}
#[no_mangle]
pub unsafe extern "C" fn zend_eval_string(
    mut str: *const ::core::ffi::c_char,
    mut retval_ptr: *mut zval,
    mut string_name: *const ::core::ffi::c_char,
) -> zend_result {
    return zend_eval_stringl(str, strlen(str), retval_ptr, string_name);
}
#[no_mangle]
pub unsafe extern "C" fn zend_eval_stringl_ex(
    mut str: *const ::core::ffi::c_char,
    mut str_len: size_t,
    mut retval_ptr: *mut zval,
    mut string_name: *const ::core::ffi::c_char,
    mut handle_exceptions: bool,
) -> zend_result {
    let mut result: zend_result = SUCCESS;
    result = zend_eval_stringl(str, str_len, retval_ptr, string_name);
    if crate::zend_type_core::eval_handle_exception(
        handle_exceptions,
        crate::zend_type_core::ptr_is_present(executor_globals.exception.is_null()),
    ) {
        result = zend_exception_error(executor_globals.exception, E_ERROR);
    }
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn zend_eval_string_ex(
    mut str: *const ::core::ffi::c_char,
    mut retval_ptr: *mut zval,
    mut string_name: *const ::core::ffi::c_char,
    mut handle_exceptions: bool,
) -> zend_result {
    return zend_eval_stringl_ex(str, strlen(str), retval_ptr, string_name, handle_exceptions);
}
#[no_mangle]
pub unsafe extern "C" fn zend_timeout() -> ! {
    zend_atomic_bool_store_ex(&raw mut executor_globals.timed_out, false_0 != 0);
    zend_set_timeout_ex(0 as zend_long, 1 as ::core::ffi::c_int != 0);
    zend_error_noreturn(
        E_ERROR,
        crate::zend_type_core::timeout_format().as_ptr()
            as *const ::core::ffi::c_char,
        executor_globals.timeout_seconds,
        crate::zend_type_core::timeout_plural_literal(
            executor_globals.timeout_seconds,
        )
        .as_ptr() as *const ::core::ffi::c_char,
    );
}
unsafe extern "C" fn zend_timeout_handler(mut dummy: ::core::ffi::c_int) {
    if zend_atomic_bool_load_ex(&raw mut executor_globals.timed_out) {
        let mut error_filename: *const ::core::ffi::c_char =
            ::core::ptr::null::<::core::ffi::c_char>();
        let mut error_lineno: uint32_t = 0 as uint32_t;
        let mut log_buffer: [::core::ffi::c_char; 2048] = [0; 2048];
        let mut output_len: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        if zend_is_compiling() {
            error_filename = &raw mut (*(zend_get_compiled_filename
                as unsafe extern "C" fn() -> *mut zend_string)(
            ))
            .val as *mut ::core::ffi::c_char;
            error_lineno = zend_get_compiled_lineno() as uint32_t;
        } else if zend_is_executing() {
            error_filename = zend_get_executed_filename();
            if *error_filename.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                == '[' as i32
            {
                error_filename = ::core::ptr::null::<::core::ffi::c_char>();
                error_lineno = 0 as uint32_t;
            } else {
                error_lineno = zend_get_executed_lineno();
            }
        }
        if crate::zend_type_core::ptr_is_absent(error_filename.is_null()) {
            error_filename = crate::zend_type_core::timeout_unknown_literal()
                .as_ptr() as *const ::core::ffi::c_char;
        }
        output_len = snprintf(
            &raw mut log_buffer as *mut ::core::ffi::c_char,
            ::core::mem::size_of::<[::core::ffi::c_char; 2048]>() as size_t,
            b"\nFatal error: Maximum execution time of %ld+%ld seconds exceeded (terminated) in %s on line %d\n\0"
                as *const u8 as *const ::core::ffi::c_char,
            executor_globals.timeout_seconds,
            executor_globals.hard_timeout,
            error_filename,
            error_lineno,
        );
        if output_len > 0 as ::core::ffi::c_int {
            ({
                let mut __x: ssize_t = write(
                    2 as ::core::ffi::c_int,
                    &raw mut log_buffer as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
                    if (output_len as usize)
                        < ::core::mem::size_of::<[::core::ffi::c_char; 2048]>() as usize
                    {
                        output_len as size_t
                    } else {
                        ::core::mem::size_of::<[::core::ffi::c_char; 2048]>() as size_t
                    },
                ) as ssize_t;
            });
        }
        _exit(124 as ::core::ffi::c_int);
    }
    if zend_on_timeout.is_some() {
        zend_on_timeout.expect("non-null function pointer")(
            executor_globals.timeout_seconds as ::core::ffi::c_int,
        );
    }
    zend_atomic_bool_store_ex(&raw mut executor_globals.timed_out, true_0 != 0);
    zend_atomic_bool_store_ex(&raw mut executor_globals.vm_interrupt, true_0 != 0);
    if crate::zend_type_core::value_is_positive(executor_globals.hard_timeout) {
        zend_set_timeout_ex(executor_globals.hard_timeout, 1 as ::core::ffi::c_int != 0);
    }
}
unsafe extern "C" fn zend_set_timeout_ex(mut seconds: zend_long, mut reset_signals: bool) {
    let mut t_r: itimerval = itimerval {
        it_interval: timeval {
            tv_sec: 0,
            tv_usec: 0,
        },
        it_value: timeval {
            tv_sec: 0,
            tv_usec: 0,
        },
    };
    let mut signo: ::core::ffi::c_int = 0;
    if crate::zend_type_core::value_is_negative(seconds) || seconds > 999999999 as zend_long {
        seconds = 0 as zend_long;
    }
    if crate::zend_type_core::value_is_nonzero(seconds) {
        t_r.it_value.tv_sec = seconds as __time_t;
        t_r.it_interval.tv_usec = 0 as __suseconds_t;
        t_r.it_interval.tv_sec = t_r.it_interval.tv_usec as __time_t;
        t_r.it_value.tv_usec = t_r.it_interval.tv_sec as __suseconds_t;
        setitimer(
            ITIMER_PROF,
            &raw mut t_r,
            ::core::ptr::null_mut::<itimerval>(),
        );
    }
    signo = SIGPROF;
    if reset_signals {
        zend_signal(
            signo,
            Some(zend_timeout_handler as unsafe extern "C" fn(::core::ffi::c_int) -> ()),
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_set_timeout(mut seconds: zend_long, mut reset_signals: bool) {
    executor_globals.timeout_seconds = seconds;
    zend_set_timeout_ex(seconds, reset_signals);
    zend_atomic_bool_store_ex(&raw mut executor_globals.timed_out, false_0 != 0);
}
#[no_mangle]
pub unsafe extern "C" fn zend_unset_timeout() {
    if crate::zend_type_core::value_is_nonzero(executor_globals.timeout_seconds) {
        let mut no_timeout: itimerval = itimerval {
            it_interval: timeval {
                tv_sec: 0,
                tv_usec: 0,
            },
            it_value: timeval {
                tv_sec: 0,
                tv_usec: 0,
            },
        };
        no_timeout.it_interval.tv_usec = 0 as __suseconds_t;
        no_timeout.it_interval.tv_sec = no_timeout.it_interval.tv_usec as __time_t;
        no_timeout.it_value.tv_usec = no_timeout.it_interval.tv_sec as __suseconds_t;
        no_timeout.it_value.tv_sec = no_timeout.it_value.tv_usec as __time_t;
        setitimer(
            ITIMER_PROF,
            &raw mut no_timeout,
            ::core::ptr::null_mut::<itimerval>(),
        );
    }
    zend_atomic_bool_store_ex(&raw mut executor_globals.timed_out, false_0 != 0);
}
unsafe extern "C" fn report_class_fetch_error(
    mut class_name: *mut zend_string,
    mut fetch_type: uint32_t,
) {
    match crate::zend_type_core::fetch_error_report(
        fetch_type,
        crate::zend_type_core::ptr_is_present(executor_globals.exception.is_null()),
    ) {
        crate::zend_type_core::FetchErrorReport::Silent
        | crate::zend_type_core::FetchErrorReport::Pending => {
            return;
        }
        crate::zend_type_core::FetchErrorReport::Uncaught => {
            zend_exception_uncaught_error(
                crate::zend_type_core::fetch_during_literal().as_ptr()
                    as *const ::core::ffi::c_char,
            );
            return;
        }
        crate::zend_type_core::FetchErrorReport::Throw => {}
    }
    zend_throw_or_error(
        fetch_type as ::core::ffi::c_int,
        ::core::ptr::null_mut::<zend_class_entry>(),
        crate::zend_type_core::fetch_not_found_format(fetch_type)
            .as_ptr() as *const ::core::ffi::c_char,
        &raw mut (*class_name).val as *mut ::core::ffi::c_char,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zend_fetch_class(
    mut class_name: *mut zend_string,
    mut fetch_type: uint32_t,
) -> *mut zend_class_entry {
    let mut ce: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
    let mut scope: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
    let mut fetch_sub_type: uint32_t =
        crate::zend_type_core::fetch_class_sub_type(fetch_type);
    loop {
        match fetch_sub_type {
            1 => {
                scope = zend_get_executed_scope();
                if crate::zend_type_core::ptr_is_absent(scope.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                    zend_throw_or_error(
                        fetch_type as ::core::ffi::c_int,
                        ::core::ptr::null_mut::<zend_class_entry>(),
                        crate::zend_type_core::fetch_self_no_scope_literal().as_ptr()
                            as *const ::core::ffi::c_char,
                    );
                }
                return scope;
            }
            2 => {
                scope = zend_get_executed_scope();
                if crate::zend_type_core::ptr_is_absent(scope.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                    zend_throw_or_error(
                        fetch_type as ::core::ffi::c_int,
                        ::core::ptr::null_mut::<zend_class_entry>(),
                        crate::zend_type_core::fetch_parent_no_scope_literal().as_ptr()
                            as *const ::core::ffi::c_char,
                    );
                    return ::core::ptr::null_mut::<zend_class_entry>();
                }
                if crate::zend_type_core::ptr_is_absent((*scope).c2rust_unnamed.parent.is_null()) as ::core::ffi::c_int
                    as ::core::ffi::c_long
                    != 0
                {
                    zend_throw_or_error(
                        fetch_type as ::core::ffi::c_int,
                        ::core::ptr::null_mut::<zend_class_entry>(),
                        crate::zend_type_core::fetch_parent_no_parent_literal().as_ptr()
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
                return (*scope).c2rust_unnamed.parent as *mut zend_class_entry;
            }
            3 => {
                ce = zend_get_called_scope(
                    executor_globals.current_execute_data as *mut zend_execute_data,
                );
                if crate::zend_type_core::ptr_is_absent(ce.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                    zend_throw_or_error(
                        fetch_type as ::core::ffi::c_int,
                        ::core::ptr::null_mut::<zend_class_entry>(),
                        crate::zend_type_core::fetch_static_no_scope_literal().as_ptr()
                            as *const ::core::ffi::c_char,
                    );
                    return ::core::ptr::null_mut::<zend_class_entry>();
                }
                return ce;
            }
            4 => {
                fetch_sub_type = zend_get_class_fetch_type(class_name);
                if !((crate::zend_type_core::value_is_nonzero(fetch_sub_type)) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0)
                {
                    break;
                }
            }
            _ => {
                break;
            }
        }
    }
    ce = zend_lookup_class_ex(
        class_name,
        ::core::ptr::null_mut::<zend_string>(),
        fetch_type,
    );
    if crate::zend_type_core::ptr_is_absent(ce.is_null()) {
        report_class_fetch_error(class_name, fetch_type);
        return ::core::ptr::null_mut::<zend_class_entry>();
    }
    return ce;
}
#[no_mangle]
pub unsafe extern "C" fn zend_fetch_class_with_scope(
    mut class_name: *mut zend_string,
    mut fetch_type: uint32_t,
    mut scope: *mut zend_class_entry,
) -> *mut zend_class_entry {
    let mut ce: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
    match crate::zend_type_core::fetch_class_sub_type(fetch_type) {
        1 => {
            if crate::zend_type_core::ptr_is_absent(scope.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                zend_throw_or_error(
                    fetch_type as ::core::ffi::c_int,
                    ::core::ptr::null_mut::<zend_class_entry>(),
                    crate::zend_type_core::fetch_self_no_scope_literal().as_ptr()
                        as *const ::core::ffi::c_char,
                );
            }
            return scope;
        }
        2 => {
            if crate::zend_type_core::ptr_is_absent(scope.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                zend_throw_or_error(
                    fetch_type as ::core::ffi::c_int,
                    ::core::ptr::null_mut::<zend_class_entry>(),
                    crate::zend_type_core::fetch_parent_no_scope_literal().as_ptr()
                        as *const ::core::ffi::c_char,
                );
                return ::core::ptr::null_mut::<zend_class_entry>();
            }
            if crate::zend_type_core::ptr_is_absent((*scope).c2rust_unnamed.parent.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                zend_throw_or_error(
                    fetch_type as ::core::ffi::c_int,
                    ::core::ptr::null_mut::<zend_class_entry>(),
                    crate::zend_type_core::fetch_parent_no_parent_literal().as_ptr()
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
            return (*scope).c2rust_unnamed.parent as *mut zend_class_entry;
        }
        0 => {}
        _ => {
            unreachable!();
        }
    }
    ce = zend_lookup_class_ex(
        class_name,
        ::core::ptr::null_mut::<zend_string>(),
        fetch_type,
    );
    if crate::zend_type_core::ptr_is_absent(ce.is_null()) {
        report_class_fetch_error(class_name, fetch_type);
        return ::core::ptr::null_mut::<zend_class_entry>();
    }
    return ce;
}
#[no_mangle]
pub unsafe extern "C" fn zend_fetch_class_by_name(
    mut class_name: *mut zend_string,
    mut key: *mut zend_string,
    mut fetch_type: uint32_t,
) -> *mut zend_class_entry {
    let mut ce: *mut zend_class_entry = zend_lookup_class_ex(class_name, key, fetch_type);
    if crate::zend_type_core::ptr_is_absent(ce.is_null()) {
        report_class_fetch_error(class_name, fetch_type);
        return ::core::ptr::null_mut::<zend_class_entry>();
    }
    return ce;
}
#[no_mangle]
pub unsafe extern "C" fn zend_delete_global_variable(mut name: *mut zend_string) -> zend_result {
    return zend_hash_del_ind(
        &raw mut executor_globals.symbol_table,
        name as *mut zend_string,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zend_rebuild_symbol_table() -> *mut zend_array {
    let mut ex: *mut zend_execute_data = ::core::ptr::null_mut::<zend_execute_data>();
    let mut symbol_table: *mut zend_array = ::core::ptr::null_mut::<zend_array>();
    ex = executor_globals.current_execute_data as *mut zend_execute_data;
    while crate::zend_type_core::ptr_is_present(ex.is_null())
        && crate::zend_type_core::executed_frame_skip(
            crate::zend_type_core::ptr_is_absent((*ex).func.is_null()),
            if crate::zend_type_core::ptr_is_absent((*ex).func.is_null()) {
                0 as ::core::ffi::c_int
            } else {
                (*(*ex).func).common.type_0 as ::core::ffi::c_int
            },
        )
    {
        ex = (*ex).prev_execute_data as *mut zend_execute_data;
    }
    if crate::zend_type_core::ptr_is_absent(ex.is_null()) {
        return ::core::ptr::null_mut::<zend_array>();
    }
    if crate::zend_type_core::symtable_present(
        (*ex).This.u1.type_info,
    ) {
        return (*ex).symbol_table;
    }
    (*ex).This.u1.type_info |= crate::zend_type_core::symtable_flag_bit();
    if executor_globals.symtable_cache_ptr
        > &raw mut executor_globals.symtable_cache as *mut *mut zend_array
    {
        executor_globals.symtable_cache_ptr = executor_globals.symtable_cache_ptr.offset(-1);
        (*ex).symbol_table = *executor_globals.symtable_cache_ptr;
        symbol_table = (*ex).symbol_table;
        if !crate::zend_type_core::compiled_vars_present(
            (*(*ex).func).op_array.last_var,
        ) {
            return symbol_table;
        }
        zend_hash_extend(
            symbol_table as *mut HashTable,
            (*(*ex).func).op_array.last_var as uint32_t,
            0 as ::core::ffi::c_int != 0,
        );
    } else {
        (*ex).symbol_table = (if 0 != 0 {
            if (*(*ex).func).op_array.last_var as uint32_t <= HT_MIN_SIZE as uint32_t {
                _zend_new_array_0()
            } else {
                _zend_new_array((*(*ex).func).op_array.last_var as uint32_t)
            }
        } else {
            _zend_new_array((*(*ex).func).op_array.last_var as uint32_t)
        }) as *mut zend_array;
        symbol_table = (*ex).symbol_table;
        if !crate::zend_type_core::compiled_vars_present(
            (*(*ex).func).op_array.last_var,
        ) {
            return symbol_table;
        }
        zend_hash_real_init_mixed(symbol_table as *mut HashTable);
    }
    if crate::zend_type_core::compiled_vars_present(
        (*(*ex).func).op_array.last_var,
    ) {
        let mut str: *mut *mut zend_string = (*(*ex).func).op_array.vars;
        let mut end: *mut *mut zend_string = str.offset((*(*ex).func).op_array.last_var as isize);
        let mut var: *mut zval =
            (ex as *mut zval).offset((ZEND_CALL_FRAME_SLOT + 0 as ::core::ffi::c_int) as isize);
        loop {
            _zend_hash_append_ind(symbol_table as *mut HashTable, *str, var as *mut zval);
            str = str.offset(1);
            var = var.offset(1);
            if !(str != end) {
                break;
            }
        }
    }
    return symbol_table;
}
#[no_mangle]
pub unsafe extern "C" fn zend_attach_symbol_table(mut execute_data: *mut zend_execute_data) {
    let mut op_array: *mut zend_op_array = &raw mut (*(*execute_data).func).op_array;
    let mut ht: *mut HashTable = (*execute_data).symbol_table as *mut HashTable;
    if crate::zend_type_core::compiled_vars_present(
        (*op_array).last_var,
    ) {
        let mut str: *mut *mut zend_string = (*op_array).vars;
        let mut end: *mut *mut zend_string = str.offset((*op_array).last_var as isize);
        let mut var: *mut zval = (execute_data as *mut zval)
            .offset((ZEND_CALL_FRAME_SLOT + 0 as ::core::ffi::c_int) as isize);
        loop {
            let mut zv: *mut zval = zend_hash_find_known_hash(ht, *str) as *mut zval;
            if crate::zend_type_core::ptr_is_present(zv.is_null()) {
                if crate::zend_type_core::attach_var_decision(
                    true,
                    zval_get_type(zv) as ::core::ffi::c_int,
                ) == crate::zend_type_core::AttachVar::Indirect
                {
                    let mut val: *mut zval = (*zv).value.zv as *mut zval;
                    let mut _z1: *mut zval = var;
                    let mut _z2: *const zval = val;
                    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
                    let mut _t: uint32_t = (*_z2).u1.type_info;
                    (*_z1).value.counted = _gc;
                    (*_z1).u1.type_info = _t;
                } else {
                    let mut _z1_0: *mut zval = var;
                    let mut _z2_0: *const zval = zv;
                    let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
                    let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
                    (*_z1_0).value.counted = _gc_0;
                    (*_z1_0).u1.type_info = _t_0;
                }
            } else {
                (*var).u1.type_info = IS_UNDEF as uint32_t;
                zv = zend_hash_add_new(ht, *str, var as *mut zval) as *mut zval;
            }
            (*zv).value.zv = var as *mut zval;
            (*zv).u1.type_info = IS_INDIRECT as uint32_t;
            str = str.offset(1);
            var = var.offset(1);
            if !(str != end) {
                break;
            }
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_detach_symbol_table(mut execute_data: *mut zend_execute_data) {
    let mut op_array: *mut zend_op_array = &raw mut (*(*execute_data).func).op_array;
    let mut ht: *mut HashTable = (*execute_data).symbol_table as *mut HashTable;
    if crate::zend_type_core::compiled_vars_present(
        (*op_array).last_var,
    ) {
        let mut str: *mut *mut zend_string = (*op_array).vars;
        let mut end: *mut *mut zend_string = str.offset((*op_array).last_var as isize);
        let mut var: *mut zval = (execute_data as *mut zval)
            .offset((ZEND_CALL_FRAME_SLOT + 0 as ::core::ffi::c_int) as isize);
        loop {
            if crate::zend_type_core::detach_var_delete(
                zval_get_type(var) as ::core::ffi::c_int,
            ) {
                zend_hash_del(ht, *str);
            } else {
                zend_hash_update(ht, *str, var as *mut zval);
                (*var).u1.type_info = IS_UNDEF as uint32_t;
            }
            str = str.offset(1);
            var = var.offset(1);
            if !(str != end) {
                break;
            }
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_set_local_var(
    mut name: *mut zend_string,
    mut value: *mut zval,
    mut force: bool,
) -> zend_result {
    let mut execute_data: *mut zend_execute_data =
        executor_globals.current_execute_data as *mut zend_execute_data;
    while crate::zend_type_core::ptr_is_present(execute_data.is_null())
        && crate::zend_type_core::executed_frame_skip(
            crate::zend_type_core::ptr_is_absent((*execute_data).func.is_null()),
            if crate::zend_type_core::ptr_is_absent((*execute_data).func.is_null()) {
                0 as ::core::ffi::c_int
            } else {
                (*(*execute_data).func).common.type_0 as ::core::ffi::c_int
            },
        )
    {
        execute_data = (*execute_data).prev_execute_data as *mut zend_execute_data;
    }
    if crate::zend_type_core::ptr_is_present(execute_data.is_null()) {
        if !crate::zend_type_core::symtable_present(
            (*execute_data).This.u1.type_info,
        ) {
            let mut h: zend_ulong = zend_string_hash_val(name as *mut zend_string);
            let mut op_array: *mut zend_op_array = &raw mut (*(*execute_data).func).op_array;
            if crate::zend_type_core::compiled_vars_present(
        (*op_array).last_var,
    ) {
                let mut str: *mut *mut zend_string = (*op_array).vars;
                let mut end: *mut *mut zend_string = str.offset((*op_array).last_var as isize);
                loop {
                    if crate::zend_type_core::set_local_var_name_match(
                        (**str).h == h,
                        zend_string_equal_content(*str, name),
                    ) {
                        let mut var: *mut zval = (execute_data as *mut zval).offset(
                            (ZEND_CALL_FRAME_SLOT
                                + str.offset_from((*op_array).vars) as ::core::ffi::c_long
                                    as ::core::ffi::c_int) as isize,
                        );
                        let mut garbage: zval = _zval_struct {
                            value: _zend_value { lval: 0 },
                            u1: C2RustUnnamed_0 { type_info: 0 },
                            u2: C2RustUnnamed { next: 0 },
                        };
                        let mut _z1: *mut zval = &raw mut garbage;
                        let mut _z2: *const zval = var;
                        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
                        let mut _t: uint32_t = (*_z2).u1.type_info;
                        (*_z1).value.counted = _gc;
                        (*_z1).u1.type_info = _t;
                        let mut _z1_0: *mut zval = var;
                        let mut _z2_0: *const zval = value;
                        let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
                        let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
                        (*_z1_0).value.counted = _gc_0;
                        (*_z1_0).u1.type_info = _t_0;
                        zval_ptr_dtor(&raw mut garbage);
                        return SUCCESS;
                    }
                    str = str.offset(1);
                    if !(str != end) {
                        break;
                    }
                }
            }
            if crate::zend_type_core::set_local_var_decision(
                true,
                false,
                force,
            ) == crate::zend_type_core::SetLocalVar::ForceRebuild
            {
                let mut symbol_table: *mut zend_array = zend_rebuild_symbol_table();
                if crate::zend_type_core::ptr_is_present(symbol_table.is_null()) {
                    zend_hash_update(
                        symbol_table as *mut HashTable,
                        name as *mut zend_string,
                        value as *mut zval,
                    );
                    return SUCCESS;
                }
            }
        } else {
            zend_hash_update_ind(
                (*execute_data).symbol_table as *mut HashTable,
                name as *mut zend_string,
                value as *mut zval,
            );
            return SUCCESS;
        }
    }
    return FAILURE;
}
#[no_mangle]
pub unsafe extern "C" fn zend_set_local_var_str(
    mut name: *const ::core::ffi::c_char,
    mut len: size_t,
    mut value: *mut zval,
    mut force: bool,
) -> zend_result {
    let mut execute_data: *mut zend_execute_data =
        executor_globals.current_execute_data as *mut zend_execute_data;
    while crate::zend_type_core::ptr_is_present(execute_data.is_null())
        && crate::zend_type_core::executed_frame_skip(
            crate::zend_type_core::ptr_is_absent((*execute_data).func.is_null()),
            if crate::zend_type_core::ptr_is_absent((*execute_data).func.is_null()) {
                0 as ::core::ffi::c_int
            } else {
                (*(*execute_data).func).common.type_0 as ::core::ffi::c_int
            },
        )
    {
        execute_data = (*execute_data).prev_execute_data as *mut zend_execute_data;
    }
    if crate::zend_type_core::ptr_is_present(execute_data.is_null()) {
        if !crate::zend_type_core::symtable_present(
            (*execute_data).This.u1.type_info,
        ) {
            let mut h: zend_ulong = zend_hash_func(name, len);
            let mut op_array: *mut zend_op_array = &raw mut (*(*execute_data).func).op_array;
            if crate::zend_type_core::compiled_vars_present(
        (*op_array).last_var,
    ) {
                let mut str: *mut *mut zend_string = (*op_array).vars;
                let mut end: *mut *mut zend_string = str.offset((*op_array).last_var as isize);
                loop {
                    if crate::zend_type_core::set_local_var_name_match(
                        (**str).h == h,
                        zend_string_equals_cstr(*str, name, len),
                    ) {
                        let mut var: *mut zval = (execute_data as *mut zval).offset(
                            (ZEND_CALL_FRAME_SLOT
                                + str.offset_from((*op_array).vars) as ::core::ffi::c_long
                                    as ::core::ffi::c_int) as isize,
                        );
                        let mut garbage: zval = _zval_struct {
                            value: _zend_value { lval: 0 },
                            u1: C2RustUnnamed_0 { type_info: 0 },
                            u2: C2RustUnnamed { next: 0 },
                        };
                        let mut _z1: *mut zval = &raw mut garbage;
                        let mut _z2: *const zval = var;
                        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
                        let mut _t: uint32_t = (*_z2).u1.type_info;
                        (*_z1).value.counted = _gc;
                        (*_z1).u1.type_info = _t;
                        let mut _z1_0: *mut zval = var;
                        let mut _z2_0: *const zval = value;
                        let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
                        let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
                        (*_z1_0).value.counted = _gc_0;
                        (*_z1_0).u1.type_info = _t_0;
                        zval_ptr_dtor(&raw mut garbage);
                        return SUCCESS;
                    }
                    str = str.offset(1);
                    if !(str != end) {
                        break;
                    }
                }
            }
            if crate::zend_type_core::set_local_var_decision(
                true,
                false,
                force,
            ) == crate::zend_type_core::SetLocalVar::ForceRebuild
            {
                let mut symbol_table: *mut zend_array = zend_rebuild_symbol_table();
                if crate::zend_type_core::ptr_is_present(symbol_table.is_null()) {
                    zend_hash_str_update(
                        symbol_table as *mut HashTable,
                        name,
                        len,
                        value as *mut zval,
                    );
                    return SUCCESS;
                }
            }
        } else {
            zend_hash_str_update_ind(
                (*execute_data).symbol_table as *mut HashTable,
                name,
                len,
                value as *mut zval,
            );
            return SUCCESS;
        }
    }
    return FAILURE;
}
#[inline(always)]
unsafe extern "C" fn zend_observer_fcall_end(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    if crate::zend_type_core::observer_fcall_end_applies(
        execute_data == executor_globals.current_observed_frame,
    ) {
        zend_observer_fcall_end_prechecked(execute_data, return_value);
    }
}
#[inline(always)]
unsafe extern "C" fn zval_ptr_dtor_nogc(mut zval_ptr: *mut zval) {
    if crate::zend_type_core::zval_dtor_candidate(
        (*zval_ptr).u1.v.type_flags as ::core::ffi::c_int,
    ) && crate::zend_type_core::zval_dtor_run(
        (*zval_ptr).u1.v.type_flags as ::core::ffi::c_int,
        zval_delref_p(zval_ptr),
    ) {
        rc_dtor_func((*zval_ptr).value.counted);
    }
}
#[inline(always)]
unsafe extern "C" fn i_zval_ptr_dtor(mut zval_ptr: *mut zval) {
    if crate::zend_type_core::zval_dtor_candidate(
        (*zval_ptr).u1.v.type_flags as ::core::ffi::c_int,
    ) {
        let mut ref_0: *mut zend_refcounted = (*zval_ptr).value.counted;
        if crate::zend_type_core::zval_dtor_run(
            (*zval_ptr).u1.v.type_flags as ::core::ffi::c_int,
            zend_gc_delref(&raw mut (*ref_0).gc),
        ) {
            rc_dtor_func(ref_0);
        } else {
            gc_check_possible_root(ref_0);
        }
    }
}
pub const SIGPROF: ::core::ffi::c_int = 27 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_rethrow_exception(mut execute_data: *mut zend_execute_data) {
    if crate::zend_type_core::rethrow_swap_opline(
        (*(*execute_data).opline).opcode as ::core::ffi::c_int,
    ) {
        executor_globals.opline_before_exception = (*execute_data).opline;
        (*execute_data).opline = &raw mut executor_globals.exception_op as *mut zend_op;
    }
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const E_ERROR: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long;
pub const E_CORE_ERROR: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_long;
pub const ZEND_MM_CHUNK_SIZE: size_t =
    (2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int =
    4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t =
    ZEND_MM_CHUNK_SIZE.wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
pub const __ATOMIC_ACQUIRE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const __ATOMIC_SEQ_CST: ::core::ffi::c_int = 5 as ::core::ffi::c_int;
