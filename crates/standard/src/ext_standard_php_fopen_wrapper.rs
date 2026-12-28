// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
pub type _IO_wide_data = php_zend_layout::IoWideData;

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
pub type _IO_codecvt = php_zend_layout::IoCodecvt;

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
pub type _IO_marker = php_zend_layout::IoMarker;

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
pub type _zend_unserialize_data = php_zend_layout::ZendUnserializeData;

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
pub type _zend_serialize_data = php_zend_layout::ZendSerializeData;

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
pub type _zend_strtod_bigint = php_zend_layout::ZendStrtodBigint;

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
pub type _zend_fiber = php_zend_layout::ZendFiber;

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
pub type _zend_fiber_context = php_zend_layout::ZendFiberContext;

extern "C" {
    static mut stdin: *mut FILE;
    static mut stdout: *mut FILE;
    static mut stderr: *mut FILE;
    fn strtoll(
        __nptr: *const ::core::ffi::c_char,
        __endptr: *mut *mut ::core::ffi::c_char,
        __base: ::core::ffi::c_int,
    ) -> ::core::ffi::c_longlong;
    fn memset(
        __s: *mut ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn strchr(__s: *const ::core::ffi::c_char, __c: ::core::ffi::c_int)
        -> *mut ::core::ffi::c_char;
    fn strstr(
        __haystack: *const ::core::ffi::c_char,
        __needle: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strtok_r(
        __s: *mut ::core::ffi::c_char,
        __delim: *const ::core::ffi::c_char,
        __save_ptr: *mut *mut ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn strerror(__errnum: ::core::ffi::c_int) -> *mut ::core::ffi::c_char;
    fn strcasecmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn strncasecmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn zend_throw_error(
        exception_ce: *mut zend_class_entry,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn zend_argument_value_error(arg_num: uint32_t, format: *const ::core::ffi::c_char, ...);
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _ecalloc(nmemb: size_t, size: size_t) -> *mut ::core::ffi::c_void;
    fn _estrndup(s: *const ::core::ffi::c_char, length: size_t) -> *mut ::core::ffi::c_char;
    fn close(__fd: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn dup(__fd: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn getdtablesize() -> ::core::ffi::c_int;
    fn fstat(__fd: ::core::ffi::c_int, __buf: *mut stat) -> ::core::ffi::c_int;
    fn __errno_location() -> *mut ::core::ffi::c_int;
    static mut executor_globals: zend_executor_globals;
    fn php_error_docref(
        docref: *const ::core::ffi::c_char,
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn _php_stream_alloc(
        ops: *const php_stream_ops,
        abstract_0: *mut ::core::ffi::c_void,
        persistent_id: *const ::core::ffi::c_char,
        mode: *const ::core::ffi::c_char,
    ) -> *mut php_stream;
    fn _php_stream_free(
        stream: *mut php_stream,
        close_options: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn _php_stream_seek(
        stream: *mut php_stream,
        offset: zend_off_t,
        whence: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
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
    fn _php_stream_open_wrapper_ex(
        path: *const ::core::ffi::c_char,
        mode: *const ::core::ffi::c_char,
        options: ::core::ffi::c_int,
        opened_path: *mut *mut zend_string,
        context: *mut php_stream_context,
    ) -> *mut php_stream;
    fn php_stream_wrapper_log_error(
        wrapper: *const php_stream_wrapper,
        options: ::core::ffi::c_int,
        fmt: *const ::core::ffi::c_char,
        ...
    );
    fn php_output_write(str: *const ::core::ffi::c_char, len: size_t) -> size_t;
    fn _php_stream_filter_append(
        chain: *mut php_stream_filter_chain,
        filter: *mut php_stream_filter,
    );
    fn php_stream_filter_create(
        filtername: *const ::core::ffi::c_char,
        filterparams: *mut zval,
        persistent: uint8_t,
    ) -> *mut php_stream_filter;
    fn _php_stream_fopen_from_file(
        file: *mut FILE,
        mode: *const ::core::ffi::c_char,
    ) -> *mut php_stream;
    fn _php_stream_fopen_from_fd(
        fd: ::core::ffi::c_int,
        mode: *const ::core::ffi::c_char,
        persistent_id: *const ::core::ffi::c_char,
        zero_position: bool,
    ) -> *mut php_stream;
    fn _php_stream_memory_create(mode: ::core::ffi::c_int) -> *mut php_stream;
    fn _php_stream_temp_create(
        mode: ::core::ffi::c_int,
        max_memory_usage: size_t,
    ) -> *mut php_stream;
    fn _php_stream_temp_create_ex(
        mode: ::core::ffi::c_int,
        max_memory_usage: size_t,
        tmpdir: *const ::core::ffi::c_char,
    ) -> *mut php_stream;
    fn php_stream_mode_from_str(mode: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    static mut core_globals: _php_core_globals;
    static php_stream_socket_ops: php_stream_ops;
    fn _php_stream_sock_open_from_socket(
        socket: php_socket_t,
        persistent_id: *const ::core::ffi::c_char,
    ) -> *mut php_stream;
    fn php_url_decode(str: *mut ::core::ffi::c_char, len: size_t) -> size_t;
    static mut sapi_module: sapi_module_struct;
    static mut sapi_globals: sapi_globals_struct;
    fn sapi_read_post_block(buffer: *mut ::core::ffi::c_char, buflen: size_t) -> size_t;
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
pub type __ssize_t = ::core::ffi::c_long;
pub type __syscall_slong_t = ::core::ffi::c_long;
pub type _IO_FILE = php_zend_layout::IoFile;
pub type _IO_lock_t = ();
pub type FILE = _IO_FILE;
pub type ssize_t = __ssize_t;
pub type gid_t = __gid_t;
pub type uid_t = __uid_t;
pub type int64_t = __int64_t;
pub type __sigset_t = php_zend_layout::Sigset;
pub type timespec = php_zend_layout::Timespec;
pub type uint8_t = __uint8_t;
pub type uint16_t = __uint16_t;
pub type uint32_t = __uint32_t;
pub type uint64_t = __uint64_t;
pub type uintptr_t = usize;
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
pub type zend_object_compare_t =
    Option<unsafe extern "C" fn(*mut zval, *mut zval) -> ::core::ffi::c_int>;
pub type zend_object_do_operation_t =
    Option<unsafe extern "C" fn(uint8_t, *mut zval, *mut zval, *mut zval) -> zend_result>;
pub type zend_object_get_gc_t = php_zend_layout::NominalObjectGetGc;
pub type zend_object_get_closure_t = php_zend_layout::NominalObjectGetClosure;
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
pub type zend_object_get_method_t = php_zend_layout::NominalObjectGetMethod;
pub type zend_object_get_properties_t =
    Option<unsafe extern "C" fn(*mut zend_object) -> *mut HashTable>;
pub type zend_object_unset_dimension_t =
    Option<unsafe extern "C" fn(*mut zend_object, *mut zval) -> ()>;
pub type zend_object_has_dimension_t = php_zend_layout::NominalObjectHasDimension;
pub type zend_object_unset_property_t = php_zend_layout::NominalObjectUnsetProperty;
pub type zend_object_has_property_t = php_zend_layout::NominalObjectHasProperty;
pub type zend_object_get_property_ptr_ptr_t = php_zend_layout::NominalObjectGetPropertyPtrPtr;
pub type zend_object_write_dimension_t =
    Option<unsafe extern "C" fn(*mut zend_object, *mut zval, *mut zval) -> ()>;
pub type zend_object_read_dimension_t = php_zend_layout::NominalObjectReadDimension;
pub type zend_object_write_property_t = php_zend_layout::NominalObjectWriteProperty;
pub type zend_object_read_property_t = php_zend_layout::NominalObjectReadProperty;
pub type zend_object_clone_obj_with_t = php_zend_layout::NominalObjectCloneObjWith;
pub type zend_object_clone_obj_t =
    Option<unsafe extern "C" fn(*mut zend_object) -> *mut zend_object>;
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
pub type llist_dtor_func_t = Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>;
pub type _zend_llist = php_zend_layout::ZendLlist;
pub type zend_llist = _zend_llist;
pub type zend_get_gc_buffer = php_zend_layout::ZendGetGcBuffer<zval>;
pub type stat = php_zend_layout::Stat;
pub type zend_stat_t = stat;
pub type zend_error_handling_t = ::core::ffi::c_uint;
pub const EH_THROW: zend_error_handling_t = 1;
pub const EH_NORMAL: zend_error_handling_t = 0;
pub type _zend_lazy_objects_store = php_zend_layout::ZendLazyObjectsStore<HashTable>;
pub type zend_lazy_objects_store = _zend_lazy_objects_store;
pub type _zend_fcall_info_cache = php_zend_layout::ZendFcallInfoCache<zend_function, zend_class_entry, zend_object>;
pub type zend_fcall_info_cache = _zend_fcall_info_cache;
pub type zend_strtod_bigint = _zend_strtod_bigint;
pub type _zend_strtod_state = php_zend_layout::ZendStrtodState<zend_strtod_bigint>;
pub type zend_strtod_state = _zend_strtod_state;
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
pub type _php_stream = php_zend_layout::PhpStream<zval, zend_resource, zend_string, ssize_t>;

// Hand-written bitfield accessors (round 8): the c2rust-bitfields
// derive was dropped (the crate is not a dependency). Bit layout
// mirrors main/php_streams.h; the storage field holds the u16
// little-endian.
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
pub type _php_core_globals = php_zend_layout::PhpCoreGlobals<zend_string, HashTable, zval>;
pub type arg_separators = _arg_separators;
pub type _arg_separators = php_zend_layout::ArgSeparators<zend_string>;
pub type php_socket_t = ::core::ffi::c_int;
pub type sapi_module_struct = _sapi_module_struct;
pub type _sapi_module_struct = php_zend_layout::SapiModuleStruct<zval, HashTable, zend_stat_t, sapi_header_struct, sapi_header_op_enum, sapi_headers_struct, zend_result, uid_t, gid_t, zend_function_entry>;
pub type sapi_header_struct = php_zend_layout::SapiHeader;
pub type sapi_headers_struct = php_zend_layout::SapiHeaders<zend_llist>;
pub type sapi_header_op_enum = ::core::ffi::c_uint;
pub const SAPI_HEADER_SET_STATUS: sapi_header_op_enum = 5;
pub const SAPI_HEADER_DELETE_ALL: sapi_header_op_enum = 4;
pub const SAPI_HEADER_DELETE_PREFIX: sapi_header_op_enum = 3;
pub const SAPI_HEADER_DELETE: sapi_header_op_enum = 2;
pub const SAPI_HEADER_ADD: sapi_header_op_enum = 1;
pub const SAPI_HEADER_REPLACE: sapi_header_op_enum = 0;
pub type php_stream_input_t = php_stream_input;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct php_stream_input {
    pub body: *mut php_stream,
    pub position: zend_off_t,
}
pub type sapi_globals_struct = _sapi_globals_struct;
pub type _sapi_globals_struct = php_zend_layout::SapiGlobals<sapi_request_info, sapi_headers_struct, zend_stat_t, HashTable, zval, zend_fcall_info_cache, sapi_request_parse_body_context>;
pub type sapi_request_parse_body_context = php_zend_layout::SapiRequestParseBodyContext<C2RustUnnamed_15>;
pub type C2RustUnnamed_15 = php_zend_layout::C2rustunnamed15V5;
pub type sapi_request_info = php_zend_layout::SapiRequestInfo<_php_stream, sapi_post_entry>;
pub type sapi_post_entry = _sapi_post_entry;
pub type _sapi_post_entry = php_zend_layout::SapiPostEntry;
pub const SEEK_SET: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const STDIN_FILENO: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const STDOUT_FILENO: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const STDERR_FILENO: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const S_IFMT: ::core::ffi::c_int = __S_IFMT;
pub const S_IFSOCK: ::core::ffi::c_int = __S_IFSOCK;
pub const PHP_STREAM_FREE_CALL_DTOR: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const PHP_STREAM_FREE_RELEASE_STREAM: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const PHP_STREAM_FREE_CLOSE: ::core::ffi::c_int =
    PHP_STREAM_FREE_CALL_DTOR | PHP_STREAM_FREE_RELEASE_STREAM;
pub const REPORT_ERRORS: ::core::ffi::c_int = 0x8 as ::core::ffi::c_int;
pub const STREAM_OPEN_FOR_INCLUDE: ::core::ffi::c_int = 0x80 as ::core::ffi::c_int;
pub const PHP_STREAM_FILTER_READ: ::core::ffi::c_int = 0x1 as ::core::ffi::c_int;
pub const PHP_STREAM_FILTER_WRITE: ::core::ffi::c_int = 0x2 as ::core::ffi::c_int;
pub const PHP_STREAM_MAX_MEM: ::core::ffi::c_int =
    2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
unsafe extern "C" fn php_stream_output_write(
    mut stream: *mut php_stream,
    mut buf: *const ::core::ffi::c_char,
    mut count: size_t,
) -> ssize_t {
    php_output_write(buf, count);
    return count as ssize_t;
}
unsafe extern "C" fn php_stream_output_read(
    mut stream: *mut php_stream,
    mut buf: *mut ::core::ffi::c_char,
    mut count: size_t,
) -> ssize_t {
    (*stream).set_eof(1 as uint16_t as uint16_t);
    return -(1 as ::core::ffi::c_int) as ssize_t;
}
unsafe extern "C" fn php_stream_output_close(
    mut stream: *mut php_stream,
    mut close_handle: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    return 0 as ::core::ffi::c_int;
}
static mut php_stream_output_ops: php_stream_ops = unsafe {
    _php_stream_ops {
        write: Some(
            php_stream_output_write
                as unsafe extern "C" fn(
                    *mut php_stream,
                    *const ::core::ffi::c_char,
                    size_t,
                ) -> ssize_t,
        ),
        read: Some(
            php_stream_output_read
                as unsafe extern "C" fn(
                    *mut php_stream,
                    *mut ::core::ffi::c_char,
                    size_t,
                ) -> ssize_t,
        ),
        close: Some(
            php_stream_output_close
                as unsafe extern "C" fn(*mut php_stream, ::core::ffi::c_int) -> ::core::ffi::c_int,
        ),
        flush: None,
        label: b"Output\0" as *const u8 as *const ::core::ffi::c_char,
        seek: None,
        cast: None,
        stat: None,
        set_option: None,
    }
};
unsafe extern "C" fn php_stream_input_write(
    mut stream: *mut php_stream,
    mut buf: *const ::core::ffi::c_char,
    mut count: size_t,
) -> ssize_t {
    return -(1 as ::core::ffi::c_int) as ssize_t;
}
unsafe extern "C" fn php_stream_input_read(
    mut stream: *mut php_stream,
    mut buf: *mut ::core::ffi::c_char,
    mut count: size_t,
) -> ssize_t {
    let mut input: *mut php_stream_input_t = (*stream).abstract_0 as *mut php_stream_input_t;
    let mut read: ssize_t = 0;
    if php_zend_type_core::value_is_zero(sapi_globals.post_read)
        && sapi_globals.read_post_bytes
            < ((*input).position as size_t).wrapping_add(count) as int64_t
    {
        let mut read_bytes: size_t = sapi_read_post_block(buf, count);
        if php_zend_type_core::value_is_positive(read_bytes) {
            _php_stream_seek((*input).body, 0 as zend_off_t, 2 as ::core::ffi::c_int);
            _php_stream_write((*input).body, buf, read_bytes);
        }
    }
    if (*(*input).body).readfilters.head.is_null() {
        _php_stream_seek((*input).body, (*input).position, 0 as ::core::ffi::c_int);
    }
    read = _php_stream_read((*input).body, buf, count);
    if php_zend_type_core::value_is_zero(read) || read as size_t == -(1 as ::core::ffi::c_int) as size_t {
        (*stream).set_eof(1 as uint16_t as uint16_t);
    } else {
        (*input).position =
            ((*input).position as ::core::ffi::c_long + read as ::core::ffi::c_long) as zend_off_t;
    }
    return read;
}
unsafe extern "C" fn php_stream_input_close(
    mut stream: *mut php_stream,
    mut close_handle: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    _efree((*stream).abstract_0);
    (*stream).abstract_0 = NULL;
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn php_stream_input_flush(mut stream: *mut php_stream) -> ::core::ffi::c_int {
    return -(1 as ::core::ffi::c_int);
}
unsafe extern "C" fn php_stream_input_seek(
    mut stream: *mut php_stream,
    mut offset: zend_off_t,
    mut whence: ::core::ffi::c_int,
    mut newoffset: *mut zend_off_t,
) -> ::core::ffi::c_int {
    let mut input: *mut php_stream_input_t = (*stream).abstract_0 as *mut php_stream_input_t;
    if php_zend_type_core::ptr_is_present((*input).body.is_null()) {
        let mut sought: ::core::ffi::c_int = _php_stream_seek((*input).body, offset, whence);
        (*input).position = (*(*input).body).position;
        *newoffset = (*input).position;
        return sought;
    }
    return -(1 as ::core::ffi::c_int);
}
static mut php_stream_input_ops: php_stream_ops = unsafe {
    _php_stream_ops {
        write: Some(
            php_stream_input_write
                as unsafe extern "C" fn(
                    *mut php_stream,
                    *const ::core::ffi::c_char,
                    size_t,
                ) -> ssize_t,
        ),
        read: Some(
            php_stream_input_read
                as unsafe extern "C" fn(
                    *mut php_stream,
                    *mut ::core::ffi::c_char,
                    size_t,
                ) -> ssize_t,
        ),
        close: Some(
            php_stream_input_close
                as unsafe extern "C" fn(*mut php_stream, ::core::ffi::c_int) -> ::core::ffi::c_int,
        ),
        flush: Some(
            php_stream_input_flush as unsafe extern "C" fn(*mut php_stream) -> ::core::ffi::c_int,
        ),
        label: b"Input\0" as *const u8 as *const ::core::ffi::c_char,
        seek: Some(
            php_stream_input_seek
                as unsafe extern "C" fn(
                    *mut php_stream,
                    zend_off_t,
                    ::core::ffi::c_int,
                    *mut zend_off_t,
                ) -> ::core::ffi::c_int,
        ),
        cast: None,
        stat: None,
        set_option: None,
    }
};
unsafe extern "C" fn php_stream_apply_filter_list(
    mut stream: *mut php_stream,
    mut filterlist: *mut ::core::ffi::c_char,
    mut read_chain: ::core::ffi::c_int,
    mut write_chain: ::core::ffi::c_int,
) {
    let mut p: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut token: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut temp_filter: *mut php_stream_filter = ::core::ptr::null_mut::<php_stream_filter>();
    p = strtok_r(
        filterlist,
        b"|\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut token,
    );
    while php_zend_type_core::ptr_is_present(p.is_null()) {
        php_url_decode(p, strlen(p));
        if php_zend_type_core::value_is_nonzero(read_chain) {
            temp_filter = php_stream_filter_create(
                p,
                ::core::ptr::null_mut::<zval>(),
                (*stream).is_persistent() as uint8_t,
            );
            if php_zend_type_core::ptr_is_present(temp_filter.is_null()) {
                _php_stream_filter_append(&raw mut (*stream).readfilters, temp_filter);
            } else {
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_WARNING,
                    b"Unable to create filter (%s)\0" as *const u8 as *const ::core::ffi::c_char,
                    p,
                );
            }
        }
        if php_zend_type_core::value_is_nonzero(write_chain) {
            temp_filter = php_stream_filter_create(
                p,
                ::core::ptr::null_mut::<zval>(),
                (*stream).is_persistent() as uint8_t,
            );
            if php_zend_type_core::ptr_is_present(temp_filter.is_null()) {
                _php_stream_filter_append(&raw mut (*stream).writefilters, temp_filter);
            } else {
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_WARNING,
                    b"Unable to create filter (%s)\0" as *const u8 as *const ::core::ffi::c_char,
                    p,
                );
            }
        }
        p = strtok_r(
            ::core::ptr::null_mut::<::core::ffi::c_char>(),
            b"|\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut token,
        );
    }
}
unsafe extern "C" fn php_stream_url_wrap_php(
    mut wrapper: *mut php_stream_wrapper,
    mut path: *const ::core::ffi::c_char,
    mut mode: *const ::core::ffi::c_char,
    mut options: ::core::ffi::c_int,
    mut opened_path: *mut *mut zend_string,
    mut context: *mut php_stream_context,
) -> *mut php_stream {
    let mut fd: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
    let mut mode_rw: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut stream: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    let mut p: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut token: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut pathdup: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut max_memory: zend_long = 0;
    let mut file: *mut FILE = ::core::ptr::null_mut::<FILE>();
    if strncasecmp(
        path,
        b"php://\0" as *const u8 as *const ::core::ffi::c_char,
        6 as size_t,
    ) == 0
    {
        path = path.offset(6 as ::core::ffi::c_int as isize);
    }
    if strncasecmp(
        path,
        b"temp\0" as *const u8 as *const ::core::ffi::c_char,
        4 as size_t,
    ) == 0
    {
        path = path.offset(4 as ::core::ffi::c_int as isize);
        max_memory = PHP_STREAM_MAX_MEM as zend_long;
        if strncasecmp(
            path,
            b"/maxmemory:\0" as *const u8 as *const ::core::ffi::c_char,
            11 as size_t,
        ) == 0
        {
            path = path.offset(11 as ::core::ffi::c_int as isize);
            max_memory = strtoll(
                path,
                ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
                10 as ::core::ffi::c_int,
            ) as zend_long;
            if php_zend_type_core::value_is_negative(max_memory) {
                zend_argument_value_error(
                    2 as uint32_t,
                    b"must be greater than or equal to 0\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                return ::core::ptr::null_mut::<php_stream>();
            }
        }
        mode_rw = php_stream_mode_from_str(mode);
        return _php_stream_temp_create(mode_rw, max_memory as size_t);
    }
    if strcasecmp(path, b"memory\0" as *const u8 as *const ::core::ffi::c_char) == 0 {
        mode_rw = php_stream_mode_from_str(mode);
        return _php_stream_memory_create(mode_rw);
    }
    if strcasecmp(path, b"output\0" as *const u8 as *const ::core::ffi::c_char) == 0 {
        return _php_stream_alloc(
            &raw const php_stream_output_ops,
            ::core::ptr::null_mut::<::core::ffi::c_void>(),
            ::core::ptr::null::<::core::ffi::c_char>(),
            b"wb\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    if strcasecmp(path, b"input\0" as *const u8 as *const ::core::ffi::c_char) == 0 {
        let mut input: *mut php_stream_input_t = ::core::ptr::null_mut::<php_stream_input_t>();
        if php_zend_type_core::flags_any_set(options, STREAM_OPEN_FOR_INCLUDE) && !core_globals.allow_url_include {
            if php_zend_type_core::flags_any_set(options, REPORT_ERRORS) {
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_WARNING,
                    b"URL file-access is disabled in the server configuration\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
            return ::core::ptr::null_mut::<php_stream>();
        }
        input = _ecalloc(
            1 as size_t,
            ::core::mem::size_of::<php_stream_input_t>() as size_t,
        ) as *mut php_stream_input_t;
        (*input).body = sapi_globals.request_info.request_body as *mut php_stream;
        if php_zend_type_core::ptr_is_present((*input).body.is_null()) {
            _php_stream_seek((*input).body, 0 as zend_off_t, SEEK_SET);
        } else {
            (*input).body = _php_stream_temp_create_ex(
                0 as ::core::ffi::c_int,
                0x4000 as size_t,
                core_globals.upload_tmp_dir,
            );
            sapi_globals.request_info.request_body = (*input).body as *mut _php_stream;
        }
        return _php_stream_alloc(
            &raw const php_stream_input_ops,
            input as *mut ::core::ffi::c_void,
            ::core::ptr::null::<::core::ffi::c_char>(),
            b"rb\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    if strcasecmp(path, b"stdin\0" as *const u8 as *const ::core::ffi::c_char) == 0 {
        if php_zend_type_core::flags_any_set(options, STREAM_OPEN_FOR_INCLUDE) && !core_globals.allow_url_include {
            if php_zend_type_core::flags_any_set(options, REPORT_ERRORS) {
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_WARNING,
                    b"URL file-access is disabled in the server configuration\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
            return ::core::ptr::null_mut::<php_stream>();
        }
        if strcmp(
            sapi_module.name,
            b"cli\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0
        {
            static mut cli_in: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
            fd = STDIN_FILENO;
            if php_zend_type_core::value_is_nonzero(cli_in) {
                fd = dup(fd);
            } else {
                cli_in = 1 as ::core::ffi::c_int;
                file = stdin;
            }
        } else {
            fd = dup(STDIN_FILENO);
        }
    } else if strcasecmp(path, b"stdout\0" as *const u8 as *const ::core::ffi::c_char) == 0 {
        if strcmp(
            sapi_module.name,
            b"cli\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0
        {
            static mut cli_out: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
            fd = STDOUT_FILENO;
            let fresh0 = cli_out;
            cli_out = cli_out + 1;
            if php_zend_type_core::value_is_nonzero(fresh0) {
                fd = dup(fd);
            } else {
                cli_out = 1 as ::core::ffi::c_int;
                file = stdout;
            }
        } else {
            fd = dup(STDOUT_FILENO);
        }
    } else if strcasecmp(path, b"stderr\0" as *const u8 as *const ::core::ffi::c_char) == 0 {
        if strcmp(
            sapi_module.name,
            b"cli\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0
        {
            static mut cli_err: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
            fd = STDERR_FILENO;
            let fresh1 = cli_err;
            cli_err = cli_err + 1;
            if php_zend_type_core::value_is_nonzero(fresh1) {
                fd = dup(fd);
            } else {
                cli_err = 1 as ::core::ffi::c_int;
                file = stderr;
            }
        } else {
            fd = dup(STDERR_FILENO);
        }
    } else if strncasecmp(
        path,
        b"fd/\0" as *const u8 as *const ::core::ffi::c_char,
        3 as size_t,
    ) == 0
    {
        let mut start: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
        let mut end: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
        let mut fildes_ori: zend_long = 0;
        let mut dtablesize: ::core::ffi::c_int = 0;
        if strcmp(
            sapi_module.name,
            b"cli\0" as *const u8 as *const ::core::ffi::c_char,
        ) != 0
        {
            if php_zend_type_core::flags_any_set(options, REPORT_ERRORS) {
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_WARNING,
                    b"Direct access to file descriptors is only available from command-line PHP\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
            return ::core::ptr::null_mut::<php_stream>();
        }
        if php_zend_type_core::flags_any_set(options, STREAM_OPEN_FOR_INCLUDE) && !core_globals.allow_url_include {
            if php_zend_type_core::flags_any_set(options, REPORT_ERRORS) {
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_WARNING,
                    b"URL file-access is disabled in the server configuration\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
            return ::core::ptr::null_mut::<php_stream>();
        }
        start = path.offset(3 as ::core::ffi::c_int as isize) as *const ::core::ffi::c_char;
        fildes_ori = strtoll(start, &raw mut end, 10 as ::core::ffi::c_int) as zend_long;
        if end == start as *mut ::core::ffi::c_char || *end as ::core::ffi::c_int != '\0' as i32 {
            php_stream_wrapper_log_error(
                wrapper,
                options,
                b"php://fd/ stream must be specified in the form php://fd/<orig fd>\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return ::core::ptr::null_mut::<php_stream>();
        }
        dtablesize = getdtablesize();
        if php_zend_type_core::value_is_negative(fildes_ori) || fildes_ori >= dtablesize as zend_long {
            php_stream_wrapper_log_error(
                wrapper,
                options,
                b"The file descriptors must be non-negative numbers smaller than %d\0" as *const u8
                    as *const ::core::ffi::c_char,
                dtablesize,
            );
            return ::core::ptr::null_mut::<php_stream>();
        }
        fd = dup(fildes_ori as ::core::ffi::c_int);
        if fd == -(1 as ::core::ffi::c_int) {
            php_stream_wrapper_log_error(
                wrapper,
                options,
                b"Error duping file descriptor %ld; possibly it doesn't exist: [%d]: %s\0"
                    as *const u8 as *const ::core::ffi::c_char,
                fildes_ori,
                *__errno_location(),
                strerror(*__errno_location()),
            );
            return ::core::ptr::null_mut::<php_stream>();
        }
    } else if strncasecmp(
        path,
        b"filter/\0" as *const u8 as *const ::core::ffi::c_char,
        7 as size_t,
    ) == 0
    {
        if !strchr(mode, 'r' as i32).is_null() || !strchr(mode, '+' as i32).is_null() {
            mode_rw |= PHP_STREAM_FILTER_READ;
        }
        if !strchr(mode, 'w' as i32).is_null()
            || !strchr(mode, '+' as i32).is_null()
            || !strchr(mode, 'a' as i32).is_null()
        {
            mode_rw |= PHP_STREAM_FILTER_WRITE;
        }
        pathdup = _estrndup(
            path.offset(6 as ::core::ffi::c_int as isize),
            strlen(path.offset(6 as ::core::ffi::c_int as isize)),
        );
        p = strstr(
            pathdup,
            b"/resource=\0" as *const u8 as *const ::core::ffi::c_char,
        );
        if php_zend_type_core::ptr_is_absent(p.is_null()) {
            zend_throw_error(
                ::core::ptr::null_mut::<zend_class_entry>(),
                b"No URL resource specified\0" as *const u8 as *const ::core::ffi::c_char,
            );
            _efree(pathdup as *mut ::core::ffi::c_void);
            return ::core::ptr::null_mut::<php_stream>();
        }
        stream = _php_stream_open_wrapper_ex(
            p.offset(10 as ::core::ffi::c_int as isize),
            mode,
            options,
            opened_path,
            context,
        );
        if php_zend_type_core::ptr_is_absent(stream.is_null()) {
            _efree(pathdup as *mut ::core::ffi::c_void);
            return ::core::ptr::null_mut::<php_stream>();
        }
        *p = '\0' as i32 as ::core::ffi::c_char;
        p = strtok_r(
            pathdup.offset(1 as ::core::ffi::c_int as isize),
            b"/\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut token,
        );
        while php_zend_type_core::ptr_is_present(p.is_null()) {
            if strncasecmp(
                p,
                b"read=\0" as *const u8 as *const ::core::ffi::c_char,
                5 as size_t,
            ) == 0
            {
                php_stream_apply_filter_list(
                    stream,
                    p.offset(5 as ::core::ffi::c_int as isize),
                    1 as ::core::ffi::c_int,
                    0 as ::core::ffi::c_int,
                );
            } else if strncasecmp(
                p,
                b"write=\0" as *const u8 as *const ::core::ffi::c_char,
                6 as size_t,
            ) == 0
            {
                php_stream_apply_filter_list(
                    stream,
                    p.offset(6 as ::core::ffi::c_int as isize),
                    0 as ::core::ffi::c_int,
                    1 as ::core::ffi::c_int,
                );
            } else {
                php_stream_apply_filter_list(
                    stream,
                    p,
                    mode_rw & PHP_STREAM_FILTER_READ,
                    mode_rw & PHP_STREAM_FILTER_WRITE,
                );
            }
            p = strtok_r(
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
                b"/\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut token,
            );
        }
        _efree(pathdup as *mut ::core::ffi::c_void);
        if php_zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
            _php_stream_free(stream, PHP_STREAM_FREE_CLOSE);
            return ::core::ptr::null_mut::<php_stream>();
        }
        return stream;
    } else {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Invalid php:// URL specified\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return ::core::ptr::null_mut::<php_stream>();
    }
    if fd == -(1 as ::core::ffi::c_int) {
        return ::core::ptr::null_mut::<php_stream>();
    }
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
    memset(
        &raw mut st as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<zend_stat_t>() as size_t,
    );
    if fstat(fd, &raw mut st) == 0 as ::core::ffi::c_int
        && st.st_mode & S_IFMT as __mode_t == S_IFSOCK as __mode_t
    {
        stream = _php_stream_sock_open_from_socket(
            fd as php_socket_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        if php_zend_type_core::ptr_is_present(stream.is_null()) {
            (*stream).ops = &raw const php_stream_socket_ops;
            return stream;
        }
    }
    if php_zend_type_core::ptr_is_present(file.is_null()) {
        stream = _php_stream_fopen_from_file(file, mode);
    } else {
        stream = _php_stream_fopen_from_fd(
            fd,
            mode,
            ::core::ptr::null::<::core::ffi::c_char>(),
            php_zend_type_core::value_is_nonzero(false_0),
        );
        if php_zend_type_core::ptr_is_absent(stream.is_null()) {
            close(fd);
        }
    }
    return stream;
}
static mut php_stdio_wops: php_stream_wrapper_ops = unsafe {
    _php_stream_wrapper_ops {
        stream_opener: Some(
            php_stream_url_wrap_php
                as unsafe extern "C" fn(
                    *mut php_stream_wrapper,
                    *const ::core::ffi::c_char,
                    *const ::core::ffi::c_char,
                    ::core::ffi::c_int,
                    *mut *mut zend_string,
                    *mut php_stream_context,
                ) -> *mut php_stream,
        ),
        stream_closer: None,
        stream_stat: None,
        url_stat: None,
        dir_opener: None,
        label: b"PHP\0" as *const u8 as *const ::core::ffi::c_char,
        unlink: None,
        rename: None,
        stream_mkdir: None,
        stream_rmdir: None,
        stream_metadata: None,
    }
};
#[no_mangle]
pub static mut php_stream_php_wrapper: php_stream_wrapper = unsafe {
    _php_stream_wrapper {
        wops: &raw const php_stdio_wops,
        abstract_0: NULL,
        is_url: 0 as ::core::ffi::c_int,
    }
};
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_long;
pub const __S_IFMT: ::core::ffi::c_int = 0o170000 as ::core::ffi::c_int;
pub const __S_IFSOCK: ::core::ffi::c_int = 0o140000 as ::core::ffi::c_int;
