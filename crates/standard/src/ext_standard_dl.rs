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

unsafe extern "C" {
}
pub type size_t = usize;
pub type __uint8_t = u8;
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __uint64_t = u64;
pub type int64_t = __int64_t;
pub type __sigset_t = php_zend_layout::Sigset;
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
pub type _zend_llist_element = php_zend_layout::ZendLlistElement;
pub type zend_llist_element = _zend_llist_element;
pub type llist_dtor_func_t = php_zend_layout::LlistDtorFuncT;
pub type _zend_llist = php_zend_layout::ZendLlist;
pub type zend_llist = _zend_llist;
pub type zend_get_gc_buffer = php_zend_layout::ZendGetGcBuffer<zval>;
pub type zend_error_handling_t = ::core::ffi::c_uint;
pub const EH_THROW: zend_error_handling_t = 1;
pub const EH_NORMAL: zend_error_handling_t = 0;
pub type _zend_lazy_objects_store = php_zend_layout::ZendLazyObjectsStore<HashTable>;
pub type zend_lazy_objects_store = _zend_lazy_objects_store;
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
pub type _php_core_globals = php_zend_layout::PhpCoreGlobals<zend_string, HashTable, zval>;
pub type arg_separators = _arg_separators;
pub type _arg_separators = php_zend_layout::ArgSeparators<zend_string>;
pub const RTLD_LAZY: ::core::ffi::c_int = 0x1 as ::core::ffi::c_int;
pub const RTLD_GLOBAL: ::core::ffi::c_int = 0x100 as ::core::ffi::c_int;
pub const PHP_RTLD_MODE: ::core::ffi::c_int = RTLD_LAZY;
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_FALSE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const IS_TRUE: ::core::ffi::c_int = 3;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
use php_zend_core::sapi_globals::core_globals;
use php_zend_core::zend_alloc::_efree;
use php_zend_core::zend_compile::executor_globals;
use php_zend_core::zend_API::module_registry;
use php_zend_core::zend::zend_error;
use php_zend_core::zend_API::zend_register_module_ex;
use php_zend_core::zend::zend_spprintf;
use php_zend_core::zend_API::zend_startup_module_ex;
use php_zend_core::zend_API::zend_wrong_parameter_error;
use php_zend_core::zend_API::zend_wrong_parameters_count_error;
use php_zend_core::zend_ini::zend_ini_string_ex;
use php_zend_core::zend_alloc::_estrdup;


use php_zend_helpers::zval_get_type;
use php_zend_helpers::core_api::{php_error_docref, php_info_print_table_row};

use php_zend_helpers::sys::{dlclose, dlerror, dlopen, dlsym};
use php_zend_helpers::sys::{strchr, strcmp, strlen};

pub const Z_TYPE_FLAGS_SHIFT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const GC_IMMUTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
pub const IS_TYPE_REFCOUNTED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const IS_TYPE_COLLECTABLE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const IS_ARRAY_EX: ::core::ffi::c_int =
    IS_ARRAY | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT | IS_TYPE_COLLECTABLE << Z_TYPE_FLAGS_SHIFT;
use php_zend_helpers::zend_gc_refcount;

use php_zend_helpers::zend_gc_try_delref;

pub const ZEND_CALL_FRAME_SLOT: ::core::ffi::c_int = (::core::mem::size_of::<zend_execute_data>()
    as ::core::ffi::c_ulong)
    .wrapping_add(::core::mem::size_of::<zval>() as ::core::ffi::c_ulong)
    .wrapping_sub(1 as ::core::ffi::c_ulong)
    .wrapping_div(::core::mem::size_of::<zval>() as ::core::ffi::c_ulong)
    as ::core::ffi::c_int;
pub const ZEND_MODULE_API_NO: ::core::ffi::c_int = 20250925 as ::core::ffi::c_int;
pub const MODULE_PERSISTENT: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const MODULE_TEMPORARY: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const ZEND_PARSE_PARAMS_QUIET: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const ZPP_ERROR_OK: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZPP_ERROR_FAILURE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZPP_ERROR_WRONG_ARG: ::core::ffi::c_int = 9 as ::core::ffi::c_int;
use php_zend_helpers::zend_parse_arg_str_ex;

use php_zend_helpers::zend_parse_arg_str;

use php_zend_helpers::zend_parse_arg_string;

use php_zend_helpers::zend_hash_str_exists;

pub const DEFAULT_SLASH: ::core::ffi::c_int = '/' as i32;
pub fn zif_dl(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    unsafe {
    let mut filename: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut filename_len: size_t = 0;
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = false;
    let mut _optional: bool = false;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_41: u64;
    if (_num_args < _min_num_args)
        || (_num_args > _max_num_args)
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
            if (_i > _num_args) {
                current_block_41 = 6717214610478484138;
            } else {
                current_block_41 = 13797916685926291137;
            }
        } else {
            current_block_41 = 13797916685926291137;
        }
        match current_block_41 {
            6717214610478484138 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_string(
                    _arg,
                    &raw mut filename,
                    &raw mut filename_len,
                    false,
                    _i,
                )
                {
                    _expected_type = (if false {
                        Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_STRING as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if !(*core_globals.as_ptr()).enable_dl {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Dynamically loaded extensions aren't enabled\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if filename_len >= MAXPATHLEN as size_t {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Filename exceeds the maximum allowed length of %d characters\0" as *const u8
                as *const ::core::ffi::c_char,
            MAXPATHLEN,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    php_dl(
        filename,
        MODULE_TEMPORARY,
        return_value,
        0 as ::core::ffi::c_int,
    );
    if zval_get_type(return_value) as ::core::ffi::c_int == IS_TRUE {
        (*executor_globals.as_ptr()).full_tables_cleanup = true;
    }
    }
}
#[no_mangle]
pub extern "C" fn php_load_shlib(
    mut path: *const ::core::ffi::c_char,
    mut errp: *mut *mut ::core::ffi::c_char,
) -> *mut ::core::ffi::c_void {
    unsafe {
    let mut handle: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
    let mut err: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    handle = dlopen(path, PHP_RTLD_MODE | RTLD_GLOBAL);
    if php_zend_type_core::ptr_is_absent(handle.is_null()) {
        err = dlerror();
        *errp = _estrdup(err);
        dlerror();
    }
    return handle;
    }
}

// Pure-Rust dl integration (new definition: no external C extensions):
// resolve dl()/extension= names against the static module registry
// before falling back to dlopen. Returns the registered module name
// when the requested library is already statically loaded.
pub fn php_static_module_name(
    filename: *const ::core::ffi::c_char,
) -> Option<::std::ffi::CString> {
    unsafe {
    let raw = php_zend_helpers::c_cstr_from_ptr(filename).to_bytes();
    let base = match raw.iter().rposition(|b| *b == b'/') {
        Some(i) => &raw[i + 1..],
        None => raw,
    };
    let mut name: &[u8] = base;
    for suffix in [&b".so"[..], &b".dll"[..]] {
        if name.ends_with(suffix) {
            name = &name[..name.len() - suffix.len()];
        }
    }
    if name.starts_with(b"php_") {
        name = &name[4..];
    }
    let candidates: &[&[u8]] = if name == b"opcache" {
        &[b"Zend OPcache", name]
    } else {
        &[name]
    };
    for cand in candidates {
        if cand.is_empty() {
            continue;
        }
        if let Ok(cname) = ::std::ffi::CString::new(*cand) {
            if zend_hash_str_exists(
                module_registry.as_ptr(),
                cname.as_ptr(),
                cand.len(),
            ) {
                return Some(cname);
            }
        }
    }
    None
    }
}

// Pure-Rust dl integration (round 218, dl assess-12 decision 1):
// dl_test temporary-module simulation. The sapi crate (above every
// extension crate) registers a provider returning the statically
// linked dl_test module entry; php_load_extension then registers it
// through the same temporary-module tail as a dlopen'ed library,
// instead of dlopen. Request shutdown unregisters temporary modules
// through the existing machinery.
pub static DL_TEST_PROVIDER: php_zend_helpers::SyncCell<Option<fn() -> *mut zend_module_entry>> =
    php_zend_helpers::SyncCell::new(None);
pub fn register_dl_test_provider(f: fn() -> *mut zend_module_entry) {
    DL_TEST_PROVIDER.set(Some(f));
}
pub static ZEND_TEST_PROVIDER: php_zend_helpers::SyncCell<Option<fn() -> *mut zend_module_entry>> =
    php_zend_helpers::SyncCell::new(None);
pub fn register_zend_test_provider(f: fn() -> *mut zend_module_entry) {
    ZEND_TEST_PROVIDER.set(Some(f));
}
pub fn php_dl_provider_name(filename: *const ::core::ffi::c_char) -> Option<&'static [u8]> {
    unsafe {
        let raw = php_zend_helpers::c_cstr_from_ptr(filename).to_bytes();
        let base = match raw.iter().rposition(|b| *b == b'/') {
            Some(i) => &raw[i + 1..],
            None => raw,
        };
        let mut name: &[u8] = base;
        for suffix in [&b".so"[..], &b".dll"[..]] {
            if name.ends_with(suffix) {
                name = &name[..name.len() - suffix.len()];
            }
        }
        if name.starts_with(b"php_") {
            name = &name[4..];
        }
        match name {
            b"dl_test" => Some(b"dl_test"),
            b"zend_test" => Some(b"zend_test"),
            _ => None,
        }
    }
}
pub fn php_dl_is_dl_test(filename: *const ::core::ffi::c_char) -> bool {
    unsafe {
        let raw = php_zend_helpers::c_cstr_from_ptr(filename).to_bytes();
        let base = match raw.iter().rposition(|b| *b == b'/') {
            Some(i) => &raw[i + 1..],
            None => raw,
        };
        let mut name: &[u8] = base;
        for suffix in [&b".so"[..], &b".dll"[..]] {
            if name.ends_with(suffix) {
                name = &name[..name.len() - suffix.len()];
            }
        }
        if name.starts_with(b"php_") {
            name = &name[4..];
        }
        name == b"dl_test"
    }
}
#[no_mangle]
pub extern "C" fn php_load_extension(
    mut filename: *const ::core::ffi::c_char,
    mut type_0: ::core::ffi::c_int,
    mut start_now: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    unsafe {
    let mut handle: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
    let mut libpath: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut module_entry: *mut zend_module_entry = ::core::ptr::null_mut::<zend_module_entry>();
    let mut get_module: php_zend_layout::OptRustFn0<*mut zend_module_entry> = None;
    let mut error_type: ::core::ffi::c_int = 0;
    let mut slash_suffix: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut extension_dir: *mut ::core::ffi::c_char =
        ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut err1: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut err2: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    if type_0 == MODULE_PERSISTENT {
        extension_dir = zend_ini_string_ex(
            b"extension_dir\0" as *const u8 as *const ::core::ffi::c_char,
            strlen(b"extension_dir\0" as *const u8 as *const ::core::ffi::c_char),
            0 as ::core::ffi::c_int,
            ::core::ptr::null_mut::<bool>(),
        );
    } else {
        extension_dir = (*core_globals.as_ptr()).extension_dir;
    }
    if type_0 == MODULE_TEMPORARY {
        error_type = E_WARNING;
    } else {
        error_type = E_CORE_WARNING;
    }
    if !strchr(filename, '/' as i32).is_null() || !strchr(filename, DEFAULT_SLASH).is_null() {
        if type_0 == MODULE_TEMPORARY {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Temporary module name should contain only filename\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return FAILURE as ::core::ffi::c_int;
        }
        libpath = _estrdup(filename);
    } else if php_zend_type_core::ptr_is_present(extension_dir.is_null())
        && php_zend_type_core::value_is_nonzero(*extension_dir.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
    {
        slash_suffix = (*extension_dir
            .offset(strlen(extension_dir).wrapping_sub(1 as size_t) as isize)
            as ::core::ffi::c_int
            == '/' as i32) as ::core::ffi::c_int;
        if php_zend_type_core::value_is_nonzero(slash_suffix) {
            zend_spprintf(
                &raw mut libpath,
                0 as size_t,
                b"%s%s\0" as *const u8 as *const ::core::ffi::c_char,
                extension_dir,
                filename,
            );
        } else {
            zend_spprintf(
                &raw mut libpath,
                0 as size_t,
                b"%s%c%s\0" as *const u8 as *const ::core::ffi::c_char,
                extension_dir,
                DEFAULT_SLASH,
                filename,
            );
        }
    } else {
        return FAILURE as ::core::ffi::c_int;
    }
    if let Some(static_name) = php_static_module_name(filename) {
        zend_error(
            E_CORE_WARNING,
            b"Module \"%s\" is already loaded\0" as *const u8 as *const ::core::ffi::c_char,
            static_name.as_ptr(),
        );
        _efree(libpath as *mut ::core::ffi::c_void);
        return FAILURE as ::core::ffi::c_int;
    }
    match php_dl_provider_name(filename) {
        Some(b"dl_test") => {
            if let Some(provider) = DL_TEST_PROVIDER.get() {
                module_entry = provider();
            }
        }
        Some(b"zend_test") => {
            if let Some(provider) = ZEND_TEST_PROVIDER.get() {
                module_entry = provider();
            }
        }
        _ => {}
    }
    if module_entry.is_null() {
    handle = php_load_shlib(libpath, &raw mut err1);
    if php_zend_type_core::ptr_is_absent(handle.is_null()) {
        let mut orig_libpath: *mut ::core::ffi::c_char = libpath;
        if php_zend_type_core::value_is_nonzero(slash_suffix) {
            zend_spprintf(
                &raw mut libpath,
                0 as size_t,
                b"%s%s.so\0" as *const u8 as *const ::core::ffi::c_char,
                extension_dir,
                filename,
            );
        } else {
            zend_spprintf(
                &raw mut libpath,
                0 as size_t,
                b"%s%c%s.so\0" as *const u8 as *const ::core::ffi::c_char,
                extension_dir,
                DEFAULT_SLASH,
                filename,
            );
        }
        handle = php_load_shlib(libpath, &raw mut err2);
        if php_zend_type_core::ptr_is_absent(handle.is_null()) {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                error_type,
                b"Unable to load dynamic library '%s' (tried: %s (%s), %s (%s))\0" as *const u8
                    as *const ::core::ffi::c_char,
                filename,
                orig_libpath,
                err1,
                libpath,
                err2,
            );
            _efree(orig_libpath as *mut ::core::ffi::c_void);
            _efree(err1 as *mut ::core::ffi::c_void);
            _efree(libpath as *mut ::core::ffi::c_void);
            _efree(err2 as *mut ::core::ffi::c_void);
            return FAILURE as ::core::ffi::c_int;
        }
        _efree(orig_libpath as *mut ::core::ffi::c_void);
        _efree(err1 as *mut ::core::ffi::c_void);
    }
    _efree(libpath as *mut ::core::ffi::c_void);
    get_module = ::core::mem::transmute::<
        *mut ::core::ffi::c_void,
        php_zend_layout::OptRustFn0<*mut zend_module_entry>,
    >(dlsym(
        handle,
        b"get_module\0" as *const u8 as *const ::core::ffi::c_char,
    ));
    if get_module.is_none() {
        get_module = ::core::mem::transmute::<
            *mut ::core::ffi::c_void,
            php_zend_layout::OptRustFn0<*mut zend_module_entry>,
        >(dlsym(
            handle,
            b"_get_module\0" as *const u8 as *const ::core::ffi::c_char,
        ));
    }
    if get_module.is_none() {
        if !dlsym(
            handle,
            b"zend_extension_entry\0" as *const u8 as *const ::core::ffi::c_char,
        )
        .is_null()
            || !dlsym(
                handle,
                b"_zend_extension_entry\0" as *const u8 as *const ::core::ffi::c_char,
            )
            .is_null()
        {
            if !handle.is_null() { dlclose(handle); }
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                error_type,
                b"Invalid library (appears to be a Zend Extension, try loading using zend_extension=%s from php.ini)\0"
                    as *const u8 as *const ::core::ffi::c_char,
                filename,
            );
            return FAILURE as ::core::ffi::c_int;
        }
        if !handle.is_null() { dlclose(handle); }
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            error_type,
            b"Invalid library (maybe not a PHP library) '%s'\0" as *const u8
                as *const ::core::ffi::c_char,
            filename,
        );
        return FAILURE as ::core::ffi::c_int;
    }
    module_entry = get_module.expect("non-null function pointer")();
    }
    if zend_hash_str_exists(
        module_registry.as_ptr(),
        (*module_entry).name,
        strlen((*module_entry).name),
    ) {
        zend_error(
            E_CORE_WARNING,
            b"Module \"%s\" is already loaded\0" as *const u8 as *const ::core::ffi::c_char,
            (*module_entry).name,
        );
        if !handle.is_null() { dlclose(handle); }
        return FAILURE as ::core::ffi::c_int;
    }
    if (*module_entry).zend_api != ZEND_MODULE_API_NO as ::core::ffi::c_uint {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            error_type,
            b"%s: Unable to initialize module\nModule compiled with module API=%d\nPHP    compiled with module API=%d\nThese options need to match\n\0"
                as *const u8 as *const ::core::ffi::c_char,
            (*module_entry).name,
            (*module_entry).zend_api,
            ZEND_MODULE_API_NO,
        );
        if !handle.is_null() { dlclose(handle); }
        return FAILURE as ::core::ffi::c_int;
    }
    if strcmp(
        (*module_entry).build_id,
        b"API20250925,NTS\0" as *const u8 as *const ::core::ffi::c_char,
    ) != 0
    {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            error_type,
            b"%s: Unable to initialize module\nModule compiled with build ID=%s\nPHP    compiled with build ID=%s\nThese options need to match\n\0"
                as *const u8 as *const ::core::ffi::c_char,
            (*module_entry).name,
            (*module_entry).build_id,
            b"API20250925,NTS\0" as *const u8 as *const ::core::ffi::c_char,
        );
        if !handle.is_null() { dlclose(handle); }
        return FAILURE as ::core::ffi::c_int;
    }
    module_entry = zend_register_module_ex(module_entry, type_0);
    if php_zend_type_core::ptr_is_absent(module_entry.is_null()) {
        if !handle.is_null() { dlclose(handle); }
        return FAILURE as ::core::ffi::c_int;
    }
    (*module_entry).handle = handle;
    if (type_0 == MODULE_TEMPORARY || php_zend_type_core::value_is_nonzero(start_now))
        && zend_startup_module_ex(module_entry) as ::core::ffi::c_int
            == FAILURE as ::core::ffi::c_int
    {
        if !handle.is_null() { dlclose(handle); }
        return FAILURE as ::core::ffi::c_int;
    }
    if (type_0 == MODULE_TEMPORARY || php_zend_type_core::value_is_nonzero(start_now))
        && (*module_entry).request_startup_func.is_some()
    {
        if (*module_entry)
            .request_startup_func
            .expect("non-null function pointer")(type_0, (*module_entry).module_number)
            as ::core::ffi::c_int
            == FAILURE as ::core::ffi::c_int
        {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                error_type,
                b"Unable to initialize module '%s'\0" as *const u8 as *const ::core::ffi::c_char,
                (*module_entry).name,
            );
            if !handle.is_null() { dlclose(handle); }
            return FAILURE as ::core::ffi::c_int;
        }
    }
    return SUCCESS as ::core::ffi::c_int;
    }
}
pub fn php_dl(
    mut file: *const ::core::ffi::c_char,
    mut type_0: ::core::ffi::c_int,
    mut return_value: *mut zval,
    mut start_now: ::core::ffi::c_int,
) {
    {
    if php_load_extension(file, type_0, start_now) == FAILURE as ::core::ffi::c_int {
        php_zend_helpers::ptr_write_c(&raw mut php_zend_helpers::ptr_mut_c(return_value).u1.type_info, IS_FALSE as uint32_t);
    } else {
        php_zend_helpers::ptr_write_c(&raw mut php_zend_helpers::ptr_mut_c(return_value).u1.type_info, IS_TRUE as uint32_t);
    };
    }
}
pub fn zm_info_dl(mut zend_module: *mut zend_module_entry) {
    {
    php_zend_helpers::c_php_info_print_table_row2(
        2 as ::core::ffi::c_int,
        b"Dynamic Library Support\0" as *const u8 as *const ::core::ffi::c_char,
        PHP_DL_SUPPORT_STATUS.as_ptr(),
    );
    }
}
pub const PHP_DL_SUPPORT_STATUS: [::core::ffi::c_char; 8] =
    { const __S: &[u8; 8] = b"enabled\0"; let mut __a = [0 as ::core::ffi::c_char; 8]; let mut __i = 0usize; while __i < 8 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a };
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const PATH_MAX: ::core::ffi::c_int = 4096 as ::core::ffi::c_int;
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_long;
pub const E_CORE_WARNING: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_long;
pub const MAXPATHLEN: ::core::ffi::c_int = PATH_MAX;
