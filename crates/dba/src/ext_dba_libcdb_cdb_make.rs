// Opaque forward declarations (c2rust emitted these as extern types,
// which are unstable on stable Rust; empty repr(C) structs are equivalent
// for the pointer-only uses in this translation).
pub type _IO_wide_data = php_zend_layout::IoWideData;
pub type _IO_codecvt = php_zend_layout::IoCodecvt;
pub type _IO_marker = php_zend_layout::IoMarker;
pub type _zend_unserialize_data = php_zend_layout::ZendUnserializeData;
pub type _zend_serialize_data = php_zend_layout::ZendSerializeData;
extern "C" {
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_emalloc(
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __errno_location() -> *mut ::core::ffi::c_int;
    fn php_error_docref(
        docref: *const ::core::ffi::c_char,
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn _php_stream_seek(
        stream: *mut php_stream,
        offset: zend_off_t,
        whence: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn _php_stream_tell(stream: *const php_stream) -> zend_off_t;
    fn _php_stream_write(
        stream: *mut php_stream,
        buf: *const ::core::ffi::c_char,
        count: size_t,
    ) -> ssize_t;
    fn _php_stream_flush(
        stream: *mut php_stream,
        closing: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn uint32_pack(out: *mut ::core::ffi::c_char, in_0: uint32);
    fn cdb_hash(_: *mut ::core::ffi::c_char, _: ::core::ffi::c_uint) -> uint32;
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
pub type uint32 = ::core::ffi::c_uint;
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
pub const SEEK_SET: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const CDB_HPLIST: ::core::ffi::c_int = 1000 as ::core::ffi::c_int;
unsafe extern "C" fn cdb_make_write(
    mut c: *mut cdb_make,
    mut buf: *mut ::core::ffi::c_char,
    mut sz: uint32,
) -> ::core::ffi::c_int {
    return if _php_stream_write((*c).fp, buf, sz as size_t) == sz as ssize_t {
        0 as ::core::ffi::c_int
    } else {
        -(1 as ::core::ffi::c_int)
    };
}
unsafe extern "C" fn cdb_posplus(
    mut c: *mut cdb_make,
    mut len: uint32,
) -> ::core::ffi::c_int {
    let mut newpos: uint32 = (*c).pos.wrapping_add(len);
    if newpos < len {
        *__errno_location() = ENOMEM;
        return -(1 as ::core::ffi::c_int);
    }
    (*c).pos = newpos;
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn cdb_make_start(
    mut c: *mut cdb_make,
    mut f: *mut php_stream,
) -> ::core::ffi::c_int {
    (*c).head = ::core::ptr::null_mut::<cdb_hplist>();
    (*c).split = ::core::ptr::null_mut::<cdb_hp>();
    (*c).hash = ::core::ptr::null_mut::<cdb_hp>();
    (*c).numentries = 0 as uint32;
    (*c).fp = f;
    (*c).pos = ::core::mem::size_of::<[::core::ffi::c_char; 2048]>() as uint32;
    if _php_stream_seek(f, (*c).pos as zend_off_t, 0 as ::core::ffi::c_int)
        == -(1 as ::core::ffi::c_int)
    {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_NOTICE,
            b"Fseek failed\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return -(1 as ::core::ffi::c_int);
    }
    return _php_stream_tell((*c).fp) as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn cdb_make_addend(
    mut c: *mut cdb_make,
    mut keylen: ::core::ffi::c_uint,
    mut datalen: ::core::ffi::c_uint,
    mut h: uint32,
) -> ::core::ffi::c_int {
    let mut head: *mut cdb_hplist = ::core::ptr::null_mut::<cdb_hplist>();
    head = (*c).head;
    if php_zend_type_core::ptr_is_absent(head.is_null()) || (*head).num >= CDB_HPLIST {
        head = (if false {
            if ::core::mem::size_of::<cdb_hplist>() as usize <= 8 as usize {
                _emalloc_8()
            } else if ::core::mem::size_of::<cdb_hplist>() as usize <= 16 as usize {
                _emalloc_16()
            } else if ::core::mem::size_of::<cdb_hplist>() as usize <= 24 as usize {
                _emalloc_24()
            } else if ::core::mem::size_of::<cdb_hplist>() as usize <= 32 as usize {
                _emalloc_32()
            } else if ::core::mem::size_of::<cdb_hplist>() as usize <= 40 as usize {
                _emalloc_40()
            } else if ::core::mem::size_of::<cdb_hplist>() as usize <= 48 as usize {
                _emalloc_48()
            } else if ::core::mem::size_of::<cdb_hplist>() as usize <= 56 as usize {
                _emalloc_56()
            } else if ::core::mem::size_of::<cdb_hplist>() as usize <= 64 as usize {
                _emalloc_64()
            } else if ::core::mem::size_of::<cdb_hplist>() as usize <= 80 as usize {
                _emalloc_80()
            } else if ::core::mem::size_of::<cdb_hplist>() as usize <= 96 as usize {
                _emalloc_96()
            } else if ::core::mem::size_of::<cdb_hplist>() as usize <= 112 as usize {
                _emalloc_112()
            } else if ::core::mem::size_of::<cdb_hplist>() as usize <= 128 as usize {
                _emalloc_128()
            } else if ::core::mem::size_of::<cdb_hplist>() as usize <= 160 as usize {
                _emalloc_160()
            } else if ::core::mem::size_of::<cdb_hplist>() as usize <= 192 as usize {
                _emalloc_192()
            } else if ::core::mem::size_of::<cdb_hplist>() as usize <= 224 as usize {
                _emalloc_224()
            } else if ::core::mem::size_of::<cdb_hplist>() as usize <= 256 as usize {
                _emalloc_256()
            } else if ::core::mem::size_of::<cdb_hplist>() as usize <= 320 as usize {
                _emalloc_320()
            } else if ::core::mem::size_of::<cdb_hplist>() as usize <= 384 as usize {
                _emalloc_384()
            } else if ::core::mem::size_of::<cdb_hplist>() as usize <= 448 as usize {
                _emalloc_448()
            } else if ::core::mem::size_of::<cdb_hplist>() as usize <= 512 as usize {
                _emalloc_512()
            } else if ::core::mem::size_of::<cdb_hplist>() as usize <= 640 as usize {
                _emalloc_640()
            } else if ::core::mem::size_of::<cdb_hplist>() as usize <= 768 as usize {
                _emalloc_768()
            } else if ::core::mem::size_of::<cdb_hplist>() as usize <= 896 as usize {
                _emalloc_896()
            } else if ::core::mem::size_of::<cdb_hplist>() as usize <= 1024 as usize {
                _emalloc_1024()
            } else if ::core::mem::size_of::<cdb_hplist>() as usize <= 1280 as usize {
                _emalloc_1280()
            } else if ::core::mem::size_of::<cdb_hplist>() as usize <= 1536 as usize {
                _emalloc_1536()
            } else if ::core::mem::size_of::<cdb_hplist>() as usize <= 1792 as usize {
                _emalloc_1792()
            } else if ::core::mem::size_of::<cdb_hplist>() as usize <= 2048 as usize {
                _emalloc_2048()
            } else if ::core::mem::size_of::<cdb_hplist>() as usize <= 2560 as usize {
                _emalloc_2560()
            } else if ::core::mem::size_of::<cdb_hplist>() as usize <= 3072 as usize {
                _emalloc_3072()
            } else if ::core::mem::size_of::<cdb_hplist>() as usize
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(::core::mem::size_of::<cdb_hplist>() as size_t)
            } else {
                _emalloc_huge(::core::mem::size_of::<cdb_hplist>() as size_t)
            }
        } else {
            _emalloc(::core::mem::size_of::<cdb_hplist>() as size_t)
        }) as *mut cdb_hplist;
        if php_zend_type_core::ptr_is_absent(head.is_null()) {
            return -(1 as ::core::ffi::c_int);
        }
        (*head).num = 0 as ::core::ffi::c_int;
        (*head).next = (*c).head;
        (*c).head = head;
    }
    (*head).hp[(*head).num as usize].h = h;
    (*head).hp[(*head).num as usize].p = (*c).pos;
    (*head).num += 1;
    (*c).numentries = (*c).numentries.wrapping_add(1);
    if cdb_posplus(c, 8 as uint32) == -(1 as ::core::ffi::c_int) {
        return -(1 as ::core::ffi::c_int);
    }
    if cdb_posplus(c, keylen as uint32) == -(1 as ::core::ffi::c_int) {
        return -(1 as ::core::ffi::c_int);
    }
    if cdb_posplus(c, datalen as uint32) == -(1 as ::core::ffi::c_int) {
        return -(1 as ::core::ffi::c_int);
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn cdb_make_addbegin(
    mut c: *mut cdb_make,
    mut keylen: ::core::ffi::c_uint,
    mut datalen: ::core::ffi::c_uint,
) -> ::core::ffi::c_int {
    let mut buf: [::core::ffi::c_char; 8] = [0; 8];
    if keylen > 0xffffffff as ::core::ffi::c_uint {
        *__errno_location() = ENOMEM;
        return -(1 as ::core::ffi::c_int);
    }
    if datalen > 0xffffffff as ::core::ffi::c_uint {
        *__errno_location() = ENOMEM;
        return -(1 as ::core::ffi::c_int);
    }
    uint32_pack(&raw mut buf as *mut ::core::ffi::c_char, keylen as uint32);
    uint32_pack(
        (&raw mut buf as *mut ::core::ffi::c_char)
            .offset(4 as ::core::ffi::c_int as isize),
        datalen as uint32,
    );
    if cdb_make_write(c, &raw mut buf as *mut ::core::ffi::c_char, 8 as uint32)
        != 0 as ::core::ffi::c_int
    {
        return -(1 as ::core::ffi::c_int);
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn cdb_make_add(
    mut c: *mut cdb_make,
    mut key: *mut ::core::ffi::c_char,
    mut keylen: ::core::ffi::c_uint,
    mut data: *mut ::core::ffi::c_char,
    mut datalen: ::core::ffi::c_uint,
) -> ::core::ffi::c_int {
    if cdb_make_addbegin(c, keylen, datalen) == -(1 as ::core::ffi::c_int) {
        return -(1 as ::core::ffi::c_int);
    }
    if cdb_make_write(c, key, keylen as uint32) != 0 as ::core::ffi::c_int {
        return -(1 as ::core::ffi::c_int);
    }
    if cdb_make_write(c, data, datalen as uint32) != 0 as ::core::ffi::c_int {
        return -(1 as ::core::ffi::c_int);
    }
    return cdb_make_addend(c, keylen, datalen, cdb_hash(key, keylen));
}
#[no_mangle]
pub unsafe extern "C" fn cdb_make_finish(mut c: *mut cdb_make) -> ::core::ffi::c_int {
    let mut buf: [::core::ffi::c_char; 8] = [0; 8];
    let mut i: ::core::ffi::c_int = 0;
    let mut len: uint32 = 0;
    let mut u: uint32 = 0;
    let mut memsize: uint32 = 0;
    let mut count: uint32 = 0;
    let mut where_0: uint32 = 0;
    let mut x: *mut cdb_hplist = ::core::ptr::null_mut::<cdb_hplist>();
    let mut hp: *mut cdb_hp = ::core::ptr::null_mut::<cdb_hp>();
    i = 0 as ::core::ffi::c_int;
    while i < 256 as ::core::ffi::c_int {
        (*c).count[i as usize] = 0 as uint32;
        i += 1;
    }
    x = (*c).head;
    while php_zend_type_core::ptr_is_present(x.is_null()) {
        i = (*x).num;
        loop {
            let fresh0 = i;
            i = i - 1;
            if !(php_zend_type_core::value_is_nonzero(fresh0)) {
                break;
            }
            (*c).count[(255 as uint32 & (*x).hp[i as usize].h) as usize] = (*c)
                .count[(255 as uint32 & (*x).hp[i as usize].h) as usize]
                .wrapping_add(1);
        }
        x = (*x).next;
    }
    memsize = 1 as uint32;
    i = 0 as ::core::ffi::c_int;
    while i < 256 as ::core::ffi::c_int {
        u = (*c).count[i as usize].wrapping_mul(2 as uint32);
        if u > memsize {
            memsize = u;
        }
        i += 1;
    }
    memsize = memsize.wrapping_add((*c).numentries);
    u = (0 as ::core::ffi::c_int as uint32)
        .wrapping_sub(1 as ::core::ffi::c_int as uint32);
    u = (u as ::core::ffi::c_ulong)
        .wrapping_div(::core::mem::size_of::<cdb_hp>() as usize as ::core::ffi::c_ulong)
        as uint32 as uint32;
    if memsize > u {
        *__errno_location() = ENOMEM;
        return -(1 as ::core::ffi::c_int);
    }
    (*c).split = _safe_emalloc(
        memsize as size_t,
        ::core::mem::size_of::<cdb_hp>() as size_t,
        0 as size_t,
    ) as *mut cdb_hp;
    if php_zend_type_core::ptr_is_absent((*c).split.is_null()) {
        return -(1 as ::core::ffi::c_int);
    }
    (*c).hash = (*c).split.offset((*c).numentries as isize);
    u = 0 as uint32;
    i = 0 as ::core::ffi::c_int;
    while i < 256 as ::core::ffi::c_int {
        u = u.wrapping_add((*c).count[i as usize]);
        (*c).start[i as usize] = u;
        i += 1;
    }
    x = (*c).head;
    while php_zend_type_core::ptr_is_present(x.is_null()) {
        i = (*x).num;
        loop {
            let fresh1 = i;
            i = i - 1;
            if !(php_zend_type_core::value_is_nonzero(fresh1)) {
                break;
            }
            (*c).start[(255 as uint32 & (*x).hp[i as usize].h) as usize] = (*c)
                .start[(255 as uint32 & (*x).hp[i as usize].h) as usize]
                .wrapping_sub(1);
            *(*c)
                .split
                .offset(
                    (*c).start[(255 as uint32 & (*x).hp[i as usize].h) as usize] as isize,
                ) = (*x).hp[i as usize];
        }
        x = (*x).next;
    }
    i = 0 as ::core::ffi::c_int;
    while i < 256 as ::core::ffi::c_int {
        count = (*c).count[i as usize];
        len = count.wrapping_add(count);
        uint32_pack(
            (&raw mut (*c).final_0 as *mut ::core::ffi::c_char)
                .offset((8 as ::core::ffi::c_int * i) as isize),
            (*c).pos,
        );
        uint32_pack(
            (&raw mut (*c).final_0 as *mut ::core::ffi::c_char)
                .offset((8 as ::core::ffi::c_int * i) as isize)
                .offset(4 as ::core::ffi::c_int as isize),
            len,
        );
        u = 0 as uint32;
        while u < len {
            let ref mut fresh2 = (*(*c).hash.offset(u as isize)).p;
            *fresh2 = 0 as uint32;
            (*(*c).hash.offset(u as isize)).h = *fresh2;
            u = u.wrapping_add(1);
        }
        hp = (*c).split.offset((*c).start[i as usize] as isize);
        u = 0 as uint32;
        while u < count {
            where_0 = ((*hp).h >> 8 as ::core::ffi::c_int).wrapping_rem(len);
            while (*(*c).hash.offset(where_0 as isize)).p != 0 {
                where_0 = where_0.wrapping_add(1);
                if where_0 == len {
                    where_0 = 0 as uint32;
                }
            }
            let fresh3 = hp;
            hp = hp.offset(1);
            *(*c).hash.offset(where_0 as isize) = *fresh3;
            u = u.wrapping_add(1);
        }
        u = 0 as uint32;
        while u < len {
            uint32_pack(
                &raw mut buf as *mut ::core::ffi::c_char,
                (*(*c).hash.offset(u as isize)).h,
            );
            uint32_pack(
                (&raw mut buf as *mut ::core::ffi::c_char)
                    .offset(4 as ::core::ffi::c_int as isize),
                (*(*c).hash.offset(u as isize)).p,
            );
            if cdb_make_write(c, &raw mut buf as *mut ::core::ffi::c_char, 8 as uint32)
                != 0 as ::core::ffi::c_int
            {
                return -(1 as ::core::ffi::c_int);
            }
            if cdb_posplus(c, 8 as uint32) == -(1 as ::core::ffi::c_int) {
                return -(1 as ::core::ffi::c_int);
            }
            u = u.wrapping_add(1);
        }
        i += 1;
    }
    if php_zend_type_core::ptr_is_present((*c).split.is_null()) {
        _efree((*c).split as *mut ::core::ffi::c_void);
    }
    x = (*c).head;
    while php_zend_type_core::ptr_is_present(x.is_null()) {
        x = (*x).next;
        _efree((*c).head as *mut ::core::ffi::c_void);
        (*c).head = x;
    }
    if _php_stream_flush((*c).fp, 0 as ::core::ffi::c_int) != 0 as ::core::ffi::c_int {
        return -(1 as ::core::ffi::c_int);
    }
    _php_stream_seek((*c).fp, 0 as zend_off_t, SEEK_SET);
    if _php_stream_tell((*c).fp) != 0 as zend_off_t {
        return -(1 as ::core::ffi::c_int);
    }
    if cdb_make_write(
        c,
        &raw mut (*c).final_0 as *mut ::core::ffi::c_char,
        ::core::mem::size_of::<[::core::ffi::c_char; 2048]>() as uint32,
    ) != 0 as ::core::ffi::c_int
    {
        return -(1 as ::core::ffi::c_int);
    }
    return _php_stream_flush((*c).fp, 0 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn cdb_make_version() -> *const ::core::ffi::c_char {
    return b"0.75, $Id: 570e3625b0cea5c29455cecf40fdfd491c0eb3c6 $\0" as *const u8
        as *const ::core::ffi::c_char;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const E_NOTICE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 3 as ::core::ffi::c_long;
pub const ZEND_MM_CHUNK_SIZE: size_t = (2 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int = 4 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t = ZEND_MM_CHUNK_SIZE
    .wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
pub const ENOMEM: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
