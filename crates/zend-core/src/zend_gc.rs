// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
use php_zend_helpers::OffsetFromExt as _;
use crate::zend_compile::executor_globals;
use crate::zend_string::zend_string_init_interned;
use crate::zend_API::object_init_ex;
use crate::zend::zend_error;
use crate::zend_exceptions::zend_exception_set_previous;
use crate::zend_alloc::__zend_realloc;
use crate::zend_alloc::_erealloc;
use crate::zend_fibers::zend_ce_fiber;
use crate::zend_fibers::zend_fiber_resume;
use crate::zend_fibers::zend_fiber_start;
use crate::zend_fibers::zend_fiber_suspend;
use crate::zend_weakrefs::zend_weakmap_get_gc;
use php_zend_helpers::core_api::{zend_error_noreturn};
use php_zend_helpers::alloc::{__zend_malloc, _emalloc, _emalloc_1024, _emalloc_112, _emalloc_128, _emalloc_1280, _emalloc_1536, _emalloc_16, _emalloc_160, _emalloc_1792, _emalloc_192, _emalloc_2048, _emalloc_224, _emalloc_24, _emalloc_256, _emalloc_2560, _emalloc_3072, _emalloc_32, _emalloc_320, _emalloc_384, _emalloc_40, _emalloc_448, _emalloc_48, _emalloc_512, _emalloc_56, _emalloc_64, _emalloc_640, _emalloc_768, _emalloc_8, _emalloc_80, _emalloc_896, _emalloc_96, _emalloc_huge, _emalloc_large};
use php_zend_helpers::sys::{free, strlen};
use crate::zend_alloc::_efree;
use crate::zend_hash::zend_hash_destroy;
use crate::zend_objects::zend_objects_destroy_object;
use crate::zend_variables::rc_dtor_func;
use crate::zend_weakrefs::zend_weakmap_get_key_entry_gc;
use crate::zend_weakrefs::zend_weakmap_get_entry_gc;
use crate::zend_weakrefs::zend_weakmap_get_object_key_entry_gc;
use crate::zend_weakrefs::zend_weakmap_get_object_entry_gc;
pub type _zend_ini_entry = php_zend_layout::ZendIniEntry<zend_string>;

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
pub type _zend_fiber_stack = php_zend_layout::ZendFiberStack;

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
pub type _zend_strtod_bigint = php_zend_layout::ZendStrtodBigint;


pub type size_t = usize;
pub type __uint8_t = u8;
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __uint64_t = u64;
pub type __time_t = ::core::ffi::c_long;
pub type __clockid_t = ::core::ffi::c_int;
pub type __syscall_slong_t = ::core::ffi::c_long;
pub type clockid_t = __clockid_t;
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
pub type zend_atomic_bool_s = php_zend_layout::ZendAtomicBool;
pub type zend_atomic_bool = zend_atomic_bool_s;
pub type ZEND_RESULT_CODE = ::core::ffi::c_int;
pub const FAILURE: ZEND_RESULT_CODE = -1;
pub const SUCCESS: ZEND_RESULT_CODE = 0;
pub type zend_result = ZEND_RESULT_CODE;
pub type _zend_object_handlers = php_zend_layout::NominalHandlers;
pub type zend_object_get_properties_for_t = php_zend_layout::ZendObjectGetPropertiesForT<zend_object, zend_array>;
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
pub type zend_object_compare_t = php_zend_layout::ZendObjectCompareT<zval>;
pub type zend_object_do_operation_t = php_zend_layout::ZendObjectDoOperationT<zval>;
pub type zend_object_get_gc_t = php_zend_layout::NominalObjectGetGc;
pub type zend_object_get_closure_t = php_zend_layout::NominalObjectGetClosure;
pub type zend_object_get_debug_info_t = php_zend_layout::ZendObjectGetDebugInfoT<zend_object, HashTable>;
pub type zend_object_count_elements_t = php_zend_layout::ZendObjectCountElementsT<zend_object>;
pub type zend_object_cast_t = php_zend_layout::ZendObjectCastT<zend_object, zval>;
pub type zend_object_get_class_name_t = php_zend_layout::ZendObjectGetClassNameT<zend_object, zend_string>;
pub type zend_object_get_constructor_t = php_zend_layout::ZendObjectGetConstructorT<zend_object, zend_function>;
pub type zend_object_get_method_t = php_zend_layout::NominalObjectGetMethod;
pub type zend_object_get_properties_t = php_zend_layout::ZendObjectGetPropertiesT<zend_object, HashTable>;
pub type zend_object_unset_dimension_t = php_zend_layout::ZendObjectUnsetDimensionT<zend_object, zval>;
pub type zend_object_has_dimension_t = php_zend_layout::NominalObjectHasDimension;
pub type zend_object_unset_property_t = php_zend_layout::NominalObjectUnsetProperty;
pub type zend_object_has_property_t = php_zend_layout::NominalObjectHasProperty;
pub type zend_object_get_property_ptr_ptr_t = php_zend_layout::NominalObjectGetPropertyPtrPtr;
pub type zend_object_write_dimension_t = php_zend_layout::ZendObjectWriteDimensionT<zend_object, zval>;
pub type zend_object_read_dimension_t = php_zend_layout::NominalObjectReadDimension;
pub type zend_object_write_property_t = php_zend_layout::NominalObjectWriteProperty;
pub type zend_object_read_property_t = php_zend_layout::NominalObjectReadProperty;
pub type zend_object_clone_obj_with_t = php_zend_layout::NominalObjectCloneObjWith;
pub type zend_object_clone_obj_t = php_zend_layout::ZendObjectCloneObjT<zend_object>;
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
pub type zend_hrtime_t = uint64_t;
pub type _zend_gc_status = php_zend_layout::ZendGcStatus<zend_hrtime_t>;
pub type zend_gc_status = _zend_gc_status;
pub type zend_gc_globals = _zend_gc_globals;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_gc_globals {
    pub buf: *mut gc_root_buffer,
    pub gc_enabled: bool,
    pub gc_active: bool,
    pub gc_protected: bool,
    pub gc_full: bool,
    pub unused: uint32_t,
    pub first_unused: uint32_t,
    pub gc_threshold: uint32_t,
    pub buf_size: uint32_t,
    pub num_roots: uint32_t,
    pub gc_runs: uint32_t,
    pub collected: uint32_t,
    pub activated_at: zend_hrtime_t,
    pub collector_time: zend_hrtime_t,
    pub dtor_time: zend_hrtime_t,
    pub free_time: zend_hrtime_t,
    pub dtor_idx: uint32_t,
    pub dtor_end: uint32_t,
    pub dtor_fiber: *mut zend_fiber,
    pub dtor_fiber_running: bool,
}
pub type zend_fiber = _zend_fiber;
pub type _zend_fiber = php_zend_layout::ZendFiberFull<zval, zend_execute_data, zend_object, zend_fiber_context, zend_fcall_info, zend_fcall_info_cache, zend_vm_stack>;
pub type zend_vm_stack = *mut _zend_vm_stack;
pub type _zend_vm_stack = php_zend_layout::ZendVmStack<zval>;
pub type zend_fcall_info_cache = _zend_fcall_info_cache;
pub type _zend_fcall_info_cache = php_zend_layout::ZendFcallInfoCache<zend_function, zend_class_entry, zend_object>;
pub type zend_fcall_info = _zend_fcall_info;
pub type _zend_fcall_info = php_zend_layout::ZendFcallInfo<zval, zend_object, HashTable>;
pub type zend_fiber_context = _zend_fiber_context;
pub type _zend_fiber_context = php_zend_layout::NominalZendFiberContext<zend_fiber_stack, zval, zend_execute_data>;
pub type zend_fiber_status = ::core::ffi::c_uint;
pub const ZEND_FIBER_STATUS_DEAD: zend_fiber_status = 3;
pub const ZEND_FIBER_STATUS_SUSPENDED: zend_fiber_status = 2;
pub const ZEND_FIBER_STATUS_RUNNING: zend_fiber_status = 1;
pub const ZEND_FIBER_STATUS_INIT: zend_fiber_status = 0;
pub type zend_fiber_stack = _zend_fiber_stack;
pub type zend_fiber_clean = php_zend_layout::ZendFiberClean<zend_fiber_context>;
pub type zend_fiber_coroutine = php_zend_layout::ZendFiberCoroutine<zend_fiber_transfer>;
pub type zend_fiber_transfer = _zend_fiber_transfer;
pub type _zend_fiber_transfer = php_zend_layout::ZendFiberTransfer<zval, zend_fiber_context>;
pub type gc_root_buffer = _gc_root_buffer;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _gc_root_buffer {
    pub ref_0: *mut zend_refcounted,
}
pub type zend_executor_globals = _zend_executor_globals;
pub type _zend_executor_globals = php_zend_layout::ZendExecutorGlobals<zval, zend_array, HashTable, _zend_execute_data, zend_class_entry, zend_object, zend_op, _zend_module_entry, zend_ini_entry, zend_string, zend_error_info, zend_fiber_context, zend_fiber, zend_function, zend_strtod_bigint>;
pub type zend_strtod_state = _zend_strtod_state;
pub type _zend_strtod_state = php_zend_layout::ZendStrtodState<zend_strtod_bigint>;
pub type zend_strtod_bigint = _zend_strtod_bigint;
pub type zend_call_stack = _zend_call_stack;
pub type _zend_call_stack = php_zend_layout::ZendCallStack;
pub type zend_get_gc_buffer = php_zend_layout::ZendGetGcBuffer<zval>;
pub type zend_lazy_objects_store = _zend_lazy_objects_store;
pub type _zend_lazy_objects_store = php_zend_layout::ZendLazyObjectsStore<HashTable>;
pub type zend_objects_store = _zend_objects_store;
pub type _zend_objects_store = php_zend_layout::ZendObjectsStore<zend_object>;
pub type zend_ini_entry = _zend_ini_entry;
pub type zend_error_handling_t = ::core::ffi::c_uint;
pub const EH_THROW: zend_error_handling_t = 1;
pub const EH_NORMAL: zend_error_handling_t = 0;
pub type zend_stack = _zend_stack;
pub type _zend_stack = php_zend_layout::ZendStack;
pub type sigjmp_buf = [__jmp_buf_tag; 1];
pub type __jmp_buf_tag = php_zend_layout::JmpBufTag;
pub type __jmp_buf = [::core::ffi::c_long; 8];
pub type gc_stack = _gc_stack;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _gc_stack {
    pub prev: *mut gc_stack,
    pub next: *mut gc_stack,
    pub data: [*mut zend_refcounted; 510],
}
pub const ZEND_FIBER_FLAG_DESTROYED: C2RustUnnamed_15 = 4;
pub type zend_string_init_interned_func_t = php_zend_layout::ZendStringInitInternedFuncT<zend_string>;
pub type C2RustUnnamed_15 = ::core::ffi::c_uint;
pub const ZEND_FIBER_FLAG_BAILOUT: C2RustUnnamed_15 = 2;
pub const ZEND_FIBER_FLAG_THREW: C2RustUnnamed_15 = 1;
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const IS_OBJECT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const IS_REFERENCE: ::core::ffi::c_int = 10 as ::core::ffi::c_int;
pub const IS_INDIRECT: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
use php_zend_helpers::zval_get_type;

pub const Z_TYPE_FLAGS_SHIFT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const Z_TYPE_INFO_EXTRA_SHIFT: ::core::ffi::c_int = 16 as ::core::ffi::c_int;
pub const GC_TYPE_MASK: ::core::ffi::c_int = 0xf as ::core::ffi::c_int;
pub const GC_FLAGS_MASK: ::core::ffi::c_int = 0x3f0 as ::core::ffi::c_int;
pub const GC_INFO_MASK: ::core::ffi::c_uint = 0xfffffc00 as ::core::ffi::c_uint;
pub const GC_FLAGS_SHIFT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const GC_INFO_SHIFT: ::core::ffi::c_int = 10 as ::core::ffi::c_int;
use php_zend_helpers::zval_gc_type;

use php_zend_helpers::zval_gc_flags;

#[inline(always)]
fn zval_gc_info(mut gc_type_info: uint32_t) -> uint32_t {
    return gc_type_info >> GC_INFO_SHIFT;
}
pub const GC_NOT_COLLECTABLE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int;
pub const GC_NULL: ::core::ffi::c_int = IS_NULL | GC_NOT_COLLECTABLE << GC_FLAGS_SHIFT;
pub const IS_TYPE_COLLECTABLE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const IS_OBJ_DESTRUCTOR_CALLED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int;
pub const IS_OBJ_FREE_CALLED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int;
use php_zend_helpers::zend_gc_refcount;

use php_zend_helpers::zend_gc_addref;

use php_zend_helpers::zend_gc_delref;

pub const ZEND_LIVE_TMPVAR: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZEND_LIVE_LOOP: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_LIVE_MASK: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const ZEND_ACC_PUBLIC: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const ZEND_INTERNAL_FUNCTION: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_HANDLE_EXCEPTION: ::core::ffi::c_int = 149 as ::core::ffi::c_int;
pub const ZEND_MM_OVERHEAD: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const GC_ADDRESS: ::core::ffi::c_uint = 0xfffff as ::core::ffi::c_uint;
pub const GC_COLOR: ::core::ffi::c_uint = 0x300000 as ::core::ffi::c_uint;
pub const GC_BITS: ::core::ffi::c_int = 0x3 as ::core::ffi::c_int;
pub const GC_ROOT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const GC_UNUSED: ::core::ffi::c_int = 0x1 as ::core::ffi::c_int;
pub const GC_GARBAGE: ::core::ffi::c_int = 0x2 as ::core::ffi::c_int;
pub const GC_DTOR_GARBAGE: ::core::ffi::c_int = 0x3 as ::core::ffi::c_int;
pub const GC_INVALID: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const GC_FIRST_ROOT: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const GC_DEFAULT_BUF_SIZE: ::core::ffi::c_int =
    16 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
pub const GC_BUF_GROW_STEP: ::core::ffi::c_int =
    128 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
pub const GC_MAX_UNCOMPRESSED: ::core::ffi::c_int =
    512 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
pub const GC_MAX_BUF_SIZE: ::core::ffi::c_int = 0x40000000 as ::core::ffi::c_int;
pub const GC_THRESHOLD_DEFAULT: ::core::ffi::c_int = 10000 as ::core::ffi::c_int + GC_FIRST_ROOT;
pub const GC_THRESHOLD_STEP: ::core::ffi::c_int = 10000 as ::core::ffi::c_int;
pub const GC_THRESHOLD_MAX: ::core::ffi::c_int = 1000000000 as ::core::ffi::c_int;
pub const GC_THRESHOLD_TRIGGER: ::core::ffi::c_int = 100 as ::core::ffi::c_int;
pub const GC_HAS_DESTRUCTORS: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const Z_FROM_WEAKMAP_KEY: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const Z_FROM_WEAKMAP: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub static gc_collect_cycles: php_zend_helpers::SyncCell<php_zend_layout::OptRustFn0<::core::ffi::c_int>> = php_zend_helpers::SyncCell::new(None);
static gc_globals: php_zend_helpers::SyncCell<zend_gc_globals> = php_zend_helpers::SyncCell::new(_zend_gc_globals {
    buf: ::core::ptr::null::<gc_root_buffer>() as *mut gc_root_buffer,
    gc_enabled: false,
    gc_active: false,
    gc_protected: false,
    gc_full: false,
    unused: 0,
    first_unused: 0,
    gc_threshold: 0,
    buf_size: 0,
    num_roots: 0,
    gc_runs: 0,
    collected: 0,
    activated_at: 0,
    collector_time: 0,
    dtor_time: 0,
    free_time: 0,
    dtor_idx: 0,
    dtor_end: 0,
    dtor_fiber: ::core::ptr::null::<zend_fiber>() as *mut zend_fiber,
    dtor_fiber_running: false,
});
pub const GC_STACK_SEGMENT_SIZE: usize = ((4096 as ::core::ffi::c_int - ZEND_MM_OVERHEAD) as usize)
    .wrapping_div(::core::mem::size_of::<*mut ::core::ffi::c_void>() as usize)
    .wrapping_sub(2 as usize);
#[inline(never)]
fn gc_stack_next(mut stack: *mut gc_stack) -> *mut gc_stack {
    {
    if crate::zend_type_core::ptr_is_absent(php_zend_helpers::ptr_mut_c(stack).next.is_null()) {
        let mut segment: *mut gc_stack = (if false {
            if ::core::mem::size_of::<gc_stack>() as usize <= 8 as usize {
                _emalloc_8()
            } else if ::core::mem::size_of::<gc_stack>() as usize <= 16 as usize {
                _emalloc_16()
            } else if ::core::mem::size_of::<gc_stack>() as usize <= 24 as usize {
                _emalloc_24()
            } else if ::core::mem::size_of::<gc_stack>() as usize <= 32 as usize {
                _emalloc_32()
            } else if ::core::mem::size_of::<gc_stack>() as usize <= 40 as usize {
                _emalloc_40()
            } else if ::core::mem::size_of::<gc_stack>() as usize <= 48 as usize {
                _emalloc_48()
            } else if ::core::mem::size_of::<gc_stack>() as usize <= 56 as usize {
                _emalloc_56()
            } else if ::core::mem::size_of::<gc_stack>() as usize <= 64 as usize {
                _emalloc_64()
            } else if ::core::mem::size_of::<gc_stack>() as usize <= 80 as usize {
                _emalloc_80()
            } else if ::core::mem::size_of::<gc_stack>() as usize <= 96 as usize {
                _emalloc_96()
            } else if ::core::mem::size_of::<gc_stack>() as usize <= 112 as usize {
                _emalloc_112()
            } else if ::core::mem::size_of::<gc_stack>() as usize <= 128 as usize {
                _emalloc_128()
            } else if ::core::mem::size_of::<gc_stack>() as usize <= 160 as usize {
                _emalloc_160()
            } else if ::core::mem::size_of::<gc_stack>() as usize <= 192 as usize {
                _emalloc_192()
            } else if ::core::mem::size_of::<gc_stack>() as usize <= 224 as usize {
                _emalloc_224()
            } else if ::core::mem::size_of::<gc_stack>() as usize <= 256 as usize {
                _emalloc_256()
            } else if ::core::mem::size_of::<gc_stack>() as usize <= 320 as usize {
                _emalloc_320()
            } else if ::core::mem::size_of::<gc_stack>() as usize <= 384 as usize {
                _emalloc_384()
            } else if ::core::mem::size_of::<gc_stack>() as usize <= 448 as usize {
                _emalloc_448()
            } else if ::core::mem::size_of::<gc_stack>() as usize <= 512 as usize {
                _emalloc_512()
            } else if ::core::mem::size_of::<gc_stack>() as usize <= 640 as usize {
                _emalloc_640()
            } else if ::core::mem::size_of::<gc_stack>() as usize <= 768 as usize {
                _emalloc_768()
            } else if ::core::mem::size_of::<gc_stack>() as usize <= 896 as usize {
                _emalloc_896()
            } else if ::core::mem::size_of::<gc_stack>() as usize <= 1024 as usize {
                _emalloc_1024()
            } else if ::core::mem::size_of::<gc_stack>() as usize <= 1280 as usize {
                _emalloc_1280()
            } else if ::core::mem::size_of::<gc_stack>() as usize <= 1536 as usize {
                _emalloc_1536()
            } else if ::core::mem::size_of::<gc_stack>() as usize <= 1792 as usize {
                _emalloc_1792()
            } else if ::core::mem::size_of::<gc_stack>() as usize <= 2048 as usize {
                _emalloc_2048()
            } else if ::core::mem::size_of::<gc_stack>() as usize <= 2560 as usize {
                _emalloc_2560()
            } else if ::core::mem::size_of::<gc_stack>() as usize <= 3072 as usize {
                _emalloc_3072()
            } else if ::core::mem::size_of::<gc_stack>() as usize <= ZEND_MM_MAX_LARGE_SIZE {
                _emalloc_large(::core::mem::size_of::<gc_stack>() as size_t)
            } else {
                _emalloc_huge(::core::mem::size_of::<gc_stack>() as size_t)
            }
        } else {
            _emalloc(::core::mem::size_of::<gc_stack>() as size_t)
        }) as *mut gc_stack;
        php_zend_helpers::ptr_mut_c(segment).prev = stack;
        php_zend_helpers::ptr_mut_c(segment).next = ::core::ptr::null_mut::<gc_stack>();
        php_zend_helpers::ptr_mut_c(stack).next = segment;
    }
    return php_zend_helpers::ptr_mut_c(stack).next;
    }
}
#[inline(always)]
fn gc_stack_push(
    mut stack: *mut *mut gc_stack,
    mut top: *mut size_t,
    mut ref_0: *mut zend_refcounted,
) {
    unsafe {
    if (*top
        == ((4096 as ::core::ffi::c_int - 0 as ::core::ffi::c_int) as usize)
            .wrapping_div(::core::mem::size_of::<*mut ::core::ffi::c_void>() as usize)
            .wrapping_sub(2 as usize))
    {
        *stack = gc_stack_next(*stack);
        *top = 0 as size_t;
    }
    let fresh3 = *top;
    *top = (*top).wrapping_add(1);
    (**stack).data[fresh3 as usize] = ref_0;
    }
}
#[inline(always)]
fn gc_stack_pop(
    mut stack: *mut *mut gc_stack,
    mut top: *mut size_t,
) -> *mut zend_refcounted {
    unsafe {
    if (*top == 0 as size_t) {
        if (**stack).prev.is_null() {
            return ::core::ptr::null_mut::<zend_refcounted>();
        } else {
            *stack = (**stack).prev;
            *top = GC_STACK_SEGMENT_SIZE.wrapping_sub(1 as usize) as size_t;
            return (**stack).data[GC_STACK_SEGMENT_SIZE.wrapping_sub(1 as usize) as usize];
        }
    } else {
        *top = (*top).wrapping_sub(1);
        return (**stack).data[*top as usize];
    };
    }
}
fn gc_stack_free(mut stack: *mut gc_stack) {
    unsafe {
    let mut p: *mut gc_stack = (*stack).next;
    while crate::zend_type_core::ptr_is_present(p.is_null()) {
        stack = (*p).next;
        _efree(p as *mut ::core::ffi::c_void);
        p = stack;
    }
    }
}
#[inline(always)]
fn gc_compress(mut idx: uint32_t) -> uint32_t {
    if (idx < (512 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as uint32_t)
    {
        return idx;
    }
    return idx.wrapping_rem(GC_MAX_UNCOMPRESSED as uint32_t) | GC_MAX_UNCOMPRESSED as uint32_t;
}
#[inline(always)]
fn gc_decompress(
    mut ref_0: *mut zend_refcounted,
    mut idx: uint32_t,
) -> *mut gc_root_buffer {
    let mut root: *mut gc_root_buffer = php_zend_helpers::ptr_mut(gc_globals.as_ptr()).buf.wrapping_offset(idx as isize);
    if ((php_zend_helpers::ptr_mut(root).ref_0 as uintptr_t & !(0x3 as ::core::ffi::c_int) as uintptr_t)
        as *mut ::core::ffi::c_void
        == ref_0 as *mut ::core::ffi::c_void)
    {
        return root;
    }
    loop {
        idx = idx.wrapping_add(GC_MAX_UNCOMPRESSED as uint32_t);
        root = php_zend_helpers::ptr_mut(gc_globals.as_ptr()).buf.wrapping_offset(idx as isize);
        if (php_zend_helpers::ptr_mut(root).ref_0 as uintptr_t & !GC_BITS as uintptr_t) as *mut ::core::ffi::c_void
            == ref_0 as *mut ::core::ffi::c_void
        {
            return root;
        }
    }
    }
#[inline(always)]
fn gc_fetch_unused() -> uint32_t {
    let mut idx: uint32_t = 0;
    let mut root: *mut gc_root_buffer = ::core::ptr::null_mut::<gc_root_buffer>();
    idx = php_zend_helpers::ptr_mut(gc_globals.as_ptr()).unused;
    root = php_zend_helpers::ptr_mut(gc_globals.as_ptr()).buf.wrapping_offset(idx as isize);
    php_zend_helpers::ptr_mut(gc_globals.as_ptr()).unused = (php_zend_helpers::ptr_mut(root).ref_0 as uintptr_t as uint32_t as usize)
        .wrapping_div(::core::mem::size_of::<*mut ::core::ffi::c_void>() as usize)
        as uint32_t;
    return idx;
    }
#[inline(always)]
fn gc_link_unused(mut root: *mut gc_root_buffer) {
    unsafe {
    (*root).ref_0 = (((*gc_globals.as_ptr()).unused as usize)
        .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_void>() as usize)
        | GC_UNUSED as usize) as uintptr_t as *mut ::core::ffi::c_void
        as *mut zend_refcounted;
    (*gc_globals.as_ptr()).unused = root.c_offset_from((*gc_globals.as_ptr()).buf) as ::core::ffi::c_long as uint32_t;
    }
}
#[inline(always)]
fn gc_fetch_next_unused() -> uint32_t {
    let mut idx: uint32_t = 0;
    idx = php_zend_helpers::ptr_mut(gc_globals.as_ptr()).first_unused;
    php_zend_helpers::ptr_mut(gc_globals.as_ptr()).first_unused = php_zend_helpers::ptr_mut(gc_globals.as_ptr()).first_unused.wrapping_add(1 as uint32_t);
    return idx;
    }
#[inline(always)]
fn gc_remove_from_roots(mut root: *mut gc_root_buffer) {
    gc_link_unused(root);
    php_zend_helpers::ptr_mut(gc_globals.as_ptr()).num_roots = php_zend_helpers::ptr_mut(gc_globals.as_ptr()).num_roots.wrapping_sub(1);
    }
fn root_buffer_dtor(mut gc_globals_0: *mut zend_gc_globals) {
    {
    if crate::zend_type_core::ptr_is_present(php_zend_helpers::ptr_mut_c(gc_globals_0).buf.is_null()) {
        php_zend_helpers::c_free(php_zend_helpers::ptr_mut_c(gc_globals_0).buf as *mut ::core::ffi::c_void);
        php_zend_helpers::ptr_mut_c(gc_globals_0).buf = ::core::ptr::null_mut::<gc_root_buffer>();
    }
    }
}
fn gc_globals_ctor_ex(mut gc_globals_0: *mut zend_gc_globals) {
    php_zend_helpers::ptr_mut(gc_globals_0).gc_enabled = false;
    php_zend_helpers::ptr_mut(gc_globals_0).gc_active = false;
    php_zend_helpers::ptr_mut(gc_globals_0).gc_protected = true;
    php_zend_helpers::ptr_mut(gc_globals_0).gc_full = false;
    php_zend_helpers::ptr_mut(gc_globals_0).buf = ::core::ptr::null_mut::<gc_root_buffer>();
    php_zend_helpers::ptr_mut(gc_globals_0).unused = GC_INVALID as uint32_t;
    php_zend_helpers::ptr_mut(gc_globals_0).first_unused = GC_INVALID as uint32_t;
    php_zend_helpers::ptr_mut(gc_globals_0).gc_threshold = GC_INVALID as uint32_t;
    php_zend_helpers::ptr_mut(gc_globals_0).buf_size = GC_INVALID as uint32_t;
    php_zend_helpers::ptr_mut(gc_globals_0).num_roots = 0 as uint32_t;
    php_zend_helpers::ptr_mut(gc_globals_0).gc_runs = 0 as uint32_t;
    php_zend_helpers::ptr_mut(gc_globals_0).collected = 0 as uint32_t;
    (php_zend_helpers::ptr_mut(gc_globals_0)).collector_time = 0 as zend_hrtime_t;
    (php_zend_helpers::ptr_mut(gc_globals_0)).dtor_time = 0 as zend_hrtime_t;
    (php_zend_helpers::ptr_mut(gc_globals_0)).free_time = 0 as zend_hrtime_t;
    (php_zend_helpers::ptr_mut(gc_globals_0)).activated_at = 0 as zend_hrtime_t;
    (php_zend_helpers::ptr_mut(gc_globals_0)).dtor_idx = GC_FIRST_ROOT as uint32_t;
    (php_zend_helpers::ptr_mut(gc_globals_0)).dtor_end = 0 as uint32_t;
    (php_zend_helpers::ptr_mut(gc_globals_0)).dtor_fiber = ::core::ptr::null_mut::<zend_fiber>();
    (php_zend_helpers::ptr_mut(gc_globals_0)).dtor_fiber_running = false_0 != 0;
    }
pub fn gc_globals_ctor() {
    gc_globals_ctor_ex(gc_globals.as_ptr());
    }
pub fn gc_globals_dtor() {
    root_buffer_dtor(gc_globals.as_ptr());
    }
pub fn gc_reset() {
    if crate::zend_type_core::ptr_is_present(php_zend_helpers::ptr_mut(gc_globals.as_ptr()).buf.is_null()) {
        php_zend_helpers::ptr_mut(gc_globals.as_ptr()).gc_active = false;
        php_zend_helpers::ptr_mut(gc_globals.as_ptr()).gc_protected = false;
        php_zend_helpers::ptr_mut(gc_globals.as_ptr()).gc_full = false;
        php_zend_helpers::ptr_mut(gc_globals.as_ptr()).unused = GC_INVALID as uint32_t;
        php_zend_helpers::ptr_mut(gc_globals.as_ptr()).first_unused = GC_FIRST_ROOT as uint32_t;
        php_zend_helpers::ptr_mut(gc_globals.as_ptr()).num_roots = 0 as uint32_t;
        php_zend_helpers::ptr_mut(gc_globals.as_ptr()).gc_runs = 0 as uint32_t;
        php_zend_helpers::ptr_mut(gc_globals.as_ptr()).collected = 0 as uint32_t;
        php_zend_helpers::ptr_mut(gc_globals.as_ptr()).collector_time = 0 as zend_hrtime_t;
        php_zend_helpers::ptr_mut(gc_globals.as_ptr()).dtor_time = 0 as zend_hrtime_t;
        php_zend_helpers::ptr_mut(gc_globals.as_ptr()).free_time = 0 as zend_hrtime_t;
        (php_zend_helpers::ptr_mut(gc_globals.as_ptr())).dtor_idx = GC_FIRST_ROOT as uint32_t;
        (php_zend_helpers::ptr_mut(gc_globals.as_ptr())).dtor_end = 0 as uint32_t;
        (php_zend_helpers::ptr_mut(gc_globals.as_ptr())).dtor_fiber = ::core::ptr::null_mut::<zend_fiber>();
        (php_zend_helpers::ptr_mut(gc_globals.as_ptr())).dtor_fiber_running = false_0 != 0;
    }
    (php_zend_helpers::ptr_mut(gc_globals.as_ptr())).activated_at = zend_hrtime();
    }
#[no_mangle]
pub extern "C" fn gc_enable(mut enable: bool) -> bool {
    unsafe {
    let mut old_enabled: bool = (*gc_globals.as_ptr()).gc_enabled;
    (*gc_globals.as_ptr()).gc_enabled = enable;
    if crate::zend_type_core::value_is_nonzero(enable as ::core::ffi::c_int) && !old_enabled && crate::zend_type_core::ptr_is_absent((*gc_globals.as_ptr()).buf.is_null()) {
        (*gc_globals.as_ptr()).buf = (if true {
            __zend_malloc(
                (::core::mem::size_of::<gc_root_buffer>() as size_t).wrapping_mul(
                    (16 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t,
                ),
            )
        } else if false {
            if (::core::mem::size_of::<gc_root_buffer>() as usize)
                .wrapping_mul((16 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as usize)
                <= 8 as usize
            {
                _emalloc_8()
            } else if (::core::mem::size_of::<gc_root_buffer>() as usize)
                .wrapping_mul((16 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as usize)
                <= 16 as usize
            {
                _emalloc_16()
            } else if (::core::mem::size_of::<gc_root_buffer>() as usize)
                .wrapping_mul((16 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as usize)
                <= 24 as usize
            {
                _emalloc_24()
            } else if (::core::mem::size_of::<gc_root_buffer>() as usize)
                .wrapping_mul((16 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as usize)
                <= 32 as usize
            {
                _emalloc_32()
            } else if (::core::mem::size_of::<gc_root_buffer>() as usize)
                .wrapping_mul((16 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as usize)
                <= 40 as usize
            {
                _emalloc_40()
            } else if (::core::mem::size_of::<gc_root_buffer>() as usize)
                .wrapping_mul((16 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as usize)
                <= 48 as usize
            {
                _emalloc_48()
            } else if (::core::mem::size_of::<gc_root_buffer>() as usize)
                .wrapping_mul((16 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as usize)
                <= 56 as usize
            {
                _emalloc_56()
            } else if (::core::mem::size_of::<gc_root_buffer>() as usize)
                .wrapping_mul((16 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as usize)
                <= 64 as usize
            {
                _emalloc_64()
            } else if (::core::mem::size_of::<gc_root_buffer>() as usize)
                .wrapping_mul((16 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as usize)
                <= 80 as usize
            {
                _emalloc_80()
            } else if (::core::mem::size_of::<gc_root_buffer>() as usize)
                .wrapping_mul((16 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as usize)
                <= 96 as usize
            {
                _emalloc_96()
            } else if (::core::mem::size_of::<gc_root_buffer>() as usize)
                .wrapping_mul((16 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as usize)
                <= 112 as usize
            {
                _emalloc_112()
            } else if (::core::mem::size_of::<gc_root_buffer>() as usize)
                .wrapping_mul((16 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as usize)
                <= 128 as usize
            {
                _emalloc_128()
            } else if (::core::mem::size_of::<gc_root_buffer>() as usize)
                .wrapping_mul((16 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as usize)
                <= 160 as usize
            {
                _emalloc_160()
            } else if (::core::mem::size_of::<gc_root_buffer>() as usize)
                .wrapping_mul((16 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as usize)
                <= 192 as usize
            {
                _emalloc_192()
            } else if (::core::mem::size_of::<gc_root_buffer>() as usize)
                .wrapping_mul((16 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as usize)
                <= 224 as usize
            {
                _emalloc_224()
            } else if (::core::mem::size_of::<gc_root_buffer>() as usize)
                .wrapping_mul((16 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as usize)
                <= 256 as usize
            {
                _emalloc_256()
            } else if (::core::mem::size_of::<gc_root_buffer>() as usize)
                .wrapping_mul((16 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as usize)
                <= 320 as usize
            {
                _emalloc_320()
            } else if (::core::mem::size_of::<gc_root_buffer>() as usize)
                .wrapping_mul((16 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as usize)
                <= 384 as usize
            {
                _emalloc_384()
            } else if (::core::mem::size_of::<gc_root_buffer>() as usize)
                .wrapping_mul((16 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as usize)
                <= 448 as usize
            {
                _emalloc_448()
            } else if (::core::mem::size_of::<gc_root_buffer>() as usize)
                .wrapping_mul((16 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as usize)
                <= 512 as usize
            {
                _emalloc_512()
            } else if (::core::mem::size_of::<gc_root_buffer>() as usize)
                .wrapping_mul((16 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as usize)
                <= 640 as usize
            {
                _emalloc_640()
            } else if (::core::mem::size_of::<gc_root_buffer>() as usize)
                .wrapping_mul((16 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as usize)
                <= 768 as usize
            {
                _emalloc_768()
            } else if (::core::mem::size_of::<gc_root_buffer>() as usize)
                .wrapping_mul((16 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as usize)
                <= 896 as usize
            {
                _emalloc_896()
            } else if (::core::mem::size_of::<gc_root_buffer>() as usize)
                .wrapping_mul((16 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as usize)
                <= 1024 as usize
            {
                _emalloc_1024()
            } else if (::core::mem::size_of::<gc_root_buffer>() as usize)
                .wrapping_mul((16 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as usize)
                <= 1280 as usize
            {
                _emalloc_1280()
            } else if (::core::mem::size_of::<gc_root_buffer>() as usize)
                .wrapping_mul((16 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as usize)
                <= 1536 as usize
            {
                _emalloc_1536()
            } else if (::core::mem::size_of::<gc_root_buffer>() as usize)
                .wrapping_mul((16 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as usize)
                <= 1792 as usize
            {
                _emalloc_1792()
            } else if (::core::mem::size_of::<gc_root_buffer>() as usize)
                .wrapping_mul((16 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as usize)
                <= 2048 as usize
            {
                _emalloc_2048()
            } else if (::core::mem::size_of::<gc_root_buffer>() as usize)
                .wrapping_mul((16 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as usize)
                <= 2560 as usize
            {
                _emalloc_2560()
            } else if (::core::mem::size_of::<gc_root_buffer>() as usize)
                .wrapping_mul((16 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as usize)
                <= 3072 as usize
            {
                _emalloc_3072()
            } else if (::core::mem::size_of::<gc_root_buffer>() as usize)
                .wrapping_mul((16 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as usize)
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(
                    (::core::mem::size_of::<gc_root_buffer>() as size_t).wrapping_mul(
                        (16 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t,
                    ),
                )
            } else {
                _emalloc_huge(
                    (::core::mem::size_of::<gc_root_buffer>() as size_t).wrapping_mul(
                        (16 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t,
                    ),
                )
            }
        } else {
            _emalloc(
                (::core::mem::size_of::<gc_root_buffer>() as size_t).wrapping_mul(
                    (16 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t,
                ),
            )
        }) as *mut gc_root_buffer;
        let ref mut fresh0 = (*(*gc_globals.as_ptr()).buf.offset(0 as ::core::ffi::c_int as isize)).ref_0;
        *fresh0 = ::core::ptr::null_mut::<zend_refcounted>();
        (*gc_globals.as_ptr()).buf_size = GC_DEFAULT_BUF_SIZE as uint32_t;
        (*gc_globals.as_ptr()).gc_threshold = GC_THRESHOLD_DEFAULT as uint32_t;
        gc_reset();
    }
    return old_enabled;
    }
}
#[no_mangle]
pub extern "C" fn gc_enabled() -> bool {
    return php_zend_helpers::ptr_ref(gc_globals.as_ptr()).gc_enabled;
}
pub fn gc_protect(mut protect: bool) -> bool {
    let mut old_protected: bool = php_zend_helpers::ptr_mut(gc_globals.as_ptr()).gc_protected;
    php_zend_helpers::ptr_mut(gc_globals.as_ptr()).gc_protected = protect;
    return old_protected;
    }
pub fn gc_protected() -> bool {
    return php_zend_helpers::ptr_ref(gc_globals.as_ptr()).gc_protected;
}
fn gc_grow_root_buffer() {
    unsafe {
    let mut new_size: size_t = 0;
    if (*gc_globals.as_ptr()).buf_size >= GC_MAX_BUF_SIZE as uint32_t {
        if !(*gc_globals.as_ptr()).gc_full {
            zend_error(
                E_WARNING,
                b"GC buffer overflow (GC disabled)\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            (*gc_globals.as_ptr()).gc_active = true;
            (*gc_globals.as_ptr()).gc_protected = true;
            (*gc_globals.as_ptr()).gc_full = true;
            return;
        }
    }
    if (*gc_globals.as_ptr()).buf_size < GC_BUF_GROW_STEP as uint32_t {
        new_size = (*gc_globals.as_ptr()).buf_size.wrapping_mul(2 as uint32_t) as size_t;
    } else {
        new_size = gc_globals.get()
            .buf_size
            .wrapping_add(GC_BUF_GROW_STEP as uint32_t) as size_t;
    }
    if new_size > GC_MAX_BUF_SIZE as size_t {
        new_size = GC_MAX_BUF_SIZE as size_t;
    }
    (*gc_globals.as_ptr()).buf = (if true {
        __zend_realloc(
            (*gc_globals.as_ptr()).buf as *mut ::core::ffi::c_void,
            (::core::mem::size_of::<gc_root_buffer>() as size_t).wrapping_mul(new_size),
        )
    } else {
        _erealloc(
            (*gc_globals.as_ptr()).buf as *mut ::core::ffi::c_void,
            (::core::mem::size_of::<gc_root_buffer>() as size_t).wrapping_mul(new_size),
        )
    }) as *mut gc_root_buffer;
    (*gc_globals.as_ptr()).buf_size = new_size as uint32_t;
    }
}
fn gc_adjust_threshold(mut count: ::core::ffi::c_int) {
    let mut new_threshold: uint32_t = 0;
    if count < GC_THRESHOLD_TRIGGER || php_zend_helpers::ptr_mut(gc_globals.as_ptr()).num_roots >= php_zend_helpers::ptr_mut(gc_globals.as_ptr()).gc_threshold {
        if php_zend_helpers::ptr_mut(gc_globals.as_ptr()).gc_threshold < GC_THRESHOLD_MAX as uint32_t {
            new_threshold = gc_globals.get()
                .gc_threshold
                .wrapping_add(GC_THRESHOLD_STEP as uint32_t);
            if new_threshold > GC_THRESHOLD_MAX as uint32_t {
                new_threshold = GC_THRESHOLD_MAX as uint32_t;
            }
            if new_threshold > php_zend_helpers::ptr_mut(gc_globals.as_ptr()).buf_size {
                gc_grow_root_buffer();
            }
            if new_threshold <= php_zend_helpers::ptr_mut(gc_globals.as_ptr()).buf_size {
                php_zend_helpers::ptr_mut(gc_globals.as_ptr()).gc_threshold = new_threshold;
            }
        }
    } else if php_zend_helpers::ptr_mut(gc_globals.as_ptr()).gc_threshold > GC_THRESHOLD_DEFAULT as uint32_t {
        new_threshold = gc_globals.get()
            .gc_threshold
            .wrapping_sub(GC_THRESHOLD_STEP as uint32_t);
        if new_threshold < GC_THRESHOLD_DEFAULT as uint32_t {
            new_threshold = GC_THRESHOLD_DEFAULT as uint32_t;
        }
        php_zend_helpers::ptr_mut(gc_globals.as_ptr()).gc_threshold = new_threshold;
    }
    }
#[inline(never)]
fn gc_possible_root_when_full(mut ref_0: *mut zend_refcounted) {
    unsafe {
    let mut idx: uint32_t = 0;
    let mut newRoot: *mut gc_root_buffer = ::core::ptr::null_mut::<gc_root_buffer>();
    if crate::zend_type_core::value_is_nonzero((*gc_globals.as_ptr()).gc_enabled as ::core::ffi::c_int) && !(*gc_globals.as_ptr()).gc_active {
        zend_gc_addref(&mut (*ref_0).gc);
        gc_adjust_threshold((*gc_collect_cycles.as_ptr()).expect("non-null function pointer")());
        if (zend_gc_delref(&mut (*ref_0).gc) == 0 as uint32_t) as ::core::ffi::c_int
            as ::core::ffi::c_long
            != 0
        {
            rc_dtor_func(ref_0);
            return;
        } else if (zval_gc_info((*ref_0).gc.u.type_info) != 0) as ::core::ffi::c_int
            as ::core::ffi::c_long
            != 0
        {
            return;
        }
    }
    if (*gc_globals.as_ptr()).unused != GC_INVALID as uint32_t {
        idx = gc_fetch_unused();
    } else if ((*gc_globals.as_ptr()).first_unused != (*gc_globals.as_ptr()).buf_size) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        idx = gc_fetch_next_unused();
    } else {
        gc_grow_root_buffer();
        if !((*gc_globals.as_ptr()).first_unused != (*gc_globals.as_ptr()).buf_size) as ::core::ffi::c_int
            as ::core::ffi::c_long
            != 0
        {
            return;
        }
        idx = gc_fetch_next_unused();
    }
    newRoot = (*gc_globals.as_ptr()).buf.offset(idx as isize);
    (*newRoot).ref_0 = ref_0;
    idx = gc_compress(idx);
    (*ref_0).gc.u.type_info = (*ref_0).gc.u.type_info & (GC_TYPE_MASK | GC_FLAGS_MASK) as uint32_t
        | (idx | 0x300000 as uint32_t) << GC_INFO_SHIFT;
    (*gc_globals.as_ptr()).num_roots = (*gc_globals.as_ptr()).num_roots.wrapping_add(1);
    }
}
#[no_mangle]
pub extern "C" fn gc_possible_root(mut ref_0: *mut zend_refcounted) {
    unsafe {
    let mut idx: uint32_t = 0;
    let mut newRoot: *mut gc_root_buffer = ::core::ptr::null_mut::<gc_root_buffer>();
    if (*gc_globals.as_ptr()).gc_protected {
        return;
    }
    if (crate::zend_type_core::value_is_nonzero((*gc_globals.as_ptr()).unused)) {
        idx = gc_fetch_unused();
    } else if ((*gc_globals.as_ptr()).first_unused < (*gc_globals.as_ptr()).gc_threshold) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        idx = gc_fetch_next_unused();
    } else {
        gc_possible_root_when_full(ref_0);
        return;
    }
    newRoot = (*gc_globals.as_ptr()).buf.offset(idx as isize);
    (*newRoot).ref_0 = ref_0;
    idx = gc_compress(idx);
    (*ref_0).gc.u.type_info = (*ref_0).gc.u.type_info & (GC_TYPE_MASK | GC_FLAGS_MASK) as uint32_t
        | (idx | 0x300000 as uint32_t) << GC_INFO_SHIFT;
    (*gc_globals.as_ptr()).num_roots = (*gc_globals.as_ptr()).num_roots.wrapping_add(1);
    }
}
fn gc_extra_root(mut ref_0: *mut zend_refcounted) {
    unsafe {
    let mut idx: uint32_t = 0;
    let mut newRoot: *mut gc_root_buffer = ::core::ptr::null_mut::<gc_root_buffer>();
    if (crate::zend_type_core::value_is_nonzero((*gc_globals.as_ptr()).unused)) {
        idx = gc_fetch_unused();
    } else if ((*gc_globals.as_ptr()).first_unused != (*gc_globals.as_ptr()).buf_size) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        idx = gc_fetch_next_unused();
    } else {
        gc_grow_root_buffer();
        if !((*gc_globals.as_ptr()).first_unused != (*gc_globals.as_ptr()).buf_size) as ::core::ffi::c_int
            as ::core::ffi::c_long
            != 0
        {
            return;
        }
        idx = gc_fetch_next_unused();
    }
    newRoot = (*gc_globals.as_ptr()).buf.offset(idx as isize);
    (*newRoot).ref_0 = ref_0;
    idx = gc_compress(idx);
    (*ref_0).gc.u.type_info = (*ref_0).gc.u.type_info & (GC_TYPE_MASK | GC_FLAGS_MASK) as uint32_t
        | (idx
            | ((*ref_0).gc.u.type_info & (0x300000 as uint32_t) << 10 as ::core::ffi::c_int)
                >> 10 as ::core::ffi::c_int)
            << GC_INFO_SHIFT;
    (*gc_globals.as_ptr()).num_roots = (*gc_globals.as_ptr()).num_roots.wrapping_add(1);
    }
}
#[inline(never)]
fn gc_remove_compressed(mut ref_0: *mut zend_refcounted, mut idx: uint32_t) {
    {
    let mut root: *mut gc_root_buffer = gc_decompress(ref_0, idx);
    gc_remove_from_roots(root);
    }
}
#[no_mangle]
pub extern "C" fn gc_remove_from_buffer(mut ref_0: *mut zend_refcounted) {
    unsafe {
    let mut root: *mut gc_root_buffer = ::core::ptr::null_mut::<gc_root_buffer>();
    let mut idx: uint32_t =
        ((*ref_0).gc.u.type_info & (GC_ADDRESS as uint32_t) << GC_INFO_SHIFT) >> GC_INFO_SHIFT;
    !((*ref_0).gc.u.type_info & (GC_COLOR as uint32_t) << GC_INFO_SHIFT
        == (0 as uint32_t) << GC_INFO_SHIFT);
    (*ref_0).gc.u.type_info = (*ref_0).gc.u.type_info & (GC_TYPE_MASK | GC_FLAGS_MASK) as uint32_t
        | ((0 as ::core::ffi::c_int) << GC_INFO_SHIFT) as uint32_t;
    if ((*gc_globals.as_ptr()).first_unused
        >= (512 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as uint32_t)
    {
        gc_remove_compressed(ref_0, idx);
        return;
    }
    root = (*gc_globals.as_ptr()).buf.offset(idx as isize);
    gc_remove_from_roots(root);
    }
}
fn gc_scan_black(mut ref_0: *mut zend_refcounted, mut stack: *mut gc_stack) {
    unsafe {
    let mut obj: *mut zend_object = ::core::ptr::null_mut::<zend_object>();
    let mut table: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut len: ::core::ffi::c_int = 0;
    let mut current_block: u64;
    let mut ht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut p: *mut Bucket = ::core::ptr::null_mut::<Bucket>();
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut n: uint32_t = 0;
    let mut _stack: *mut gc_stack = stack;
    let mut _top: size_t = 0 as size_t;
    '_tail_call: loop {
        if zval_gc_type((*ref_0).gc.u.type_info) as ::core::ffi::c_int == IS_OBJECT {
            obj = ref_0 as *mut zend_object;
            if (zval_gc_flags((*ref_0).gc.u.type_info)
                & ((1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int) as uint32_t
                == 0)
            {
                table = ::core::ptr::null_mut::<zval>();
                len = 0;
                if (zval_gc_flags((*obj).gc.u.type_info)
                    & ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int) as uint32_t
                    != 0)
                {
                    zend_weakmap_get_object_key_entry_gc(obj, &raw mut table, &raw mut len);
                    n = len as uint32_t;
                    zv = table;
                    while crate::zend_type_core::value_is_nonzero(n) {
                        let mut entry: *mut zval = (*zv).value.ptr as *mut zval;
                        let mut weakmap: *mut zval = zv.offset(1 as ::core::ffi::c_int as isize);
                        if (*entry).u1.type_info
                            & (IS_TYPE_COLLECTABLE << Z_TYPE_FLAGS_SHIFT) as uint32_t
                            != 0 as uint32_t
                        {
                            let mut _z: *mut zval = entry;
                            (*_z).u1.type_info = (*_z).u1.type_info
                                & !(Z_FROM_WEAKMAP_KEY << Z_TYPE_INFO_EXTRA_SHIFT) as uint32_t;
                            if (*(*weakmap).value.counted).gc.u.type_info
                                & (GC_COLOR as uint32_t) << GC_INFO_SHIFT
                                == (0x200000 as uint32_t) << GC_INFO_SHIFT
                            {
                                if ((*(*weakmap).value.counted).gc.u.type_info
                                    & (GC_ADDRESS as uint32_t) << GC_INFO_SHIFT)
                                    >> GC_INFO_SHIFT
                                    == 0
                                {
                                    gc_extra_root((*weakmap).value.counted);
                                }
                            } else if (*entry).u1.type_info
                                & (Z_FROM_WEAKMAP << Z_TYPE_INFO_EXTRA_SHIFT) as uint32_t
                                == 0
                            {
                                ref_0 = (*entry).value.counted;
                                zend_gc_addref(&mut (*ref_0).gc);
                                if !((*ref_0).gc.u.type_info
                                    & (GC_COLOR as uint32_t) << GC_INFO_SHIFT
                                    == (0 as uint32_t) << GC_INFO_SHIFT)
                                {
                                    (*ref_0).gc.u.type_info = ((*ref_0).gc.u.type_info
                                        as ::core::ffi::c_uint
                                        & !(GC_COLOR << GC_INFO_SHIFT))
                                        as uint32_t;
                                    gc_stack_push(&raw mut _stack, &raw mut _top, ref_0);
                                }
                            }
                        }
                        zv = zv.offset(2 as ::core::ffi::c_int as isize);
                        n = n.wrapping_sub(2 as uint32_t);
                    }
                }
                if ((*(*obj).handlers).get_gc
                    == Some(
                        zend_weakmap_get_gc
                           ,
                    ))
                {
                    zend_weakmap_get_key_entry_gc(obj, &raw mut table, &raw mut len);
                    n = len as uint32_t;
                    zv = table;
                    while crate::zend_type_core::value_is_nonzero(n) {
                        let mut key: *mut zval = zv;
                        let mut entry_0: *mut zval =
                            (*zv.offset(1 as ::core::ffi::c_int as isize)).value.ptr as *mut zval;
                        if (*entry_0).u1.type_info
                            & (IS_TYPE_COLLECTABLE << Z_TYPE_FLAGS_SHIFT) as uint32_t
                            != 0 as uint32_t
                        {
                            let mut _z_0: *mut zval = entry_0;
                            (*_z_0).u1.type_info = (*_z_0).u1.type_info
                                & !(Z_FROM_WEAKMAP << Z_TYPE_INFO_EXTRA_SHIFT) as uint32_t;
                            if (*(*key).value.counted).gc.u.type_info
                                & (GC_COLOR as uint32_t) << GC_INFO_SHIFT
                                == (0x200000 as uint32_t) << GC_INFO_SHIFT
                            {
                                if ((*(*key).value.counted).gc.u.type_info
                                    & (GC_ADDRESS as uint32_t) << GC_INFO_SHIFT)
                                    >> GC_INFO_SHIFT
                                    == 0
                                {
                                    gc_extra_root((*key).value.counted);
                                }
                            } else if (*entry_0).u1.type_info
                                & (Z_FROM_WEAKMAP_KEY << Z_TYPE_INFO_EXTRA_SHIFT) as uint32_t
                                == 0
                            {
                                ref_0 = (*entry_0).value.counted;
                                zend_gc_addref(&mut (*ref_0).gc);
                                if !((*ref_0).gc.u.type_info
                                    & (GC_COLOR as uint32_t) << GC_INFO_SHIFT
                                    == (0 as uint32_t) << GC_INFO_SHIFT)
                                {
                                    (*ref_0).gc.u.type_info = ((*ref_0).gc.u.type_info
                                        as ::core::ffi::c_uint
                                        & !(GC_COLOR << GC_INFO_SHIFT))
                                        as uint32_t;
                                    gc_stack_push(&raw mut _stack, &raw mut _top, ref_0);
                                }
                            }
                        }
                        zv = zv.offset(2 as ::core::ffi::c_int as isize);
                        n = n.wrapping_sub(2 as uint32_t);
                    }
                    current_block = 6552733771315600448;
                } else {
                    ht = (*(*obj).handlers)
                        .get_gc
                        .expect("non-null function pointer")(
                        obj, &raw mut table, &raw mut len
                    );
                    n = len as uint32_t;
                    zv = table;
                    if crate::zend_type_core::ptr_is_present(ht.is_null()) {
                        zend_gc_addref(&mut (*ht).gc);
                        if !((*ht).gc.u.type_info & (GC_COLOR as uint32_t) << GC_INFO_SHIFT
                            == (0 as uint32_t) << GC_INFO_SHIFT)
                        {
                            (*ht).gc.u.type_info = ((*ht).gc.u.type_info as ::core::ffi::c_uint
                                & !(GC_COLOR << GC_INFO_SHIFT))
                                as uint32_t;
                            while crate::zend_type_core::value_is_nonzero(n) {
                                if crate::zend_type_core::TypeFlags::new((*zv).u1.v.type_flags).is_collectable()
                                {
                                    ref_0 = (*zv).value.counted;
                                    zend_gc_addref(&mut (*ref_0).gc);
                                    if !((*ref_0).gc.u.type_info
                                        & (GC_COLOR as uint32_t) << GC_INFO_SHIFT
                                        == (0 as uint32_t) << GC_INFO_SHIFT)
                                    {
                                        (*ref_0).gc.u.type_info = ((*ref_0).gc.u.type_info
                                            as ::core::ffi::c_uint
                                            & !(GC_COLOR << GC_INFO_SHIFT))
                                            as uint32_t;
                                        gc_stack_push(&raw mut _stack, &raw mut _top, ref_0);
                                    }
                                }
                                zv = zv.offset(1);
                                n = n.wrapping_sub(1);
                            }
                            current_block = 8454236078890312632;
                        } else {
                            current_block = 993425571616822999;
                        }
                    } else {
                        current_block = 993425571616822999;
                    }
                }
            } else {
                current_block = 6552733771315600448;
            }
        } else if zval_gc_type((*ref_0).gc.u.type_info) as ::core::ffi::c_int == IS_ARRAY {
            ht = ref_0 as *mut zend_array as *mut HashTable;
            current_block = 8454236078890312632;
        } else if zval_gc_type((*ref_0).gc.u.type_info) as ::core::ffi::c_int == IS_REFERENCE {
            if (*(ref_0 as *mut zend_reference)).val.u1.v.type_flags as ::core::ffi::c_int & IS_TYPE_COLLECTABLE != 0 as ::core::ffi::c_int
            {
                ref_0 = (*(ref_0 as *mut zend_reference)).val.value.counted;
                zend_gc_addref(&mut (*ref_0).gc);
                if !((*ref_0).gc.u.type_info & (GC_COLOR as uint32_t) << GC_INFO_SHIFT
                    == (0 as uint32_t) << GC_INFO_SHIFT)
                {
                    (*ref_0).gc.u.type_info = ((*ref_0).gc.u.type_info as ::core::ffi::c_uint
                        & !(GC_COLOR << GC_INFO_SHIFT))
                        as uint32_t;
                    continue;
                } else {
                    current_block = 6552733771315600448;
                }
            } else {
                current_block = 6552733771315600448;
            }
        } else {
            current_block = 6552733771315600448;
        }
        match current_block {
            8454236078890312632 => {
                n = (*ht).nNumUsed;
                zv = (*ht).c2rust_unnamed.arPacked as *mut zval;
                if crate::zend_type_core::flags_any_set((*ht).u.flags, HASH_FLAG_PACKED as uint32_t) {
                    current_block = 993425571616822999;
                } else {
                    p = zv as *mut Bucket;
                    while crate::zend_type_core::value_is_nonzero(n) {
                        zv = &raw mut (*p).val as *mut zval;
                        if zval_get_type(zv) as ::core::ffi::c_int == IS_INDIRECT {
                            zv = (*zv).value.zv as *mut zval;
                        }
                        if crate::zend_type_core::TypeFlags::new((*zv).u1.v.type_flags).is_collectable()
                        {
                            ref_0 = (*zv).value.counted;
                            zend_gc_addref(&mut (*ref_0).gc);
                            if !((*ref_0).gc.u.type_info & (GC_COLOR as uint32_t) << GC_INFO_SHIFT
                                == (0 as uint32_t) << GC_INFO_SHIFT)
                            {
                                (*ref_0).gc.u.type_info = ((*ref_0).gc.u.type_info
                                    as ::core::ffi::c_uint
                                    & !(GC_COLOR << GC_INFO_SHIFT))
                                    as uint32_t;
                                p = p.offset(1);
                                loop {
                                    n = n.wrapping_sub(1);
                                    if !(crate::zend_type_core::value_is_nonzero(n)) {
                                        break;
                                    }
                                    zv = &raw mut (*p).val as *mut zval;
                                    if zval_get_type(zv) as ::core::ffi::c_int == IS_INDIRECT {
                                        zv = (*zv).value.zv as *mut zval;
                                    }
                                    if crate::zend_type_core::TypeFlags::new((*zv).u1.v.type_flags).is_collectable()
                                    {
                                        let mut ref_2: *mut zend_refcounted = (*zv).value.counted;
                                        zend_gc_addref(&mut (*ref_2).gc);
                                        if !((*ref_2).gc.u.type_info
                                            & (GC_COLOR as uint32_t) << GC_INFO_SHIFT
                                            == (0 as uint32_t) << GC_INFO_SHIFT)
                                        {
                                            (*ref_2).gc.u.type_info = ((*ref_2).gc.u.type_info
                                                as ::core::ffi::c_uint
                                                & !(GC_COLOR << GC_INFO_SHIFT))
                                                as uint32_t;
                                            gc_stack_push(&raw mut _stack, &raw mut _top, ref_2);
                                        }
                                    }
                                    p = p.offset(1);
                                }
                                continue '_tail_call;
                            }
                        }
                        p = p.offset(1);
                        n = n.wrapping_sub(1);
                    }
                    current_block = 6552733771315600448;
                }
            }
            _ => {}
        }
        loop {
            match current_block {
                6552733771315600448 => {
                    ref_0 = gc_stack_pop(&raw mut _stack, &raw mut _top);
                    if crate::zend_type_core::ptr_is_present(ref_0.is_null()) {
                        break;
                    } else {
                        break '_tail_call;
                    }
                }
                _ => {
                    if !(crate::zend_type_core::value_is_nonzero(n)) {
                        current_block = 6552733771315600448;
                        continue;
                    }
                    if crate::zend_type_core::TypeFlags::new((*zv).u1.v.type_flags).is_collectable()
                    {
                        ref_0 = (*zv).value.counted;
                        zend_gc_addref(&mut (*ref_0).gc);
                        if !((*ref_0).gc.u.type_info & (GC_COLOR as uint32_t) << GC_INFO_SHIFT
                            == (0 as uint32_t) << GC_INFO_SHIFT)
                        {
                            (*ref_0).gc.u.type_info = ((*ref_0).gc.u.type_info
                                as ::core::ffi::c_uint
                                & !(GC_COLOR << GC_INFO_SHIFT))
                                as uint32_t;
                            zv = zv.offset(1);
                            loop {
                                n = n.wrapping_sub(1);
                                if !(crate::zend_type_core::value_is_nonzero(n)) {
                                    break;
                                }
                                if crate::zend_type_core::TypeFlags::new((*zv).u1.v.type_flags).is_collectable()
                                {
                                    let mut ref_1: *mut zend_refcounted = (*zv).value.counted;
                                    zend_gc_addref(&mut (*ref_1).gc);
                                    if !((*ref_1).gc.u.type_info
                                        & (GC_COLOR as uint32_t) << GC_INFO_SHIFT
                                        == (0 as uint32_t) << GC_INFO_SHIFT)
                                    {
                                        (*ref_1).gc.u.type_info = ((*ref_1).gc.u.type_info
                                            as ::core::ffi::c_uint
                                            & !(GC_COLOR << GC_INFO_SHIFT))
                                            as uint32_t;
                                        gc_stack_push(&raw mut _stack, &raw mut _top, ref_1);
                                    }
                                }
                                zv = zv.offset(1);
                            }
                            break;
                        }
                    }
                    zv = zv.offset(1);
                    n = n.wrapping_sub(1);
                    current_block = 993425571616822999;
                }
            }
        }
    }
    }
}
fn gc_mark_grey(mut ref_0: *mut zend_refcounted, mut stack: *mut gc_stack) {
    unsafe {
    let mut obj: *mut zend_object = ::core::ptr::null_mut::<zend_object>();
    let mut table: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut len: ::core::ffi::c_int = 0;
    let mut current_block: u64;
    let mut ht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut p: *mut Bucket = ::core::ptr::null_mut::<Bucket>();
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut n: uint32_t = 0;
    let mut _stack: *mut gc_stack = stack;
    let mut _top: size_t = 0 as size_t;
    's_20: loop {
        if zval_gc_type((*ref_0).gc.u.type_info) as ::core::ffi::c_int == IS_OBJECT {
            obj = ref_0 as *mut zend_object;
            if (zval_gc_flags((*ref_0).gc.u.type_info)
                & ((1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int) as uint32_t
                == 0)
            {
                table = ::core::ptr::null_mut::<zval>();
                len = 0;
                if (zval_gc_flags((*obj).gc.u.type_info)
                    & ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int) as uint32_t
                    != 0)
                {
                    zend_weakmap_get_object_key_entry_gc(obj, &raw mut table, &raw mut len);
                    n = len as uint32_t;
                    zv = table;
                    while crate::zend_type_core::value_is_nonzero(n) {
                        let mut entry: *mut zval = (*zv).value.ptr as *mut zval;
                        let mut weakmap: *mut zval = zv.offset(1 as ::core::ffi::c_int as isize);
                        if crate::zend_type_core::TypeFlags::new((*entry).u1.v.type_flags).is_collectable()
                        {
                            let mut _z: *mut zval = entry;
                            (*_z).u1.type_info = (*_z).u1.type_info
                                | (Z_FROM_WEAKMAP_KEY << Z_TYPE_INFO_EXTRA_SHIFT) as uint32_t;
                            ref_0 = (*entry).value.counted;
                            if (*entry).u1.type_info
                                & (Z_FROM_WEAKMAP << Z_TYPE_INFO_EXTRA_SHIFT) as uint32_t
                                == 0
                            {
                                zend_gc_delref(&mut (*ref_0).gc);
                            }
                            if !((*ref_0).gc.u.type_info & (GC_COLOR as uint32_t) << GC_INFO_SHIFT
                                == (0x200000 as uint32_t) << GC_INFO_SHIFT)
                            {
                                (*ref_0).gc.u.type_info = (*ref_0).gc.u.type_info
                                    & !((GC_COLOR as uint32_t) << GC_INFO_SHIFT)
                                    | (0x200000 as uint32_t) << GC_INFO_SHIFT;
                                gc_stack_push(&raw mut _stack, &raw mut _top, ref_0);
                            }
                        }
                        zv = zv.offset(2 as ::core::ffi::c_int as isize);
                        n = n.wrapping_sub(2 as uint32_t);
                    }
                }
                if ((*(*obj).handlers).get_gc
                    == Some(
                        zend_weakmap_get_gc
                           ,
                    ))
                {
                    zend_weakmap_get_entry_gc(obj, &raw mut table, &raw mut len);
                    n = len as uint32_t;
                    zv = table;
                    while crate::zend_type_core::value_is_nonzero(n) {
                        let mut entry_0: *mut zval = (*zv).value.ptr as *mut zval;
                        if crate::zend_type_core::TypeFlags::new((*entry_0).u1.v.type_flags).is_collectable()
                        {
                            let mut _z_0: *mut zval = entry_0;
                            (*_z_0).u1.type_info = (*_z_0).u1.type_info
                                | (Z_FROM_WEAKMAP << Z_TYPE_INFO_EXTRA_SHIFT) as uint32_t;
                            ref_0 = (*entry_0).value.counted;
                            if (*entry_0).u1.type_info
                                & (Z_FROM_WEAKMAP_KEY << Z_TYPE_INFO_EXTRA_SHIFT) as uint32_t
                                == 0
                            {
                                zend_gc_delref(&mut (*ref_0).gc);
                            }
                            if !((*ref_0).gc.u.type_info & (GC_COLOR as uint32_t) << GC_INFO_SHIFT
                                == (0x200000 as uint32_t) << GC_INFO_SHIFT)
                            {
                                (*ref_0).gc.u.type_info = (*ref_0).gc.u.type_info
                                    & !((GC_COLOR as uint32_t) << GC_INFO_SHIFT)
                                    | (0x200000 as uint32_t) << GC_INFO_SHIFT;
                                gc_stack_push(&raw mut _stack, &raw mut _top, ref_0);
                            }
                        }
                        zv = zv.offset(1);
                        n = n.wrapping_sub(1);
                    }
                    current_block = 682285036536613779;
                } else {
                    ht = (*(*obj).handlers)
                        .get_gc
                        .expect("non-null function pointer")(
                        obj, &raw mut table, &raw mut len
                    );
                    n = len as uint32_t;
                    zv = table;
                    if crate::zend_type_core::ptr_is_present(ht.is_null()) {
                        zend_gc_delref(&mut (*ht).gc);
                        if !((*ht).gc.u.type_info & (GC_COLOR as uint32_t) << GC_INFO_SHIFT
                            == (0x200000 as uint32_t) << GC_INFO_SHIFT)
                        {
                            (*ht).gc.u.type_info = (*ht).gc.u.type_info
                                & !((GC_COLOR as uint32_t) << GC_INFO_SHIFT)
                                | (0x200000 as uint32_t) << GC_INFO_SHIFT;
                            while crate::zend_type_core::value_is_nonzero(n) {
                                if crate::zend_type_core::TypeFlags::new((*zv).u1.v.type_flags).is_collectable()
                                {
                                    ref_0 = (*zv).value.counted;
                                    zend_gc_delref(&mut (*ref_0).gc);
                                    if !((*ref_0).gc.u.type_info
                                        & (GC_COLOR as uint32_t) << GC_INFO_SHIFT
                                        == (0x200000 as uint32_t) << GC_INFO_SHIFT)
                                    {
                                        (*ref_0).gc.u.type_info = (*ref_0).gc.u.type_info
                                            & !((GC_COLOR as uint32_t) << GC_INFO_SHIFT)
                                            | (0x200000 as uint32_t) << GC_INFO_SHIFT;
                                        gc_stack_push(&raw mut _stack, &raw mut _top, ref_0);
                                    }
                                }
                                zv = zv.offset(1);
                                n = n.wrapping_sub(1);
                            }
                            current_block = 7760574910070014878;
                        } else {
                            current_block = 15462640364611497761;
                        }
                    } else {
                        current_block = 15462640364611497761;
                    }
                }
            } else {
                current_block = 682285036536613779;
            }
        } else if zval_gc_type((*ref_0).gc.u.type_info) as ::core::ffi::c_int == IS_ARRAY {
            ht = ref_0 as *mut zend_array as *mut HashTable;
            current_block = 7760574910070014878;
        } else if zval_gc_type((*ref_0).gc.u.type_info) as ::core::ffi::c_int == IS_REFERENCE {
            if (*(ref_0 as *mut zend_reference)).val.u1.v.type_flags as ::core::ffi::c_int & IS_TYPE_COLLECTABLE != 0 as ::core::ffi::c_int
            {
                ref_0 = (*(ref_0 as *mut zend_reference)).val.value.counted;
                zend_gc_delref(&mut (*ref_0).gc);
                if !((*ref_0).gc.u.type_info & (GC_COLOR as uint32_t) << GC_INFO_SHIFT
                    == (0x200000 as uint32_t) << GC_INFO_SHIFT)
                {
                    (*ref_0).gc.u.type_info = (*ref_0).gc.u.type_info
                        & !((GC_COLOR as uint32_t) << GC_INFO_SHIFT)
                        | (0x200000 as uint32_t) << GC_INFO_SHIFT;
                    continue;
                } else {
                    current_block = 682285036536613779;
                }
            } else {
                current_block = 682285036536613779;
            }
        } else {
            current_block = 682285036536613779;
        }
        match current_block {
            7760574910070014878 => {
                n = (*ht).nNumUsed;
                if crate::zend_type_core::flags_any_set((*ht).u.flags, HASH_FLAG_PACKED as uint32_t) {
                    zv = (*ht).c2rust_unnamed.arPacked as *mut zval;
                    current_block = 15462640364611497761;
                } else {
                    p = (*ht).c2rust_unnamed.arData;
                    while crate::zend_type_core::value_is_nonzero(n) {
                        zv = &raw mut (*p).val as *mut zval;
                        if zval_get_type(zv) as ::core::ffi::c_int == IS_INDIRECT {
                            zv = (*zv).value.zv as *mut zval;
                        }
                        if crate::zend_type_core::TypeFlags::new((*zv).u1.v.type_flags).is_collectable()
                        {
                            ref_0 = (*zv).value.counted;
                            zend_gc_delref(&mut (*ref_0).gc);
                            if !((*ref_0).gc.u.type_info & (GC_COLOR as uint32_t) << GC_INFO_SHIFT
                                == (0x200000 as uint32_t) << GC_INFO_SHIFT)
                            {
                                (*ref_0).gc.u.type_info = (*ref_0).gc.u.type_info
                                    & !((GC_COLOR as uint32_t) << GC_INFO_SHIFT)
                                    | (0x200000 as uint32_t) << GC_INFO_SHIFT;
                                p = p.offset(1);
                                loop {
                                    n = n.wrapping_sub(1);
                                    if !(crate::zend_type_core::value_is_nonzero(n)) {
                                        break;
                                    }
                                    zv = &raw mut (*p).val as *mut zval;
                                    if zval_get_type(zv) as ::core::ffi::c_int == IS_INDIRECT {
                                        zv = (*zv).value.zv as *mut zval;
                                    }
                                    if crate::zend_type_core::TypeFlags::new((*zv).u1.v.type_flags).is_collectable()
                                    {
                                        let mut ref_2: *mut zend_refcounted = (*zv).value.counted;
                                        zend_gc_delref(&mut (*ref_2).gc);
                                        if !((*ref_2).gc.u.type_info
                                            & (GC_COLOR as uint32_t) << GC_INFO_SHIFT
                                            == (0x200000 as uint32_t) << GC_INFO_SHIFT)
                                        {
                                            (*ref_2).gc.u.type_info = (*ref_2).gc.u.type_info
                                                & !((GC_COLOR as uint32_t) << GC_INFO_SHIFT)
                                                | (0x200000 as uint32_t) << GC_INFO_SHIFT;
                                            gc_stack_push(&raw mut _stack, &raw mut _top, ref_2);
                                        }
                                    }
                                    p = p.offset(1);
                                }
                                continue 's_20;
                            }
                        }
                        p = p.offset(1);
                        n = n.wrapping_sub(1);
                    }
                    current_block = 682285036536613779;
                }
            }
            _ => {}
        }
        loop {
            match current_block {
                682285036536613779 => {
                    ref_0 = gc_stack_pop(&raw mut _stack, &raw mut _top);
                    if crate::zend_type_core::ptr_is_present(ref_0.is_null()) {
                        break;
                    } else {
                        break 's_20;
                    }
                }
                _ => {
                    if !(crate::zend_type_core::value_is_nonzero(n)) {
                        current_block = 682285036536613779;
                        continue;
                    }
                    if crate::zend_type_core::TypeFlags::new((*zv).u1.v.type_flags).is_collectable()
                    {
                        ref_0 = (*zv).value.counted;
                        zend_gc_delref(&mut (*ref_0).gc);
                        if !((*ref_0).gc.u.type_info & (GC_COLOR as uint32_t) << GC_INFO_SHIFT
                            == (0x200000 as uint32_t) << GC_INFO_SHIFT)
                        {
                            (*ref_0).gc.u.type_info = (*ref_0).gc.u.type_info
                                & !((GC_COLOR as uint32_t) << GC_INFO_SHIFT)
                                | (0x200000 as uint32_t) << GC_INFO_SHIFT;
                            zv = zv.offset(1);
                            loop {
                                n = n.wrapping_sub(1);
                                if !(crate::zend_type_core::value_is_nonzero(n)) {
                                    break;
                                }
                                if crate::zend_type_core::TypeFlags::new((*zv).u1.v.type_flags).is_collectable()
                                {
                                    let mut ref_1: *mut zend_refcounted = (*zv).value.counted;
                                    zend_gc_delref(&mut (*ref_1).gc);
                                    if !((*ref_1).gc.u.type_info
                                        & (GC_COLOR as uint32_t) << GC_INFO_SHIFT
                                        == (0x200000 as uint32_t) << GC_INFO_SHIFT)
                                    {
                                        (*ref_1).gc.u.type_info = (*ref_1).gc.u.type_info
                                            & !((GC_COLOR as uint32_t) << GC_INFO_SHIFT)
                                            | (0x200000 as uint32_t) << GC_INFO_SHIFT;
                                        gc_stack_push(&raw mut _stack, &raw mut _top, ref_1);
                                    }
                                }
                                zv = zv.offset(1);
                            }
                            break;
                        }
                    }
                    zv = zv.offset(1);
                    n = n.wrapping_sub(1);
                    current_block = 15462640364611497761;
                }
            }
        }
    }
    }
}
fn gc_compact() {
    unsafe {
    if (*gc_globals.as_ptr()).num_roots.wrapping_add(GC_FIRST_ROOT as uint32_t) != (*gc_globals.as_ptr()).first_unused {
        if crate::zend_type_core::value_is_nonzero((*gc_globals.as_ptr()).num_roots) {
            let mut free_0: *mut gc_root_buffer =
                (*gc_globals.as_ptr()).buf.offset(1 as ::core::ffi::c_int as isize);
            let mut scan: *mut gc_root_buffer = gc_globals.get()
                .buf
                .offset((*gc_globals.as_ptr()).first_unused.wrapping_sub(1 as uint32_t) as isize);
            let mut end: *mut gc_root_buffer = (*gc_globals.as_ptr()).buf.offset((*gc_globals.as_ptr()).num_roots as isize);
            let mut idx: uint32_t = 0;
            let mut p: *mut zend_refcounted = ::core::ptr::null_mut::<zend_refcounted>();
            while free_0 < scan {
                while !((*free_0).ref_0 as uintptr_t & GC_BITS as uintptr_t
                    == GC_UNUSED as uintptr_t)
                {
                    free_0 = free_0.offset(1);
                }
                while (*scan).ref_0 as uintptr_t & GC_BITS as uintptr_t == GC_UNUSED as uintptr_t {
                    scan = scan.offset(-1);
                }
                if !(scan > free_0) {
                    continue;
                }
                p = (*scan).ref_0;
                (*free_0).ref_0 = p;
                p = (p as uintptr_t & !GC_BITS as uintptr_t) as *mut ::core::ffi::c_void
                    as *mut zend_refcounted;
                idx = gc_compress(
                    free_0.c_offset_from((*gc_globals.as_ptr()).buf) as ::core::ffi::c_long as uint32_t
                );
                (*p).gc.u.type_info = (*p).gc.u.type_info
                    & (GC_TYPE_MASK | GC_FLAGS_MASK) as uint32_t
                    | (idx
                        | ((*p).gc.u.type_info
                            & (0x300000 as uint32_t) << 10 as ::core::ffi::c_int)
                            >> 10 as ::core::ffi::c_int)
                        << GC_INFO_SHIFT;
                free_0 = free_0.offset(1);
                scan = scan.offset(-1);
                if scan <= end {
                    break;
                }
            }
        }
        (*gc_globals.as_ptr()).unused = GC_INVALID as uint32_t;
        (*gc_globals.as_ptr()).first_unused = (*gc_globals.as_ptr()).num_roots.wrapping_add(GC_FIRST_ROOT as uint32_t);
    }
    }
}
fn gc_mark_roots(mut stack: *mut gc_stack) {
    unsafe {
    let mut current: *mut gc_root_buffer = ::core::ptr::null_mut::<gc_root_buffer>();
    let mut last: *mut gc_root_buffer = ::core::ptr::null_mut::<gc_root_buffer>();
    gc_compact();
    current = (*gc_globals.as_ptr()).buf.offset(1 as ::core::ffi::c_int as isize);
    last = (*gc_globals.as_ptr()).buf.offset((*gc_globals.as_ptr()).first_unused as isize);
    while current != last {
        if (*current).ref_0 as uintptr_t & GC_BITS as uintptr_t == GC_ROOT as uintptr_t {
            if (*(*current).ref_0).gc.u.type_info & (GC_COLOR as uint32_t) << GC_INFO_SHIFT
                == (0x300000 as uint32_t) << GC_INFO_SHIFT
            {
                (*(*current).ref_0).gc.u.type_info = (*(*current).ref_0).gc.u.type_info
                    & !((GC_COLOR as uint32_t) << GC_INFO_SHIFT)
                    | (0x200000 as uint32_t) << GC_INFO_SHIFT;
                gc_mark_grey((*current).ref_0, stack);
            }
        }
        current = current.offset(1);
    }
    }
}
fn gc_scan(mut ref_0: *mut zend_refcounted, mut stack: *mut gc_stack) {
    unsafe {
    let mut obj: *mut zend_object = ::core::ptr::null_mut::<zend_object>();
    let mut table: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut len: ::core::ffi::c_int = 0;
    let mut current_block: u64;
    let mut ht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut p: *mut Bucket = ::core::ptr::null_mut::<Bucket>();
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut n: uint32_t = 0;
    let mut _stack: *mut gc_stack = stack;
    let mut _top: size_t = 0 as size_t;
    '_tail_call: loop {
        if (*ref_0).gc.u.type_info & (GC_COLOR as uint32_t) << GC_INFO_SHIFT
            == (0x100000 as uint32_t) << GC_INFO_SHIFT
        {
            if zend_gc_refcount(&*(&(*ref_0).gc)) > 0 as uint32_t {
                if !((*ref_0).gc.u.type_info & (GC_COLOR as uint32_t) << GC_INFO_SHIFT
                    == (0 as uint32_t) << GC_INFO_SHIFT)
                {
                    (*ref_0).gc.u.type_info = ((*ref_0).gc.u.type_info as ::core::ffi::c_uint
                        & !(GC_COLOR << GC_INFO_SHIFT))
                        as uint32_t;
                    if crate::zend_type_core::ptr_is_absent((*_stack).next.is_null()) {
                        gc_stack_next(_stack);
                    }
                    (*(*_stack).next).prev = ::core::ptr::null_mut::<gc_stack>();
                    gc_scan_black(ref_0, (*_stack).next);
                    (*(*_stack).next).prev = _stack;
                }
            } else {
                if zval_gc_type((*ref_0).gc.u.type_info) as ::core::ffi::c_int == IS_OBJECT {
                    obj = ref_0 as *mut zend_object;
                    if (zval_gc_flags((*ref_0).gc.u.type_info)
                        & ((1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int) as uint32_t
                        == 0)
                    {
                        table = ::core::ptr::null_mut::<zval>();
                        len = 0;
                        if (zval_gc_flags((*obj).gc.u.type_info)
                            & ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int) as uint32_t
                            != 0) as ::core::ffi::c_int
                            as ::core::ffi::c_long
                            != 0
                        {
                            zend_weakmap_get_object_entry_gc(obj, &raw mut table, &raw mut len);
                            n = len as uint32_t;
                            zv = table;
                            while crate::zend_type_core::value_is_nonzero(n) {
                                let mut entry: *mut zval = (*zv).value.ptr as *mut zval;
                                if (*entry).u1.type_info
                                    & (IS_TYPE_COLLECTABLE << Z_TYPE_FLAGS_SHIFT) as uint32_t
                                    != 0 as uint32_t
                                {
                                    ref_0 = (*entry).value.counted;
                                    if (*ref_0).gc.u.type_info
                                        & (GC_COLOR as uint32_t) << GC_INFO_SHIFT
                                        == (0x200000 as uint32_t) << GC_INFO_SHIFT
                                    {
                                        (*ref_0).gc.u.type_info = (*ref_0).gc.u.type_info
                                            & !((GC_COLOR as uint32_t) << GC_INFO_SHIFT)
                                            | (0x100000 as uint32_t) << GC_INFO_SHIFT;
                                        gc_stack_push(&raw mut _stack, &raw mut _top, ref_0);
                                    }
                                }
                                zv = zv.offset(1);
                                n = n.wrapping_sub(1);
                            }
                        }
                        ht = (*(*obj).handlers)
                            .get_gc
                            .expect("non-null function pointer")(
                            obj, &raw mut table, &raw mut len
                        );
                        n = len as uint32_t;
                        zv = table;
                        if crate::zend_type_core::ptr_is_present(ht.is_null()) {
                            if (*ht).gc.u.type_info & (GC_COLOR as uint32_t) << GC_INFO_SHIFT
                                == (0x200000 as uint32_t) << GC_INFO_SHIFT
                            {
                                (*ht).gc.u.type_info = (*ht).gc.u.type_info
                                    & !((GC_COLOR as uint32_t) << GC_INFO_SHIFT)
                                    | (0x100000 as uint32_t) << GC_INFO_SHIFT;
                                gc_stack_push(
                                    &raw mut _stack,
                                    &raw mut _top,
                                    ht as *mut zend_refcounted,
                                );
                                while crate::zend_type_core::value_is_nonzero(n) {
                                    if crate::zend_type_core::TypeFlags::new((*zv).u1.v.type_flags).is_collectable()
                                    {
                                        ref_0 = (*zv).value.counted;
                                        if (*ref_0).gc.u.type_info
                                            & (GC_COLOR as uint32_t) << GC_INFO_SHIFT
                                            == (0x200000 as uint32_t) << GC_INFO_SHIFT
                                        {
                                            (*ref_0).gc.u.type_info = (*ref_0).gc.u.type_info
                                                & !((GC_COLOR as uint32_t) << GC_INFO_SHIFT)
                                                | (0x100000 as uint32_t) << GC_INFO_SHIFT;
                                            gc_stack_push(&raw mut _stack, &raw mut _top, ref_0);
                                        }
                                    }
                                    zv = zv.offset(1);
                                    n = n.wrapping_sub(1);
                                }
                                current_block = 14712076381794077510;
                            } else {
                                current_block = 9353995356876505083;
                            }
                        } else {
                            current_block = 9353995356876505083;
                        }
                    } else {
                        current_block = 12400209336519961529;
                    }
                } else if zval_gc_type((*ref_0).gc.u.type_info) as ::core::ffi::c_int == IS_ARRAY {
                    ht = ref_0 as *mut HashTable;
                    current_block = 14712076381794077510;
                } else if zval_gc_type((*ref_0).gc.u.type_info) as ::core::ffi::c_int
                    == IS_REFERENCE
                {
                    if (*(ref_0 as *mut zend_reference)).val.u1.v.type_flags as ::core::ffi::c_int & IS_TYPE_COLLECTABLE != 0 as ::core::ffi::c_int
                    {
                        ref_0 = (*(ref_0 as *mut zend_reference)).val.value.counted;
                        if (*ref_0).gc.u.type_info & (GC_COLOR as uint32_t) << GC_INFO_SHIFT
                            == (0x200000 as uint32_t) << GC_INFO_SHIFT
                        {
                            (*ref_0).gc.u.type_info = (*ref_0).gc.u.type_info
                                & !((GC_COLOR as uint32_t) << GC_INFO_SHIFT)
                                | (0x100000 as uint32_t) << GC_INFO_SHIFT;
                            continue;
                        } else {
                            current_block = 12400209336519961529;
                        }
                    } else {
                        current_block = 12400209336519961529;
                    }
                } else {
                    current_block = 12400209336519961529;
                }
                match current_block {
                    12400209336519961529 => {}
                    _ => {
                        match current_block {
                            14712076381794077510 => {
                                n = (*ht).nNumUsed;
                                if crate::zend_type_core::flags_any_set((*ht).u.flags, HASH_FLAG_PACKED as uint32_t) {
                                    zv = (*ht).c2rust_unnamed.arPacked as *mut zval;
                                    current_block = 9353995356876505083;
                                } else {
                                    p = (*ht).c2rust_unnamed.arData;
                                    while crate::zend_type_core::value_is_nonzero(n) {
                                        zv = &raw mut (*p).val as *mut zval;
                                        if zval_get_type(zv) as ::core::ffi::c_int == IS_INDIRECT {
                                            zv = (*zv).value.zv as *mut zval;
                                        }
                                        if crate::zend_type_core::TypeFlags::new((*zv).u1.v.type_flags).is_collectable()
                                        {
                                            ref_0 = (*zv).value.counted;
                                            if (*ref_0).gc.u.type_info
                                                & (GC_COLOR as uint32_t) << GC_INFO_SHIFT
                                                == (0x200000 as uint32_t) << GC_INFO_SHIFT
                                            {
                                                (*ref_0).gc.u.type_info = (*ref_0).gc.u.type_info
                                                    & !((GC_COLOR as uint32_t) << GC_INFO_SHIFT)
                                                    | (0x100000 as uint32_t) << GC_INFO_SHIFT;
                                                p = p.offset(1);
                                                loop {
                                                    n = n.wrapping_sub(1);
                                                    if !(crate::zend_type_core::value_is_nonzero(n)) {
                                                        break;
                                                    }
                                                    zv = &raw mut (*p).val as *mut zval;
                                                    if zval_get_type(zv) as ::core::ffi::c_int
                                                        == IS_INDIRECT
                                                    {
                                                        zv = (*zv).value.zv as *mut zval;
                                                    }
                                                    if crate::zend_type_core::TypeFlags::new((*zv).u1.v.type_flags).is_collectable()
                                                    {
                                                        let mut ref_2: *mut zend_refcounted =
                                                            (*zv).value.counted;
                                                        if (*ref_2).gc.u.type_info
                                                            & (GC_COLOR as uint32_t)
                                                                << GC_INFO_SHIFT
                                                            == (0x200000 as uint32_t)
                                                                << GC_INFO_SHIFT
                                                        {
                                                            (*ref_2).gc.u.type_info =
                                                                (*ref_2).gc.u.type_info
                                                                    & !((GC_COLOR as uint32_t)
                                                                        << GC_INFO_SHIFT)
                                                                    | (0x100000 as uint32_t)
                                                                        << GC_INFO_SHIFT;
                                                            gc_stack_push(
                                                                &raw mut _stack,
                                                                &raw mut _top,
                                                                ref_2,
                                                            );
                                                        }
                                                    }
                                                    p = p.offset(1);
                                                }
                                                continue '_tail_call;
                                            }
                                        }
                                        p = p.offset(1);
                                        n = n.wrapping_sub(1);
                                    }
                                    current_block = 12400209336519961529;
                                }
                            }
                            _ => {}
                        }
                        match current_block {
                            12400209336519961529 => {}
                            _ => {
                                while crate::zend_type_core::value_is_nonzero(n) {
                                    if crate::zend_type_core::TypeFlags::new((*zv).u1.v.type_flags).is_collectable()
                                    {
                                        ref_0 = (*zv).value.counted;
                                        if (*ref_0).gc.u.type_info
                                            & (GC_COLOR as uint32_t) << GC_INFO_SHIFT
                                            == (0x200000 as uint32_t) << GC_INFO_SHIFT
                                        {
                                            (*ref_0).gc.u.type_info = (*ref_0).gc.u.type_info
                                                & !((GC_COLOR as uint32_t) << GC_INFO_SHIFT)
                                                | (0x100000 as uint32_t) << GC_INFO_SHIFT;
                                            zv = zv.offset(1);
                                            loop {
                                                n = n.wrapping_sub(1);
                                                if !(crate::zend_type_core::value_is_nonzero(n)) {
                                                    break;
                                                }
                                                if crate::zend_type_core::TypeFlags::new((*zv).u1.v.type_flags).is_collectable()
                                                {
                                                    let mut ref_1: *mut zend_refcounted =
                                                        (*zv).value.counted;
                                                    if (*ref_1).gc.u.type_info
                                                        & (GC_COLOR as uint32_t) << GC_INFO_SHIFT
                                                        == (0x200000 as uint32_t) << GC_INFO_SHIFT
                                                    {
                                                        (*ref_1).gc.u.type_info =
                                                            (*ref_1).gc.u.type_info
                                                                & !((GC_COLOR as uint32_t)
                                                                    << GC_INFO_SHIFT)
                                                                | (0x100000 as uint32_t)
                                                                    << GC_INFO_SHIFT;
                                                        gc_stack_push(
                                                            &raw mut _stack,
                                                            &raw mut _top,
                                                            ref_1,
                                                        );
                                                    }
                                                }
                                                zv = zv.offset(1);
                                            }
                                            continue '_tail_call;
                                        }
                                    }
                                    zv = zv.offset(1);
                                    n = n.wrapping_sub(1);
                                }
                            }
                        }
                    }
                }
            }
        }
        ref_0 = gc_stack_pop(&raw mut _stack, &raw mut _top);
        if crate::zend_type_core::ptr_is_absent(ref_0.is_null()) {
            break;
        }
    }
    }
}
fn gc_scan_roots(mut stack: *mut gc_stack) {
    unsafe {
    let mut idx: uint32_t = 0;
    let mut end: uint32_t = 0;
    let mut current: *mut gc_root_buffer = ::core::ptr::null_mut::<gc_root_buffer>();
    idx = GC_FIRST_ROOT as uint32_t;
    end = (*gc_globals.as_ptr()).first_unused;
    while idx != end {
        current = (*gc_globals.as_ptr()).buf.offset(idx as isize);
        if (*current).ref_0 as uintptr_t & GC_BITS as uintptr_t == GC_ROOT as uintptr_t {
            if (*(*current).ref_0).gc.u.type_info & (GC_COLOR as uint32_t) << GC_INFO_SHIFT
                == (0x200000 as uint32_t) << GC_INFO_SHIFT
            {
                (*(*current).ref_0).gc.u.type_info = (*(*current).ref_0).gc.u.type_info
                    & !((GC_COLOR as uint32_t) << GC_INFO_SHIFT)
                    | (0x100000 as uint32_t) << GC_INFO_SHIFT;
                gc_scan((*current).ref_0, stack);
            }
        }
        idx = idx.wrapping_add(1);
    }
    while idx != (*gc_globals.as_ptr()).first_unused {
        current = (*gc_globals.as_ptr()).buf.offset(idx as isize);
        if (*current).ref_0 as uintptr_t & GC_BITS as uintptr_t == GC_ROOT as uintptr_t {
            if (*(*current).ref_0).gc.u.type_info & (GC_COLOR as uint32_t) << GC_INFO_SHIFT
                == (0x200000 as uint32_t) << GC_INFO_SHIFT
            {
                (*(*current).ref_0).gc.u.type_info = (*(*current).ref_0).gc.u.type_info
                    & !((GC_COLOR as uint32_t) << GC_INFO_SHIFT)
                    | (0x100000 as uint32_t) << GC_INFO_SHIFT;
                gc_scan((*current).ref_0, stack);
            }
        }
        idx = idx.wrapping_add(1);
    }
    }
}
fn gc_add_garbage(mut ref_0: *mut zend_refcounted) {
    unsafe {
    let mut idx: uint32_t = 0;
    let mut buf: *mut gc_root_buffer = ::core::ptr::null_mut::<gc_root_buffer>();
    if (*gc_globals.as_ptr()).unused != GC_INVALID as uint32_t {
        idx = gc_fetch_unused();
    } else if (*gc_globals.as_ptr()).first_unused != (*gc_globals.as_ptr()).buf_size {
        idx = gc_fetch_next_unused();
    } else {
        gc_grow_root_buffer();
        if !((*gc_globals.as_ptr()).first_unused != (*gc_globals.as_ptr()).buf_size) as ::core::ffi::c_int
            as ::core::ffi::c_long
            != 0
        {
            return;
        }
        idx = gc_fetch_next_unused();
    }
    buf = (*gc_globals.as_ptr()).buf.offset(idx as isize);
    (*buf).ref_0 = (ref_0 as uintptr_t | GC_GARBAGE as uintptr_t) as *mut ::core::ffi::c_void
        as *mut zend_refcounted;
    idx = gc_compress(idx);
    (*ref_0).gc.u.type_info = (*ref_0).gc.u.type_info & (GC_TYPE_MASK | GC_FLAGS_MASK) as uint32_t
        | (idx | 0 as uint32_t) << GC_INFO_SHIFT;
    (*gc_globals.as_ptr()).num_roots = (*gc_globals.as_ptr()).num_roots.wrapping_add(1);
    }
}
fn gc_collect_white(
    mut ref_0: *mut zend_refcounted,
    mut flags: *mut uint32_t,
    mut stack: *mut gc_stack,
) -> ::core::ffi::c_int {
    unsafe {
    let mut obj: *mut zend_object = ::core::ptr::null_mut::<zend_object>();
    let mut len: ::core::ffi::c_int = 0;
    let mut table: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut current_block: u64;
    let mut count: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut ht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut p: *mut Bucket = ::core::ptr::null_mut::<Bucket>();
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut n: uint32_t = 0;
    let mut _stack: *mut gc_stack = stack;
    let mut _top: size_t = 0 as size_t;
    '_tail_call: loop {
        if zval_gc_type((*ref_0).gc.u.type_info) as ::core::ffi::c_int != IS_REFERENCE {
            count += 1;
        }
        if zval_gc_type((*ref_0).gc.u.type_info) as ::core::ffi::c_int == IS_OBJECT {
            obj = ref_0 as *mut zend_object;
            if (zval_gc_flags((*ref_0).gc.u.type_info)
                & ((1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int) as uint32_t
                == 0)
            {
                len = 0;
                table = ::core::ptr::null_mut::<zval>();
                if zval_gc_info((*ref_0).gc.u.type_info) == 0 {
                    gc_add_garbage(ref_0);
                }
                if crate::zend_type_core::flags_are_clear(zval_gc_flags((*obj).gc.u.type_info), IS_OBJ_DESTRUCTOR_CALLED as uint32_t)
                    && ((*(*obj).handlers).dtor_obj
                        != Some(
                            zend_objects_destroy_object
                               ,
                        )
                        || !(*(*obj).ce).destructor.is_null())
                {
                    *flags |= GC_HAS_DESTRUCTORS as uint32_t;
                }
                if (zval_gc_flags((*obj).gc.u.type_info)
                    & ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int) as uint32_t
                    != 0)
                {
                    zend_weakmap_get_object_entry_gc(obj, &raw mut table, &raw mut len);
                    n = len as uint32_t;
                    zv = table;
                    while crate::zend_type_core::value_is_nonzero(n) {
                        let mut entry: *mut zval = (*zv).value.ptr as *mut zval;
                        if crate::zend_type_core::TypeFlags::new((*entry).u1.v.type_flags).is_collectable()
                            && (*entry).u1.type_info
                                & (Z_FROM_WEAKMAP_KEY << Z_TYPE_INFO_EXTRA_SHIFT) as uint32_t
                                != 0
                        {
                            let mut _z: *mut zval = entry;
                            (*_z).u1.type_info = (*_z).u1.type_info
                                & !(Z_FROM_WEAKMAP_KEY << Z_TYPE_INFO_EXTRA_SHIFT) as uint32_t;
                            let mut _z_0: *mut zval = entry;
                            (*_z_0).u1.type_info = (*_z_0).u1.type_info
                                & !(Z_FROM_WEAKMAP << Z_TYPE_INFO_EXTRA_SHIFT) as uint32_t;
                            ref_0 = (*entry).value.counted;
                            zend_gc_addref(&mut (*ref_0).gc);
                            if (*ref_0).gc.u.type_info & (GC_COLOR as uint32_t) << GC_INFO_SHIFT
                                == (0x100000 as uint32_t) << GC_INFO_SHIFT
                            {
                                (*ref_0).gc.u.type_info = ((*ref_0).gc.u.type_info
                                    as ::core::ffi::c_uint
                                    & !(GC_COLOR << GC_INFO_SHIFT))
                                    as uint32_t;
                                gc_stack_push(&raw mut _stack, &raw mut _top, ref_0);
                            }
                        }
                        zv = zv.offset(1);
                        n = n.wrapping_sub(1);
                    }
                }
                if ((*(*obj).handlers).get_gc
                    == Some(
                        zend_weakmap_get_gc
                           ,
                    ))
                {
                    zend_weakmap_get_entry_gc(obj, &raw mut table, &raw mut len);
                    n = len as uint32_t;
                    zv = table;
                    while crate::zend_type_core::value_is_nonzero(n) {
                        let mut entry_0: *mut zval = (*zv).value.ptr as *mut zval;
                        if crate::zend_type_core::TypeFlags::new((*entry_0).u1.v.type_flags).is_collectable()
                            && (*entry_0).u1.type_info
                                & (Z_FROM_WEAKMAP << Z_TYPE_INFO_EXTRA_SHIFT) as uint32_t
                                != 0
                        {
                            let mut _z_1: *mut zval = entry_0;
                            (*_z_1).u1.type_info = (*_z_1).u1.type_info
                                & !(Z_FROM_WEAKMAP_KEY << Z_TYPE_INFO_EXTRA_SHIFT) as uint32_t;
                            let mut _z_2: *mut zval = entry_0;
                            (*_z_2).u1.type_info = (*_z_2).u1.type_info
                                & !(Z_FROM_WEAKMAP << Z_TYPE_INFO_EXTRA_SHIFT) as uint32_t;
                            ref_0 = (*entry_0).value.counted;
                            zend_gc_addref(&mut (*ref_0).gc);
                            if (*ref_0).gc.u.type_info & (GC_COLOR as uint32_t) << GC_INFO_SHIFT
                                == (0x100000 as uint32_t) << GC_INFO_SHIFT
                            {
                                (*ref_0).gc.u.type_info = ((*ref_0).gc.u.type_info
                                    as ::core::ffi::c_uint
                                    & !(GC_COLOR << GC_INFO_SHIFT))
                                    as uint32_t;
                                gc_stack_push(&raw mut _stack, &raw mut _top, ref_0);
                            }
                        }
                        zv = zv.offset(1);
                        n = n.wrapping_sub(1);
                    }
                    current_block = 4336400920984000997;
                } else {
                    ht = (*(*obj).handlers)
                        .get_gc
                        .expect("non-null function pointer")(
                        obj, &raw mut table, &raw mut len
                    );
                    n = len as uint32_t;
                    zv = table;
                    if crate::zend_type_core::ptr_is_present(ht.is_null()) {
                        zend_gc_addref(&mut (*ht).gc);
                        if (*ht).gc.u.type_info & (GC_COLOR as uint32_t) << GC_INFO_SHIFT
                            == (0x100000 as uint32_t) << GC_INFO_SHIFT
                        {
                            (*ht).gc.u.type_info = ((*ht).gc.u.type_info as ::core::ffi::c_uint
                                & !(GC_COLOR << GC_INFO_SHIFT))
                                as uint32_t;
                            if zval_gc_info((*ht).gc.u.type_info) == 0 {
                                gc_add_garbage(ht as *mut zend_refcounted);
                            }
                            while crate::zend_type_core::value_is_nonzero(n) {
                                if crate::zend_type_core::TypeFlags::new((*zv).u1.v.type_flags).is_collectable()
                                {
                                    ref_0 = (*zv).value.counted;
                                    zend_gc_addref(&mut (*ref_0).gc);
                                    if (*ref_0).gc.u.type_info
                                        & (GC_COLOR as uint32_t) << GC_INFO_SHIFT
                                        == (0x100000 as uint32_t) << GC_INFO_SHIFT
                                    {
                                        (*ref_0).gc.u.type_info = ((*ref_0).gc.u.type_info
                                            as ::core::ffi::c_uint
                                            & !(GC_COLOR << GC_INFO_SHIFT))
                                            as uint32_t;
                                        gc_stack_push(&raw mut _stack, &raw mut _top, ref_0);
                                    }
                                }
                                zv = zv.offset(1);
                                n = n.wrapping_sub(1);
                            }
                            current_block = 11697225552146246054;
                        } else {
                            current_block = 9705665520141849625;
                        }
                    } else {
                        current_block = 9705665520141849625;
                    }
                }
            } else {
                current_block = 4336400920984000997;
            }
        } else if zval_gc_type((*ref_0).gc.u.type_info) as ::core::ffi::c_int == IS_ARRAY {
            if zval_gc_info((*ref_0).gc.u.type_info) == 0 {
                gc_add_garbage(ref_0);
            }
            ht = ref_0 as *mut zend_array as *mut HashTable;
            current_block = 11697225552146246054;
        } else if zval_gc_type((*ref_0).gc.u.type_info) as ::core::ffi::c_int == IS_REFERENCE {
            if (*(ref_0 as *mut zend_reference)).val.u1.v.type_flags as ::core::ffi::c_int & IS_TYPE_COLLECTABLE != 0 as ::core::ffi::c_int
            {
                ref_0 = (*(ref_0 as *mut zend_reference)).val.value.counted;
                zend_gc_addref(&mut (*ref_0).gc);
                if (*ref_0).gc.u.type_info & (GC_COLOR as uint32_t) << GC_INFO_SHIFT
                    == (0x100000 as uint32_t) << GC_INFO_SHIFT
                {
                    (*ref_0).gc.u.type_info = ((*ref_0).gc.u.type_info as ::core::ffi::c_uint
                        & !(GC_COLOR << GC_INFO_SHIFT))
                        as uint32_t;
                    continue;
                } else {
                    current_block = 4336400920984000997;
                }
            } else {
                current_block = 4336400920984000997;
            }
        } else {
            current_block = 4336400920984000997;
        }
        match current_block {
            11697225552146246054 => {
                n = (*ht).nNumUsed;
                if crate::zend_type_core::flags_any_set((*ht).u.flags, HASH_FLAG_PACKED as uint32_t) {
                    zv = (*ht).c2rust_unnamed.arPacked as *mut zval;
                    current_block = 9705665520141849625;
                } else {
                    p = (*ht).c2rust_unnamed.arData;
                    while crate::zend_type_core::value_is_nonzero(n) {
                        zv = &raw mut (*p).val as *mut zval;
                        if zval_get_type(zv) as ::core::ffi::c_int == IS_INDIRECT {
                            zv = (*zv).value.zv as *mut zval;
                        }
                        if crate::zend_type_core::TypeFlags::new((*zv).u1.v.type_flags).is_collectable()
                        {
                            ref_0 = (*zv).value.counted;
                            zend_gc_addref(&mut (*ref_0).gc);
                            if (*ref_0).gc.u.type_info & (GC_COLOR as uint32_t) << GC_INFO_SHIFT
                                == (0x100000 as uint32_t) << GC_INFO_SHIFT
                            {
                                (*ref_0).gc.u.type_info = ((*ref_0).gc.u.type_info
                                    as ::core::ffi::c_uint
                                    & !(GC_COLOR << GC_INFO_SHIFT))
                                    as uint32_t;
                                p = p.offset(1);
                                loop {
                                    n = n.wrapping_sub(1);
                                    if !(crate::zend_type_core::value_is_nonzero(n)) {
                                        break;
                                    }
                                    zv = &raw mut (*p).val as *mut zval;
                                    if zval_get_type(zv) as ::core::ffi::c_int == IS_INDIRECT {
                                        zv = (*zv).value.zv as *mut zval;
                                    }
                                    if crate::zend_type_core::TypeFlags::new((*zv).u1.v.type_flags).is_collectable()
                                    {
                                        let mut ref_2: *mut zend_refcounted = (*zv).value.counted;
                                        zend_gc_addref(&mut (*ref_2).gc);
                                        if (*ref_2).gc.u.type_info
                                            & (GC_COLOR as uint32_t) << GC_INFO_SHIFT
                                            == (0x100000 as uint32_t) << GC_INFO_SHIFT
                                        {
                                            (*ref_2).gc.u.type_info = ((*ref_2).gc.u.type_info
                                                as ::core::ffi::c_uint
                                                & !(GC_COLOR << GC_INFO_SHIFT))
                                                as uint32_t;
                                            gc_stack_push(&raw mut _stack, &raw mut _top, ref_2);
                                        }
                                    }
                                    p = p.offset(1);
                                }
                                continue '_tail_call;
                            }
                        }
                        p = p.offset(1);
                        n = n.wrapping_sub(1);
                    }
                    current_block = 4336400920984000997;
                }
            }
            _ => {}
        }
        loop {
            match current_block {
                4336400920984000997 => {
                    ref_0 = gc_stack_pop(&raw mut _stack, &raw mut _top);
                    if crate::zend_type_core::ptr_is_present(ref_0.is_null()) {
                        break;
                    } else {
                        break '_tail_call;
                    }
                }
                _ => {
                    if !(crate::zend_type_core::value_is_nonzero(n)) {
                        current_block = 4336400920984000997;
                        continue;
                    }
                    if crate::zend_type_core::TypeFlags::new((*zv).u1.v.type_flags).is_collectable()
                    {
                        ref_0 = (*zv).value.counted;
                        zend_gc_addref(&mut (*ref_0).gc);
                        if (*ref_0).gc.u.type_info & (GC_COLOR as uint32_t) << GC_INFO_SHIFT
                            == (0x100000 as uint32_t) << GC_INFO_SHIFT
                        {
                            (*ref_0).gc.u.type_info = ((*ref_0).gc.u.type_info
                                as ::core::ffi::c_uint
                                & !(GC_COLOR << GC_INFO_SHIFT))
                                as uint32_t;
                            zv = zv.offset(1);
                            loop {
                                n = n.wrapping_sub(1);
                                if !(crate::zend_type_core::value_is_nonzero(n)) {
                                    break;
                                }
                                if crate::zend_type_core::TypeFlags::new((*zv).u1.v.type_flags).is_collectable()
                                {
                                    let mut ref_1: *mut zend_refcounted = (*zv).value.counted;
                                    zend_gc_addref(&mut (*ref_1).gc);
                                    if (*ref_1).gc.u.type_info
                                        & (GC_COLOR as uint32_t) << GC_INFO_SHIFT
                                        == (0x100000 as uint32_t) << GC_INFO_SHIFT
                                    {
                                        (*ref_1).gc.u.type_info = ((*ref_1).gc.u.type_info
                                            as ::core::ffi::c_uint
                                            & !(GC_COLOR << GC_INFO_SHIFT))
                                            as uint32_t;
                                        gc_stack_push(&raw mut _stack, &raw mut _top, ref_1);
                                    }
                                }
                                zv = zv.offset(1);
                            }
                            break;
                        }
                    }
                    zv = zv.offset(1);
                    n = n.wrapping_sub(1);
                    current_block = 9705665520141849625;
                }
            }
        }
    }
    return count;
    }
}
fn gc_collect_roots(
    mut flags: *mut uint32_t,
    mut stack: *mut gc_stack,
) -> ::core::ffi::c_int {
    unsafe {
    let mut idx: uint32_t = 0;
    let mut end: uint32_t = 0;
    let mut ref_0: *mut zend_refcounted = ::core::ptr::null_mut::<zend_refcounted>();
    let mut count: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut current: *mut gc_root_buffer = (*gc_globals.as_ptr()).buf.offset(1 as ::core::ffi::c_int as isize);
    let mut last: *mut gc_root_buffer = (*gc_globals.as_ptr()).buf.offset((*gc_globals.as_ptr()).first_unused as isize);
    while current != last {
        if (*current).ref_0 as uintptr_t & GC_BITS as uintptr_t == GC_ROOT as uintptr_t {
            if (*(*current).ref_0).gc.u.type_info & (GC_COLOR as uint32_t) << GC_INFO_SHIFT
                == (0 as uint32_t) << GC_INFO_SHIFT
            {
                (*(*current).ref_0).gc.u.type_info = (*(*current).ref_0).gc.u.type_info
                    & (GC_TYPE_MASK | GC_FLAGS_MASK) as uint32_t
                    | ((0 as ::core::ffi::c_int) << GC_INFO_SHIFT) as uint32_t;
                gc_remove_from_roots(current);
            }
        }
        current = current.offset(1);
    }
    gc_compact();
    idx = GC_FIRST_ROOT as uint32_t;
    end = (*gc_globals.as_ptr()).first_unused;
    while idx != end {
        current = (*gc_globals.as_ptr()).buf.offset(idx as isize);
        ref_0 = (*current).ref_0;
        (*current).ref_0 = (ref_0 as uintptr_t | GC_GARBAGE as uintptr_t)
            as *mut ::core::ffi::c_void as *mut zend_refcounted;
        if (*ref_0).gc.u.type_info & (GC_COLOR as uint32_t) << GC_INFO_SHIFT
            == (0x100000 as uint32_t) << GC_INFO_SHIFT
        {
            (*ref_0).gc.u.type_info = ((*ref_0).gc.u.type_info as ::core::ffi::c_uint
                & !(GC_COLOR << GC_INFO_SHIFT)) as uint32_t;
            count += gc_collect_white(ref_0, flags, stack);
        }
        idx = idx.wrapping_add(1);
    }
    return count;
    }
}
fn gc_remove_nested_data_from_buffer(
    mut ref_0: *mut zend_refcounted,
    mut root: *mut gc_root_buffer,
    mut stack: *mut gc_stack,
) -> ::core::ffi::c_int {
    unsafe {
    let mut obj: *mut zend_object = ::core::ptr::null_mut::<zend_object>();
    let mut len: ::core::ffi::c_int = 0;
    let mut table: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut current_block: u64;
    let mut ht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut p: *mut Bucket = ::core::ptr::null_mut::<Bucket>();
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut n: uint32_t = 0;
    let mut count: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _stack: *mut gc_stack = stack;
    let mut _top: size_t = 0 as size_t;
    '_tail_call: loop {
        if crate::zend_type_core::ptr_is_present(root.is_null()) {
            root = ::core::ptr::null_mut::<gc_root_buffer>();
            count += 1;
            current_block = 15904375183555213903;
        } else if ((*ref_0).gc.u.type_info & (GC_ADDRESS as uint32_t) << GC_INFO_SHIFT)
            >> GC_INFO_SHIFT
            != 0 as uint32_t
            && (*ref_0).gc.u.type_info & (GC_COLOR as uint32_t) << GC_INFO_SHIFT
                == (0 as uint32_t) << GC_INFO_SHIFT
        {
            let mut _p: *mut zend_refcounted = ref_0;
            if crate::zend_type_core::flags_any_set((*_p).gc.u.type_info, GC_INFO_MASK as uint32_t) {
                gc_remove_from_buffer(_p);
            }
            count += 1;
            current_block = 15904375183555213903;
        } else if zval_gc_type((*ref_0).gc.u.type_info) as ::core::ffi::c_int == IS_REFERENCE {
            if (*(ref_0 as *mut zend_reference)).val.u1.v.type_flags as ::core::ffi::c_int & IS_TYPE_COLLECTABLE != 0 as ::core::ffi::c_int
            {
                ref_0 = (*(ref_0 as *mut zend_reference)).val.value.counted;
                continue;
            } else {
                current_block = 5025420249633243896;
            }
        } else {
            current_block = 5025420249633243896;
        }
        match current_block {
            15904375183555213903 => {
                if zval_gc_type((*ref_0).gc.u.type_info) as ::core::ffi::c_int == IS_OBJECT {
                    obj = ref_0 as *mut zend_object;
                    if (zval_gc_flags((*ref_0).gc.u.type_info)
                        & ((1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int) as uint32_t
                        == 0)
                    {
                        len = 0;
                        table = ::core::ptr::null_mut::<zval>();
                        if (zval_gc_flags((*obj).gc.u.type_info)
                            & ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int) as uint32_t
                            != 0) as ::core::ffi::c_int
                            as ::core::ffi::c_long
                            != 0
                        {
                            zend_weakmap_get_object_entry_gc(obj, &raw mut table, &raw mut len);
                            n = len as uint32_t;
                            zv = table;
                            while crate::zend_type_core::value_is_nonzero(n) {
                                let mut entry: *mut zval = (*zv).value.ptr as *mut zval;
                                if (*entry).u1.type_info
                                    & (IS_TYPE_COLLECTABLE << Z_TYPE_FLAGS_SHIFT) as uint32_t
                                    != 0 as uint32_t
                                {
                                    ref_0 = (*entry).value.counted;
                                    gc_stack_push(&raw mut _stack, &raw mut _top, ref_0);
                                }
                                zv = zv.offset(1);
                                n = n.wrapping_sub(1);
                            }
                        }
                        ht = (*(*obj).handlers)
                            .get_gc
                            .expect("non-null function pointer")(
                            obj, &raw mut table, &raw mut len
                        );
                        n = len as uint32_t;
                        zv = table;
                        if crate::zend_type_core::ptr_is_present(ht.is_null()) {
                            while crate::zend_type_core::value_is_nonzero(n) {
                                if crate::zend_type_core::TypeFlags::new((*zv).u1.v.type_flags).is_collectable()
                                {
                                    ref_0 = (*zv).value.counted;
                                    gc_stack_push(&raw mut _stack, &raw mut _top, ref_0);
                                }
                                zv = zv.offset(1);
                                n = n.wrapping_sub(1);
                            }
                            if ((*ht).gc.u.type_info & (GC_ADDRESS as uint32_t) << GC_INFO_SHIFT)
                                >> GC_INFO_SHIFT
                                != 0 as uint32_t
                                && (*ht).gc.u.type_info & (GC_COLOR as uint32_t) << GC_INFO_SHIFT
                                    == (0 as uint32_t) << GC_INFO_SHIFT
                            {
                                let mut _p_0: *mut zend_refcounted = ht as *mut zend_refcounted;
                                if crate::zend_type_core::flags_any_set((*_p_0).gc.u.type_info, GC_INFO_MASK as uint32_t) {
                                    gc_remove_from_buffer(_p_0);
                                }
                            }
                            current_block = 7217346984712062628;
                        } else {
                            current_block = 3689906465960840878;
                        }
                    } else {
                        current_block = 5025420249633243896;
                    }
                } else if zval_gc_type((*ref_0).gc.u.type_info) as ::core::ffi::c_int == IS_ARRAY {
                    ht = ref_0 as *mut zend_array as *mut HashTable;
                    current_block = 7217346984712062628;
                } else {
                    current_block = 5025420249633243896;
                }
                match current_block {
                    5025420249633243896 => {}
                    _ => {
                        match current_block {
                            7217346984712062628 => {
                                n = (*ht).nNumUsed;
                                if crate::zend_type_core::flags_any_set((*ht).u.flags, HASH_FLAG_PACKED as uint32_t) {
                                    zv = (*ht).c2rust_unnamed.arPacked as *mut zval;
                                    current_block = 3689906465960840878;
                                } else {
                                    p = (*ht).c2rust_unnamed.arData;
                                    while crate::zend_type_core::value_is_nonzero(n) {
                                        zv = &raw mut (*p).val as *mut zval;
                                        if zval_get_type(zv) as ::core::ffi::c_int == IS_INDIRECT {
                                            zv = (*zv).value.zv as *mut zval;
                                        }
                                        if crate::zend_type_core::TypeFlags::new((*zv).u1.v.type_flags).is_collectable()
                                        {
                                            ref_0 = (*zv).value.counted;
                                            p = p.offset(1);
                                            loop {
                                                n = n.wrapping_sub(1);
                                                if !(crate::zend_type_core::value_is_nonzero(n)) {
                                                    break;
                                                }
                                                zv = &raw mut (*p).val as *mut zval;
                                                if zval_get_type(zv) as ::core::ffi::c_int
                                                    == IS_INDIRECT
                                                {
                                                    zv = (*zv).value.zv as *mut zval;
                                                }
                                                if crate::zend_type_core::TypeFlags::new((*zv).u1.v.type_flags).is_collectable()
                                                {
                                                    let mut ref_2: *mut zend_refcounted =
                                                        (*zv).value.counted;
                                                    gc_stack_push(
                                                        &raw mut _stack,
                                                        &raw mut _top,
                                                        ref_2,
                                                    );
                                                }
                                                p = p.offset(1);
                                            }
                                            continue '_tail_call;
                                        } else {
                                            p = p.offset(1);
                                            n = n.wrapping_sub(1);
                                        }
                                    }
                                    current_block = 5025420249633243896;
                                }
                            }
                            _ => {}
                        }
                        match current_block {
                            5025420249633243896 => {}
                            _ => {
                                while crate::zend_type_core::value_is_nonzero(n) {
                                    if crate::zend_type_core::TypeFlags::new((*zv).u1.v.type_flags).is_collectable()
                                    {
                                        ref_0 = (*zv).value.counted;
                                        zv = zv.offset(1);
                                        loop {
                                            n = n.wrapping_sub(1);
                                            if !(crate::zend_type_core::value_is_nonzero(n)) {
                                                break;
                                            }
                                            if crate::zend_type_core::TypeFlags::new((*zv).u1.v.type_flags).is_collectable()
                                            {
                                                let mut ref_1: *mut zend_refcounted =
                                                    (*zv).value.counted;
                                                gc_stack_push(
                                                    &raw mut _stack,
                                                    &raw mut _top,
                                                    ref_1,
                                                );
                                            }
                                            zv = zv.offset(1);
                                        }
                                        continue '_tail_call;
                                    } else {
                                        zv = zv.offset(1);
                                        n = n.wrapping_sub(1);
                                    }
                                }
                            }
                        }
                    }
                }
            }
            _ => {}
        }
        ref_0 = gc_stack_pop(&raw mut _stack, &raw mut _top);
        if crate::zend_type_core::ptr_is_absent(ref_0.is_null()) {
            break;
        }
    }
    return count;
    }
}
fn gc_create_destructor_fiber_error() -> ! {
    {
    php_zend_helpers::c_zend_error_noreturn0(
        E_ERROR,
        b"Unable to create destructor fiber\0" as *const u8 as *const ::core::ffi::c_char,
    );
    }
}
fn gc_start_destructor_fiber_error() -> ! {
    {
    php_zend_helpers::c_zend_error_noreturn0(
        E_ERROR,
        b"Unable to start destructor fiber\0" as *const u8 as *const ::core::ffi::c_char,
    );
    }
}
#[inline(always)]
fn gc_call_destructors(
    mut idx: uint32_t,
    mut end: uint32_t,
    mut fiber: *mut zend_fiber,
) -> zend_result {
    unsafe {
    let mut current: *mut gc_root_buffer = ::core::ptr::null_mut::<gc_root_buffer>();
    let mut p: *mut zend_refcounted = ::core::ptr::null_mut::<zend_refcounted>();
    while idx != end {
        current = (*gc_globals.as_ptr()).buf.offset(idx as isize);
        if (*current).ref_0 as uintptr_t & GC_BITS as uintptr_t == GC_DTOR_GARBAGE as uintptr_t {
            p = ((*current).ref_0 as uintptr_t & !GC_BITS as uintptr_t) as *mut ::core::ffi::c_void
                as *mut zend_refcounted;
            (*current).ref_0 = p;
            if crate::zend_type_core::flags_are_clear(zval_gc_flags((*p).gc.u.type_info), IS_OBJ_DESTRUCTOR_CALLED as uint32_t) {
                if crate::zend_type_core::ptr_is_present(fiber.is_null()) {
                    (*gc_globals.as_ptr()).dtor_idx = idx;
                }
                let mut obj: *mut zend_object = p as *mut zend_object;
                (*obj).gc.u.type_info = crate::zend_type_core::TypeInfo::new((*obj).gc.u.type_info).with_bits_set(1 << 8).bits();
                zend_gc_addref(&mut (*obj).gc);
                (*(*obj).handlers)
                    .dtor_obj
                    .expect("non-null function pointer")(obj);
                zend_gc_delref(&mut (*obj).gc);
                if (crate::zend_type_core::ptr_is_present(fiber.is_null()) && (*gc_globals.as_ptr()).dtor_fiber != fiber) as ::core::ffi::c_int
                    as ::core::ffi::c_long
                    != 0
                {
                    gc_check_possible_root(&raw mut (*obj).gc as *mut zend_refcounted);
                    return FAILURE;
                }
            }
        }
        idx = idx.wrapping_add(1);
    }
    return SUCCESS;
    }
}
fn gc_create_destructor_fiber() -> *mut zend_fiber {
    {
    let mut zobj: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut fiber: *mut zend_fiber = ::core::ptr::null_mut::<zend_fiber>();
    if (object_init_ex(&raw mut zobj, zend_ce_fiber.get()) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int)
    {
        gc_create_destructor_fiber_error();
    }
    fiber = php_zend_helpers::ptr_read(&raw const zobj.value.obj) as *mut zend_fiber;
    php_zend_helpers::ptr_mut_c(fiber).fci.size = ::core::mem::size_of::<zend_fcall_info>() as usize as size_t;
    php_zend_helpers::ptr_mut_c(fiber).fci_cache.function_handler = gc_destructor_fiber.as_ptr() as *mut zend_function;
    php_zend_helpers::ptr_mut_c(gc_globals.as_ptr()).dtor_fiber = fiber;
    if (zend_fiber_start(fiber as *mut _, ::core::ptr::null_mut::<zval>()) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int)
    {
        gc_start_destructor_fiber_error();
    }
    return fiber;
    }
}
fn remember_prev_exception(mut prev_exception: *mut *mut zend_object) {
    unsafe {
    if crate::zend_type_core::ptr_is_present((*executor_globals.as_ptr()).exception.is_null()) {
        if crate::zend_type_core::ptr_is_present((*prev_exception).is_null()) {
            zend_exception_set_previous((*executor_globals.as_ptr()).exception, *prev_exception);
        }
        *prev_exception = (*executor_globals.as_ptr()).exception;
        (*executor_globals.as_ptr()).exception = ::core::ptr::null_mut::<zend_object>();
    }
    }
}
#[inline(never)]
fn gc_call_destructors_in_fiber(mut end: uint32_t) {
    unsafe {
    let mut fiber: *mut zend_fiber = (*gc_globals.as_ptr()).dtor_fiber;
    (*gc_globals.as_ptr()).dtor_idx = GC_FIRST_ROOT as uint32_t;
    (*gc_globals.as_ptr()).dtor_end = (*gc_globals.as_ptr()).first_unused;
    let mut exception: *mut zend_object = ::core::ptr::null_mut::<zend_object>();
    let mut opline_before_exception: *const zend_op = (*executor_globals.as_ptr()).opline_before_exception;
    remember_prev_exception(&raw mut exception);
    let mut old_exception: *mut zend_object = exception;
    if crate::zend_type_core::ptr_is_absent(fiber.is_null()) {
        fiber = gc_create_destructor_fiber();
    } else {
        zend_fiber_resume(
            fiber as *mut _,
            ::core::ptr::null_mut::<zval>(),
            ::core::ptr::null_mut::<zval>(),
        );
    }
    remember_prev_exception(&raw mut exception);
    while (*gc_globals.as_ptr()).dtor_fiber_running {
        (*gc_globals.as_ptr()).dtor_fiber = ::core::ptr::null_mut::<zend_fiber>();
        (*gc_globals.as_ptr()).dtor_idx = (*gc_globals.as_ptr()).dtor_idx.wrapping_add(1);
        zend_object_release(&raw mut (*fiber).std);
        remember_prev_exception(&raw mut exception);
        fiber = gc_create_destructor_fiber();
        remember_prev_exception(&raw mut exception);
    }
    (*executor_globals.as_ptr()).exception = exception;
    (*executor_globals.as_ptr()).opline_before_exception = opline_before_exception;
    if crate::zend_type_core::ptr_is_present(exception.is_null())
        && crate::zend_type_core::ptr_is_absent(old_exception.is_null())
        && crate::zend_type_core::ptr_is_present((*executor_globals.as_ptr()).current_execute_data.is_null())
        && crate::zend_type_core::ptr_is_present((*(*executor_globals.as_ptr()).current_execute_data).func.is_null())
        && (*(*(*executor_globals.as_ptr()).current_execute_data).func)
            .common
            .type_0 as ::core::ffi::c_int
            != ZEND_INTERNAL_FUNCTION
    {
        zend_rethrow_exception((*executor_globals.as_ptr()).current_execute_data as *mut zend_execute_data);
    }
    }
}
pub fn zend_gc_collect_cycles() -> ::core::ffi::c_int {
    unsafe {
    let mut total_count: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut should_rerun_gc: bool = false;
    let mut did_rerun_gc: bool = false;
    let mut start_time: zend_hrtime_t = zend_hrtime();
    if crate::zend_type_core::value_is_nonzero((*gc_globals.as_ptr()).num_roots) && !(*gc_globals.as_ptr()).gc_active {
        zend_gc_remove_root_tmpvars();
    }
    loop {
        if crate::zend_type_core::value_is_nonzero((*gc_globals.as_ptr()).num_roots) {
            let mut count: ::core::ffi::c_int = 0;
            let mut current: *mut gc_root_buffer = ::core::ptr::null_mut::<gc_root_buffer>();
            let mut last: *mut gc_root_buffer = ::core::ptr::null_mut::<gc_root_buffer>();
            let mut p: *mut zend_refcounted = ::core::ptr::null_mut::<zend_refcounted>();
            let mut gc_flags: uint32_t = 0 as uint32_t;
            let mut idx: uint32_t = 0;
            let mut end: uint32_t = 0;
            let mut stack: gc_stack = _gc_stack {
                prev: ::core::ptr::null_mut::<gc_stack>(),
                next: ::core::ptr::null_mut::<gc_stack>(),
                data: [::core::ptr::null_mut::<zend_refcounted>(); 510],
            };
            stack.prev = ::core::ptr::null_mut::<gc_stack>();
            stack.next = ::core::ptr::null_mut::<gc_stack>();
            if (*gc_globals.as_ptr()).gc_active {
                (*gc_globals.as_ptr()).collector_time = gc_globals.get()
                    .collector_time
                    .wrapping_add(zend_hrtime().wrapping_sub(start_time));
                return 0 as ::core::ffi::c_int;
            }
            (*gc_globals.as_ptr()).gc_runs = (*gc_globals.as_ptr()).gc_runs.wrapping_add(1);
            (*gc_globals.as_ptr()).gc_active = true;
            gc_mark_roots(&raw mut stack);
            gc_scan_roots(&raw mut stack);
            count = gc_collect_roots(&raw mut gc_flags, &raw mut stack);
            if crate::zend_type_core::value_is_zero((*gc_globals.as_ptr()).num_roots) {
                gc_stack_free(&raw mut stack);
                (*gc_globals.as_ptr()).gc_active = false;
                break;
            } else {
                end = (*gc_globals.as_ptr()).first_unused;
                if crate::zend_type_core::flags_any_set(gc_flags, GC_HAS_DESTRUCTORS as uint32_t) {
                    should_rerun_gc = true;
                    idx = GC_FIRST_ROOT as uint32_t;
                    current = (*gc_globals.as_ptr()).buf.offset(1 as ::core::ffi::c_int as isize);
                    while idx != end {
                        if (*current).ref_0 as uintptr_t & GC_BITS as uintptr_t
                            == GC_GARBAGE as uintptr_t
                        {
                            p = ((*current).ref_0 as uintptr_t & !GC_BITS as uintptr_t)
                                as *mut ::core::ffi::c_void
                                as *mut zend_refcounted;
                            if zval_gc_type((*p).gc.u.type_info) as ::core::ffi::c_int == IS_OBJECT
                                && crate::zend_type_core::flags_are_clear(zval_gc_flags((*p).gc.u.type_info), IS_OBJ_DESTRUCTOR_CALLED as uint32_t)
                            {
                                let mut obj: *mut zend_object = p as *mut zend_object;
                                if (*(*obj).handlers).dtor_obj
                                    != Some(
                                        zend_objects_destroy_object
                                           ,
                                    )
                                    || !(*(*obj).ce).destructor.is_null()
                                {
                                    (*current).ref_0 = (obj as uintptr_t
                                        | GC_DTOR_GARBAGE as uintptr_t)
                                        as *mut ::core::ffi::c_void
                                        as *mut zend_refcounted;
                                    (*obj).gc.u.type_info = (*obj).gc.u.type_info
                                        & !((GC_COLOR as uint32_t) << GC_INFO_SHIFT)
                                        | (0x300000 as uint32_t) << GC_INFO_SHIFT;
                                } else {
                                    (*obj).gc.u.type_info = crate::zend_type_core::TypeInfo::new((*obj).gc.u.type_info).with_bits_set(1 << 8).bits();
                                }
                            }
                        }
                        current = current.offset(1);
                        idx = idx.wrapping_add(1);
                    }
                    idx = GC_FIRST_ROOT as uint32_t;
                    current = (*gc_globals.as_ptr()).buf.offset(1 as ::core::ffi::c_int as isize);
                    while idx != end {
                        if (*current).ref_0 as uintptr_t & GC_BITS as uintptr_t
                            == GC_DTOR_GARBAGE as uintptr_t
                        {
                            p = ((*current).ref_0 as uintptr_t & !GC_BITS as uintptr_t)
                                as *mut ::core::ffi::c_void
                                as *mut zend_refcounted;
                            count -= gc_remove_nested_data_from_buffer(p, current, &raw mut stack);
                        }
                        current = current.offset(1);
                        idx = idx.wrapping_add(1);
                    }
                    let mut dtor_start_time: zend_hrtime_t = zend_hrtime();
                    if crate::zend_type_core::ptr_is_absent((*executor_globals.as_ptr()).active_fiber.is_null()) as ::core::ffi::c_int
                        as ::core::ffi::c_long
                        != 0
                    {
                        gc_call_destructors(
                            GC_FIRST_ROOT as uint32_t,
                            end,
                            ::core::ptr::null_mut::<zend_fiber>(),
                        );
                    } else {
                        gc_call_destructors_in_fiber(end);
                    }
                    (*gc_globals.as_ptr()).dtor_time = gc_globals.get()
                        .dtor_time
                        .wrapping_add(zend_hrtime().wrapping_sub(dtor_start_time));
                    if (*gc_globals.as_ptr()).gc_protected {
                        zend_get_gc_buffer_release();
                        (*gc_globals.as_ptr()).collector_time = gc_globals.get()
                            .collector_time
                            .wrapping_add(zend_hrtime().wrapping_sub(start_time));
                        return 0 as ::core::ffi::c_int;
                    }
                }
                gc_stack_free(&raw mut stack);
                let mut free_start_time: zend_hrtime_t = zend_hrtime();
                idx = GC_FIRST_ROOT as uint32_t;
                while idx != end {
                    current = (*gc_globals.as_ptr()).buf.offset(idx as isize);
                    if (*current).ref_0 as uintptr_t & GC_BITS as uintptr_t
                        == GC_GARBAGE as uintptr_t
                    {
                        p = ((*current).ref_0 as uintptr_t & !GC_BITS as uintptr_t)
                            as *mut ::core::ffi::c_void
                            as *mut zend_refcounted;
                        if zval_gc_type((*p).gc.u.type_info) as ::core::ffi::c_int == IS_OBJECT {
                            let mut obj_0: *mut zend_object = p as *mut zend_object;
                            let ref mut fresh1 = *executor_globals.get()
                                .objects_store
                                .object_buckets
                                .offset((*obj_0).handle as isize);
                            *fresh1 = (obj_0 as uintptr_t | OBJ_BUCKET_INVALID as uintptr_t)
                                as *mut zend_object;
                            (*obj_0).gc.u.type_info = GC_NULL as uint32_t
                                | (*obj_0).gc.u.type_info & !GC_TYPE_MASK as uint32_t;
                            (*current).ref_0 = ((obj_0 as *mut ::core::ffi::c_char)
                                .offset(-((*(*obj_0).handlers).offset as isize))
                                as uintptr_t
                                | GC_GARBAGE as uintptr_t)
                                as *mut ::core::ffi::c_void
                                as *mut zend_refcounted;
                            if crate::zend_type_core::flags_are_clear(zval_gc_flags((*obj_0).gc.u.type_info), IS_OBJ_FREE_CALLED as uint32_t)
                            {
                                (*obj_0).gc.u.type_info = crate::zend_type_core::TypeInfo::new((*obj_0).gc.u.type_info).with_bits_set(1 << 9).bits();
                                zend_gc_addref(&mut (*obj_0).gc);
                                (*(*obj_0).handlers)
                                    .free_obj
                                    .expect("non-null function pointer")(
                                    obj_0
                                );
                                zend_gc_delref(&mut (*obj_0).gc);
                            }
                            let ref mut fresh2 = *executor_globals.get()
                                .objects_store
                                .object_buckets
                                .offset((*obj_0).handle as isize);
                            *fresh2 = (((*executor_globals.as_ptr()).objects_store.free_list_head as uintptr_t)
                                << 1 as ::core::ffi::c_int
                                | OBJ_BUCKET_INVALID as uintptr_t)
                                as *mut zend_object;
                            (*executor_globals.as_ptr()).objects_store.free_list_head =
                                (*obj_0).handle as ::core::ffi::c_int;
                        } else if zval_gc_type((*p).gc.u.type_info) as ::core::ffi::c_int
                            == IS_ARRAY
                        {
                            let mut arr: *mut zend_array = p as *mut zend_array;
                            (*arr).gc.u.type_info = GC_NULL as uint32_t
                                | (*arr).gc.u.type_info & !GC_TYPE_MASK as uint32_t;
                            zend_hash_destroy(arr as *mut HashTable);
                        }
                    }
                    idx = idx.wrapping_add(1);
                }
                current = (*gc_globals.as_ptr()).buf.offset(1 as ::core::ffi::c_int as isize);
                last = (*gc_globals.as_ptr()).buf.offset(end as isize);
                while current != last {
                    if (*current).ref_0 as uintptr_t & GC_BITS as uintptr_t
                        == GC_GARBAGE as uintptr_t
                    {
                        p = ((*current).ref_0 as uintptr_t & !GC_BITS as uintptr_t)
                            as *mut ::core::ffi::c_void
                            as *mut zend_refcounted;
                        gc_link_unused(current);
                        (*gc_globals.as_ptr()).num_roots = (*gc_globals.as_ptr()).num_roots.wrapping_sub(1);
                        _efree(p as *mut ::core::ffi::c_void);
                    }
                    current = current.offset(1);
                }
                (*gc_globals.as_ptr()).free_time = gc_globals.get()
                    .free_time
                    .wrapping_add(zend_hrtime().wrapping_sub(free_start_time));
                (*gc_globals.as_ptr()).collected = (*gc_globals.as_ptr()).collected.wrapping_add(count as uint32_t);
                total_count += count;
                (*gc_globals.as_ptr()).gc_active = false;
            }
        }
        gc_compact();
        if !(crate::zend_type_core::value_is_nonzero(should_rerun_gc as ::core::ffi::c_int) && !did_rerun_gc) {
            break;
        }
        did_rerun_gc = true;
    }
    zend_get_gc_buffer_release();
    (*gc_globals.as_ptr()).gc_active = true;
    zend_gc_check_root_tmpvars();
    (*gc_globals.as_ptr()).gc_active = false;
    (*gc_globals.as_ptr()).collector_time = gc_globals.get()
        .collector_time
        .wrapping_add(zend_hrtime().wrapping_sub(start_time));
    return total_count;
    }
}
pub fn zend_gc_get_status(mut status: *mut zend_gc_status) {
    php_zend_helpers::ptr_mut(status).active = php_zend_helpers::ptr_mut(gc_globals.as_ptr()).gc_active;
    php_zend_helpers::ptr_mut(status).gc_protected = php_zend_helpers::ptr_mut(gc_globals.as_ptr()).gc_protected;
    php_zend_helpers::ptr_mut(status).full = php_zend_helpers::ptr_mut(gc_globals.as_ptr()).gc_full;
    php_zend_helpers::ptr_mut(status).runs = php_zend_helpers::ptr_mut(gc_globals.as_ptr()).gc_runs;
    php_zend_helpers::ptr_mut(status).collected = php_zend_helpers::ptr_mut(gc_globals.as_ptr()).collected;
    php_zend_helpers::ptr_mut(status).threshold = php_zend_helpers::ptr_mut(gc_globals.as_ptr()).gc_threshold;
    (php_zend_helpers::ptr_mut(status)).buf_size = (php_zend_helpers::ptr_mut(gc_globals.as_ptr())).buf_size;
    (php_zend_helpers::ptr_mut(status)).num_roots = (php_zend_helpers::ptr_mut(gc_globals.as_ptr())).num_roots;
    (php_zend_helpers::ptr_mut(status)).application_time = zend_hrtime().wrapping_sub((php_zend_helpers::ptr_mut(gc_globals.as_ptr())).activated_at);
    (php_zend_helpers::ptr_mut(status)).collector_time = (php_zend_helpers::ptr_mut(gc_globals.as_ptr())).collector_time;
    (php_zend_helpers::ptr_mut(status)).dtor_time = (php_zend_helpers::ptr_mut(gc_globals.as_ptr())).dtor_time;
    (php_zend_helpers::ptr_mut(status)).free_time = (php_zend_helpers::ptr_mut(gc_globals.as_ptr())).free_time;
    }
pub fn zend_get_gc_buffer_create() -> *mut zend_get_gc_buffer {
    unsafe {
    let mut gc_buffer: *mut zend_get_gc_buffer = &raw mut (*executor_globals.as_ptr()).get_gc_buffer;
    (*gc_buffer).cur = (*gc_buffer).start;
    return gc_buffer;
    }
}
#[no_mangle]
pub extern "C" fn zend_get_gc_buffer_grow(mut gc_buffer: *mut zend_get_gc_buffer) {
    unsafe {
    let mut old_capacity: size_t =
        (*gc_buffer).end.c_offset_from((*gc_buffer).start) as ::core::ffi::c_long as size_t;
    let mut new_capacity: size_t = if crate::zend_type_core::value_is_zero(old_capacity) {
        64 as size_t
    } else {
        old_capacity.wrapping_mul(2 as size_t)
    };
    (*gc_buffer).start = _erealloc(
        (*gc_buffer).start as *mut ::core::ffi::c_void,
        new_capacity.wrapping_mul(::core::mem::size_of::<zval>() as size_t),
    ) as *mut zval;
    (*gc_buffer).end = (*gc_buffer).start.offset(new_capacity as isize);
    (*gc_buffer).cur = (*gc_buffer).start.offset(old_capacity as isize);
    }
}
fn zend_get_gc_buffer_release() {
    unsafe {
    let mut gc_buffer: *mut zend_get_gc_buffer = &raw mut (*executor_globals.as_ptr()).get_gc_buffer;
    _efree((*gc_buffer).start as *mut ::core::ffi::c_void);
    (*gc_buffer).cur = ::core::ptr::null_mut::<zval>();
    (*gc_buffer).end = (*gc_buffer).cur;
    (*gc_buffer).start = (*gc_buffer).end;
    }
}
fn zend_gc_check_root_tmpvars() {
    unsafe {
    let mut ex: *mut zend_execute_data =
        (*executor_globals.as_ptr()).current_execute_data as *mut zend_execute_data;
    while crate::zend_type_core::ptr_is_present(ex.is_null()) {
        let mut func: *mut zend_function = (*ex).func;
        if !(crate::zend_type_core::ptr_is_absent(func.is_null()) || !((*func).type_0 as ::core::ffi::c_int != ZEND_INTERNAL_FUNCTION)) {
            // Round 506: when a GC destructor threw, the frame's
            // opline is ZEND_HANDLE_EXCEPTION and the live ranges
            // must be evaluated at opline_before_exception
            // (Zend/zend_gc.c zend_gc_check_root_tmpvars /
            // zend_gc_remove_root_tmpvars). The translation lacked
            // this, so a live loop tmpvar was not re-rooted after a
            // throwing GC destructor and leaked (gc_054).
            let mut opline: *const zend_op = (*ex).opline;
            if (*opline).opcode as ::core::ffi::c_int == ZEND_HANDLE_EXCEPTION {
                opline = (*executor_globals.as_ptr()).opline_before_exception;
                if crate::zend_type_core::ptr_is_absent(opline.is_null()) {
                    ex = (*ex).prev_execute_data;
                    continue;
                }
            }
            let mut op_num: uint32_t = opline.c_offset_from((*(*ex).func).op_array.opcodes)
                as ::core::ffi::c_long as uint32_t;
            let mut i: uint32_t = 0 as uint32_t;
            while i < (*func).op_array.last_live_range as uint32_t {
                let mut range: *const zend_live_range =
                    (*func).op_array.live_range.offset(i as isize) as *mut zend_live_range;
                if (*range).start > op_num {
                    break;
                }
                if !((*range).end <= op_num) {
                    let mut kind: uint32_t = (*range).var & ZEND_LIVE_MASK as uint32_t;
                    if kind == ZEND_LIVE_TMPVAR as uint32_t || kind == ZEND_LIVE_LOOP as uint32_t {
                        let mut var_num: uint32_t = (*range).var & !ZEND_LIVE_MASK as uint32_t;
                        let mut var: *mut zval = (ex as *mut ::core::ffi::c_char)
                            .offset(var_num as ::core::ffi::c_int as isize)
                            as *mut zval;
                        if crate::zend_type_core::TypeFlags::new((*var).u1.v.type_flags).is_collectable()
                        {
                            gc_check_possible_root((*var).value.counted);
                        }
                    }
                }
                i = i.wrapping_add(1);
            }
        }
        ex = (*ex).prev_execute_data;
    }
    }
}
fn zend_gc_remove_root_tmpvars() {
    unsafe {
    let mut ex: *mut zend_execute_data =
        (*executor_globals.as_ptr()).current_execute_data as *mut zend_execute_data;
    while crate::zend_type_core::ptr_is_present(ex.is_null()) {
        let mut func: *mut zend_function = (*ex).func;
        if !(crate::zend_type_core::ptr_is_absent(func.is_null()) || !((*func).type_0 as ::core::ffi::c_int != ZEND_INTERNAL_FUNCTION)) {
            // Round 506: when a GC destructor threw, the frame's
            // opline is ZEND_HANDLE_EXCEPTION and the live ranges
            // must be evaluated at opline_before_exception
            // (Zend/zend_gc.c zend_gc_check_root_tmpvars /
            // zend_gc_remove_root_tmpvars). The translation lacked
            // this, so a live loop tmpvar was not re-rooted after a
            // throwing GC destructor and leaked (gc_054).
            let mut opline: *const zend_op = (*ex).opline;
            if (*opline).opcode as ::core::ffi::c_int == ZEND_HANDLE_EXCEPTION {
                opline = (*executor_globals.as_ptr()).opline_before_exception;
                if crate::zend_type_core::ptr_is_absent(opline.is_null()) {
                    ex = (*ex).prev_execute_data;
                    continue;
                }
            }
            let mut op_num: uint32_t = opline.c_offset_from((*(*ex).func).op_array.opcodes)
                as ::core::ffi::c_long as uint32_t;
            let mut i: uint32_t = 0 as uint32_t;
            while i < (*func).op_array.last_live_range as uint32_t {
                let mut range: *const zend_live_range =
                    (*func).op_array.live_range.offset(i as isize) as *mut zend_live_range;
                if (*range).start > op_num {
                    break;
                }
                if !((*range).end <= op_num) {
                    let mut kind: uint32_t = (*range).var & ZEND_LIVE_MASK as uint32_t;
                    if kind == ZEND_LIVE_TMPVAR as uint32_t || kind == ZEND_LIVE_LOOP as uint32_t {
                        let mut var_num: uint32_t = (*range).var & !ZEND_LIVE_MASK as uint32_t;
                        let mut var: *mut zval = (ex as *mut ::core::ffi::c_char)
                            .offset(var_num as ::core::ffi::c_int as isize)
                            as *mut zval;
                        if crate::zend_type_core::TypeFlags::new((*var).u1.v.type_flags).is_collectable()
                        {
                            let mut _p: *mut zend_refcounted = (*var).value.counted;
                            if crate::zend_type_core::flags_any_set((*_p).gc.u.type_info, GC_INFO_MASK as uint32_t) {
                                gc_remove_from_buffer(_p);
                            }
                        }
                    }
                }
                i = i.wrapping_add(1);
            }
        }
        ex = (*ex).prev_execute_data;
    }
    }
}
fn zif_gc_destructor_fiber(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut idx: uint32_t = 0;
    let mut end: uint32_t = 0;
    let mut fiber: *mut zend_fiber = php_zend_helpers::ptr_mut(gc_globals.as_ptr()).dtor_fiber;
    loop {
        php_zend_helpers::ptr_mut(gc_globals.as_ptr()).dtor_fiber_running = true_0 != 0;
        idx = php_zend_helpers::ptr_mut(gc_globals.as_ptr()).dtor_idx;
        end = php_zend_helpers::ptr_mut(gc_globals.as_ptr()).dtor_end;
        if (gc_call_destructors(idx, end, fiber) as ::core::ffi::c_int
            == FAILURE as ::core::ffi::c_int) as ::core::ffi::c_int
            as ::core::ffi::c_long
            != 0
        {
            return;
        }
        php_zend_helpers::ptr_mut(gc_globals.as_ptr()).dtor_fiber_running = false_0 != 0;
        zend_fiber_suspend(
            fiber as *mut _,
            ::core::ptr::null_mut::<zval>(),
            ::core::ptr::null_mut::<zval>(),
        );
        if (crate::zend_type_core::flags_any_set(php_zend_helpers::ptr_mut(fiber).flags as ::core::ffi::c_int, ZEND_FIBER_FLAG_DESTROYED as ::core::ffi::c_int))
        {
            if php_zend_helpers::ptr_mut(gc_globals.as_ptr()).dtor_fiber == fiber {
                php_zend_helpers::ptr_mut(gc_globals.as_ptr()).dtor_fiber = ::core::ptr::null_mut::<zend_fiber>();
            }
            zend_gc_delref(&mut php_zend_helpers::ptr_mut(fiber).std.gc);
            gc_check_possible_root(&raw mut php_zend_helpers::ptr_mut(fiber).std.gc as *mut zend_refcounted);
            return;
        }
    }
    }
static gc_destructor_fiber: php_zend_helpers::SyncCell<zend_internal_function> = php_zend_helpers::SyncCell::new({
    _zend_internal_function {
        type_0: ZEND_INTERNAL_FUNCTION as uint8_t,
        arg_flags: [0; 3],
        fn_flags: ZEND_ACC_PUBLIC as uint32_t,
        function_name: ::core::ptr::null::<zend_string>() as *mut zend_string,
        scope: ::core::ptr::null::<zend_class_entry>() as *mut zend_class_entry,
        prototype: ::core::ptr::null::<zend_function>() as *mut zend_function,
        num_args: 0,
        required_num_args: 0,
        arg_info: ::core::ptr::null::<zend_internal_arg_info>() as *mut zend_internal_arg_info,
        attributes: ::core::ptr::null::<HashTable>() as *mut HashTable,
        run_time_cache__ptr: ::core::ptr::null::<*mut ::core::ffi::c_void>()
            as *mut *mut ::core::ffi::c_void,
        doc_comment: ::core::ptr::null::<zend_string>() as *mut zend_string,
        T: 0,
        prop_info: ::core::ptr::null::<zend_property_info>(),
        handler: Some(
            zif_gc_destructor_fiber
               ,
        ),
        module: ::core::ptr::null::<_zend_module_entry>() as *mut _zend_module_entry,
        frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
        reserved: [::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void; 6],
    }
});
pub fn gc_init() {
    unsafe {
    (*gc_destructor_fiber.as_ptr()).function_name = zend_string_init_interned.get()
        .expect("non-null function pointer")(
        b"gc_destructor_fiber\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"gc_destructor_fiber\0" as *const u8 as *const ::core::ffi::c_char),
        true_0 != 0,
    ) as *mut zend_string;
    }
}
pub const HASH_FLAG_PACKED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
use php_zend_helpers::gc_check_possible_root;

pub const OBJ_BUCKET_INVALID: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
use php_zend_helpers::zend_object_release;

use php_zend_helpers::zend_rethrow_exception;

pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const ZEND_MM_CHUNK_SIZE: size_t =
    (2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int =
    4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t =
    ZEND_MM_CHUNK_SIZE.wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
use php_zend_helpers::zend_hrtime;

pub const E_ERROR: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long;
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_long;
