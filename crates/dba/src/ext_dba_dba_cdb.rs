// Opaque forward declarations (c2rust emitted these as extern types,
// which are unstable on stable Rust; empty repr(C) structs are equivalent
// for the pointer-only uses in this translation).
pub type _IO_wide_data = php_zend_layout::IoWideData;
pub type _IO_codecvt = php_zend_layout::IoCodecvt;
pub type _IO_marker = php_zend_layout::IoMarker;
pub type _zend_unserialize_data = php_zend_layout::ZendUnserializeData;
pub type _zend_serialize_data = php_zend_layout::ZendSerializeData;
extern "C" {
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn memset(
        __s: *mut ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _estrdup(s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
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
    fn uint32_unpack(in_0: *const ::core::ffi::c_char, out: *mut uint32);
    fn cdb_free(_: *mut cdb);
    fn cdb_init(_: *mut cdb, fp: *mut php_stream);
    fn cdb_read(
        _: *mut cdb,
        _: *mut ::core::ffi::c_char,
        _: ::core::ffi::c_uint,
        _: uint32,
    ) -> ::core::ffi::c_int;
    fn cdb_findnext(
        _: *mut cdb,
        _: *mut ::core::ffi::c_char,
        _: ::core::ffi::c_uint,
    ) -> ::core::ffi::c_int;
    fn cdb_find(
        _: *mut cdb,
        _: *mut ::core::ffi::c_char,
        _: ::core::ffi::c_uint,
    ) -> ::core::ffi::c_int;
    fn cdb_version() -> *const ::core::ffi::c_char;
    fn cdb_make_start(_: *mut cdb_make, _: *mut php_stream) -> ::core::ffi::c_int;
    fn cdb_make_add(
        _: *mut cdb_make,
        _: *mut ::core::ffi::c_char,
        _: ::core::ffi::c_uint,
        _: *mut ::core::ffi::c_char,
        _: ::core::ffi::c_uint,
    ) -> ::core::ffi::c_int;
    fn cdb_make_finish(_: *mut cdb_make) -> ::core::ffi::c_int;
    fn cdb_make_version() -> *const ::core::ffi::c_char;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct dba_cdb {
    pub c: cdb,
    pub m: cdb_make,
    pub file: *mut php_stream,
    pub make: ::core::ffi::c_int,
    pub eod: uint32,
    pub pos: uint32,
}
pub type uint32 = ::core::ffi::c_uint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct cdb_make {
    pub final_0: [::core::ffi::c_char; 2048],
    pub count: [uint32; 256],
    pub start: [uint32; 256],
    pub head: *mut cdb_hplist,
    pub split: *mut cdb_hp,
    pub hash: *mut cdb_hp,
    pub numentries: uint32,
    pub pos: uint32,
    pub fp: *mut php_stream,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct cdb_hp {
    pub h: uint32,
    pub p: uint32,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct cdb_hplist {
    pub hp: [cdb_hp; 1000],
    pub next: *mut cdb_hplist,
    pub num: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct cdb {
    pub fp: *mut php_stream,
    pub loop_0: uint32,
    pub khash: uint32,
    pub kpos: uint32,
    pub hpos: uint32,
    pub hslots: uint32,
    pub dpos: uint32,
    pub dlen: uint32,
}
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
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
pub const IS_STR_INTERNED: ::core::ffi::c_int = GC_IMMUTABLE;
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
unsafe extern "C" fn zend_gc_delref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_sub(1);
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
#[no_mangle]
pub unsafe extern "C" fn dba_open_cdb(
    mut info: *mut dba_info,
    mut error: *mut *const ::core::ffi::c_char,
) -> zend_result {
    let mut file: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    let mut make: ::core::ffi::c_int = 0;
    let mut cdb: *mut dba_cdb = ::core::ptr::null_mut::<dba_cdb>();
    let mut pinfo: *mut dba_info = info;
    match (*info).mode as ::core::ffi::c_uint {
        1 => {
            make = 0 as ::core::ffi::c_int;
            file = (*info).fp;
        }
        3 => {
            make = 1 as ::core::ffi::c_int;
            file = (*info).fp;
        }
        4 | 2 => {
            *error = b"Update operations are not supported\0" as *const u8
                as *const ::core::ffi::c_char;
            return FAILURE;
        }
        _ => {
            *error = b"Currently not supported\0" as *const u8
                as *const ::core::ffi::c_char;
            return FAILURE;
        }
    }
    cdb = (if (*info).flags & 0x20 as ::core::ffi::c_int != 0 {
        __zend_malloc(::core::mem::size_of::<dba_cdb>() as size_t)
    } else if false {
        if ::core::mem::size_of::<dba_cdb>() as usize <= 8 as usize {
            _emalloc_8()
        } else if ::core::mem::size_of::<dba_cdb>() as usize <= 16 as usize {
            _emalloc_16()
        } else if ::core::mem::size_of::<dba_cdb>() as usize <= 24 as usize {
            _emalloc_24()
        } else if ::core::mem::size_of::<dba_cdb>() as usize <= 32 as usize {
            _emalloc_32()
        } else if ::core::mem::size_of::<dba_cdb>() as usize <= 40 as usize {
            _emalloc_40()
        } else if ::core::mem::size_of::<dba_cdb>() as usize <= 48 as usize {
            _emalloc_48()
        } else if ::core::mem::size_of::<dba_cdb>() as usize <= 56 as usize {
            _emalloc_56()
        } else if ::core::mem::size_of::<dba_cdb>() as usize <= 64 as usize {
            _emalloc_64()
        } else if ::core::mem::size_of::<dba_cdb>() as usize <= 80 as usize {
            _emalloc_80()
        } else if ::core::mem::size_of::<dba_cdb>() as usize <= 96 as usize {
            _emalloc_96()
        } else if ::core::mem::size_of::<dba_cdb>() as usize <= 112 as usize {
            _emalloc_112()
        } else if ::core::mem::size_of::<dba_cdb>() as usize <= 128 as usize {
            _emalloc_128()
        } else if ::core::mem::size_of::<dba_cdb>() as usize <= 160 as usize {
            _emalloc_160()
        } else if ::core::mem::size_of::<dba_cdb>() as usize <= 192 as usize {
            _emalloc_192()
        } else if ::core::mem::size_of::<dba_cdb>() as usize <= 224 as usize {
            _emalloc_224()
        } else if ::core::mem::size_of::<dba_cdb>() as usize <= 256 as usize {
            _emalloc_256()
        } else if ::core::mem::size_of::<dba_cdb>() as usize <= 320 as usize {
            _emalloc_320()
        } else if ::core::mem::size_of::<dba_cdb>() as usize <= 384 as usize {
            _emalloc_384()
        } else if ::core::mem::size_of::<dba_cdb>() as usize <= 448 as usize {
            _emalloc_448()
        } else if ::core::mem::size_of::<dba_cdb>() as usize <= 512 as usize {
            _emalloc_512()
        } else if ::core::mem::size_of::<dba_cdb>() as usize <= 640 as usize {
            _emalloc_640()
        } else if ::core::mem::size_of::<dba_cdb>() as usize <= 768 as usize {
            _emalloc_768()
        } else if ::core::mem::size_of::<dba_cdb>() as usize <= 896 as usize {
            _emalloc_896()
        } else if ::core::mem::size_of::<dba_cdb>() as usize <= 1024 as usize {
            _emalloc_1024()
        } else if ::core::mem::size_of::<dba_cdb>() as usize <= 1280 as usize {
            _emalloc_1280()
        } else if ::core::mem::size_of::<dba_cdb>() as usize <= 1536 as usize {
            _emalloc_1536()
        } else if ::core::mem::size_of::<dba_cdb>() as usize <= 1792 as usize {
            _emalloc_1792()
        } else if ::core::mem::size_of::<dba_cdb>() as usize <= 2048 as usize {
            _emalloc_2048()
        } else if ::core::mem::size_of::<dba_cdb>() as usize <= 2560 as usize {
            _emalloc_2560()
        } else if ::core::mem::size_of::<dba_cdb>() as usize <= 3072 as usize {
            _emalloc_3072()
        } else if ::core::mem::size_of::<dba_cdb>() as usize <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large(::core::mem::size_of::<dba_cdb>() as size_t)
        } else {
            _emalloc_huge(::core::mem::size_of::<dba_cdb>() as size_t)
        }
    } else {
        _emalloc(::core::mem::size_of::<dba_cdb>() as size_t)
    }) as *mut dba_cdb;
    memset(
        cdb as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<dba_cdb>() as size_t,
    );
    if php_zend_type_core::value_is_nonzero(make) {
        cdb_make_start(&raw mut (*cdb).m, file);
    } else {
        cdb_init(&raw mut (*cdb).c, file);
    }
    (*cdb).make = make;
    (*cdb).file = file;
    (*pinfo).dbf = cdb as *mut ::core::ffi::c_void;
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn dba_close_cdb(mut info: *mut dba_info) {
    let mut cdb: *mut dba_cdb = (*info).dbf as *mut dba_cdb;
    if php_zend_type_core::value_is_nonzero((*cdb).make) {
        cdb_make_finish(&raw mut (*cdb).m);
    } else {
        cdb_free(&raw mut (*cdb).c);
    }
    if (*info).flags & 0x20 as ::core::ffi::c_int != 0 {
        free(cdb as *mut ::core::ffi::c_void);
    } else {
        _efree(cdb as *mut ::core::ffi::c_void);
    };
}
#[no_mangle]
pub unsafe extern "C" fn dba_fetch_cdb(
    mut info: *mut dba_info,
    mut key: *mut zend_string,
    mut skip: ::core::ffi::c_int,
) -> *mut zend_string {
    let mut cdb: *mut dba_cdb = (*info).dbf as *mut dba_cdb;
    let mut fetched_val: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut len: ::core::ffi::c_uint = 0;
    if php_zend_type_core::value_is_nonzero((*cdb).make) {
        return ::core::ptr::null_mut::<zend_string>();
    }
    if cdb_find(
        &raw mut (*cdb).c,
        &raw mut (*key).val as *mut ::core::ffi::c_char,
        (*key).len as ::core::ffi::c_uint,
    ) == 1 as ::core::ffi::c_int
    {
        loop {
            let fresh0 = skip;
            skip = skip - 1;
            if !(php_zend_type_core::value_is_nonzero(fresh0)) {
                break;
            }
            if cdb_findnext(
                &raw mut (*cdb).c,
                &raw mut (*key).val as *mut ::core::ffi::c_char,
                (*key).len as ::core::ffi::c_uint,
            ) != 1 as ::core::ffi::c_int
            {
                return ::core::ptr::null_mut::<zend_string>();
            }
        }
        len = (*cdb).c.dlen as ::core::ffi::c_uint;
        fetched_val = zend_string_alloc(len as size_t, false_0 != 0) as *mut zend_string;
        if cdb_read(
            &raw mut (*cdb).c,
            &raw mut (*fetched_val).val as *mut ::core::ffi::c_char,
            len,
            (*cdb).c.dpos,
        ) == -(1 as ::core::ffi::c_int)
        {
            zend_string_release_ex(fetched_val as *mut zend_string, false_0 != 0);
            return ::core::ptr::null_mut::<zend_string>();
        }
        *(&raw mut (*fetched_val).val as *mut ::core::ffi::c_char)
            .offset(len as isize) = 0 as ::core::ffi::c_char;
    }
    return fetched_val;
}
#[no_mangle]
pub unsafe extern "C" fn dba_update_cdb(
    mut info: *mut dba_info,
    mut key: *mut zend_string,
    mut val: *mut zend_string,
    mut mode: ::core::ffi::c_int,
) -> zend_result {
    let mut cdb: *mut dba_cdb = (*info).dbf as *mut dba_cdb;
    if php_zend_type_core::value_is_zero((*cdb).make) {
        return FAILURE;
    }
    if php_zend_type_core::value_is_zero(mode) {
        return FAILURE;
    }
    if cdb_make_add(
        &raw mut (*cdb).m,
        &raw mut (*key).val as *mut ::core::ffi::c_char,
        (*key).len as ::core::ffi::c_uint,
        &raw mut (*val).val as *mut ::core::ffi::c_char,
        (*val).len as ::core::ffi::c_uint,
    ) != -(1 as ::core::ffi::c_int)
    {
        return SUCCESS;
    }
    return FAILURE;
}
#[no_mangle]
pub unsafe extern "C" fn dba_exists_cdb(
    mut info: *mut dba_info,
    mut key: *mut zend_string,
) -> zend_result {
    let mut cdb: *mut dba_cdb = (*info).dbf as *mut dba_cdb;
    if php_zend_type_core::value_is_nonzero((*cdb).make) {
        return FAILURE;
    }
    if cdb_find(
        &raw mut (*cdb).c,
        &raw mut (*key).val as *mut ::core::ffi::c_char,
        (*key).len as ::core::ffi::c_uint,
    ) == 1 as ::core::ffi::c_int
    {
        return SUCCESS;
    }
    return FAILURE;
}
#[no_mangle]
pub unsafe extern "C" fn dba_delete_cdb(
    mut info: *mut dba_info,
    mut key: *mut zend_string,
) -> zend_result {
    return FAILURE;
}
#[no_mangle]
pub unsafe extern "C" fn cdb_file_lseek(
    mut fp: *mut php_stream,
    mut offset: zend_off_t,
    mut whence: ::core::ffi::c_int,
) -> zend_off_t {
    _php_stream_seek(fp, offset, whence);
    return _php_stream_tell(fp);
}
#[no_mangle]
pub unsafe extern "C" fn dba_firstkey_cdb(mut info: *mut dba_info) -> *mut zend_string {
    let mut cdb: *mut dba_cdb = (*info).dbf as *mut dba_cdb;
    let mut klen: uint32 = 0;
    let mut dlen: uint32 = 0;
    let mut buf: [::core::ffi::c_char; 8] = [0; 8];
    let mut key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if php_zend_type_core::value_is_nonzero((*cdb).make) {
        return ::core::ptr::null_mut::<zend_string>();
    }
    (*cdb).eod = -(1 as ::core::ffi::c_int) as uint32;
    if 0 as uint32 >= (*cdb).eod {
        return ::core::ptr::null_mut::<zend_string>();
    }
    if cdb_file_lseek((*cdb).file, 0 as ::core::ffi::c_int as zend_off_t, SEEK_SET)
        != 0 as ::core::ffi::c_int as zend_off_t
    {
        return ::core::ptr::null_mut::<zend_string>();
    }
    if _php_stream_read(
        (*cdb).file,
        &raw mut buf as *mut ::core::ffi::c_char,
        4 as size_t,
    ) < 4 as ssize_t
    {
        return ::core::ptr::null_mut::<zend_string>();
    }
    uint32_unpack(&raw mut buf as *mut ::core::ffi::c_char, &raw mut (*cdb).eod);
    if 2048 as uint32 >= (*cdb).eod {
        return ::core::ptr::null_mut::<zend_string>();
    }
    if cdb_file_lseek((*cdb).file, 2048 as ::core::ffi::c_int as zend_off_t, SEEK_SET)
        != 2048 as ::core::ffi::c_int as zend_off_t
    {
        return ::core::ptr::null_mut::<zend_string>();
    }
    if _php_stream_read(
        (*cdb).file,
        &raw mut buf as *mut ::core::ffi::c_char,
        8 as size_t,
    ) < 8 as ssize_t
    {
        return ::core::ptr::null_mut::<zend_string>();
    }
    uint32_unpack(&raw mut buf as *mut ::core::ffi::c_char, &raw mut klen);
    uint32_unpack(
        (&raw mut buf as *mut ::core::ffi::c_char)
            .offset(4 as ::core::ffi::c_int as isize),
        &raw mut dlen,
    );
    key = zend_string_alloc(klen as size_t, false_0 != 0) as *mut zend_string;
    if _php_stream_read(
        (*cdb).file,
        &raw mut (*key).val as *mut ::core::ffi::c_char,
        klen as size_t,
    ) < klen as ssize_t
    {
        zend_string_release_ex(key as *mut zend_string, false_0 != 0);
        key = ::core::ptr::null_mut::<zend_string>();
    } else {
        *(&raw mut (*key).val as *mut ::core::ffi::c_char).offset(klen as isize) = 0
            as ::core::ffi::c_char;
    }
    (*cdb).pos = ((2048 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
        + 4 as ::core::ffi::c_int) as uint32)
        .wrapping_add(klen)
        .wrapping_add(dlen);
    return key;
}
#[no_mangle]
pub unsafe extern "C" fn dba_nextkey_cdb(mut info: *mut dba_info) -> *mut zend_string {
    let mut cdb: *mut dba_cdb = (*info).dbf as *mut dba_cdb;
    let mut klen: uint32 = 0;
    let mut dlen: uint32 = 0;
    let mut buf: [::core::ffi::c_char; 8] = [0; 8];
    let mut key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if php_zend_type_core::value_is_nonzero((*cdb).make) {
        return ::core::ptr::null_mut::<zend_string>();
    }
    if (*cdb).pos >= (*cdb).eod {
        return ::core::ptr::null_mut::<zend_string>();
    }
    if cdb_file_lseek((*cdb).file, (*cdb).pos as zend_off_t, SEEK_SET)
        != (*cdb).pos as zend_off_t
    {
        return ::core::ptr::null_mut::<zend_string>();
    }
    if _php_stream_read(
        (*cdb).file,
        &raw mut buf as *mut ::core::ffi::c_char,
        8 as size_t,
    ) < 8 as ssize_t
    {
        return ::core::ptr::null_mut::<zend_string>();
    }
    uint32_unpack(&raw mut buf as *mut ::core::ffi::c_char, &raw mut klen);
    uint32_unpack(
        (&raw mut buf as *mut ::core::ffi::c_char)
            .offset(4 as ::core::ffi::c_int as isize),
        &raw mut dlen,
    );
    key = zend_string_alloc(klen as size_t, false_0 != 0) as *mut zend_string;
    if _php_stream_read(
        (*cdb).file,
        &raw mut (*key).val as *mut ::core::ffi::c_char,
        klen as size_t,
    ) < klen as ssize_t
    {
        zend_string_release_ex(key as *mut zend_string, false_0 != 0);
        key = ::core::ptr::null_mut::<zend_string>();
    } else {
        *(&raw mut (*key).val as *mut ::core::ffi::c_char).offset(klen as isize) = 0
            as ::core::ffi::c_char;
    }
    (*cdb).pos = (*cdb)
        .pos
        .wrapping_add((8 as uint32).wrapping_add(klen).wrapping_add(dlen));
    return key;
}
#[no_mangle]
pub unsafe extern "C" fn dba_optimize_cdb(mut info: *mut dba_info) -> zend_result {
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn dba_sync_cdb(mut info: *mut dba_info) -> zend_result {
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn dba_info_cdb(
    mut hnd: *const dba_handler,
    mut info: *mut dba_info,
) -> *mut ::core::ffi::c_char {
    if strcmp((*hnd).name, b"cdb\0" as *const u8 as *const ::core::ffi::c_char) == 0 {
        return _estrdup(cdb_version())
    } else {
        return _estrdup(cdb_make_version())
    };
}
pub const SEEK_SET: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZEND_MM_CHUNK_SIZE: size_t = (2 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int = 4 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t = ZEND_MM_CHUNK_SIZE
    .wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
