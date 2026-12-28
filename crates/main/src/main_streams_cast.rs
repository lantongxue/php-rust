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

extern "C" {
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn fopencookie(
        __magic_cookie: *mut ::core::ffi::c_void,
        __modes: *const ::core::ffi::c_char,
        __io_funcs: cookie_io_functions_t,
    ) -> *mut FILE;
    fn fseek(
        __stream: *mut FILE,
        __off: ::core::ffi::c_long,
        __whence: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn rewind(__stream: *mut FILE);
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn php_error_docref(
        docref: *const ::core::ffi::c_char,
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    );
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
    fn _php_stream_flush(
        stream: *mut php_stream,
        closing: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn _php_stream_copy_to_stream_ex(
        src: *mut php_stream,
        dest: *mut php_stream,
        maxlen: size_t,
        len: *mut size_t,
    ) -> zend_result;
    fn _php_stream_open_wrapper_ex(
        path: *const ::core::ffi::c_char,
        mode: *const ::core::ffi::c_char,
        options: ::core::ffi::c_int,
        opened_path: *mut *mut zend_string,
        context: *mut php_stream_context,
    ) -> *mut php_stream;
    static mut php_stream_stdio_ops: php_stream_ops;
    fn _php_stream_fopen_tmpfile(dummy: ::core::ffi::c_int) -> *mut php_stream;
    fn _php_stream_temp_create(
        mode: ::core::ffi::c_int,
        max_memory_usage: size_t,
    ) -> *mut php_stream;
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
pub type off64_t = __off64_t;
pub type ssize_t = isize;
pub type int64_t = __int64_t;
pub type timespec = php_zend_layout::Timespec;
pub type uint8_t = __uint8_t;
pub type uint16_t = __uint16_t;
pub type uint32_t = __uint32_t;
pub type uint64_t = __uint64_t;
pub type uintptr_t = usize;
pub type _IO_FILE = php_zend_layout::IoFile;
pub type _IO_lock_t = ();
pub type FILE = _IO_FILE;
pub type cookie_read_function_t =
    unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_char, size_t) -> __ssize_t;
pub type cookie_write_function_t =
    unsafe extern "C" fn(*mut ::core::ffi::c_void, *const ::core::ffi::c_char, size_t) -> __ssize_t;
pub type cookie_seek_function_t = unsafe extern "C" fn(
    *mut ::core::ffi::c_void,
    *mut __off64_t,
    ::core::ffi::c_int,
) -> ::core::ffi::c_int;
pub type cookie_close_function_t =
    unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ::core::ffi::c_int;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _IO_cookie_io_functions_t {
    pub read: Option<cookie_read_function_t>,
    pub write: Option<cookie_write_function_t>,
    pub seek: Option<cookie_seek_function_t>,
    pub close: Option<cookie_close_function_t>,
}
pub type cookie_io_functions_t = _IO_cookie_io_functions_t;
pub type zend_long = int64_t;
pub type zend_ulong = uint64_t;
pub type zend_off_t = int64_t;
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
pub type stat = php_zend_layout::Stat;
pub type zend_stat_t = stat;
pub type _php_stream = php_zend_layout::PhpStream<zval, zend_resource, zend_string, ssize_t>;
pub type php_stream_wrapper = _php_stream_wrapper;

// Hand-written bitfield accessors (round 16): the c2rust-bitfields
// derive was dropped (the crate is not a dependency). Bit layout
// mirrors main/php_streams.h; the storage field holds the u16
// little-endian.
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
pub type php_stream_make_seekable_status = ::core::ffi::c_uint;
pub const PHP_STREAM_CRITICAL: php_stream_make_seekable_status = 3;
pub const PHP_STREAM_FAILED: php_stream_make_seekable_status = 2;
pub const PHP_STREAM_RELEASED: php_stream_make_seekable_status = 1;
pub const PHP_STREAM_UNCHANGED: php_stream_make_seekable_status = 0;
pub const GC_FLAGS_MASK: ::core::ffi::c_int = 0x3f0 as ::core::ffi::c_int;
pub const GC_FLAGS_SHIFT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_gc_flags(mut gc_type_info: uint32_t) -> uint32_t {
    return gc_type_info >> GC_FLAGS_SHIFT & (GC_FLAGS_MASK >> GC_FLAGS_SHIFT) as uint32_t;
}
pub const GC_IMMUTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
pub const IS_STR_INTERNED: ::core::ffi::c_int = GC_IMMUTABLE;
#[inline(always)]
unsafe extern "C" fn zend_gc_delref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_sub(1);
    return (*p).refcount;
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
pub const PHP_STREAM_FLAG_NO_SEEK: ::core::ffi::c_int = 0x1 as ::core::ffi::c_int;
pub const PHP_STREAM_FCLOSE_NONE: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const PHP_STREAM_FCLOSE_FOPENCOOKIE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const PHP_STREAM_FREE_CALL_DTOR: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const PHP_STREAM_FREE_RELEASE_STREAM: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const PHP_STREAM_FREE_CLOSE: ::core::ffi::c_int =
    PHP_STREAM_FREE_CALL_DTOR | PHP_STREAM_FREE_RELEASE_STREAM;
pub const PHP_STREAM_AS_STDIO: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const PHP_STREAM_AS_FD_FOR_SELECT: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const PHP_STREAM_CAST_TRY_HARD: ::core::ffi::c_uint = 0x80000000 as ::core::ffi::c_uint;
pub const PHP_STREAM_CAST_RELEASE: ::core::ffi::c_int = 0x40000000 as ::core::ffi::c_int;
pub const PHP_STREAM_CAST_INTERNAL: ::core::ffi::c_int = 0x20000000 as ::core::ffi::c_int;
pub const PHP_STREAM_CAST_MASK: ::core::ffi::c_uint = PHP_STREAM_CAST_TRY_HARD
    | PHP_STREAM_CAST_RELEASE as ::core::ffi::c_uint
    | PHP_STREAM_CAST_INTERNAL as ::core::ffi::c_uint;
pub const PHP_STREAM_PREFER_STDIO: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const PHP_STREAM_FORCE_CONVERSION: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
unsafe extern "C" fn stream_cookie_reader(
    mut cookie: *mut ::core::ffi::c_void,
    mut buffer: *mut ::core::ffi::c_char,
    mut size: size_t,
) -> __ssize_t {
    let mut ret: __ssize_t = 0;
    ret = _php_stream_read(cookie as *mut php_stream, buffer, size) as __ssize_t;
    return ret;
}
unsafe extern "C" fn stream_cookie_writer(
    mut cookie: *mut ::core::ffi::c_void,
    mut buffer: *const ::core::ffi::c_char,
    mut size: size_t,
) -> __ssize_t {
    return _php_stream_write(
        cookie as *mut php_stream,
        buffer as *mut ::core::ffi::c_char,
        size,
    ) as __ssize_t;
}
unsafe extern "C" fn stream_cookie_seeker(
    mut cookie: *mut ::core::ffi::c_void,
    mut position: *mut off64_t,
    mut whence: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    *position =
        _php_stream_seek(cookie as *mut php_stream, *position as zend_off_t, whence) as off64_t;
    if *position == -(1 as ::core::ffi::c_int) as off64_t {
        return -(1 as ::core::ffi::c_int);
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn stream_cookie_closer(
    mut cookie: *mut ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut stream: *mut php_stream = cookie as *mut php_stream;
    (*stream).set_fclose_stdiocast(PHP_STREAM_FCLOSE_NONE as uint16_t as uint16_t);
    return _php_stream_free(
        stream,
        1 as ::core::ffi::c_int
            | 2 as ::core::ffi::c_int
            | 64 as ::core::ffi::c_int
            | 8 as ::core::ffi::c_int,
    );
}
static mut stream_cookie_functions: cookie_io_functions_t = unsafe {
    _IO_cookie_io_functions_t {
        read: Some(
            stream_cookie_reader
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *mut ::core::ffi::c_char,
                    size_t,
                ) -> __ssize_t,
        ),
        write: Some(
            stream_cookie_writer
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *const ::core::ffi::c_char,
                    size_t,
                ) -> __ssize_t,
        ),
        seek: Some(
            stream_cookie_seeker
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *mut off64_t,
                    ::core::ffi::c_int,
                ) -> ::core::ffi::c_int,
        ),
        close: Some(
            stream_cookie_closer
                as unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ::core::ffi::c_int,
        ),
    }
};
#[no_mangle]
pub unsafe extern "C" fn php_stream_mode_sanitize_fdopen_fopencookie(
    mut stream: *mut php_stream,
    mut result: *mut ::core::ffi::c_char,
) {
    let mut cur_mode: *const ::core::ffi::c_char =
        &raw mut (*stream).mode as *mut ::core::ffi::c_char;
    let mut has_plus: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut has_bin: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut i: ::core::ffi::c_int = 0;
    let mut res_curs: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    if *cur_mode.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int == 'r' as i32
        || *cur_mode.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int == 'w' as i32
        || *cur_mode.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int == 'a' as i32
    {
        let fresh2 = res_curs;
        res_curs = res_curs + 1;
        *result.offset(fresh2 as isize) = *cur_mode.offset(0 as ::core::ffi::c_int as isize);
    } else {
        let fresh3 = res_curs;
        res_curs = res_curs + 1;
        *result.offset(fresh3 as isize) = 'w' as i32 as ::core::ffi::c_char;
    }
    i = 1 as ::core::ffi::c_int;
    while i < 4 as ::core::ffi::c_int
        && *cur_mode.offset(i as isize) as ::core::ffi::c_int != '\0' as i32
    {
        if *cur_mode.offset(i as isize) as ::core::ffi::c_int == 'b' as i32 {
            has_bin = 1 as ::core::ffi::c_int;
        } else if *cur_mode.offset(i as isize) as ::core::ffi::c_int == '+' as i32 {
            has_plus = 1 as ::core::ffi::c_int;
        }
        i += 1;
    }
    if php_zend_type_core::value_is_nonzero(has_bin) {
        let fresh4 = res_curs;
        res_curs = res_curs + 1;
        *result.offset(fresh4 as isize) = 'b' as i32 as ::core::ffi::c_char;
    }
    if php_zend_type_core::value_is_nonzero(has_plus) {
        let fresh5 = res_curs;
        res_curs = res_curs + 1;
        *result.offset(fresh5 as isize) = '+' as i32 as ::core::ffi::c_char;
    }
    *result.offset(res_curs as isize) = '\0' as i32 as ::core::ffi::c_char;
}
#[no_mangle]
pub unsafe extern "C" fn _php_stream_cast(
    mut stream: *mut php_stream,
    mut castas: ::core::ffi::c_int,
    mut ret: *mut *mut ::core::ffi::c_void,
    mut show_err: ::core::ffi::c_int,
) -> zend_result {
    let mut flags: ::core::ffi::c_int =
        (castas as ::core::ffi::c_uint & PHP_STREAM_CAST_MASK) as ::core::ffi::c_int;
    castas = (castas as ::core::ffi::c_uint & !PHP_STREAM_CAST_MASK) as ::core::ffi::c_int;
    if php_zend_type_core::ptr_is_present(ret.is_null()) && castas != PHP_STREAM_AS_FD_FOR_SELECT {
        _php_stream_flush(stream, 0 as ::core::ffi::c_int);
        if (*(*stream).ops).seek.is_some()
            && php_zend_type_core::flags_are_clear((*stream).flags, PHP_STREAM_FLAG_NO_SEEK as uint32_t)
        {
            let mut dummy: zend_off_t = 0;
            (*(*stream).ops).seek.expect("non-null function pointer")(
                stream,
                (*stream).position,
                SEEK_SET,
                &raw mut dummy,
            );
            (*stream).writepos = 0 as zend_off_t;
            (*stream).readpos = (*stream).writepos;
        }
    }
    if castas == PHP_STREAM_AS_STDIO {
        if php_zend_type_core::ptr_is_present((*stream).stdiocast.is_null()) {
            if php_zend_type_core::ptr_is_present(ret.is_null()) {
                let ref mut fresh0 = *(ret as *mut *mut FILE);
                *fresh0 = (*stream).stdiocast;
            }
        } else if !((*stream).ops == &raw mut php_stream_stdio_ops as *const php_stream_ops
            && (*(*stream).ops).cast.is_some()
            && !(php_zend_type_core::ptr_is_present((*stream).readfilters.head.is_null()) || php_zend_type_core::ptr_is_present((*stream).writefilters.head.is_null()))
            && (*(*stream).ops).cast.expect("non-null function pointer")(stream, castas, ret)
                == SUCCESS as ::core::ffi::c_int)
        {
            if php_zend_type_core::ptr_is_present(ret.is_null()) {
                let mut fixed_mode: [::core::ffi::c_char; 5] = [0; 5];
                php_stream_mode_sanitize_fdopen_fopencookie(
                    stream,
                    &raw mut fixed_mode as *mut ::core::ffi::c_char,
                );
                let ref mut fresh1 = *(ret as *mut *mut FILE);
                *fresh1 = fopencookie(
                    stream as *mut ::core::ffi::c_void,
                    &raw mut fixed_mode as *mut ::core::ffi::c_char,
                    stream_cookie_functions,
                );
                if php_zend_type_core::ptr_is_present((*ret).is_null()) {
                    let mut pos: zend_off_t = 0;
                    (*stream).set_fclose_stdiocast(
                        PHP_STREAM_FCLOSE_FOPENCOOKIE as uint16_t as uint16_t,
                    );
                    pos = _php_stream_tell(stream);
                    if php_zend_type_core::value_is_positive(pos) {
                        fseek(*ret as *mut FILE, pos as ::core::ffi::c_long, SEEK_SET);
                    }
                } else {
                    php_error_docref(
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        E_ERROR,
                        b"fopencookie failed\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    return FAILURE;
                }
            }
        }
    } else if php_zend_type_core::ptr_is_present((*stream).readfilters.head.is_null()) || php_zend_type_core::ptr_is_present((*stream).writefilters.head.is_null()) {
        if php_zend_type_core::value_is_nonzero(show_err) {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Cannot cast a filtered stream on this system\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
        return FAILURE;
    } else if !((*(*stream).ops).cast.is_some()
        && (*(*stream).ops).cast.expect("non-null function pointer")(stream, castas, ret)
            == SUCCESS as ::core::ffi::c_int)
    {
        if php_zend_type_core::value_is_nonzero(show_err) {
            static mut cast_names: [*const ::core::ffi::c_char; 4] = [
                b"STDIO FILE*\0" as *const u8 as *const ::core::ffi::c_char,
                b"File Descriptor\0" as *const u8 as *const ::core::ffi::c_char,
                b"Socket Descriptor\0" as *const u8 as *const ::core::ffi::c_char,
                b"select()able descriptor\0" as *const u8 as *const ::core::ffi::c_char,
            ];
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Cannot represent a stream of type %s as a %s\0" as *const u8
                    as *const ::core::ffi::c_char,
                (*(*stream).ops).label,
                cast_names[castas as usize],
            );
        }
        return FAILURE;
    }
    if (*stream).writepos - (*stream).readpos > 0 as zend_off_t
        && (*stream).fclose_stdiocast() as ::core::ffi::c_int != PHP_STREAM_FCLOSE_FOPENCOOKIE
        && php_zend_type_core::flags_are_clear(flags, PHP_STREAM_CAST_INTERNAL)
    {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"%ld bytes of buffered data lost during stream conversion!\0" as *const u8
                as *const ::core::ffi::c_char,
            (*stream).writepos - (*stream).readpos,
        );
    }
    if castas == PHP_STREAM_AS_STDIO && php_zend_type_core::ptr_is_present(ret.is_null()) {
        (*stream).stdiocast = *(ret as *mut *mut FILE);
    }
    if php_zend_type_core::flags_any_set(flags, PHP_STREAM_CAST_RELEASE) {
        _php_stream_free(
            stream,
            1 as ::core::ffi::c_int | 2 as ::core::ffi::c_int | 4 as ::core::ffi::c_int,
        );
    }
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn _php_stream_open_wrapper_as_file(
    mut path: *mut ::core::ffi::c_char,
    mut mode: *mut ::core::ffi::c_char,
    mut options: ::core::ffi::c_int,
    mut opened_path: *mut *mut zend_string,
) -> *mut FILE {
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut stream: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    stream = _php_stream_open_wrapper_ex(
        path,
        mode,
        options | 0x20 as ::core::ffi::c_int,
        opened_path,
        ::core::ptr::null_mut::<php_stream_context>(),
    );
    if php_zend_type_core::ptr_is_absent(stream.is_null()) {
        return ::core::ptr::null_mut::<FILE>();
    }
    if _php_stream_cast(
        stream,
        (0 as ::core::ffi::c_uint
            | 0x80000000 as ::core::ffi::c_uint
            | 0x40000000 as ::core::ffi::c_int as ::core::ffi::c_uint)
            as ::core::ffi::c_int,
        &raw mut fp as *mut *mut ::core::ffi::c_void,
        0x8 as ::core::ffi::c_int,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        _php_stream_free(stream, PHP_STREAM_FREE_CLOSE);
        if php_zend_type_core::ptr_is_present(opened_path.is_null()) && php_zend_type_core::ptr_is_present((*opened_path).is_null()) {
            zend_string_release_ex(*opened_path, false);
        }
        return ::core::ptr::null_mut::<FILE>();
    }
    return fp;
}
#[no_mangle]
pub unsafe extern "C" fn _php_stream_make_seekable(
    mut origstream: *mut php_stream,
    mut newstream: *mut *mut php_stream,
    mut flags: ::core::ffi::c_int,
) -> php_stream_make_seekable_status {
    if php_zend_type_core::ptr_is_absent(newstream.is_null()) {
        return PHP_STREAM_FAILED;
    }
    *newstream = ::core::ptr::null_mut::<php_stream>();
    if php_zend_type_core::flags_are_clear(flags, PHP_STREAM_FORCE_CONVERSION)
        && (*(*origstream).ops).seek.is_some()
    {
        *newstream = origstream;
        return PHP_STREAM_UNCHANGED;
    }
    if php_zend_type_core::flags_any_set(flags, PHP_STREAM_PREFER_STDIO) {
        *newstream = _php_stream_fopen_tmpfile(0 as ::core::ffi::c_int);
    } else {
        *newstream = _php_stream_temp_create(
            0 as ::core::ffi::c_int,
            (2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int)
                as size_t,
        );
    }
    if php_zend_type_core::ptr_is_absent((*newstream).is_null()) {
        return PHP_STREAM_FAILED;
    }
    if _php_stream_copy_to_stream_ex(
        origstream,
        *newstream,
        -(1 as ::core::ffi::c_int) as size_t,
        ::core::ptr::null_mut::<size_t>(),
    ) as ::core::ffi::c_int
        != SUCCESS as ::core::ffi::c_int
    {
        _php_stream_free(*newstream, PHP_STREAM_FREE_CLOSE);
        *newstream = ::core::ptr::null_mut::<php_stream>();
        return PHP_STREAM_CRITICAL;
    }
    _php_stream_free(origstream, PHP_STREAM_FREE_CLOSE);
    _php_stream_seek(*newstream, 0 as zend_off_t, 0 as ::core::ffi::c_int);
    return PHP_STREAM_RELEASED;
}
pub const SEEK_SET: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const E_ERROR: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long;
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_long;
