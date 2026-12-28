// Opaque forward declarations (c2rust emitted these as extern types,
// which are unstable on stable Rust; empty repr(C) structs are equivalent
// for the pointer-only uses in this translation).
pub type _IO_wide_data = php_zend_layout::IoWideData;
pub type _IO_codecvt = php_zend_layout::IoCodecvt;
pub type _IO_marker = php_zend_layout::IoMarker;
pub type _zend_unserialize_data = php_zend_layout::ZendUnserializeData;
pub type _zend_serialize_data = php_zend_layout::ZendSerializeData;
#[repr(C)]
pub struct MDB_env {
    _private: [u8; 0],
}
#[repr(C)]
pub struct MDB_txn {
    _private: [u8; 0],
}
#[repr(C)]
pub struct MDB_cursor {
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
    fn zend_argument_value_error(
        arg_num: uint32_t,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _estrdup(s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn php_error_docref(
        docref: *const ::core::ffi::c_char,
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn mdb_strerror(err: ::core::ffi::c_int) -> *mut ::core::ffi::c_char;
    fn mdb_env_create(env: *mut *mut MDB_env) -> ::core::ffi::c_int;
    fn mdb_env_open(
        env: *mut MDB_env,
        path: *const ::core::ffi::c_char,
        flags: ::core::ffi::c_uint,
        mode: mdb_mode_t,
    ) -> ::core::ffi::c_int;
    fn mdb_env_sync(env: *mut MDB_env, force: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn mdb_env_close(env: *mut MDB_env);
    fn mdb_env_set_mapsize(env: *mut MDB_env, size: size_t) -> ::core::ffi::c_int;
    fn mdb_txn_begin(
        env: *mut MDB_env,
        parent: *mut MDB_txn,
        flags: ::core::ffi::c_uint,
        txn: *mut *mut MDB_txn,
    ) -> ::core::ffi::c_int;
    fn mdb_txn_commit(txn: *mut MDB_txn) -> ::core::ffi::c_int;
    fn mdb_txn_abort(txn: *mut MDB_txn);
    fn mdb_txn_reset(txn: *mut MDB_txn);
    fn mdb_txn_renew(txn: *mut MDB_txn) -> ::core::ffi::c_int;
    fn mdb_dbi_open(
        txn: *mut MDB_txn,
        name: *const ::core::ffi::c_char,
        flags: ::core::ffi::c_uint,
        dbi: *mut MDB_dbi,
    ) -> ::core::ffi::c_int;
    fn mdb_dbi_close(env: *mut MDB_env, dbi: MDB_dbi);
    fn mdb_get(
        txn: *mut MDB_txn,
        dbi: MDB_dbi,
        key: *mut MDB_val,
        data: *mut MDB_val,
    ) -> ::core::ffi::c_int;
    fn mdb_put(
        txn: *mut MDB_txn,
        dbi: MDB_dbi,
        key: *mut MDB_val,
        data: *mut MDB_val,
        flags: ::core::ffi::c_uint,
    ) -> ::core::ffi::c_int;
    fn mdb_del(
        txn: *mut MDB_txn,
        dbi: MDB_dbi,
        key: *mut MDB_val,
        data: *mut MDB_val,
    ) -> ::core::ffi::c_int;
    fn mdb_cursor_open(
        txn: *mut MDB_txn,
        dbi: MDB_dbi,
        cursor: *mut *mut MDB_cursor,
    ) -> ::core::ffi::c_int;
    fn mdb_cursor_close(cursor: *mut MDB_cursor);
    fn mdb_cursor_get(
        cursor: *mut MDB_cursor,
        key: *mut MDB_val,
        data: *mut MDB_val,
        op: MDB_cursor_op,
    ) -> ::core::ffi::c_int;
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
pub type mode_t = __mode_t;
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
pub type zend_long = int64_t;
pub type zend_ulong = uint64_t;
pub type zend_off_t = int64_t;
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
pub type stat = php_zend_layout::Stat;
pub type zend_stat_t = stat;
pub type _php_stream = php_zend_layout::PhpStream<zval, zend_resource, zend_string, ssize_t>;
// Hand-written bitfield accessors (round 534, after round 514): c2rust-bitfields derive dropped, layout mirrors C.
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
pub type dba_mode_t = ::core::ffi::c_uint;
pub const DBA_CREAT: dba_mode_t = 4;
pub const DBA_TRUNC: dba_mode_t = 3;
pub const DBA_WRITER: dba_mode_t = 2;
pub const DBA_READER: dba_mode_t = 1;
pub type dba_lock = php_zend_layout::DbaLock<php_stream>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct dba_info {
    pub dbf: *mut ::core::ffi::c_void,
    pub path: *mut zend_string,
    pub mode: dba_mode_t,
    pub fp: *mut php_stream,
    pub fd: ::core::ffi::c_int,
    pub file_permission: ::core::ffi::c_int,
    pub map_size: zend_long,
    pub driver_flags: zend_long,
    pub flags: ::core::ffi::c_int,
    pub hnd: *const dba_handler,
    pub lock: dba_lock,
}
pub type dba_handler = php_zend_layout::DbaHandler<zend_string, dba_info, zend_result>;
pub type mdb_mode_t = mode_t;
pub type MDB_dbi = ::core::ffi::c_uint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct MDB_val {
    pub mv_size: size_t,
    pub mv_data: *mut ::core::ffi::c_void,
}
pub type MDB_cursor_op = ::core::ffi::c_uint;
pub const MDB_PREV_MULTIPLE: MDB_cursor_op = 18;
pub const MDB_SET_RANGE: MDB_cursor_op = 17;
pub const MDB_SET_KEY: MDB_cursor_op = 16;
pub const MDB_SET: MDB_cursor_op = 15;
pub const MDB_PREV_NODUP: MDB_cursor_op = 14;
pub const MDB_PREV_DUP: MDB_cursor_op = 13;
pub const MDB_PREV: MDB_cursor_op = 12;
pub const MDB_NEXT_NODUP: MDB_cursor_op = 11;
pub const MDB_NEXT_MULTIPLE: MDB_cursor_op = 10;
pub const MDB_NEXT_DUP: MDB_cursor_op = 9;
pub const MDB_NEXT: MDB_cursor_op = 8;
pub const MDB_LAST_DUP: MDB_cursor_op = 7;
pub const MDB_LAST: MDB_cursor_op = 6;
pub const MDB_GET_MULTIPLE: MDB_cursor_op = 5;
pub const MDB_GET_CURRENT: MDB_cursor_op = 4;
pub const MDB_GET_BOTH_RANGE: MDB_cursor_op = 3;
pub const MDB_GET_BOTH: MDB_cursor_op = 2;
pub const MDB_FIRST_DUP: MDB_cursor_op = 1;
pub const MDB_FIRST: MDB_cursor_op = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct php_lmdb_info {
    pub env: *mut MDB_env,
    pub txn: *mut MDB_txn,
    pub dbi: MDB_dbi,
    pub cur: *mut MDB_cursor,
}
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const GC_FLAGS_SHIFT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const GC_NOT_COLLECTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 4 as ::core::ffi::c_int;
pub const GC_PERSISTENT: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 7 as ::core::ffi::c_int;
pub const GC_STRING: ::core::ffi::c_int = IS_STRING
    | GC_NOT_COLLECTABLE << GC_FLAGS_SHIFT;
pub const IS_STR_PERSISTENT: ::core::ffi::c_int = GC_PERSISTENT;
#[inline(always)]
unsafe extern "C" fn zend_gc_set_refcount(
    mut p: *mut zend_refcounted_h,
    mut rc: uint32_t,
) -> uint32_t {
    (*p).refcount = rc;
    return (*p).refcount;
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
pub const DBA_DEFAULT_DRIVER_FLAGS: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
pub const MDB_NOSUBDIR: ::core::ffi::c_int = 0x4000 as ::core::ffi::c_int;
pub const MDB_RDONLY: ::core::ffi::c_int = 0x20000 as ::core::ffi::c_int;
pub const MDB_NOOVERWRITE: ::core::ffi::c_int = 0x10 as ::core::ffi::c_int;
pub const MDB_KEYEXIST: ::core::ffi::c_int = -(30799 as ::core::ffi::c_int);
pub const MDB_NOTFOUND: ::core::ffi::c_int = -(30798 as ::core::ffi::c_int);
#[no_mangle]
pub unsafe extern "C" fn dba_open_lmdb(
    mut info: *mut dba_info,
    mut error: *mut *const ::core::ffi::c_char,
) -> zend_result {
    let mut env: *mut MDB_env = ::core::ptr::null_mut::<MDB_env>();
    let mut txn: *mut MDB_txn = ::core::ptr::null_mut::<MDB_txn>();
    let mut rc: ::core::ffi::c_int = 0;
    let mut mode: ::core::ffi::c_int = (*info).file_permission;
    let mut map_size: zend_long = (*info).map_size;
    let mut flags: ::core::ffi::c_int = MDB_NOSUBDIR;
    if (*info).driver_flags != DBA_DEFAULT_DRIVER_FLAGS as zend_long {
        match (*info).driver_flags {
            0 | 16384 => {
                flags = (*info).driver_flags as ::core::ffi::c_int;
            }
            _ => {
                zend_argument_value_error(
                    6 as uint32_t,
                    b"must be either DBA_LMDB_USE_SUB_DIR or DBA_LMDB_NO_SUB_DIR for LMDB driver\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
                return FAILURE;
            }
        }
    }
    if (*info).mode as ::core::ffi::c_uint
        == DBA_READER as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        flags |= MDB_RDONLY;
    }
    rc = mdb_env_create(&raw mut env);
    if php_zend_type_core::value_is_nonzero(rc) {
        *error = mdb_strerror(rc);
        return FAILURE;
    }
    if php_zend_type_core::value_is_positive(map_size) {
        rc = mdb_env_set_mapsize(env, map_size as size_t);
        if php_zend_type_core::value_is_nonzero(rc) {
            *error = mdb_strerror(rc);
            return FAILURE;
        }
    }
    rc = mdb_env_open(
        env,
        &raw mut (*(*info).path).val as *mut ::core::ffi::c_char,
        flags as ::core::ffi::c_uint,
        mode as mdb_mode_t,
    );
    if php_zend_type_core::value_is_nonzero(rc) {
        mdb_env_close(env);
        *error = mdb_strerror(rc);
        return FAILURE;
    }
    rc = mdb_txn_begin(
        env,
        ::core::ptr::null_mut::<MDB_txn>(),
        MDB_RDONLY as ::core::ffi::c_uint,
        &raw mut txn,
    );
    if php_zend_type_core::value_is_nonzero(rc) {
        mdb_env_close(env);
        *error = mdb_strerror(rc);
        return FAILURE;
    }
    (*info).dbf = if (*info).flags & 0x20 as ::core::ffi::c_int != 0 {
        __zend_malloc(::core::mem::size_of::<php_lmdb_info>() as size_t)
    } else if false {
        if ::core::mem::size_of::<php_lmdb_info>() as usize <= 8 as usize {
            _emalloc_8()
        } else if ::core::mem::size_of::<php_lmdb_info>() as usize <= 16 as usize {
            _emalloc_16()
        } else if ::core::mem::size_of::<php_lmdb_info>() as usize <= 24 as usize {
            _emalloc_24()
        } else if ::core::mem::size_of::<php_lmdb_info>() as usize <= 32 as usize {
            _emalloc_32()
        } else if ::core::mem::size_of::<php_lmdb_info>() as usize <= 40 as usize {
            _emalloc_40()
        } else if ::core::mem::size_of::<php_lmdb_info>() as usize <= 48 as usize {
            _emalloc_48()
        } else if ::core::mem::size_of::<php_lmdb_info>() as usize <= 56 as usize {
            _emalloc_56()
        } else if ::core::mem::size_of::<php_lmdb_info>() as usize <= 64 as usize {
            _emalloc_64()
        } else if ::core::mem::size_of::<php_lmdb_info>() as usize <= 80 as usize {
            _emalloc_80()
        } else if ::core::mem::size_of::<php_lmdb_info>() as usize <= 96 as usize {
            _emalloc_96()
        } else if ::core::mem::size_of::<php_lmdb_info>() as usize <= 112 as usize {
            _emalloc_112()
        } else if ::core::mem::size_of::<php_lmdb_info>() as usize <= 128 as usize {
            _emalloc_128()
        } else if ::core::mem::size_of::<php_lmdb_info>() as usize <= 160 as usize {
            _emalloc_160()
        } else if ::core::mem::size_of::<php_lmdb_info>() as usize <= 192 as usize {
            _emalloc_192()
        } else if ::core::mem::size_of::<php_lmdb_info>() as usize <= 224 as usize {
            _emalloc_224()
        } else if ::core::mem::size_of::<php_lmdb_info>() as usize <= 256 as usize {
            _emalloc_256()
        } else if ::core::mem::size_of::<php_lmdb_info>() as usize <= 320 as usize {
            _emalloc_320()
        } else if ::core::mem::size_of::<php_lmdb_info>() as usize <= 384 as usize {
            _emalloc_384()
        } else if ::core::mem::size_of::<php_lmdb_info>() as usize <= 448 as usize {
            _emalloc_448()
        } else if ::core::mem::size_of::<php_lmdb_info>() as usize <= 512 as usize {
            _emalloc_512()
        } else if ::core::mem::size_of::<php_lmdb_info>() as usize <= 640 as usize {
            _emalloc_640()
        } else if ::core::mem::size_of::<php_lmdb_info>() as usize <= 768 as usize {
            _emalloc_768()
        } else if ::core::mem::size_of::<php_lmdb_info>() as usize <= 896 as usize {
            _emalloc_896()
        } else if ::core::mem::size_of::<php_lmdb_info>() as usize <= 1024 as usize {
            _emalloc_1024()
        } else if ::core::mem::size_of::<php_lmdb_info>() as usize <= 1280 as usize {
            _emalloc_1280()
        } else if ::core::mem::size_of::<php_lmdb_info>() as usize <= 1536 as usize {
            _emalloc_1536()
        } else if ::core::mem::size_of::<php_lmdb_info>() as usize <= 1792 as usize {
            _emalloc_1792()
        } else if ::core::mem::size_of::<php_lmdb_info>() as usize <= 2048 as usize {
            _emalloc_2048()
        } else if ::core::mem::size_of::<php_lmdb_info>() as usize <= 2560 as usize {
            _emalloc_2560()
        } else if ::core::mem::size_of::<php_lmdb_info>() as usize <= 3072 as usize {
            _emalloc_3072()
        } else if ::core::mem::size_of::<php_lmdb_info>() as usize
            <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(::core::mem::size_of::<php_lmdb_info>() as size_t)
        } else {
            _emalloc_huge(::core::mem::size_of::<php_lmdb_info>() as size_t)
        }
    } else {
        _emalloc(::core::mem::size_of::<php_lmdb_info>() as size_t)
    };
    if php_zend_type_core::ptr_is_absent((*info).dbf.is_null()) {
        *error = b"Failed to allocate php_lmdb_info.\0" as *const u8
            as *const ::core::ffi::c_char;
        return FAILURE;
    }
    memset(
        (*info).dbf,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<php_lmdb_info>() as size_t,
    );
    rc = mdb_dbi_open(
        txn,
        ::core::ptr::null::<::core::ffi::c_char>(),
        0 as ::core::ffi::c_uint,
        &raw mut (*((*info).dbf as *mut php_lmdb_info)).dbi,
    );
    if php_zend_type_core::value_is_nonzero(rc) {
        mdb_env_close(env);
        if (*info).flags & 0x20 as ::core::ffi::c_int != 0 {
            free((*info).dbf);
        } else {
            _efree((*info).dbf);
        };
        *error = mdb_strerror(rc);
        return FAILURE;
    }
    let ref mut fresh0 = (*((*info).dbf as *mut php_lmdb_info)).env;
    *fresh0 = env;
    let ref mut fresh1 = (*((*info).dbf as *mut php_lmdb_info)).txn;
    *fresh1 = txn;
    mdb_txn_abort((*((*info).dbf as *mut php_lmdb_info)).txn);
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn dba_close_lmdb(mut info: *mut dba_info) {
    mdb_dbi_close(
        (*((*info).dbf as *mut php_lmdb_info)).env,
        (*((*info).dbf as *mut php_lmdb_info)).dbi,
    );
    mdb_env_close((*((*info).dbf as *mut php_lmdb_info)).env);
    if (*info).flags & 0x20 as ::core::ffi::c_int != 0 {
        free((*info).dbf);
    } else {
        _efree((*info).dbf);
    };
}
#[no_mangle]
pub unsafe extern "C" fn dba_fetch_lmdb(
    mut info: *mut dba_info,
    mut key: *mut zend_string,
    mut skip: ::core::ffi::c_int,
) -> *mut zend_string {
    let mut rc: ::core::ffi::c_int = 0;
    let mut k: MDB_val = MDB_val {
        mv_size: 0,
        mv_data: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    };
    let mut v: MDB_val = MDB_val {
        mv_size: 0,
        mv_data: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    };
    let mut ret: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if !(*((*info).dbf as *mut php_lmdb_info)).cur.is_null() {
        rc = mdb_txn_renew((*((*info).dbf as *mut php_lmdb_info)).txn);
    } else {
        rc = mdb_txn_begin(
            (*((*info).dbf as *mut php_lmdb_info)).env,
            ::core::ptr::null_mut::<MDB_txn>(),
            MDB_RDONLY as ::core::ffi::c_uint,
            &raw mut (*((*info).dbf as *mut php_lmdb_info)).txn,
        );
    }
    if php_zend_type_core::value_is_nonzero(rc) {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            mdb_strerror(rc),
        );
        return ::core::ptr::null_mut::<zend_string>();
    }
    k.mv_size = (*key).len;
    k.mv_data = &raw mut (*key).val as *mut ::core::ffi::c_char
        as *mut ::core::ffi::c_void;
    rc = mdb_get(
        (*((*info).dbf as *mut php_lmdb_info)).txn,
        (*((*info).dbf as *mut php_lmdb_info)).dbi,
        &raw mut k,
        &raw mut v,
    );
    if php_zend_type_core::value_is_nonzero(rc) {
        if MDB_NOTFOUND != rc {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                mdb_strerror(rc),
            );
        }
        mdb_txn_abort((*((*info).dbf as *mut php_lmdb_info)).txn);
        return ::core::ptr::null_mut::<zend_string>();
    }
    if php_zend_type_core::ptr_is_present(v.mv_data.is_null()) {
        ret = zend_string_init(
            v.mv_data as *const ::core::ffi::c_char,
            v.mv_size,
            false_0 != 0,
        ) as *mut zend_string;
    }
    if !(*((*info).dbf as *mut php_lmdb_info)).cur.is_null() {
        mdb_txn_reset((*((*info).dbf as *mut php_lmdb_info)).txn);
    } else {
        mdb_txn_abort((*((*info).dbf as *mut php_lmdb_info)).txn);
    }
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn dba_update_lmdb(
    mut info: *mut dba_info,
    mut key: *mut zend_string,
    mut val: *mut zend_string,
    mut mode: ::core::ffi::c_int,
) -> zend_result {
    let mut rc: ::core::ffi::c_int = 0;
    let mut k: MDB_val = MDB_val {
        mv_size: 0,
        mv_data: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    };
    let mut v: MDB_val = MDB_val {
        mv_size: 0,
        mv_data: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    };
    rc = mdb_txn_begin(
        (*((*info).dbf as *mut php_lmdb_info)).env,
        ::core::ptr::null_mut::<MDB_txn>(),
        0 as ::core::ffi::c_uint,
        &raw mut (*((*info).dbf as *mut php_lmdb_info)).txn,
    );
    if php_zend_type_core::value_is_nonzero(rc) {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            mdb_strerror(rc),
        );
        return FAILURE;
    }
    k.mv_size = (*key).len;
    k.mv_data = &raw mut (*key).val as *mut ::core::ffi::c_char
        as *mut ::core::ffi::c_void;
    v.mv_size = (*val).len;
    v.mv_data = &raw mut (*val).val as *mut ::core::ffi::c_char
        as *mut ::core::ffi::c_void;
    rc = mdb_put(
        (*((*info).dbf as *mut php_lmdb_info)).txn,
        (*((*info).dbf as *mut php_lmdb_info)).dbi,
        &raw mut k,
        &raw mut v,
        (if mode == 1 as ::core::ffi::c_int {
            MDB_NOOVERWRITE
        } else {
            0 as ::core::ffi::c_int
        }) as ::core::ffi::c_uint,
    );
    if php_zend_type_core::value_is_nonzero(rc) {
        if MDB_KEYEXIST != rc {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                mdb_strerror(rc),
            );
        }
        mdb_txn_abort((*((*info).dbf as *mut php_lmdb_info)).txn);
        return FAILURE;
    }
    rc = mdb_txn_commit((*((*info).dbf as *mut php_lmdb_info)).txn);
    if php_zend_type_core::value_is_nonzero(rc) {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            mdb_strerror(rc),
        );
        mdb_txn_abort((*((*info).dbf as *mut php_lmdb_info)).txn);
        return FAILURE;
    }
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn dba_exists_lmdb(
    mut info: *mut dba_info,
    mut key: *mut zend_string,
) -> zend_result {
    let mut rc: ::core::ffi::c_int = 0;
    let mut k: MDB_val = MDB_val {
        mv_size: 0,
        mv_data: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    };
    let mut v: MDB_val = MDB_val {
        mv_size: 0,
        mv_data: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    };
    if !(*((*info).dbf as *mut php_lmdb_info)).cur.is_null() {
        rc = mdb_txn_renew((*((*info).dbf as *mut php_lmdb_info)).txn);
    } else {
        rc = mdb_txn_begin(
            (*((*info).dbf as *mut php_lmdb_info)).env,
            ::core::ptr::null_mut::<MDB_txn>(),
            MDB_RDONLY as ::core::ffi::c_uint,
            &raw mut (*((*info).dbf as *mut php_lmdb_info)).txn,
        );
    }
    if php_zend_type_core::value_is_nonzero(rc) {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            mdb_strerror(rc),
        );
        return FAILURE;
    }
    k.mv_size = (*key).len;
    k.mv_data = &raw mut (*key).val as *mut ::core::ffi::c_char
        as *mut ::core::ffi::c_void;
    rc = mdb_get(
        (*((*info).dbf as *mut php_lmdb_info)).txn,
        (*((*info).dbf as *mut php_lmdb_info)).dbi,
        &raw mut k,
        &raw mut v,
    );
    if php_zend_type_core::value_is_nonzero(rc) {
        if MDB_NOTFOUND != rc {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                mdb_strerror(rc),
            );
        }
        mdb_txn_abort((*((*info).dbf as *mut php_lmdb_info)).txn);
        return FAILURE;
    }
    if !(*((*info).dbf as *mut php_lmdb_info)).cur.is_null() {
        mdb_txn_reset((*((*info).dbf as *mut php_lmdb_info)).txn);
    } else {
        mdb_txn_abort((*((*info).dbf as *mut php_lmdb_info)).txn);
    }
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn dba_delete_lmdb(
    mut info: *mut dba_info,
    mut key: *mut zend_string,
) -> zend_result {
    let mut rc: ::core::ffi::c_int = 0;
    let mut k: MDB_val = MDB_val {
        mv_size: 0,
        mv_data: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    };
    rc = mdb_txn_begin(
        (*((*info).dbf as *mut php_lmdb_info)).env,
        ::core::ptr::null_mut::<MDB_txn>(),
        0 as ::core::ffi::c_uint,
        &raw mut (*((*info).dbf as *mut php_lmdb_info)).txn,
    );
    if php_zend_type_core::value_is_nonzero(rc) {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            mdb_strerror(rc),
        );
        return FAILURE;
    }
    k.mv_size = (*key).len;
    k.mv_data = &raw mut (*key).val as *mut ::core::ffi::c_char
        as *mut ::core::ffi::c_void;
    rc = mdb_del(
        (*((*info).dbf as *mut php_lmdb_info)).txn,
        (*((*info).dbf as *mut php_lmdb_info)).dbi,
        &raw mut k,
        ::core::ptr::null_mut::<MDB_val>(),
    );
    if php_zend_type_core::value_is_zero(rc) {
        rc = mdb_txn_commit((*((*info).dbf as *mut php_lmdb_info)).txn);
        if php_zend_type_core::value_is_nonzero(rc) {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                mdb_strerror(rc),
            );
            mdb_txn_abort((*((*info).dbf as *mut php_lmdb_info)).txn);
            return FAILURE;
        }
        return SUCCESS;
    }
    php_error_docref(
        ::core::ptr::null::<::core::ffi::c_char>(),
        E_WARNING,
        b"%s\0" as *const u8 as *const ::core::ffi::c_char,
        mdb_strerror(rc),
    );
    mdb_txn_abort((*((*info).dbf as *mut php_lmdb_info)).txn);
    return FAILURE;
}
#[no_mangle]
pub unsafe extern "C" fn dba_firstkey_lmdb(mut info: *mut dba_info) -> *mut zend_string {
    let mut rc: ::core::ffi::c_int = 0;
    let mut k: MDB_val = MDB_val {
        mv_size: 0,
        mv_data: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    };
    let mut v: MDB_val = MDB_val {
        mv_size: 0,
        mv_data: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    };
    let mut ret: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    rc = mdb_txn_begin(
        (*((*info).dbf as *mut php_lmdb_info)).env,
        ::core::ptr::null_mut::<MDB_txn>(),
        MDB_RDONLY as ::core::ffi::c_uint,
        &raw mut (*((*info).dbf as *mut php_lmdb_info)).txn,
    );
    if php_zend_type_core::value_is_nonzero(rc) {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            mdb_strerror(rc),
        );
        return ::core::ptr::null_mut::<zend_string>();
    }
    rc = mdb_cursor_open(
        (*((*info).dbf as *mut php_lmdb_info)).txn,
        (*((*info).dbf as *mut php_lmdb_info)).dbi,
        &raw mut (*((*info).dbf as *mut php_lmdb_info)).cur,
    );
    if php_zend_type_core::value_is_nonzero(rc) {
        mdb_txn_abort((*((*info).dbf as *mut php_lmdb_info)).txn);
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            mdb_strerror(rc),
        );
        return ::core::ptr::null_mut::<zend_string>();
    }
    rc = mdb_cursor_get(
        (*((*info).dbf as *mut php_lmdb_info)).cur,
        &raw mut k,
        &raw mut v,
        MDB_FIRST,
    );
    if php_zend_type_core::value_is_nonzero(rc) {
        mdb_txn_abort((*((*info).dbf as *mut php_lmdb_info)).txn);
        mdb_cursor_close((*((*info).dbf as *mut php_lmdb_info)).cur);
        let ref mut fresh2 = (*((*info).dbf as *mut php_lmdb_info)).cur;
        *fresh2 = ::core::ptr::null_mut::<MDB_cursor>();
        if MDB_NOTFOUND != rc {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                mdb_strerror(rc),
            );
        }
        return ::core::ptr::null_mut::<zend_string>();
    }
    if php_zend_type_core::ptr_is_present(k.mv_data.is_null()) {
        ret = zend_string_init(
            k.mv_data as *const ::core::ffi::c_char,
            k.mv_size,
            false_0 != 0,
        ) as *mut zend_string;
    }
    mdb_txn_reset((*((*info).dbf as *mut php_lmdb_info)).txn);
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn dba_nextkey_lmdb(mut info: *mut dba_info) -> *mut zend_string {
    let mut rc: ::core::ffi::c_int = 0;
    let mut k: MDB_val = MDB_val {
        mv_size: 0,
        mv_data: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    };
    let mut v: MDB_val = MDB_val {
        mv_size: 0,
        mv_data: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    };
    let mut ret: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    rc = mdb_txn_renew((*((*info).dbf as *mut php_lmdb_info)).txn);
    if php_zend_type_core::value_is_nonzero(rc) {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            mdb_strerror(rc),
        );
        return ::core::ptr::null_mut::<zend_string>();
    }
    rc = mdb_cursor_get(
        (*((*info).dbf as *mut php_lmdb_info)).cur,
        &raw mut k,
        &raw mut v,
        MDB_NEXT,
    );
    if php_zend_type_core::value_is_nonzero(rc) {
        mdb_txn_abort((*((*info).dbf as *mut php_lmdb_info)).txn);
        mdb_cursor_close((*((*info).dbf as *mut php_lmdb_info)).cur);
        let ref mut fresh3 = (*((*info).dbf as *mut php_lmdb_info)).cur;
        *fresh3 = ::core::ptr::null_mut::<MDB_cursor>();
        if MDB_NOTFOUND != rc {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                mdb_strerror(rc),
            );
        }
        return ::core::ptr::null_mut::<zend_string>();
    }
    if php_zend_type_core::ptr_is_present(k.mv_data.is_null()) {
        ret = zend_string_init(
            k.mv_data as *const ::core::ffi::c_char,
            k.mv_size,
            false_0 != 0,
        ) as *mut zend_string;
    }
    mdb_txn_reset((*((*info).dbf as *mut php_lmdb_info)).txn);
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn dba_optimize_lmdb(mut info: *mut dba_info) -> zend_result {
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn dba_sync_lmdb(mut info: *mut dba_info) -> zend_result {
    let mut rc: ::core::ffi::c_int = 0;
    rc = mdb_env_sync(
        (*((*info).dbf as *mut php_lmdb_info)).env,
        1 as ::core::ffi::c_int,
    );
    if php_zend_type_core::value_is_nonzero(rc) {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            mdb_strerror(rc),
        );
        return FAILURE;
    }
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn dba_info_lmdb(
    mut hnd: *const dba_handler,
    mut info: *mut dba_info,
) -> *mut ::core::ffi::c_char {
    return _estrdup(
        b"LMDB 0.9.31: (July 10, 2023)\0" as *const u8 as *const ::core::ffi::c_char,
    );
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_long;
pub const ZEND_MM_CHUNK_SIZE: size_t = (2 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int = 4 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t = ZEND_MM_CHUNK_SIZE
    .wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
