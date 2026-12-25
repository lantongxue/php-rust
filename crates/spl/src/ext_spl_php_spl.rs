#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused_assignments,
    unused_mut
)]
#![feature(core_intrinsics, extern_types, raw_ref_op)]
// Opaque C types (round 14): c2rust emitted these as extern
// types, which need nightly `extern_types`. They are only ever
// used behind pointers (via the `pub type X = ...` aliases
// below), so zero-sized structs are exactly equivalent.
pub struct _IO_wide_data { _private: [u8; 0] }
pub struct _IO_codecvt { _private: [u8; 0] }
pub struct _IO_marker { _private: [u8; 0] }
pub struct _zend_unserialize_data { _private: [u8; 0] }
pub struct _zend_serialize_data { _private: [u8; 0] }
pub struct _zend_strtod_bigint { _private: [u8; 0] }
pub struct _zend_encoding { _private: [u8; 0] }
pub struct _zend_fiber { _private: [u8; 0] }
pub struct _zend_fiber_context { _private: [u8; 0] }

extern "C" {
    fn free(__ptr: *mut ::core::ffi::c_void);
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
    fn strchr(__s: *const ::core::ffi::c_char, __c: ::core::ffi::c_int)
        -> *mut ::core::ffi::c_char;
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
    static mut zend_compile_file: Option<
        unsafe extern "C" fn(*mut zend_file_handle, ::core::ffi::c_int) -> *mut zend_op_array,
    >;
    fn destroy_op_array(op_array: *mut zend_op_array);
    fn zend_destroy_static_vars(op_array: *mut zend_op_array);
    fn zend_parse_parameters(
        num_args: uint32_t,
        type_spec: *const ::core::ffi::c_char,
        ...
    ) -> zend_result;
    fn zend_zval_value_name(arg: *const zval) -> *const ::core::ffi::c_char;
    fn zend_release_fcall_info_cache(fcc: *mut zend_fcall_info_cache);
    fn zend_is_callable_ex(
        callable: *mut zval,
        object: *mut zend_object,
        check_flags: uint32_t,
        callable_name: *mut *mut zend_string,
        fcc: *mut zend_fcall_info_cache,
        error: *mut *mut ::core::ffi::c_char,
    ) -> bool;
    fn add_next_index_str(arg: *mut zval, str: *mut zend_string) -> zend_result;
    fn add_next_index_object(arg: *mut zval, obj: *mut zend_object) -> zend_result;
    fn zend_fcall_info_init(
        callable: *mut zval,
        check_flags: uint32_t,
        fci: *mut zend_fcall_info,
        fcc: *mut zend_fcall_info_cache,
        callable_name: *mut *mut zend_string,
        error: *mut *mut ::core::ffi::c_char,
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
    fn zend_wrong_parameters_none_error();
    fn zend_wrong_parameters_count_error(min_num_args: uint32_t, max_num_args: uint32_t);
    fn zend_wrong_parameter_error(
        error_code: ::core::ffi::c_int,
        num: uint32_t,
        name: *mut ::core::ffi::c_char,
        expected_type: zend_expected_type,
        arg: *mut zval,
    );
    fn zend_argument_type_error(arg_num: uint32_t, format: *const ::core::ffi::c_char, ...);
    fn zend_argument_value_error(arg_num: uint32_t, format: *const ::core::ffi::c_char, ...);
    fn zend_parse_arg_bool_slow(arg: *const zval, dest: *mut bool, arg_num: uint32_t) -> bool;
    fn zend_flf_parse_arg_bool_slow(arg: *const zval, dest: *mut bool, arg_num: uint32_t) -> bool;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _estrdup(s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree_1280(_: *mut ::core::ffi::c_void);
    fn _efree_2560(_: *mut ::core::ffi::c_void);
    fn _efree_3072(_: *mut ::core::ffi::c_void);
    fn _efree_1792(_: *mut ::core::ffi::c_void);
    fn _efree_8(_: *mut ::core::ffi::c_void);
    fn _efree_16(_: *mut ::core::ffi::c_void);
    fn _efree_24(_: *mut ::core::ffi::c_void);
    fn _efree_32(_: *mut ::core::ffi::c_void);
    fn _efree_40(_: *mut ::core::ffi::c_void);
    fn _efree_48(_: *mut ::core::ffi::c_void);
    fn _efree_56(_: *mut ::core::ffi::c_void);
    fn _efree_64(_: *mut ::core::ffi::c_void);
    fn _efree_80(_: *mut ::core::ffi::c_void);
    fn _efree_1536(_: *mut ::core::ffi::c_void);
    fn _efree_112(_: *mut ::core::ffi::c_void);
    fn _efree_128(_: *mut ::core::ffi::c_void);
    fn _efree_160(_: *mut ::core::ffi::c_void);
    fn _efree_192(_: *mut ::core::ffi::c_void);
    fn _efree_224(_: *mut ::core::ffi::c_void);
    fn _efree_256(_: *mut ::core::ffi::c_void);
    fn _efree_320(_: *mut ::core::ffi::c_void);
    fn _efree_384(_: *mut ::core::ffi::c_void);
    fn _efree_448(_: *mut ::core::ffi::c_void);
    fn _efree_2048(_: *mut ::core::ffi::c_void);
    fn _efree_512(_: *mut ::core::ffi::c_void);
    fn _efree_640(_: *mut ::core::ffi::c_void);
    fn _efree_768(_: *mut ::core::ffi::c_void);
    fn _efree_896(_: *mut ::core::ffi::c_void);
    fn _efree_1024(_: *mut ::core::ffi::c_void);
    fn _efree_96(_: *mut ::core::ffi::c_void);
    fn _efree_large(_: *mut ::core::ffi::c_void, size: size_t);
    fn _efree_huge(_: *mut ::core::ffi::c_void, size: size_t);
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn zend_string_equal_val(s1: *const zend_string, s2: *const zend_string) -> bool;
    fn _zend_hash_init(
        ht: *mut HashTable,
        nSize: uint32_t,
        pDestructor: dtor_func_t,
        persistent: bool,
    );
    fn zend_hash_destroy(ht: *mut HashTable);
    fn zend_hash_clean(ht: *mut HashTable);
    fn zend_hash_real_init_mixed(ht: *mut HashTable);
    fn zend_hash_add(ht: *mut HashTable, key: *mut zend_string, pData: *mut zval) -> *mut zval;
    fn zend_hash_next_index_insert(ht: *mut HashTable, pData: *mut zval) -> *mut zval;
    fn zend_hash_del_bucket(ht: *mut HashTable, p: *mut Bucket);
    fn zend_hash_find(ht: *const HashTable, key: *mut zend_string) -> *mut zval;
    fn zend_hash_str_find(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
    ) -> *mut zval;
    fn zend_hash_move_forward_ex(ht: *const HashTable, pos: *mut HashPosition) -> zend_result;
    fn zend_hash_get_current_data_ex(ht: *const HashTable, pos: *const HashPosition) -> *mut zval;
    fn zend_hash_internal_pointer_reset_ex(ht: *const HashTable, pos: *mut HashPosition);
    fn zend_hash_rehash(ht: *mut HashTable);
    fn _zend_new_array_0() -> *mut HashTable;
    fn _zend_new_array(size: uint32_t) -> *mut HashTable;
    fn zend_array_dup(source: *const HashTable) -> *mut HashTable;
    fn zend_array_destroy(ht: *mut HashTable);
    fn zval_ptr_dtor(zval_ptr: *mut zval);
    fn gc_possible_root(ref_0: *mut zend_refcounted);
    fn zend_stream_init_filename_ex(handle: *mut zend_file_handle, filename: *mut zend_string);
    fn zend_destroy_file_handle(file_handle: *mut zend_file_handle);
    fn instanceof_function_slow(
        instance_ce: *const zend_class_entry,
        ce: *const zend_class_entry,
    ) -> bool;
    fn zend_str_tolower_copy(
        dest: *mut ::core::ffi::c_char,
        source: *const ::core::ffi::c_char,
        length: size_t,
    ) -> *mut ::core::ffi::c_char;
    fn zend_string_tolower_ex(str: *mut zend_string, persistent: bool) -> *mut zend_string;
    static mut compiler_globals: _zend_compiler_globals;
    static mut executor_globals: zend_executor_globals;
    static mut zend_autoload:
        Option<unsafe extern "C" fn(*mut zend_string, *mut zend_string) -> *mut zend_class_entry>;
    fn zend_execute(op_array: *mut zend_op_array, return_value: *mut zval);
    fn zend_lookup_class_ex(
        name: *mut zend_string,
        lcname: *mut zend_string,
        flags: uint32_t,
    ) -> *mut zend_class_entry;
    fn zend_objects_store_del(object: *mut zend_object);
    fn php_error_docref(
        docref: *const ::core::ffi::c_char,
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn php_stream_open_for_zend_ex(
        handle: *mut zend_file_handle,
        mode: ::core::ffi::c_int,
    ) -> zend_result;
    fn php_info_print_table_row(num_cols: ::core::ffi::c_int, ...);
    fn php_info_print_table_start();
    fn php_info_print_table_end();
    fn zif_iterator_apply(execute_data: *mut zend_execute_data, return_value: *mut zval);
    fn zif_iterator_count(execute_data: *mut zend_execute_data, return_value: *mut zval);
    fn zif_iterator_to_array(execute_data: *mut zend_execute_data, return_value: *mut zval);
    fn spl_add_class_name(
        list: *mut zval,
        pce: *mut zend_class_entry,
        allow: ::core::ffi::c_int,
        ce_flags: ::core::ffi::c_int,
    );
    fn spl_add_interfaces(
        list: *mut zval,
        pce: *mut zend_class_entry,
        allow: ::core::ffi::c_int,
        ce_flags: ::core::ffi::c_int,
    );
    fn spl_add_traits(
        list: *mut zval,
        pce: *mut zend_class_entry,
        allow: ::core::ffi::c_int,
        ce_flags: ::core::ffi::c_int,
    );
    fn spl_add_classes(
        pce: *mut zend_class_entry,
        list: *mut zval,
        sub: bool,
        allow: ::core::ffi::c_int,
        ce_flags: ::core::ffi::c_int,
    );
    static mut spl_ce_ArrayObject: *mut zend_class_entry;
    static mut spl_ce_ArrayIterator: *mut zend_class_entry;
    static mut spl_ce_RecursiveArrayIterator: *mut zend_class_entry;
    fn zm_startup_spl_array(
        type_0: ::core::ffi::c_int,
        module_number: ::core::ffi::c_int,
    ) -> zend_result;
    static mut spl_ce_SplFileInfo: *mut zend_class_entry;
    static mut spl_ce_DirectoryIterator: *mut zend_class_entry;
    static mut spl_ce_FilesystemIterator: *mut zend_class_entry;
    static mut spl_ce_RecursiveDirectoryIterator: *mut zend_class_entry;
    static mut spl_ce_GlobIterator: *mut zend_class_entry;
    static mut spl_ce_SplFileObject: *mut zend_class_entry;
    static mut spl_ce_SplTempFileObject: *mut zend_class_entry;
    fn zm_startup_spl_directory(
        type_0: ::core::ffi::c_int,
        module_number: ::core::ffi::c_int,
    ) -> zend_result;
    static mut spl_ce_AppendIterator: *mut zend_class_entry;
    static mut spl_ce_CachingIterator: *mut zend_class_entry;
    static mut spl_ce_CallbackFilterIterator: *mut zend_class_entry;
    static mut spl_ce_EmptyIterator: *mut zend_class_entry;
    static mut spl_ce_FilterIterator: *mut zend_class_entry;
    static mut spl_ce_InfiniteIterator: *mut zend_class_entry;
    static mut spl_ce_IteratorIterator: *mut zend_class_entry;
    static mut spl_ce_LimitIterator: *mut zend_class_entry;
    static mut spl_ce_NoRewindIterator: *mut zend_class_entry;
    static mut spl_ce_OuterIterator: *mut zend_class_entry;
    static mut spl_ce_ParentIterator: *mut zend_class_entry;
    static mut spl_ce_RecursiveCachingIterator: *mut zend_class_entry;
    static mut spl_ce_RecursiveCallbackFilterIterator: *mut zend_class_entry;
    static mut spl_ce_RecursiveFilterIterator: *mut zend_class_entry;
    static mut spl_ce_RecursiveIterator: *mut zend_class_entry;
    static mut spl_ce_RecursiveIteratorIterator: *mut zend_class_entry;
    static mut spl_ce_RecursiveRegexIterator: *mut zend_class_entry;
    static mut spl_ce_RecursiveTreeIterator: *mut zend_class_entry;
    static mut spl_ce_RegexIterator: *mut zend_class_entry;
    static mut spl_ce_SeekableIterator: *mut zend_class_entry;
    fn zm_startup_spl_iterators(
        type_0: ::core::ffi::c_int,
        module_number: ::core::ffi::c_int,
    ) -> zend_result;
    static mut spl_ce_LogicException: *mut zend_class_entry;
    static mut spl_ce_BadFunctionCallException: *mut zend_class_entry;
    static mut spl_ce_BadMethodCallException: *mut zend_class_entry;
    static mut spl_ce_DomainException: *mut zend_class_entry;
    static mut spl_ce_InvalidArgumentException: *mut zend_class_entry;
    static mut spl_ce_LengthException: *mut zend_class_entry;
    static mut spl_ce_OutOfRangeException: *mut zend_class_entry;
    static mut spl_ce_RuntimeException: *mut zend_class_entry;
    static mut spl_ce_OutOfBoundsException: *mut zend_class_entry;
    static mut spl_ce_OverflowException: *mut zend_class_entry;
    static mut spl_ce_RangeException: *mut zend_class_entry;
    static mut spl_ce_UnderflowException: *mut zend_class_entry;
    static mut spl_ce_UnexpectedValueException: *mut zend_class_entry;
    fn zm_startup_spl_exceptions(
        type_0: ::core::ffi::c_int,
        module_number: ::core::ffi::c_int,
    ) -> zend_result;
    static mut spl_ce_SplObserver: *mut zend_class_entry;
    static mut spl_ce_SplSubject: *mut zend_class_entry;
    static mut spl_ce_SplObjectStorage: *mut zend_class_entry;
    static mut spl_ce_MultipleIterator: *mut zend_class_entry;
    fn zm_startup_spl_observer(
        type_0: ::core::ffi::c_int,
        module_number: ::core::ffi::c_int,
    ) -> zend_result;
    static mut spl_ce_SplDoublyLinkedList: *mut zend_class_entry;
    static mut spl_ce_SplQueue: *mut zend_class_entry;
    static mut spl_ce_SplStack: *mut zend_class_entry;
    fn zm_startup_spl_dllist(
        type_0: ::core::ffi::c_int,
        module_number: ::core::ffi::c_int,
    ) -> zend_result;
    static mut spl_ce_SplHeap: *mut zend_class_entry;
    static mut spl_ce_SplMinHeap: *mut zend_class_entry;
    static mut spl_ce_SplMaxHeap: *mut zend_class_entry;
    static mut spl_ce_SplPriorityQueue: *mut zend_class_entry;
    fn zm_startup_spl_heap(
        type_0: ::core::ffi::c_int,
        module_number: ::core::ffi::c_int,
    ) -> zend_result;
    static mut spl_ce_SplFixedArray: *mut zend_class_entry;
    fn zm_startup_spl_fixedarray(
        type_0: ::core::ffi::c_int,
        module_number: ::core::ffi::c_int,
    ) -> zend_result;
}
pub type size_t = usize;
pub type __uint8_t = u8;
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __uint64_t = u64;
pub type __off_t = ::core::ffi::c_long;
pub type __off64_t = ::core::ffi::c_long;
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
pub type intptr_t = isize;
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
pub type zend_module_dep = _zend_module_dep;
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
pub struct autoload_func_info {
    pub func_ptr: *mut zend_function,
    pub obj: *mut zend_object,
    pub closure: *mut zend_object,
    pub ce: *mut zend_class_entry,
}
#[inline(always)]
unsafe extern "C" fn zend_atomic_load_acquire_32(mut ptr: *const uint32_t) -> uint32_t {
    // Stable equivalent of the atomic_load_acquire intrinsic
    // (nightly-only); AtomicU32::from_ptr is stable since 1.83.
    return ::core::sync::atomic::AtomicU32::from_ptr(ptr as *mut u32)
        .load(::core::sync::atomic::Ordering::Acquire);
}
pub const _ZEND_TYPE_NULLABLE_BIT: ::core::ffi::c_uint = 0x2 as ::core::ffi::c_uint;
pub const IS_UNDEF: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_FALSE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const IS_TRUE: ::core::ffi::c_int = 3;
pub const IS_LONG: ::core::ffi::c_int = 4;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const IS_OBJECT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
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
pub const IS_ARRAY_EX: ::core::ffi::c_int =
    IS_ARRAY | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT | IS_TYPE_COLLECTABLE << Z_TYPE_FLAGS_SHIFT;
pub const IS_STR_CLASS_NAME_MAP_PTR: ::core::ffi::c_int = GC_PROTECTED;
pub const IS_STR_INTERNED: ::core::ffi::c_int = GC_IMMUTABLE;
pub const IS_STR_PERSISTENT: ::core::ffi::c_int = GC_PERSISTENT;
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
    if php_zend_type_core::flags_are_clear((*p).u.type_info, GC_IMMUTABLE as uint32_t) {
        (*p).refcount = (*p).refcount.wrapping_sub(1);
    }
}
#[inline(always)]
unsafe extern "C" fn zend_gc_delref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_sub(1);
    return (*p).refcount;
}
pub const ZEND_ACC_INTERFACE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const ZEND_ACC_TRAIT: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const ZEND_CALL_FRAME_SLOT: ::core::ffi::c_int = (::core::mem::size_of::<zend_execute_data>()
    as ::core::ffi::c_ulong)
    .wrapping_add(::core::mem::size_of::<zval>() as ::core::ffi::c_ulong)
    .wrapping_sub(1 as ::core::ffi::c_ulong)
    .wrapping_div(::core::mem::size_of::<zval>() as ::core::ffi::c_ulong)
    as ::core::ffi::c_int;
pub const ZEND_FETCH_CLASS_NO_AUTOLOAD: ::core::ffi::c_int = 0x80 as ::core::ffi::c_int;
pub const ZEND_INTERNAL_FUNCTION: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_REQUIRE: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int;
pub const ZEND_MODULE_API_NO: ::core::ffi::c_int = 20250925 as ::core::ffi::c_int;
pub const USING_ZTS: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const MODULE_DEP_REQUIRED: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_PARSE_PARAMS_QUIET: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const IS_CALLABLE_SUPPRESS_DEPRECATIONS: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn add_next_index_zval(mut arg: *mut zval, mut value: *mut zval) -> zend_result {
    return (if !zend_hash_next_index_insert((*arg).value.arr as *mut HashTable, value as *mut zval)
        .is_null()
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        FAILURE as ::core::ffi::c_int
    }) as zend_result;
}
pub const ZPP_ERROR_OK: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZPP_ERROR_FAILURE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZPP_ERROR_WRONG_CALLBACK: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const ZPP_ERROR_WRONG_ARG: ::core::ffi::c_int = 9 as ::core::ffi::c_int;
pub const ZPP_ERROR_WRONG_CALLBACK_OR_NULL: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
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
    if (zval_get_type(arg) as ::core::ffi::c_int == 3 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        *dest = 1 as ::core::ffi::c_int != 0;
    } else if (zval_get_type(arg) as ::core::ffi::c_int == 2 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        *dest = 0 as ::core::ffi::c_int != 0;
    } else if php_zend_type_core::value_is_nonzero(check_null as ::core::ffi::c_int)
        && zval_get_type(arg) as ::core::ffi::c_int == IS_NULL
    {
        *is_null = 1 as ::core::ffi::c_int != 0;
        *dest = 0 as ::core::ffi::c_int != 0;
    } else if frameless {
        return zend_flf_parse_arg_bool_slow(arg, dest, arg_num);
    } else {
        return zend_parse_arg_bool_slow(arg, dest, arg_num);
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
unsafe extern "C" fn zend_parse_arg_obj(
    mut arg: *const zval,
    mut dest: *mut *mut zend_object,
    mut ce: *mut zend_class_entry,
    mut check_null: bool,
) -> bool {
    if (zval_get_type(arg) as ::core::ffi::c_int == 8 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
        && (php_zend_type_core::ptr_is_absent(ce.is_null())
            || (instanceof_function((*(*arg).value.obj).ce, ce) as ::core::ffi::c_int
                != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                as ::core::ffi::c_long
                != 0)
    {
        *dest = (*arg).value.obj as *mut zend_object;
    } else if php_zend_type_core::value_is_nonzero(check_null as ::core::ffi::c_int)
        && (php_zend_type_core::value_is_one(zval_get_type(arg) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
    {
        *dest = ::core::ptr::null_mut::<zend_object>();
    } else {
        return 0 as ::core::ffi::c_int != 0;
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_func(
    mut arg: *mut zval,
    mut dest_fci: *mut zend_fcall_info,
    mut dest_fcc: *mut zend_fcall_info_cache,
    mut check_null: bool,
    mut error: *mut *mut ::core::ffi::c_char,
    mut free_trampoline: bool,
) -> bool {
    if php_zend_type_core::value_is_nonzero(check_null as ::core::ffi::c_int)
        && (php_zend_type_core::value_is_one(zval_get_type(arg) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
    {
        (*dest_fci).size = 0 as size_t;
        (*dest_fcc).function_handler = ::core::ptr::null_mut::<zend_function>();
        *error = ::core::ptr::null_mut::<::core::ffi::c_char>();
    } else if (zend_fcall_info_init(
        arg,
        0 as uint32_t,
        dest_fci,
        dest_fcc,
        ::core::ptr::null_mut::<*mut zend_string>(),
        error,
    ) as ::core::ffi::c_int
        != SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        return 0 as ::core::ffi::c_int != 0;
    }
    if free_trampoline {
        zend_release_fcall_info_cache(dest_fcc);
    }
    return 1 as ::core::ffi::c_int != 0;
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
unsafe extern "C" fn zend_hash_exists(mut ht: *const HashTable, mut key: *mut zend_string) -> bool {
    return !zend_hash_find(ht, key).is_null();
}
#[inline(always)]
unsafe extern "C" fn zend_hash_next_index_insert_ptr(
    mut ht: *mut HashTable,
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
    zv = zend_hash_next_index_insert(ht, &raw mut tmp);
    if php_zend_type_core::ptr_is_present(zv.is_null()) {
        return (*zv).value.ptr;
    } else {
        return NULL;
    };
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
unsafe extern "C" fn zend_hash_get_current_data_ptr_ex(
    mut ht: *const HashTable,
    mut pos: *const HashPosition,
) -> *mut ::core::ffi::c_void {
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    zv = zend_hash_get_current_data_ex(ht, pos);
    if php_zend_type_core::ptr_is_present(zv.is_null()) {
        return (*zv).value.ptr;
    } else {
        return NULL;
    };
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
unsafe extern "C" fn zend_string_tolower(mut str: *mut zend_string) -> *mut zend_string {
    return zend_string_tolower_ex(str, false_0 != 0);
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
pub const USE_PATH: ::core::ffi::c_int = 0x1 as ::core::ffi::c_int;
pub const STREAM_OPEN_FOR_INCLUDE: ::core::ffi::c_int = 0x80 as ::core::ffi::c_int;
pub const DEFAULT_SLASH: ::core::ffi::c_int = '/' as i32;
static mut spl_autoload_extensions: *mut zend_string =
    ::core::ptr::null::<zend_string>() as *mut zend_string;
static mut spl_autoload_functions: *mut HashTable =
    ::core::ptr::null::<HashTable>() as *mut HashTable;
pub const SPL_DEFAULT_FILE_EXTENSIONS: [::core::ffi::c_char; 10] =
    unsafe { ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b".inc,.php\0") };
unsafe extern "C" fn spl_find_ce_by_name(
    mut name: *mut zend_string,
    mut autoload: bool,
) -> *mut zend_class_entry {
    let mut ce: *mut zend_class_entry = zend_lookup_class_ex(
        name,
        ::core::ptr::null_mut::<zend_string>(),
        (if php_zend_type_core::value_is_nonzero(autoload as ::core::ffi::c_int) {
            0 as ::core::ffi::c_int
        } else {
            ZEND_FETCH_CLASS_NO_AUTOLOAD
        }) as uint32_t,
    );
    if php_zend_type_core::ptr_is_absent(ce.is_null()) {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Class %s does not exist%s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*name).val as *mut ::core::ffi::c_char,
            if php_zend_type_core::value_is_nonzero(autoload as ::core::ffi::c_int) {
                b" and could not be loaded\0" as *const u8 as *const ::core::ffi::c_char
            } else {
                b"\0" as *const u8 as *const ::core::ffi::c_char
            },
        );
        return ::core::ptr::null_mut::<zend_class_entry>();
    }
    return ce;
}
#[no_mangle]
pub unsafe extern "C" fn zif_class_parents(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut obj: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut parent_class: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
    let mut ce: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
    let mut autoload: bool = 1 as ::core::ffi::c_int != 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"z|b\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut obj,
        &raw mut autoload,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if zval_get_type(obj) as ::core::ffi::c_int != IS_OBJECT
        && zval_get_type(obj) as ::core::ffi::c_int != IS_STRING
    {
        zend_argument_type_error(
            1 as uint32_t,
            b"must be of type object|string, %s given\0" as *const u8 as *const ::core::ffi::c_char,
            zend_zval_value_name(obj),
        );
        return;
    }
    if zval_get_type(obj) as ::core::ffi::c_int == IS_STRING {
        ce = spl_find_ce_by_name((*obj).value.str_0 as *mut zend_string, autoload);
        if php_zend_type_core::ptr_is_absent(ce.is_null()) {
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        }
    } else {
        ce = (*(*obj).value.obj).ce as *mut zend_class_entry;
    }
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
    parent_class = (*ce).c2rust_unnamed.parent as *mut zend_class_entry;
    while php_zend_type_core::ptr_is_present(parent_class.is_null()) {
        spl_add_class_name(
            return_value,
            parent_class,
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
        parent_class = (*parent_class).c2rust_unnamed.parent as *mut zend_class_entry;
    }
}
#[no_mangle]
pub unsafe extern "C" fn zif_class_implements(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut obj: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut autoload: bool = 1 as ::core::ffi::c_int != 0;
    let mut ce: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"z|b\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut obj,
        &raw mut autoload,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if zval_get_type(obj) as ::core::ffi::c_int != IS_OBJECT
        && zval_get_type(obj) as ::core::ffi::c_int != IS_STRING
    {
        zend_argument_type_error(
            1 as uint32_t,
            b"must be of type object|string, %s given\0" as *const u8 as *const ::core::ffi::c_char,
            zend_zval_value_name(obj),
        );
        return;
    }
    if zval_get_type(obj) as ::core::ffi::c_int == IS_STRING {
        ce = spl_find_ce_by_name((*obj).value.str_0 as *mut zend_string, autoload);
        if php_zend_type_core::ptr_is_absent(ce.is_null()) {
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        }
    } else {
        ce = (*(*obj).value.obj).ce as *mut zend_class_entry;
    }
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
    spl_add_interfaces(
        return_value,
        ce,
        1 as ::core::ffi::c_int,
        ZEND_ACC_INTERFACE,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zif_class_uses(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut obj: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut autoload: bool = 1 as ::core::ffi::c_int != 0;
    let mut ce: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"z|b\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut obj,
        &raw mut autoload,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if zval_get_type(obj) as ::core::ffi::c_int != IS_OBJECT
        && zval_get_type(obj) as ::core::ffi::c_int != IS_STRING
    {
        zend_argument_type_error(
            1 as uint32_t,
            b"must be of type object|string, %s given\0" as *const u8 as *const ::core::ffi::c_char,
            zend_zval_value_name(obj),
        );
        return;
    }
    if zval_get_type(obj) as ::core::ffi::c_int == IS_STRING {
        ce = spl_find_ce_by_name((*obj).value.str_0 as *mut zend_string, autoload);
        if php_zend_type_core::ptr_is_absent(ce.is_null()) {
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        }
    } else {
        ce = (*(*obj).value.obj).ce as *mut zend_class_entry;
    }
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
    spl_add_traits(return_value, ce, 1 as ::core::ffi::c_int, ZEND_ACC_TRAIT);
}
#[no_mangle]
pub unsafe extern "C" fn zif_spl_classes(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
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
    spl_add_classes(
        spl_ce_AppendIterator,
        return_value,
        0 as ::core::ffi::c_int != 0,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_ArrayIterator,
        return_value,
        0 as ::core::ffi::c_int != 0,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_ArrayObject,
        return_value,
        0 as ::core::ffi::c_int != 0,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_BadFunctionCallException,
        return_value,
        0 as ::core::ffi::c_int != 0,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_BadMethodCallException,
        return_value,
        0 as ::core::ffi::c_int != 0,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_CachingIterator,
        return_value,
        0 as ::core::ffi::c_int != 0,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_CallbackFilterIterator,
        return_value,
        0 as ::core::ffi::c_int != 0,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_DirectoryIterator,
        return_value,
        0 as ::core::ffi::c_int != 0,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_DomainException,
        return_value,
        0 as ::core::ffi::c_int != 0,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_EmptyIterator,
        return_value,
        0 as ::core::ffi::c_int != 0,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_FilesystemIterator,
        return_value,
        0 as ::core::ffi::c_int != 0,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_FilterIterator,
        return_value,
        0 as ::core::ffi::c_int != 0,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_GlobIterator,
        return_value,
        0 as ::core::ffi::c_int != 0,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_InfiniteIterator,
        return_value,
        0 as ::core::ffi::c_int != 0,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_InvalidArgumentException,
        return_value,
        0 as ::core::ffi::c_int != 0,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_IteratorIterator,
        return_value,
        0 as ::core::ffi::c_int != 0,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_LengthException,
        return_value,
        0 as ::core::ffi::c_int != 0,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_LimitIterator,
        return_value,
        0 as ::core::ffi::c_int != 0,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_LogicException,
        return_value,
        0 as ::core::ffi::c_int != 0,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_MultipleIterator,
        return_value,
        0 as ::core::ffi::c_int != 0,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_NoRewindIterator,
        return_value,
        0 as ::core::ffi::c_int != 0,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_OuterIterator,
        return_value,
        0 as ::core::ffi::c_int != 0,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_OutOfBoundsException,
        return_value,
        0 as ::core::ffi::c_int != 0,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_OutOfRangeException,
        return_value,
        0 as ::core::ffi::c_int != 0,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_OverflowException,
        return_value,
        0 as ::core::ffi::c_int != 0,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_ParentIterator,
        return_value,
        0 as ::core::ffi::c_int != 0,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_RangeException,
        return_value,
        0 as ::core::ffi::c_int != 0,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_RecursiveArrayIterator,
        return_value,
        0 as ::core::ffi::c_int != 0,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_RecursiveCachingIterator,
        return_value,
        0 as ::core::ffi::c_int != 0,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_RecursiveCallbackFilterIterator,
        return_value,
        0 as ::core::ffi::c_int != 0,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_RecursiveDirectoryIterator,
        return_value,
        0 as ::core::ffi::c_int != 0,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_RecursiveFilterIterator,
        return_value,
        0 as ::core::ffi::c_int != 0,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_RecursiveIterator,
        return_value,
        0 as ::core::ffi::c_int != 0,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_RecursiveIteratorIterator,
        return_value,
        0 as ::core::ffi::c_int != 0,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_RecursiveRegexIterator,
        return_value,
        0 as ::core::ffi::c_int != 0,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_RecursiveTreeIterator,
        return_value,
        0 as ::core::ffi::c_int != 0,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_RegexIterator,
        return_value,
        0 as ::core::ffi::c_int != 0,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_RuntimeException,
        return_value,
        0 as ::core::ffi::c_int != 0,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_SeekableIterator,
        return_value,
        0 as ::core::ffi::c_int != 0,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_SplDoublyLinkedList,
        return_value,
        0 as ::core::ffi::c_int != 0,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_SplFileInfo,
        return_value,
        0 as ::core::ffi::c_int != 0,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_SplFileObject,
        return_value,
        0 as ::core::ffi::c_int != 0,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_SplFixedArray,
        return_value,
        0 as ::core::ffi::c_int != 0,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_SplHeap,
        return_value,
        0 as ::core::ffi::c_int != 0,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_SplMinHeap,
        return_value,
        0 as ::core::ffi::c_int != 0,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_SplMaxHeap,
        return_value,
        0 as ::core::ffi::c_int != 0,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_SplObjectStorage,
        return_value,
        0 as ::core::ffi::c_int != 0,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_SplObserver,
        return_value,
        0 as ::core::ffi::c_int != 0,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_SplPriorityQueue,
        return_value,
        0 as ::core::ffi::c_int != 0,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_SplQueue,
        return_value,
        0 as ::core::ffi::c_int != 0,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_SplStack,
        return_value,
        0 as ::core::ffi::c_int != 0,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_SplSubject,
        return_value,
        0 as ::core::ffi::c_int != 0,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_SplTempFileObject,
        return_value,
        0 as ::core::ffi::c_int != 0,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_UnderflowException,
        return_value,
        0 as ::core::ffi::c_int != 0,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_UnexpectedValueException,
        return_value,
        0 as ::core::ffi::c_int != 0,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
}
unsafe extern "C" fn spl_autoload(
    mut class_name: *mut zend_string,
    mut lc_name: *mut zend_string,
    mut ext: *const ::core::ffi::c_char,
    mut ext_len: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut class_file: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut dummy: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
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
    let mut ret: ::core::ffi::c_int = 0;
    class_file = zend_strpprintf(
        0 as size_t,
        b"%s%.*s\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut (*lc_name).val as *mut ::core::ffi::c_char,
        ext_len,
        ext,
    );
    let mut ptr: *mut ::core::ffi::c_char = &raw mut (*class_file).val as *mut ::core::ffi::c_char;
    let mut end: *mut ::core::ffi::c_char = ptr.offset((*class_file).len as isize);
    loop {
        ptr = memchr(
            ptr as *const ::core::ffi::c_void,
            '\\' as i32,
            end.offset_from(ptr) as ::core::ffi::c_long as size_t,
        ) as *mut ::core::ffi::c_char;
        if php_zend_type_core::ptr_is_absent(ptr.is_null()) {
            break;
        }
        *ptr = DEFAULT_SLASH as ::core::ffi::c_char;
    }
    zend_stream_init_filename_ex(&raw mut file_handle, class_file as *mut zend_string);
    ret = php_stream_open_for_zend_ex(&raw mut file_handle, USE_PATH | STREAM_OPEN_FOR_INCLUDE)
        as ::core::ffi::c_int;
    if ret == SUCCESS as ::core::ffi::c_int {
        let mut opened_path: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        if php_zend_type_core::ptr_is_absent(file_handle.opened_path.is_null()) {
            file_handle.opened_path = zend_string_copy(class_file as *mut zend_string);
        }
        opened_path = zend_string_copy(file_handle.opened_path) as *mut zend_string;
        dummy.u1.type_info = IS_NULL as uint32_t;
        if !zend_hash_add(
            &raw mut executor_globals.included_files,
            opened_path as *mut zend_string,
            &raw mut dummy,
        )
        .is_null()
        {
            new_op_array = zend_compile_file.expect("non-null function pointer")(
                &raw mut file_handle,
                ZEND_REQUIRE,
            );
        } else {
            new_op_array = ::core::ptr::null_mut::<zend_op_array>();
        }
        zend_string_release_ex(
            opened_path as *mut zend_string,
            0 as ::core::ffi::c_int != 0,
        );
        if php_zend_type_core::ptr_is_present(new_op_array.is_null()) {
            let mut orig_jit_trace_num: uint32_t = executor_globals.jit_trace_num;
            result.u1.type_info = IS_UNDEF as uint32_t;
            zend_execute(new_op_array, &raw mut result);
            executor_globals.jit_trace_num = orig_jit_trace_num;
            zend_destroy_static_vars(new_op_array);
            destroy_op_array(new_op_array);
            _efree(new_op_array as *mut ::core::ffi::c_void);
            if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                zval_ptr_dtor(&raw mut result);
            }
            zend_destroy_file_handle(&raw mut file_handle);
            zend_string_release(class_file as *mut zend_string);
            return zend_hash_exists(executor_globals.class_table, lc_name as *mut zend_string)
                as ::core::ffi::c_int;
        }
    }
    zend_destroy_file_handle(&raw mut file_handle);
    zend_string_release(class_file as *mut zend_string);
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn zif_spl_autoload(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut pos_len: ::core::ffi::c_int = 0;
    let mut pos1_len: ::core::ffi::c_int = 0;
    let mut pos: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut pos1: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut class_name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut lc_name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut file_exts: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"S|S!\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut class_name,
        &raw mut file_exts,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if php_zend_type_core::ptr_is_absent(file_exts.is_null()) {
        file_exts = spl_autoload_extensions;
    }
    if php_zend_type_core::ptr_is_absent(file_exts.is_null()) {
        pos = SPL_DEFAULT_FILE_EXTENSIONS.as_ptr() as *mut ::core::ffi::c_char;
        pos_len = (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
            .wrapping_sub(1 as usize) as ::core::ffi::c_int;
    } else {
        pos = &raw mut (*file_exts).val as *mut ::core::ffi::c_char;
        pos_len = (*file_exts).len as ::core::ffi::c_int;
    }
    if *(&raw mut (*class_name).val as *mut ::core::ffi::c_char)
        .offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
        == '\\' as i32
    {
        lc_name = zend_string_alloc(
            (*class_name).len.wrapping_sub(1 as size_t),
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        zend_str_tolower_copy(
            &raw mut (*lc_name).val as *mut ::core::ffi::c_char,
            (&raw mut (*class_name).val as *mut ::core::ffi::c_char)
                .offset(1 as ::core::ffi::c_int as isize),
            (*class_name).len.wrapping_sub(1 as size_t),
        );
    } else {
        lc_name = zend_string_tolower(class_name);
    }
    while php_zend_type_core::ptr_is_present(pos.is_null()) && php_zend_type_core::value_is_nonzero(*pos as ::core::ffi::c_int) && php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null())
    {
        pos1 = strchr(pos, ',' as i32);
        if php_zend_type_core::ptr_is_present(pos1.is_null()) {
            pos1_len = pos1.offset_from(pos) as ::core::ffi::c_long as ::core::ffi::c_int;
        } else {
            pos1_len = pos_len;
        }
        if spl_autoload(class_name, lc_name, pos, pos1_len) != 0 {
            break;
        }
        pos = if php_zend_type_core::ptr_is_present(pos1.is_null()) {
            pos1.offset(1 as ::core::ffi::c_int as isize)
        } else {
            ::core::ptr::null_mut::<::core::ffi::c_char>()
        };
        pos_len = if php_zend_type_core::ptr_is_present(pos1.is_null()) {
            pos_len - pos1_len - 1 as ::core::ffi::c_int
        } else {
            0 as ::core::ffi::c_int
        };
    }
    zend_string_release(lc_name as *mut zend_string);
}
#[no_mangle]
pub unsafe extern "C" fn zif_spl_autoload_extensions(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut file_exts: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"|S!\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut file_exts,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if php_zend_type_core::ptr_is_present(file_exts.is_null()) {
        if php_zend_type_core::ptr_is_present(spl_autoload_extensions.is_null()) {
            zend_string_release_ex(
                spl_autoload_extensions as *mut zend_string,
                0 as ::core::ffi::c_int != 0,
            );
        }
        spl_autoload_extensions =
            zend_string_copy(file_exts as *mut zend_string) as *mut zend_string;
    }
    if php_zend_type_core::ptr_is_absent(spl_autoload_extensions.is_null()) {
        let mut __z: *mut zval = return_value;
        let mut __s: *mut zend_string = zend_string_init(
            b".inc,.php\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
                .wrapping_sub(1 as size_t),
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = IS_STRING_EX as uint32_t;
        return;
    } else {
        zend_string_addref(spl_autoload_extensions as *mut zend_string);
        let mut __z_0: *mut zval = return_value;
        let mut __s_0: *mut zend_string = spl_autoload_extensions;
        (*__z_0).value.str_0 = __s_0 as *mut zend_string;
        (*__z_0).u1.type_info =
            (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s_0).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
                IS_INTERNED_STRING_EX
            } else {
                IS_STRING_EX
            }) as uint32_t;
        return;
    };
}
unsafe extern "C" fn autoload_func_info_destroy(mut alfi: *mut autoload_func_info) {
    if php_zend_type_core::ptr_is_present((*alfi).obj.is_null()) {
        zend_object_release((*alfi).obj);
    }
    if php_zend_type_core::ptr_is_present((*alfi).func_ptr.is_null())
        && ((*(*alfi).func_ptr).common.fn_flags
            & ((1 as ::core::ffi::c_int) << 18 as ::core::ffi::c_int) as uint32_t
            != 0) as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
    {
        zend_string_release_ex(
            (*(*alfi).func_ptr).common.function_name as *mut zend_string,
            0 as ::core::ffi::c_int != 0,
        );
        if (*alfi).func_ptr == &raw mut executor_globals.trampoline {
            executor_globals.trampoline.common.attributes = ::core::ptr::null_mut::<HashTable>();
            executor_globals.trampoline.common.function_name =
                ::core::ptr::null_mut::<zend_string>();
        } else {
            _efree((*alfi).func_ptr as *mut ::core::ffi::c_void);
        }
    }
    if php_zend_type_core::ptr_is_present((*alfi).closure.is_null()) {
        zend_object_release((*alfi).closure);
    }
    _efree(alfi as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn autoload_func_info_zval_dtor(mut element: *mut zval) {
    autoload_func_info_destroy((*element).value.ptr as *mut autoload_func_info);
}
unsafe extern "C" fn autoload_func_info_from_fci(
    mut fci: *mut zend_fcall_info,
    mut fcc: *mut zend_fcall_info_cache,
) -> *mut autoload_func_info {
    let mut alfi: *mut autoload_func_info = (if 0 != 0 {
        if ::core::mem::size_of::<autoload_func_info>() as usize <= 8 as usize {
            _emalloc_8()
        } else if ::core::mem::size_of::<autoload_func_info>() as usize <= 16 as usize {
            _emalloc_16()
        } else if ::core::mem::size_of::<autoload_func_info>() as usize <= 24 as usize {
            _emalloc_24()
        } else if ::core::mem::size_of::<autoload_func_info>() as usize <= 32 as usize {
            _emalloc_32()
        } else if ::core::mem::size_of::<autoload_func_info>() as usize <= 40 as usize {
            _emalloc_40()
        } else if ::core::mem::size_of::<autoload_func_info>() as usize <= 48 as usize {
            _emalloc_48()
        } else if ::core::mem::size_of::<autoload_func_info>() as usize <= 56 as usize {
            _emalloc_56()
        } else if ::core::mem::size_of::<autoload_func_info>() as usize <= 64 as usize {
            _emalloc_64()
        } else if ::core::mem::size_of::<autoload_func_info>() as usize <= 80 as usize {
            _emalloc_80()
        } else if ::core::mem::size_of::<autoload_func_info>() as usize <= 96 as usize {
            _emalloc_96()
        } else if ::core::mem::size_of::<autoload_func_info>() as usize <= 112 as usize {
            _emalloc_112()
        } else if ::core::mem::size_of::<autoload_func_info>() as usize <= 128 as usize {
            _emalloc_128()
        } else if ::core::mem::size_of::<autoload_func_info>() as usize <= 160 as usize {
            _emalloc_160()
        } else if ::core::mem::size_of::<autoload_func_info>() as usize <= 192 as usize {
            _emalloc_192()
        } else if ::core::mem::size_of::<autoload_func_info>() as usize <= 224 as usize {
            _emalloc_224()
        } else if ::core::mem::size_of::<autoload_func_info>() as usize <= 256 as usize {
            _emalloc_256()
        } else if ::core::mem::size_of::<autoload_func_info>() as usize <= 320 as usize {
            _emalloc_320()
        } else if ::core::mem::size_of::<autoload_func_info>() as usize <= 384 as usize {
            _emalloc_384()
        } else if ::core::mem::size_of::<autoload_func_info>() as usize <= 448 as usize {
            _emalloc_448()
        } else if ::core::mem::size_of::<autoload_func_info>() as usize <= 512 as usize {
            _emalloc_512()
        } else if ::core::mem::size_of::<autoload_func_info>() as usize <= 640 as usize {
            _emalloc_640()
        } else if ::core::mem::size_of::<autoload_func_info>() as usize <= 768 as usize {
            _emalloc_768()
        } else if ::core::mem::size_of::<autoload_func_info>() as usize <= 896 as usize {
            _emalloc_896()
        } else if ::core::mem::size_of::<autoload_func_info>() as usize <= 1024 as usize {
            _emalloc_1024()
        } else if ::core::mem::size_of::<autoload_func_info>() as usize <= 1280 as usize {
            _emalloc_1280()
        } else if ::core::mem::size_of::<autoload_func_info>() as usize <= 1536 as usize {
            _emalloc_1536()
        } else if ::core::mem::size_of::<autoload_func_info>() as usize <= 1792 as usize {
            _emalloc_1792()
        } else if ::core::mem::size_of::<autoload_func_info>() as usize <= 2048 as usize {
            _emalloc_2048()
        } else if ::core::mem::size_of::<autoload_func_info>() as usize <= 2560 as usize {
            _emalloc_2560()
        } else if ::core::mem::size_of::<autoload_func_info>() as usize <= 3072 as usize {
            _emalloc_3072()
        } else if ::core::mem::size_of::<autoload_func_info>() as usize <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large(::core::mem::size_of::<autoload_func_info>() as size_t)
        } else {
            _emalloc_huge(::core::mem::size_of::<autoload_func_info>() as size_t)
        }
    } else {
        _emalloc(::core::mem::size_of::<autoload_func_info>() as size_t)
    }) as *mut autoload_func_info;
    (*alfi).ce = (*fcc).calling_scope;
    (*alfi).func_ptr = (*fcc).function_handler;
    (*alfi).obj = (*fcc).object;
    if php_zend_type_core::ptr_is_present((*alfi).obj.is_null()) {
        zend_gc_addref(&raw mut (*(*alfi).obj).gc);
    }
    if zval_get_type(&raw mut (*fci).function_name) as ::core::ffi::c_int == IS_OBJECT {
        (*alfi).closure = (*fci).function_name.value.obj as *mut zend_object;
        zend_gc_addref(&raw mut (*(*alfi).closure).gc);
    } else {
        (*alfi).closure = ::core::ptr::null_mut::<zend_object>();
    }
    return alfi;
}
unsafe extern "C" fn autoload_func_info_equals(
    mut alfi1: *const autoload_func_info,
    mut alfi2: *const autoload_func_info,
) -> bool {
    if ((*(*alfi1).func_ptr).common.fn_flags
        & ((1 as ::core::ffi::c_int) << 18 as ::core::ffi::c_int) as uint32_t
        != 0
        && (*(*alfi2).func_ptr).common.fn_flags
            & ((1 as ::core::ffi::c_int) << 18 as ::core::ffi::c_int) as uint32_t
            != 0) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        return (*alfi1).obj == (*alfi2).obj
            && (*alfi1).ce == (*alfi2).ce
            && (*alfi1).closure == (*alfi2).closure
            && zend_string_equals(
                (*(*alfi1).func_ptr).common.function_name,
                (*(*alfi2).func_ptr).common.function_name,
            ) as ::core::ffi::c_int
                != 0;
    }
    return (*alfi1).func_ptr == (*alfi2).func_ptr
        && (*alfi1).obj == (*alfi2).obj
        && (*alfi1).ce == (*alfi2).ce
        && (*alfi1).closure == (*alfi2).closure;
}
pub unsafe extern "C" fn spl_perform_autoload(
    mut class_name: *mut zend_string,
    mut lc_name: *mut zend_string,
) -> *mut zend_class_entry {
    if php_zend_type_core::ptr_is_absent(spl_autoload_functions.is_null()) {
        return ::core::ptr::null_mut::<zend_class_entry>();
    }
    let mut pos: HashPosition = 0;
    zend_hash_internal_pointer_reset_ex(spl_autoload_functions, &raw mut pos);
    loop {
        let mut alfi: *mut autoload_func_info =
            zend_hash_get_current_data_ptr_ex(spl_autoload_functions, &raw mut pos)
                as *mut autoload_func_info;
        if php_zend_type_core::ptr_is_absent(alfi.is_null()) {
            break;
        }
        let mut func: *mut zend_function = (*alfi).func_ptr;
        if ((*func).common.fn_flags
            & ((1 as ::core::ffi::c_int) << 18 as ::core::ffi::c_int) as uint32_t
            != 0) as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            func = (if 0 != 0 {
                if ::core::mem::size_of::<zend_op_array>() as usize <= 8 as usize {
                    _emalloc_8()
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 16 as usize {
                    _emalloc_16()
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 24 as usize {
                    _emalloc_24()
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 32 as usize {
                    _emalloc_32()
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 40 as usize {
                    _emalloc_40()
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 48 as usize {
                    _emalloc_48()
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 56 as usize {
                    _emalloc_56()
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 64 as usize {
                    _emalloc_64()
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 80 as usize {
                    _emalloc_80()
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 96 as usize {
                    _emalloc_96()
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 112 as usize {
                    _emalloc_112()
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 128 as usize {
                    _emalloc_128()
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 160 as usize {
                    _emalloc_160()
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 192 as usize {
                    _emalloc_192()
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 224 as usize {
                    _emalloc_224()
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 256 as usize {
                    _emalloc_256()
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 320 as usize {
                    _emalloc_320()
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 384 as usize {
                    _emalloc_384()
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 448 as usize {
                    _emalloc_448()
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 512 as usize {
                    _emalloc_512()
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 640 as usize {
                    _emalloc_640()
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 768 as usize {
                    _emalloc_768()
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 896 as usize {
                    _emalloc_896()
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 1024 as usize {
                    _emalloc_1024()
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 1280 as usize {
                    _emalloc_1280()
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 1536 as usize {
                    _emalloc_1536()
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 1792 as usize {
                    _emalloc_1792()
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 2048 as usize {
                    _emalloc_2048()
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 2560 as usize {
                    _emalloc_2560()
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 3072 as usize {
                    _emalloc_3072()
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= ZEND_MM_MAX_LARGE_SIZE
                {
                    _emalloc_large(::core::mem::size_of::<zend_op_array>() as size_t)
                } else {
                    _emalloc_huge(::core::mem::size_of::<zend_op_array>() as size_t)
                }
            } else {
                _emalloc(::core::mem::size_of::<zend_op_array>() as size_t)
            }) as *mut zend_function;
            memcpy(
                func as *mut ::core::ffi::c_void,
                (*alfi).func_ptr as *const ::core::ffi::c_void,
                ::core::mem::size_of::<zend_op_array>() as size_t,
            );
            zend_string_addref((*func).op_array.function_name as *mut zend_string);
        }
        let mut param: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        let mut __z: *mut zval = &raw mut param;
        let mut __s: *mut zend_string = class_name;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info =
            (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
                IS_INTERNED_STRING_EX
            } else {
                IS_STRING_EX
            }) as uint32_t;
        zend_call_known_function(
            func,
            (*alfi).obj,
            (*alfi).ce,
            ::core::ptr::null_mut::<zval>(),
            1 as uint32_t,
            &raw mut param,
            ::core::ptr::null_mut::<HashTable>(),
        );
        if php_zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
            break;
        }
        if php_zend_type_core::value_is_nonzero(zstr_has_ce_cache(class_name) as ::core::ffi::c_int)
            && !(if 1 as ::core::ffi::c_int == 0
                || ((zend_gc_refcount(&raw mut (*class_name).gc).wrapping_sub(1 as uint32_t)
                    as usize)
                    .wrapping_div(::core::mem::size_of::<*mut ::core::ffi::c_void>() as usize)
                    < compiler_globals.map_ptr_last) as ::core::ffi::c_int
                    as ::core::ffi::c_long
                    != 0
            {
                *((compiler_globals.map_ptr_base as *mut ::core::ffi::c_char)
                    .offset(zend_gc_refcount(&raw mut (*class_name).gc) as isize)
                    as *mut *mut ::core::ffi::c_void
                    as *mut *mut zend_class_entry)
            } else {
                ::core::ptr::null_mut::<zend_class_entry>()
            })
            .is_null()
        {
            return if 1 as ::core::ffi::c_int == 0
                || ((zend_gc_refcount(&raw mut (*class_name).gc).wrapping_sub(1 as uint32_t)
                    as usize)
                    .wrapping_div(::core::mem::size_of::<*mut ::core::ffi::c_void>() as usize)
                    < compiler_globals.map_ptr_last) as ::core::ffi::c_int
                    as ::core::ffi::c_long
                    != 0
            {
                *((compiler_globals.map_ptr_base as *mut ::core::ffi::c_char)
                    .offset(zend_gc_refcount(&raw mut (*class_name).gc) as isize)
                    as *mut *mut ::core::ffi::c_void
                    as *mut *mut zend_class_entry)
            } else {
                ::core::ptr::null_mut::<zend_class_entry>()
            };
        } else {
            let mut ce: *mut zend_class_entry =
                zend_hash_find_ptr(executor_globals.class_table, lc_name as *mut zend_string)
                    as *mut zend_class_entry;
            if php_zend_type_core::ptr_is_present(ce.is_null()) {
                return ce;
            }
        }
        zend_hash_move_forward_ex(spl_autoload_functions, &raw mut pos);
    }
    return ::core::ptr::null_mut::<zend_class_entry>();
}
#[no_mangle]
pub unsafe extern "C" fn zif_spl_autoload_call(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut class_name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"S\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut class_name,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut lc_name: *mut zend_string = zend_string_tolower(class_name);
    spl_perform_autoload(class_name, lc_name);
    zend_string_release(lc_name as *mut zend_string);
}
unsafe extern "C" fn spl_find_registered_function(
    mut find_alfi: *mut autoload_func_info,
) -> *mut Bucket {
    if php_zend_type_core::ptr_is_absent(spl_autoload_functions.is_null()) {
        return ::core::ptr::null_mut::<Bucket>();
    }
    let mut alfi: *mut autoload_func_info = ::core::ptr::null_mut::<autoload_func_info>();
    let mut __ht: *const HashTable = spl_autoload_functions;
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
            alfi = (*_z).value.ptr as *mut autoload_func_info;
            if autoload_func_info_equals(alfi, find_alfi) {
                return _p;
            }
        }
        _p = _p.offset(1);
    }
    return ::core::ptr::null_mut::<Bucket>();
}
#[no_mangle]
pub unsafe extern "C" fn zif_spl_autoload_register(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut do_throw: bool = 1 as ::core::ffi::c_int != 0;
    let mut prepend: bool = 0 as ::core::ffi::c_int != 0;
    let mut fci: zend_fcall_info = _zend_fcall_info {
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
    let mut fcc: zend_fcall_info_cache = _zend_fcall_info_cache {
        function_handler: ::core::ptr::null_mut::<zend_function>(),
        calling_scope: ::core::ptr::null_mut::<zend_class_entry>(),
        called_scope: ::core::ptr::null_mut::<zend_class_entry>(),
        object: ::core::ptr::null_mut::<zend_object>(),
        closure: ::core::ptr::null_mut::<zend_object>(),
    };
    let mut alfi: *mut autoload_func_info = ::core::ptr::null_mut::<autoload_func_info>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 0 as uint32_t;
    let mut _max_num_args: uint32_t = 3 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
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
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _optional = 1 as ::core::ffi::c_int != 0;
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_104 = 5697748000427295508;
            } else {
                current_block_104 = 5783071609795492627;
            }
        } else {
            current_block_104 = 5783071609795492627;
        }
        match current_block_104 {
            5697748000427295508 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_func(
                    _arg,
                    &raw mut fci,
                    &raw mut fcc,
                    1 as ::core::ffi::c_int != 0,
                    &raw mut _error,
                    1 as ::core::ffi::c_int != 0,
                ) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    if php_zend_type_core::ptr_is_absent(_error.is_null()) {
                        _expected_type = (if 1 as ::core::ffi::c_int != 0 {
                            Z_EXPECTED_FUNC_OR_NULL as ::core::ffi::c_int
                        } else {
                            Z_EXPECTED_FUNC as ::core::ffi::c_int
                        }) as zend_expected_type;
                        _error_code = ZPP_ERROR_WRONG_ARG;
                    } else {
                        _error_code = if 1 as ::core::ffi::c_int != 0 {
                            ZPP_ERROR_WRONG_CALLBACK_OR_NULL
                        } else {
                            ZPP_ERROR_WRONG_CALLBACK
                        };
                    }
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            current_block_104 = 5697748000427295508;
                        } else {
                            current_block_104 = 1724319918354933278;
                        }
                    } else {
                        current_block_104 = 1724319918354933278;
                    }
                    match current_block_104 {
                        5697748000427295508 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_bool(
                                _arg,
                                &raw mut do_throw,
                                &raw mut _dummy,
                                0 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_BOOL_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_BOOL as ::core::ffi::c_int
                                })
                                    as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            } else {
                                _i = _i.wrapping_add(1);
                                if _optional {
                                    if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                                        != 0
                                    {
                                        current_block_104 = 5697748000427295508;
                                    } else {
                                        current_block_104 = 6002151390280567665;
                                    }
                                } else {
                                    current_block_104 = 6002151390280567665;
                                }
                                match current_block_104 {
                                    5697748000427295508 => {}
                                    _ => {
                                        _real_arg = _real_arg.offset(1);
                                        _arg = _real_arg;
                                        if !zend_parse_arg_bool(
                                            _arg,
                                            &raw mut prepend,
                                            &raw mut _dummy,
                                            0 as ::core::ffi::c_int != 0,
                                            _i,
                                        )
                                            as ::core::ffi::c_int
                                            as ::core::ffi::c_long
                                            != 0
                                        {
                                            _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                                Z_EXPECTED_BOOL_OR_NULL as ::core::ffi::c_int
                                            } else {
                                                Z_EXPECTED_BOOL as ::core::ffi::c_int
                                            })
                                                as zend_expected_type;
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
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if !do_throw {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_NOTICE,
            b"Argument #2 ($do_throw) has been ignored, spl_autoload_register() will always throw\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
    }
    if php_zend_type_core::ptr_is_absent(spl_autoload_functions.is_null()) {
        spl_autoload_functions = (if 0 != 0 {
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
            spl_autoload_functions,
            1 as uint32_t,
            Some(autoload_func_info_zval_dtor as unsafe extern "C" fn(*mut zval) -> ()),
            0 as ::core::ffi::c_int != 0,
        );
        zend_hash_real_init_mixed(spl_autoload_functions);
    }
    if php_zend_type_core::value_is_nonzero(fci.size) {
        if php_zend_type_core::ptr_is_absent(fcc.function_handler.is_null()) {
            zend_is_callable_ex(
                &raw mut fci.function_name,
                ::core::ptr::null_mut::<zend_object>(),
                IS_CALLABLE_SUPPRESS_DEPRECATIONS as uint32_t,
                ::core::ptr::null_mut::<*mut zend_string>(),
                &raw mut fcc,
                ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
            );
        }
        if (*fcc.function_handler).type_0 as ::core::ffi::c_int == ZEND_INTERNAL_FUNCTION
            && (*fcc.function_handler).internal_function.handler
                == Some(
                    zif_spl_autoload_call
                        as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
                )
        {
            zend_argument_value_error(
                1 as uint32_t,
                b"must not be the spl_autoload_call() function\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return;
        }
        alfi = autoload_func_info_from_fci(&raw mut fci, &raw mut fcc);
        if ((*alfi).func_ptr == &raw mut executor_globals.trampoline) as ::core::ffi::c_int
            as ::core::ffi::c_long
            != 0
        {
            let mut copy: *mut zend_function = (if 0 != 0 {
                if ::core::mem::size_of::<zend_op_array>() as usize <= 8 as usize {
                    _emalloc_8()
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 16 as usize {
                    _emalloc_16()
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 24 as usize {
                    _emalloc_24()
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 32 as usize {
                    _emalloc_32()
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 40 as usize {
                    _emalloc_40()
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 48 as usize {
                    _emalloc_48()
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 56 as usize {
                    _emalloc_56()
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 64 as usize {
                    _emalloc_64()
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 80 as usize {
                    _emalloc_80()
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 96 as usize {
                    _emalloc_96()
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 112 as usize {
                    _emalloc_112()
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 128 as usize {
                    _emalloc_128()
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 160 as usize {
                    _emalloc_160()
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 192 as usize {
                    _emalloc_192()
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 224 as usize {
                    _emalloc_224()
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 256 as usize {
                    _emalloc_256()
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 320 as usize {
                    _emalloc_320()
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 384 as usize {
                    _emalloc_384()
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 448 as usize {
                    _emalloc_448()
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 512 as usize {
                    _emalloc_512()
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 640 as usize {
                    _emalloc_640()
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 768 as usize {
                    _emalloc_768()
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 896 as usize {
                    _emalloc_896()
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 1024 as usize {
                    _emalloc_1024()
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 1280 as usize {
                    _emalloc_1280()
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 1536 as usize {
                    _emalloc_1536()
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 1792 as usize {
                    _emalloc_1792()
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 2048 as usize {
                    _emalloc_2048()
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 2560 as usize {
                    _emalloc_2560()
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= 3072 as usize {
                    _emalloc_3072()
                } else if ::core::mem::size_of::<zend_op_array>() as usize <= ZEND_MM_MAX_LARGE_SIZE
                {
                    _emalloc_large(::core::mem::size_of::<zend_op_array>() as size_t)
                } else {
                    _emalloc_huge(::core::mem::size_of::<zend_op_array>() as size_t)
                }
            } else {
                _emalloc(::core::mem::size_of::<zend_op_array>() as size_t)
            }) as *mut zend_function;
            memcpy(
                copy as *mut ::core::ffi::c_void,
                (*alfi).func_ptr as *const ::core::ffi::c_void,
                ::core::mem::size_of::<zend_op_array>() as size_t,
            );
            (*(*alfi).func_ptr).common.function_name = ::core::ptr::null_mut::<zend_string>();
            (*alfi).func_ptr = copy;
        }
    } else {
        alfi = (if 0 != 0 {
            if ::core::mem::size_of::<autoload_func_info>() as usize <= 8 as usize {
                _emalloc_8()
            } else if ::core::mem::size_of::<autoload_func_info>() as usize <= 16 as usize {
                _emalloc_16()
            } else if ::core::mem::size_of::<autoload_func_info>() as usize <= 24 as usize {
                _emalloc_24()
            } else if ::core::mem::size_of::<autoload_func_info>() as usize <= 32 as usize {
                _emalloc_32()
            } else if ::core::mem::size_of::<autoload_func_info>() as usize <= 40 as usize {
                _emalloc_40()
            } else if ::core::mem::size_of::<autoload_func_info>() as usize <= 48 as usize {
                _emalloc_48()
            } else if ::core::mem::size_of::<autoload_func_info>() as usize <= 56 as usize {
                _emalloc_56()
            } else if ::core::mem::size_of::<autoload_func_info>() as usize <= 64 as usize {
                _emalloc_64()
            } else if ::core::mem::size_of::<autoload_func_info>() as usize <= 80 as usize {
                _emalloc_80()
            } else if ::core::mem::size_of::<autoload_func_info>() as usize <= 96 as usize {
                _emalloc_96()
            } else if ::core::mem::size_of::<autoload_func_info>() as usize <= 112 as usize {
                _emalloc_112()
            } else if ::core::mem::size_of::<autoload_func_info>() as usize <= 128 as usize {
                _emalloc_128()
            } else if ::core::mem::size_of::<autoload_func_info>() as usize <= 160 as usize {
                _emalloc_160()
            } else if ::core::mem::size_of::<autoload_func_info>() as usize <= 192 as usize {
                _emalloc_192()
            } else if ::core::mem::size_of::<autoload_func_info>() as usize <= 224 as usize {
                _emalloc_224()
            } else if ::core::mem::size_of::<autoload_func_info>() as usize <= 256 as usize {
                _emalloc_256()
            } else if ::core::mem::size_of::<autoload_func_info>() as usize <= 320 as usize {
                _emalloc_320()
            } else if ::core::mem::size_of::<autoload_func_info>() as usize <= 384 as usize {
                _emalloc_384()
            } else if ::core::mem::size_of::<autoload_func_info>() as usize <= 448 as usize {
                _emalloc_448()
            } else if ::core::mem::size_of::<autoload_func_info>() as usize <= 512 as usize {
                _emalloc_512()
            } else if ::core::mem::size_of::<autoload_func_info>() as usize <= 640 as usize {
                _emalloc_640()
            } else if ::core::mem::size_of::<autoload_func_info>() as usize <= 768 as usize {
                _emalloc_768()
            } else if ::core::mem::size_of::<autoload_func_info>() as usize <= 896 as usize {
                _emalloc_896()
            } else if ::core::mem::size_of::<autoload_func_info>() as usize <= 1024 as usize {
                _emalloc_1024()
            } else if ::core::mem::size_of::<autoload_func_info>() as usize <= 1280 as usize {
                _emalloc_1280()
            } else if ::core::mem::size_of::<autoload_func_info>() as usize <= 1536 as usize {
                _emalloc_1536()
            } else if ::core::mem::size_of::<autoload_func_info>() as usize <= 1792 as usize {
                _emalloc_1792()
            } else if ::core::mem::size_of::<autoload_func_info>() as usize <= 2048 as usize {
                _emalloc_2048()
            } else if ::core::mem::size_of::<autoload_func_info>() as usize <= 2560 as usize {
                _emalloc_2560()
            } else if ::core::mem::size_of::<autoload_func_info>() as usize <= 3072 as usize {
                _emalloc_3072()
            } else if ::core::mem::size_of::<autoload_func_info>() as usize
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(::core::mem::size_of::<autoload_func_info>() as size_t)
            } else {
                _emalloc_huge(::core::mem::size_of::<autoload_func_info>() as size_t)
            }
        } else {
            _emalloc(::core::mem::size_of::<autoload_func_info>() as size_t)
        }) as *mut autoload_func_info;
        (*alfi).func_ptr = zend_hash_str_find_ptr(
            compiler_globals.function_table,
            b"spl_autoload\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as *mut zend_function;
        (*alfi).obj = ::core::ptr::null_mut::<zend_object>();
        (*alfi).ce = ::core::ptr::null_mut::<zend_class_entry>();
        (*alfi).closure = ::core::ptr::null_mut::<zend_object>();
    }
    if !spl_find_registered_function(alfi).is_null() {
        autoload_func_info_destroy(alfi);
        (*return_value).u1.type_info = IS_TRUE as uint32_t;
        return;
    }
    zend_hash_next_index_insert_ptr(spl_autoload_functions, alfi as *mut ::core::ffi::c_void);
    if php_zend_type_core::value_is_nonzero(prepend as ::core::ffi::c_int)
        && (*spl_autoload_functions).nNumOfElements > 1 as uint32_t
    {
        let mut tmp: Bucket = *(*spl_autoload_functions).c2rust_unnamed.arData.offset(
            (*spl_autoload_functions)
                .nNumUsed
                .wrapping_sub(1 as uint32_t) as isize,
        );
        memmove(
            (*spl_autoload_functions)
                .c2rust_unnamed
                .arData
                .offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_void,
            (*spl_autoload_functions).c2rust_unnamed.arData as *const ::core::ffi::c_void,
            (::core::mem::size_of::<Bucket>() as size_t).wrapping_mul(
                (*spl_autoload_functions)
                    .nNumUsed
                    .wrapping_sub(1 as uint32_t) as size_t,
            ),
        );
        *(*spl_autoload_functions)
            .c2rust_unnamed
            .arData
            .offset(0 as ::core::ffi::c_int as isize) = tmp;
        zend_hash_rehash(spl_autoload_functions);
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_spl_autoload_unregister(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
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
    let mut fcc: zend_fcall_info_cache = _zend_fcall_info_cache {
        function_handler: ::core::ptr::null_mut::<zend_function>(),
        calling_scope: ::core::ptr::null_mut::<zend_class_entry>(),
        called_scope: ::core::ptr::null_mut::<zend_class_entry>(),
        object: ::core::ptr::null_mut::<zend_object>(),
        closure: ::core::ptr::null_mut::<zend_object>(),
    };
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_45: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_45 = 16738040538446813684;
            } else {
                current_block_45 = 13797916685926291137;
            }
        } else {
            current_block_45 = 13797916685926291137;
        }
        match current_block_45 {
            16738040538446813684 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_func(
                    _arg,
                    &raw mut fci,
                    &raw mut fcc,
                    0 as ::core::ffi::c_int != 0,
                    &raw mut _error,
                    1 as ::core::ffi::c_int != 0,
                ) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    if php_zend_type_core::ptr_is_absent(_error.is_null()) {
                        _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                            Z_EXPECTED_FUNC_OR_NULL as ::core::ffi::c_int
                        } else {
                            Z_EXPECTED_FUNC as ::core::ffi::c_int
                        }) as zend_expected_type;
                        _error_code = ZPP_ERROR_WRONG_ARG;
                    } else {
                        _error_code = if 0 as ::core::ffi::c_int != 0 {
                            ZPP_ERROR_WRONG_CALLBACK_OR_NULL
                        } else {
                            ZPP_ERROR_WRONG_CALLBACK
                        };
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if php_zend_type_core::ptr_is_present(fcc.function_handler.is_null())
        && zend_string_equals_cstr(
            (*fcc.function_handler).common.function_name,
            b"spl_autoload_call\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int
            != 0
    {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_DEPRECATED,
            b"Using spl_autoload_call() as a callback for spl_autoload_unregister() is deprecated, to remove all registered autoloaders, call spl_autoload_unregister() for all values returned from spl_autoload_functions()\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        if php_zend_type_core::ptr_is_present(executor_globals.exception.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            return;
        }
        if php_zend_type_core::ptr_is_present(spl_autoload_functions.is_null()) {
            zend_hash_clean(spl_autoload_functions);
        }
        (*return_value).u1.type_info = IS_TRUE as uint32_t;
        return;
    }
    if php_zend_type_core::ptr_is_absent(fcc.function_handler.is_null()) {
        zend_is_callable_ex(
            &raw mut fci.function_name,
            ::core::ptr::null_mut::<zend_object>(),
            0 as uint32_t,
            ::core::ptr::null_mut::<*mut zend_string>(),
            &raw mut fcc,
            ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
        );
    }
    let mut alfi: *mut autoload_func_info = autoload_func_info_from_fci(&raw mut fci, &raw mut fcc);
    let mut p: *mut Bucket = spl_find_registered_function(alfi);
    autoload_func_info_destroy(alfi);
    if php_zend_type_core::ptr_is_present(p.is_null()) {
        zend_hash_del_bucket(spl_autoload_functions, p);
        (*return_value).u1.type_info = IS_TRUE as uint32_t;
        return;
    }
    (*return_value).u1.type_info = IS_FALSE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_spl_autoload_functions(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut alfi: *mut autoload_func_info = ::core::ptr::null_mut::<autoload_func_info>();
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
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
    if php_zend_type_core::ptr_is_present(spl_autoload_functions.is_null()) {
        let mut __ht: *const HashTable = spl_autoload_functions;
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
                alfi = (*_z).value.ptr as *mut autoload_func_info;
                if php_zend_type_core::ptr_is_present((*alfi).closure.is_null()) {
                    zend_gc_addref(&raw mut (*(*alfi).closure).gc);
                    add_next_index_object(return_value, (*alfi).closure);
                } else if !(*(*alfi).func_ptr).common.scope.is_null() {
                    let mut tmp: zval = _zval_struct {
                        value: _zend_value { lval: 0 },
                        u1: C2RustUnnamed_0 { type_info: 0 },
                        u2: C2RustUnnamed { next: 0 },
                    };
                    let mut __arr_0: *mut zend_array = if 0 != 0 {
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
                    if php_zend_type_core::ptr_is_present((*alfi).obj.is_null()) {
                        zend_gc_addref(&raw mut (*(*alfi).obj).gc);
                        add_next_index_object(&raw mut tmp, (*alfi).obj);
                    } else {
                        add_next_index_str(
                            &raw mut tmp,
                            zend_string_copy((*(*alfi).ce).name as *mut zend_string)
                                as *mut zend_string,
                        );
                    }
                    add_next_index_str(
                        &raw mut tmp,
                        zend_string_copy(
                            (*(*alfi).func_ptr).common.function_name as *mut zend_string,
                        ) as *mut zend_string,
                    );
                    add_next_index_zval(return_value, &raw mut tmp);
                } else {
                    add_next_index_str(
                        return_value,
                        zend_string_copy(
                            (*(*alfi).func_ptr).common.function_name as *mut zend_string,
                        ) as *mut zend_string,
                    );
                }
            }
            _p = _p.offset(1);
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn zif_spl_object_hash(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut obj: *mut zend_object = ::core::ptr::null_mut::<zend_object>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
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
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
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
                if !zend_parse_arg_obj(
                    _arg,
                    &raw mut obj,
                    ::core::ptr::null_mut::<zend_class_entry>(),
                    0 as ::core::ffi::c_int != 0,
                ) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_OBJECT_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_OBJECT as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    let mut __z_0: *mut zval = return_value;
    let mut __s: *mut zend_string = php_spl_object_hash(obj);
    (*__z_0).value.str_0 = __s as *mut zend_string;
    (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_spl_object_id(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut obj: *mut zend_object = ::core::ptr::null_mut::<zend_object>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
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
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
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
                if !zend_parse_arg_obj(
                    _arg,
                    &raw mut obj,
                    ::core::ptr::null_mut::<zend_class_entry>(),
                    0 as ::core::ffi::c_int != 0,
                ) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_OBJECT_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_OBJECT as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    let mut __z_0: *mut zval = return_value;
    (*__z_0).value.lval = (*obj).handle as zend_long;
    (*__z_0).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn php_spl_object_hash(mut obj: *mut zend_object) -> *mut zend_string {
    return zend_strpprintf(
        32 as size_t,
        b"%016zx0000000000000000\0" as *const u8 as *const ::core::ffi::c_char,
        (*obj).handle as intptr_t,
    );
}
unsafe extern "C" fn spl_build_class_list_string(
    mut entry: *mut zval,
    mut list: *mut *mut ::core::ffi::c_char,
) {
    let mut res: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    zend_spprintf(
        &raw mut res,
        0 as size_t,
        b"%s, %s\0" as *const u8 as *const ::core::ffi::c_char,
        *list,
        &raw mut (*(*entry).value.str_0).val as *mut ::core::ffi::c_char,
    );
    _efree(*list as *mut ::core::ffi::c_void);
    *list = res;
}
#[no_mangle]
pub unsafe extern "C" fn zm_info_spl(mut zend_module: *mut zend_module_entry) {
    let mut list: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut strg: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    php_info_print_table_start();
    php_info_print_table_row(
        2 as ::core::ffi::c_int,
        b"SPL support\0" as *const u8 as *const ::core::ffi::c_char,
        b"enabled\0" as *const u8 as *const ::core::ffi::c_char,
    );
    let mut __arr: *mut zend_array = if 0 != 0 {
        if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array(0 as uint32_t) as *mut zend_array
    };
    let mut __z: *mut zval = &raw mut list;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    spl_add_classes(
        spl_ce_AppendIterator,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        1 as ::core::ffi::c_int,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_ArrayIterator,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        1 as ::core::ffi::c_int,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_ArrayObject,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        1 as ::core::ffi::c_int,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_BadFunctionCallException,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        1 as ::core::ffi::c_int,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_BadMethodCallException,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        1 as ::core::ffi::c_int,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_CachingIterator,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        1 as ::core::ffi::c_int,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_CallbackFilterIterator,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        1 as ::core::ffi::c_int,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_DirectoryIterator,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        1 as ::core::ffi::c_int,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_DomainException,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        1 as ::core::ffi::c_int,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_EmptyIterator,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        1 as ::core::ffi::c_int,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_FilesystemIterator,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        1 as ::core::ffi::c_int,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_FilterIterator,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        1 as ::core::ffi::c_int,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_GlobIterator,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        1 as ::core::ffi::c_int,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_InfiniteIterator,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        1 as ::core::ffi::c_int,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_InvalidArgumentException,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        1 as ::core::ffi::c_int,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_IteratorIterator,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        1 as ::core::ffi::c_int,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_LengthException,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        1 as ::core::ffi::c_int,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_LimitIterator,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        1 as ::core::ffi::c_int,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_LogicException,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        1 as ::core::ffi::c_int,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_MultipleIterator,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        1 as ::core::ffi::c_int,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_NoRewindIterator,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        1 as ::core::ffi::c_int,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_OuterIterator,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        1 as ::core::ffi::c_int,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_OutOfBoundsException,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        1 as ::core::ffi::c_int,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_OutOfRangeException,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        1 as ::core::ffi::c_int,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_OverflowException,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        1 as ::core::ffi::c_int,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_ParentIterator,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        1 as ::core::ffi::c_int,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_RangeException,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        1 as ::core::ffi::c_int,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_RecursiveArrayIterator,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        1 as ::core::ffi::c_int,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_RecursiveCachingIterator,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        1 as ::core::ffi::c_int,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_RecursiveCallbackFilterIterator,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        1 as ::core::ffi::c_int,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_RecursiveDirectoryIterator,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        1 as ::core::ffi::c_int,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_RecursiveFilterIterator,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        1 as ::core::ffi::c_int,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_RecursiveIterator,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        1 as ::core::ffi::c_int,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_RecursiveIteratorIterator,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        1 as ::core::ffi::c_int,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_RecursiveRegexIterator,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        1 as ::core::ffi::c_int,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_RecursiveTreeIterator,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        1 as ::core::ffi::c_int,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_RegexIterator,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        1 as ::core::ffi::c_int,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_RuntimeException,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        1 as ::core::ffi::c_int,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_SeekableIterator,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        1 as ::core::ffi::c_int,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_SplDoublyLinkedList,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        1 as ::core::ffi::c_int,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_SplFileInfo,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        1 as ::core::ffi::c_int,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_SplFileObject,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        1 as ::core::ffi::c_int,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_SplFixedArray,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        1 as ::core::ffi::c_int,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_SplHeap,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        1 as ::core::ffi::c_int,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_SplMinHeap,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        1 as ::core::ffi::c_int,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_SplMaxHeap,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        1 as ::core::ffi::c_int,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_SplObjectStorage,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        1 as ::core::ffi::c_int,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_SplObserver,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        1 as ::core::ffi::c_int,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_SplPriorityQueue,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        1 as ::core::ffi::c_int,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_SplQueue,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        1 as ::core::ffi::c_int,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_SplStack,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        1 as ::core::ffi::c_int,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_SplSubject,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        1 as ::core::ffi::c_int,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_SplTempFileObject,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        1 as ::core::ffi::c_int,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_UnderflowException,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        1 as ::core::ffi::c_int,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_UnexpectedValueException,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        1 as ::core::ffi::c_int,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    strg = _estrdup(b"\0" as *const u8 as *const ::core::ffi::c_char);
    let mut __ht: *const HashTable = list.value.arr;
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
            zv = _z;
            spl_build_class_list_string(zv, &raw mut strg);
        }
        _p = _p.offset(1);
    }
    zend_array_destroy(list.value.arr as *mut HashTable);
    php_info_print_table_row(
        2 as ::core::ffi::c_int,
        b"Interfaces\0" as *const u8 as *const ::core::ffi::c_char,
        strg.offset(2 as ::core::ffi::c_int as isize),
    );
    _efree(strg as *mut ::core::ffi::c_void);
    let mut __arr_0: *mut zend_array = if 0 != 0 {
        if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array(0 as uint32_t) as *mut zend_array
    };
    let mut __z_0: *mut zval = &raw mut list;
    (*__z_0).value.arr = __arr_0 as *mut zend_array;
    (*__z_0).u1.type_info = IS_ARRAY_EX as uint32_t;
    spl_add_classes(
        spl_ce_AppendIterator,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        -(1 as ::core::ffi::c_int),
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_ArrayIterator,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        -(1 as ::core::ffi::c_int),
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_ArrayObject,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        -(1 as ::core::ffi::c_int),
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_BadFunctionCallException,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        -(1 as ::core::ffi::c_int),
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_BadMethodCallException,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        -(1 as ::core::ffi::c_int),
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_CachingIterator,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        -(1 as ::core::ffi::c_int),
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_CallbackFilterIterator,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        -(1 as ::core::ffi::c_int),
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_DirectoryIterator,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        -(1 as ::core::ffi::c_int),
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_DomainException,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        -(1 as ::core::ffi::c_int),
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_EmptyIterator,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        -(1 as ::core::ffi::c_int),
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_FilesystemIterator,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        -(1 as ::core::ffi::c_int),
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_FilterIterator,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        -(1 as ::core::ffi::c_int),
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_GlobIterator,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        -(1 as ::core::ffi::c_int),
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_InfiniteIterator,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        -(1 as ::core::ffi::c_int),
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_InvalidArgumentException,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        -(1 as ::core::ffi::c_int),
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_IteratorIterator,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        -(1 as ::core::ffi::c_int),
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_LengthException,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        -(1 as ::core::ffi::c_int),
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_LimitIterator,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        -(1 as ::core::ffi::c_int),
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_LogicException,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        -(1 as ::core::ffi::c_int),
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_MultipleIterator,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        -(1 as ::core::ffi::c_int),
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_NoRewindIterator,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        -(1 as ::core::ffi::c_int),
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_OuterIterator,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        -(1 as ::core::ffi::c_int),
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_OutOfBoundsException,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        -(1 as ::core::ffi::c_int),
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_OutOfRangeException,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        -(1 as ::core::ffi::c_int),
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_OverflowException,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        -(1 as ::core::ffi::c_int),
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_ParentIterator,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        -(1 as ::core::ffi::c_int),
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_RangeException,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        -(1 as ::core::ffi::c_int),
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_RecursiveArrayIterator,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        -(1 as ::core::ffi::c_int),
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_RecursiveCachingIterator,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        -(1 as ::core::ffi::c_int),
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_RecursiveCallbackFilterIterator,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        -(1 as ::core::ffi::c_int),
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_RecursiveDirectoryIterator,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        -(1 as ::core::ffi::c_int),
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_RecursiveFilterIterator,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        -(1 as ::core::ffi::c_int),
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_RecursiveIterator,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        -(1 as ::core::ffi::c_int),
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_RecursiveIteratorIterator,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        -(1 as ::core::ffi::c_int),
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_RecursiveRegexIterator,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        -(1 as ::core::ffi::c_int),
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_RecursiveTreeIterator,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        -(1 as ::core::ffi::c_int),
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_RegexIterator,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        -(1 as ::core::ffi::c_int),
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_RuntimeException,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        -(1 as ::core::ffi::c_int),
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_SeekableIterator,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        -(1 as ::core::ffi::c_int),
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_SplDoublyLinkedList,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        -(1 as ::core::ffi::c_int),
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_SplFileInfo,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        -(1 as ::core::ffi::c_int),
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_SplFileObject,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        -(1 as ::core::ffi::c_int),
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_SplFixedArray,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        -(1 as ::core::ffi::c_int),
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_SplHeap,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        -(1 as ::core::ffi::c_int),
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_SplMinHeap,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        -(1 as ::core::ffi::c_int),
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_SplMaxHeap,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        -(1 as ::core::ffi::c_int),
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_SplObjectStorage,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        -(1 as ::core::ffi::c_int),
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_SplObserver,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        -(1 as ::core::ffi::c_int),
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_SplPriorityQueue,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        -(1 as ::core::ffi::c_int),
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_SplQueue,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        -(1 as ::core::ffi::c_int),
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_SplStack,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        -(1 as ::core::ffi::c_int),
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_SplSubject,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        -(1 as ::core::ffi::c_int),
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_SplTempFileObject,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        -(1 as ::core::ffi::c_int),
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_UnderflowException,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        -(1 as ::core::ffi::c_int),
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    spl_add_classes(
        spl_ce_UnexpectedValueException,
        &raw mut list,
        0 as ::core::ffi::c_int != 0,
        -(1 as ::core::ffi::c_int),
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
    );
    strg = _estrdup(b"\0" as *const u8 as *const ::core::ffi::c_char);
    let mut __ht_0: *const HashTable = list.value.arr;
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
            zv = _z_0;
            spl_build_class_list_string(zv, &raw mut strg);
        }
        _p_0 = _p_0.offset(1);
    }
    zend_array_destroy(list.value.arr as *mut HashTable);
    php_info_print_table_row(
        2 as ::core::ffi::c_int,
        b"Classes\0" as *const u8 as *const ::core::ffi::c_char,
        strg.offset(2 as ::core::ffi::c_int as isize),
    );
    _efree(strg as *mut ::core::ffi::c_void);
    php_info_print_table_end();
}
#[no_mangle]
pub unsafe extern "C" fn zm_startup_spl(
    mut type_0: ::core::ffi::c_int,
    mut module_number: ::core::ffi::c_int,
) -> zend_result {
    zend_autoload = Some(
        spl_perform_autoload
            as unsafe extern "C" fn(*mut zend_string, *mut zend_string) -> *mut zend_class_entry,
    )
        as Option<
            unsafe extern "C" fn(*mut zend_string, *mut zend_string) -> *mut zend_class_entry,
        >;
    zm_startup_spl_exceptions(type_0, module_number);
    zm_startup_spl_iterators(type_0, module_number);
    zm_startup_spl_array(type_0, module_number);
    zm_startup_spl_directory(type_0, module_number);
    zm_startup_spl_dllist(type_0, module_number);
    zm_startup_spl_heap(type_0, module_number);
    zm_startup_spl_fixedarray(type_0, module_number);
    zm_startup_spl_observer(type_0, module_number);
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn zm_activate_spl(
    mut type_0: ::core::ffi::c_int,
    mut module_number: ::core::ffi::c_int,
) -> zend_result {
    spl_autoload_extensions = ::core::ptr::null_mut::<zend_string>();
    spl_autoload_functions = ::core::ptr::null_mut::<HashTable>();
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn zm_deactivate_spl(
    mut type_0: ::core::ffi::c_int,
    mut module_number: ::core::ffi::c_int,
) -> zend_result {
    if php_zend_type_core::ptr_is_present(spl_autoload_extensions.is_null()) {
        zend_string_release_ex(
            spl_autoload_extensions as *mut zend_string,
            0 as ::core::ffi::c_int != 0,
        );
        spl_autoload_extensions = ::core::ptr::null_mut::<zend_string>();
    }
    if php_zend_type_core::ptr_is_present(spl_autoload_functions.is_null()) {
        zend_hash_destroy(spl_autoload_functions);
        if 0 != 0 {
            if ::core::mem::size_of::<HashTable>() as usize <= 8 as usize {
                _efree_8(spl_autoload_functions as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 16 as usize {
                _efree_16(spl_autoload_functions as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 24 as usize {
                _efree_24(spl_autoload_functions as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 32 as usize {
                _efree_32(spl_autoload_functions as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 40 as usize {
                _efree_40(spl_autoload_functions as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 48 as usize {
                _efree_48(spl_autoload_functions as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 56 as usize {
                _efree_56(spl_autoload_functions as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 64 as usize {
                _efree_64(spl_autoload_functions as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 80 as usize {
                _efree_80(spl_autoload_functions as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 96 as usize {
                _efree_96(spl_autoload_functions as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 112 as usize {
                _efree_112(spl_autoload_functions as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 128 as usize {
                _efree_128(spl_autoload_functions as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 160 as usize {
                _efree_160(spl_autoload_functions as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 192 as usize {
                _efree_192(spl_autoload_functions as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 224 as usize {
                _efree_224(spl_autoload_functions as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 256 as usize {
                _efree_256(spl_autoload_functions as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 320 as usize {
                _efree_320(spl_autoload_functions as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 384 as usize {
                _efree_384(spl_autoload_functions as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 448 as usize {
                _efree_448(spl_autoload_functions as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 512 as usize {
                _efree_512(spl_autoload_functions as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 640 as usize {
                _efree_640(spl_autoload_functions as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 768 as usize {
                _efree_768(spl_autoload_functions as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 896 as usize {
                _efree_896(spl_autoload_functions as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1024 as usize {
                _efree_1024(spl_autoload_functions as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1280 as usize {
                _efree_1280(spl_autoload_functions as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1536 as usize {
                _efree_1536(spl_autoload_functions as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1792 as usize {
                _efree_1792(spl_autoload_functions as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 2048 as usize {
                _efree_2048(spl_autoload_functions as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 2560 as usize {
                _efree_2560(spl_autoload_functions as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 3072 as usize {
                _efree_3072(spl_autoload_functions as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= ZEND_MM_MAX_LARGE_SIZE {
                _efree_large(
                    spl_autoload_functions as *mut ::core::ffi::c_void,
                    ::core::mem::size_of::<HashTable>() as size_t,
                );
            } else {
                _efree_huge(
                    spl_autoload_functions as *mut ::core::ffi::c_void,
                    ::core::mem::size_of::<HashTable>() as size_t,
                );
            }
        } else {
            _efree(spl_autoload_functions as *mut ::core::ffi::c_void);
        }
        spl_autoload_functions = ::core::ptr::null_mut::<HashTable>();
    }
    return SUCCESS;
}
static mut spl_deps: [zend_module_dep; 2] = [
    _zend_module_dep {
        name: b"json\0" as *const u8 as *const ::core::ffi::c_char,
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
pub static mut spl_module_entry: zend_module_entry = unsafe {
    _zend_module_entry {
        size: ::core::mem::size_of::<zend_module_entry>() as ::core::ffi::c_ushort,
        zend_api: ZEND_MODULE_API_NO as ::core::ffi::c_uint,
        zend_debug: ZEND_DEBUG as ::core::ffi::c_uchar,
        zts: USING_ZTS as ::core::ffi::c_uchar,
        ini_entry: ::core::ptr::null::<_zend_ini_entry>(),
        deps: &raw const spl_deps as *const _zend_module_dep,
        name: b"SPL\0" as *const u8 as *const ::core::ffi::c_char,
        functions: &raw const ext_functions as *const _zend_function_entry,
        module_startup_func: Some(
            zm_startup_spl
                as unsafe extern "C" fn(::core::ffi::c_int, ::core::ffi::c_int) -> zend_result,
        ),
        module_shutdown_func: None,
        request_startup_func: Some(
            zm_activate_spl
                as unsafe extern "C" fn(::core::ffi::c_int, ::core::ffi::c_int) -> zend_result,
        ),
        request_shutdown_func: Some(
            zm_deactivate_spl
                as unsafe extern "C" fn(::core::ffi::c_int, ::core::ffi::c_int) -> zend_result,
        ),
        info_func: Some(zm_info_spl as unsafe extern "C" fn(*mut zend_module_entry) -> ()),
        version: PHP_SPL_VERSION.as_ptr(),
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
pub const PHP_SPL_VERSION: [::core::ffi::c_char; 11] = PHP_VERSION;
static mut arginfo_class_implements: [zend_internal_arg_info; 3] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
static mut arginfo_spl_autoload: [zend_internal_arg_info; 3] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
static mut arginfo_spl_autoload_call: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_spl_autoload_extensions: [zend_internal_arg_info; 2] =
    [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            type_mask: 0,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }; 2];
static mut arginfo_spl_autoload_functions: [zend_internal_arg_info; 1] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 1];
static mut arginfo_spl_autoload_register: [zend_internal_arg_info; 4] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 4];
static mut arginfo_spl_autoload_unregister: [zend_internal_arg_info; 2] =
    [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            type_mask: 0,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }; 2];
static mut arginfo_spl_object_hash: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_spl_object_id: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_iterator_apply: [zend_internal_arg_info; 4] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 4];
static mut arginfo_iterator_count: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_iterator_to_array: [zend_internal_arg_info; 3] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
pub static mut ext_functions: [zend_function_entry; 16] = [_zend_function_entry {
    fname: ::core::ptr::null::<::core::ffi::c_char>(),
    handler: None,
    arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
    num_args: 0,
    flags: 0,
    frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
    doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
}; 16];
pub const PHP_VERSION: [::core::ffi::c_char; 11] =
    unsafe { ::core::mem::transmute::<[u8; 11], [::core::ffi::c_char; 11]>(*b"8.5.14-dev\0") };
pub const ZEND_DEBUG: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_long;
pub const E_NOTICE: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_long;
pub const E_DEPRECATED: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 13 as ::core::ffi::c_long;
pub const ZEND_MM_CHUNK_SIZE: size_t =
    (2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int =
    4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t =
    ZEND_MM_CHUNK_SIZE.wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
pub const __ATOMIC_ACQUIRE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
unsafe extern "C" fn run_static_initializers() {
    ext_functions = [
        _zend_function_entry {
            fname: b"class_implements\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_class_implements
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_implements as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 3]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"class_parents\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_class_parents as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_implements as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 3]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"class_uses\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_class_uses as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_class_implements as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 3]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"spl_autoload\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_spl_autoload as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_spl_autoload as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 3]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"spl_autoload_call\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_spl_autoload_call
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_spl_autoload_call as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"spl_autoload_extensions\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_spl_autoload_extensions
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_spl_autoload_extensions as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"spl_autoload_functions\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_spl_autoload_functions
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_spl_autoload_functions as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"spl_autoload_register\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_spl_autoload_register
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_spl_autoload_register as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 4]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"spl_autoload_unregister\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_spl_autoload_unregister
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_spl_autoload_unregister as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"spl_classes\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_spl_classes as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_spl_autoload_functions as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"spl_object_hash\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_spl_object_hash
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_spl_object_hash as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"spl_object_id\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_spl_object_id as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_spl_object_id as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"iterator_apply\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_iterator_apply as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_iterator_apply as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 4]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"iterator_count\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_iterator_count as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_iterator_count as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"iterator_to_array\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_iterator_to_array
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_iterator_to_array as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 3]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: ::core::ptr::null::<::core::ffi::c_char>(),
            handler: None,
            arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
            num_args: 0 as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_iterator_to_array = [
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
                }) | (if 0 as ::core::ffi::c_int != 0 {
                    0x2 as uint32_t
                } else {
                    0 as uint32_t
                }) | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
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
            name: b"iterator\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"Traversable\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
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
            name: b"preserve_keys\0" as *const u8 as *const ::core::ffi::c_char,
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
                }) | (if 0 as ::core::ffi::c_int != 0 {
                    0x2 as uint32_t
                } else {
                    0 as uint32_t
                }) | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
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
    arginfo_iterator_count = [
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
                }) | (if 0 as ::core::ffi::c_int != 0 {
                    0x2 as uint32_t
                } else {
                    0 as uint32_t
                }) | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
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
            name: b"iterator\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"Traversable\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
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
    arginfo_iterator_apply = [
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
                }) | (if 0 as ::core::ffi::c_int != 0 {
                    0x2 as uint32_t
                } else {
                    0 as uint32_t
                }) | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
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
            name: b"iterator\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"Traversable\0" as *const u8 as *const ::core::ffi::c_char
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
                }) | (if 0 as ::core::ffi::c_int != 0 {
                    0x2 as uint32_t
                } else {
                    0 as uint32_t
                }) | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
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
            name: b"args\0" as *const u8 as *const ::core::ffi::c_char,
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
                }) | (if 1 as ::core::ffi::c_int != 0 {
                    0x2 as uint32_t
                } else {
                    0 as uint32_t
                }) | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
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
            default_value: b"null\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_spl_object_id = [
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
                }) | (if 0 as ::core::ffi::c_int != 0 {
                    0x2 as uint32_t
                } else {
                    0 as uint32_t
                }) | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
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
            name: b"object\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 8 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 8 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 8 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                }) | (if 0 as ::core::ffi::c_int != 0 {
                    0x2 as uint32_t
                } else {
                    0 as uint32_t
                }) | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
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
    arginfo_spl_object_hash = [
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
                }) | (if 0 as ::core::ffi::c_int != 0 {
                    0x2 as uint32_t
                } else {
                    0 as uint32_t
                }) | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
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
            name: b"object\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 8 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 8 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 8 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                }) | (if 0 as ::core::ffi::c_int != 0 {
                    0x2 as uint32_t
                } else {
                    0 as uint32_t
                }) | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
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
    arginfo_spl_autoload_functions = [_zend_internal_arg_info {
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
    arginfo_spl_autoload_unregister = [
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
                }) | (if 0 as ::core::ffi::c_int != 0 {
                    0x2 as uint32_t
                } else {
                    0 as uint32_t
                }) | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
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
                }) | (if 0 as ::core::ffi::c_int != 0 {
                    0x2 as uint32_t
                } else {
                    0 as uint32_t
                }) | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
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
    arginfo_spl_autoload_register = [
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
                }) | (if 0 as ::core::ffi::c_int != 0 {
                    0x2 as uint32_t
                } else {
                    0 as uint32_t
                }) | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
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
                }) | (if 1 as ::core::ffi::c_int != 0 {
                    0x2 as uint32_t
                } else {
                    0 as uint32_t
                }) | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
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
            default_value: b"null\0" as *const u8 as *const ::core::ffi::c_char,
        },
        _zend_internal_arg_info {
            name: b"throw\0" as *const u8 as *const ::core::ffi::c_char,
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
                }) | (if 0 as ::core::ffi::c_int != 0 {
                    0x2 as uint32_t
                } else {
                    0 as uint32_t
                }) | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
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
        _zend_internal_arg_info {
            name: b"prepend\0" as *const u8 as *const ::core::ffi::c_char,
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
                }) | (if 0 as ::core::ffi::c_int != 0 {
                    0x2 as uint32_t
                } else {
                    0 as uint32_t
                }) | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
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
            default_value: b"false\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_spl_autoload_extensions = [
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
                }) | (if 0 as ::core::ffi::c_int != 0 {
                    0x2 as uint32_t
                } else {
                    0 as uint32_t
                }) | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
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
            name: b"file_extensions\0" as *const u8 as *const ::core::ffi::c_char,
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
                }) | (if 1 as ::core::ffi::c_int != 0 {
                    0x2 as uint32_t
                } else {
                    0 as uint32_t
                }) | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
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
            default_value: b"null\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_spl_autoload_call = [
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
                }) | (if 0 as ::core::ffi::c_int != 0 {
                    0x2 as uint32_t
                } else {
                    0 as uint32_t
                }) | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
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
            name: b"class\0" as *const u8 as *const ::core::ffi::c_char,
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
                }) | (if 0 as ::core::ffi::c_int != 0 {
                    0x2 as uint32_t
                } else {
                    0 as uint32_t
                }) | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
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
    arginfo_spl_autoload = [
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
                }) | (if 0 as ::core::ffi::c_int != 0 {
                    0x2 as uint32_t
                } else {
                    0 as uint32_t
                }) | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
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
            name: b"class\0" as *const u8 as *const ::core::ffi::c_char,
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
                }) | (if 0 as ::core::ffi::c_int != 0 {
                    0x2 as uint32_t
                } else {
                    0 as uint32_t
                }) | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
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
            name: b"file_extensions\0" as *const u8 as *const ::core::ffi::c_char,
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
                }) | (if 1 as ::core::ffi::c_int != 0 {
                    0x2 as uint32_t
                } else {
                    0 as uint32_t
                }) | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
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
            default_value: b"null\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_class_implements = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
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
            name: b"object_or_class\0" as *const u8 as *const ::core::ffi::c_char,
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
            name: b"autoload\0" as *const u8 as *const ::core::ffi::c_char,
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
                }) | (if 0 as ::core::ffi::c_int != 0 {
                    0x2 as uint32_t
                } else {
                    0 as uint32_t
                }) | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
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
}
#[used]
#[cfg_attr(target_os = "linux", link_section = ".init_array")]
#[cfg_attr(target_os = "windows", link_section = ".CRT$XIB")]
#[cfg_attr(target_os = "macos", link_section = "__DATA,__mod_init_func")]
static INIT_ARRAY: [unsafe extern "C" fn(); 1] = [run_static_initializers];
