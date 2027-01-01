
use crate::zend_compile::compiler_globals;
use crate::zend_language_scanner::language_scanner_globals;
use crate::zend_ini::zend_ini_string;
use php_zend_helpers::alloc::_efree;
use php_zend_helpers::alloc::{__zend_malloc, _emalloc, _emalloc_1024, _emalloc_112, _emalloc_128, _emalloc_1280, _emalloc_1536, _emalloc_16, _emalloc_160, _emalloc_1792, _emalloc_192, _emalloc_2048, _emalloc_224, _emalloc_24, _emalloc_256, _emalloc_2560, _emalloc_3072, _emalloc_32, _emalloc_320, _emalloc_384, _emalloc_40, _emalloc_448, _emalloc_48, _emalloc_512, _emalloc_56, _emalloc_64, _emalloc_640, _emalloc_768, _emalloc_8, _emalloc_80, _emalloc_896, _emalloc_96, _emalloc_huge, _emalloc_large};
use php_zend_helpers::sys::{free, strlen};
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
pub type _zend_function_entry = php_zend_layout::NominalFunctionEntry;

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
pub type _zend_encoding = php_zend_layout::ZendEncoding;

extern "C" {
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
pub type _zend_module_dep = php_zend_layout::ZendModuleDep;
pub type _zend_ini_entry = php_zend_layout::ZendIniEntry<zend_string>;
pub type zend_ini_entry_def = _zend_ini_entry_def;
pub type _zend_ini_entry_def = php_zend_layout::ZendIniEntryDef<zend_ini_entry, zend_string>;
pub type zend_ini_entry = _zend_ini_entry;
pub type zend_string = _zend_string;
pub type _zend_string = php_zend_layout::ZendString;
pub type zend_refcounted_h = _zend_refcounted_h;
pub type _zend_refcounted_h = php_zend_layout::ZendRefcountedH;
pub type C2RustUnnamed_4 = php_zend_layout::GcHeaderU;
pub type zif_handler = php_zend_layout::NominalZifHandler;
pub type zend_execute_data = php_zend_layout::NominalExecuteData;
pub type _zend_execute_data = php_zend_layout::NominalExecuteData;
pub type zend_array = php_zend_layout::NominalArray;
pub type _zend_array = php_zend_layout::NominalArray;
pub type dtor_func_t = php_zend_layout::NominalDtorFunc;
pub type C2RustUnnamed_5 = php_zend_layout::NominalArrayData;
pub type Bucket = php_zend_layout::NominalBucket;
pub type _Bucket = php_zend_layout::NominalBucket;
pub type C2RustUnnamed_6 = php_zend_layout::ZendArrayU;
pub type C2RustUnnamed_7 = php_zend_layout::ZendArrayUV;
pub type zend_op = php_zend_layout::NominalOp;
pub type _zend_op = php_zend_layout::NominalOp;
pub type znode_op = _znode_op;
pub type _znode_op = php_zend_layout::ZnodeOp;
pub type zend_vm_opcode_handler_t = *const ::core::ffi::c_void;
pub type zend_property_info = php_zend_layout::NominalPropertyInfo;
pub type _zend_property_info = php_zend_layout::NominalPropertyInfo;
pub type zend_type = php_zend_layout::ZendType;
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
pub type _zend_internal_arg_info = php_zend_layout::NominalInternalArgInfo;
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
pub type _zend_ast = php_zend_layout::ZendAst;
pub type zend_ast = _zend_ast;
pub type zend_ast_attr = uint16_t;
pub type zend_ast_kind = uint16_t;
pub type _zend_llist_element = php_zend_layout::ZendLlistElement;
pub type zend_llist_element = _zend_llist_element;
pub type llist_dtor_func_t = php_zend_layout::LlistDtorFuncT;
pub type _zend_llist = php_zend_layout::ZendLlist;
pub type zend_llist = _zend_llist;
pub type zend_stream_fsizer_t = php_zend_layout::ZendStreamFsizerT;
pub type zend_stream_reader_t = php_zend_layout::ZendStreamReaderT;
pub type zend_stream_closer_t = php_zend_layout::ZendStreamCloserT;
pub type _zend_stream = php_zend_layout::ZendStream;
pub type zend_stream = _zend_stream;
pub type _zend_file_handle = php_zend_layout::ZendFileHandle<C2RustUnnamed_15, zend_string>;
pub type C2RustUnnamed_15 = php_zend_layout::C2rustunnamed15<FILE, zend_stream>;
pub type zend_file_handle = _zend_file_handle;
pub type zend_property_hook_kind = ::core::ffi::c_uint;
pub const ZEND_PROPERTY_HOOK_SET: zend_property_hook_kind = 1;
pub const ZEND_PROPERTY_HOOK_GET: zend_property_hook_kind = 0;
pub type _zend_declarables = php_zend_layout::ZendDeclarables;
pub type zend_declarables = _zend_declarables;
pub type _zend_file_context = php_zend_layout::ZendFileContext<zend_string, HashTable>;
pub type zend_file_context = _zend_file_context;
pub type _zend_brk_cont_element = php_zend_layout::ZendBrkContElement;
pub type zend_brk_cont_element = _zend_brk_cont_element;
pub type _zend_oparray_context = php_zend_layout::ZendOparrayContext<zend_op_array, HashTable, zend_string>;
pub type zend_oparray_context = _zend_oparray_context;
pub type _zend_compiler_globals = php_zend_layout::ZendCompilerGlobals<zend_class_entry, zend_string, zend_op_array, HashTable, _zend_ini_parser_param>;
pub type zend_stack = _zend_stack;
pub type _zend_stack = php_zend_layout::ZendStack;
pub type zend_memoize_mode = ::core::ffi::c_uint;
pub const ZEND_MEMOIZE_FETCH: zend_memoize_mode = 2;
pub const ZEND_MEMOIZE_COMPILE: zend_memoize_mode = 1;
pub const ZEND_MEMOIZE_NONE: zend_memoize_mode = 0;
pub type zend_arena = _zend_arena;
pub type _zend_arena = php_zend_layout::ZendArena;
pub type zend_encoding = _zend_encoding;
pub type _zend_ini_parser_param = php_zend_layout::ZendIniParserParam<zval>;
pub type zend_ini_parser_cb_t = php_zend_layout::ZendIniParserCbT<zval>;
pub type _zend_php_scanner_globals = php_zend_layout::ZendPhpScannerGlobals<zend_file_handle, zend_stack, zend_ptr_stack, zend_encoding_filter, zend_encoding, zend_php_scanner_event>;
pub type zend_php_scanner_event = ::core::ffi::c_uint;
pub const ON_STOP: zend_php_scanner_event = 2;
pub const ON_FEEDBACK: zend_php_scanner_event = 1;
pub const ON_TOKEN: zend_php_scanner_event = 0;
pub type zend_encoding_filter = php_zend_layout::ZendEncodingFilter;
pub type zend_ptr_stack = _zend_ptr_stack;
pub type _zend_ptr_stack = php_zend_layout::ZendPtrStack;
pub type zend_php_scanner_globals = _zend_php_scanner_globals;
pub type zend_encoding_fetcher = php_zend_layout::ZendEncodingFetcher<zend_encoding>;
pub type zend_encoding_name_getter = php_zend_layout::ZendEncodingNameGetter<zend_encoding>;
pub type zend_encoding_lexer_compatibility_checker = php_zend_layout::ZendEncodingLexerCompatibilityChecker<zend_encoding>;
pub type zend_encoding_detector = php_zend_layout::ZendEncodingDetector<zend_encoding>;
pub type zend_encoding_converter = php_zend_layout::ZendEncodingConverter<zend_encoding>;
pub type zend_encoding_list_parser = php_zend_layout::ZendEncodingListParser<zend_encoding>;
pub type zend_encoding_internal_encoding_getter = php_zend_layout::ZendEncodingInternalEncodingGetter<zend_encoding>;
pub type zend_encoding_internal_encoding_setter = php_zend_layout::ZendEncodingInternalEncodingSetter<zend_encoding>;
pub type _zend_multibyte_functions = php_zend_layout::ZendMultibyteFunctions<zend_encoding_fetcher, zend_encoding_name_getter, zend_encoding_lexer_compatibility_checker, zend_encoding_detector, zend_encoding_converter, zend_encoding_list_parser, zend_encoding_internal_encoding_getter, zend_encoding_internal_encoding_setter>;
pub type zend_multibyte_functions = _zend_multibyte_functions;
fn dummy_encoding_fetcher(
    mut encoding_name: *const ::core::ffi::c_char,
) -> *const zend_encoding {
    return ::core::ptr::null::<zend_encoding>();
}
fn dummy_encoding_name_getter(
    mut encoding: *const zend_encoding,
) -> *const ::core::ffi::c_char {
    return encoding as *const ::core::ffi::c_char;
}
fn dummy_encoding_lexer_compatibility_checker(
    mut encoding: *const zend_encoding,
) -> bool {
    return false;
}
fn dummy_encoding_detector(
    mut string: *const ::core::ffi::c_uchar,
    mut length: size_t,
    mut list: *mut *const zend_encoding,
    mut list_size: size_t,
) -> *const zend_encoding {
    return ::core::ptr::null::<zend_encoding>();
}
fn dummy_encoding_converter(
    mut to: *mut *mut ::core::ffi::c_uchar,
    mut to_length: *mut size_t,
    mut from: *const ::core::ffi::c_uchar,
    mut from_length: size_t,
    mut encoding_to: *const zend_encoding,
    mut encoding_from: *const zend_encoding,
) -> size_t {
    return -(1 as ::core::ffi::c_int) as size_t;
}
fn dummy_encoding_list_parser(
    mut encoding_list: *const ::core::ffi::c_char,
    mut encoding_list_len: size_t,
    mut return_list: *mut *mut *const zend_encoding,
    mut return_size: *mut size_t,
    mut persistent: bool,
) -> zend_result {
    unsafe {
    *return_list = (if crate::zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
        __zend_malloc(0 as size_t)
    } else if false {
        if 0 as ::core::ffi::c_int <= 8 as ::core::ffi::c_int {
            _emalloc_8()
        } else if 0 as ::core::ffi::c_int <= 16 as ::core::ffi::c_int {
            _emalloc_16()
        } else if 0 as ::core::ffi::c_int <= 24 as ::core::ffi::c_int {
            _emalloc_24()
        } else if 0 as ::core::ffi::c_int <= 32 as ::core::ffi::c_int {
            _emalloc_32()
        } else if 0 as ::core::ffi::c_int <= 40 as ::core::ffi::c_int {
            _emalloc_40()
        } else if 0 as ::core::ffi::c_int <= 48 as ::core::ffi::c_int {
            _emalloc_48()
        } else if 0 as ::core::ffi::c_int <= 56 as ::core::ffi::c_int {
            _emalloc_56()
        } else if 0 as ::core::ffi::c_int <= 64 as ::core::ffi::c_int {
            _emalloc_64()
        } else if 0 as ::core::ffi::c_int <= 80 as ::core::ffi::c_int {
            _emalloc_80()
        } else if 0 as ::core::ffi::c_int <= 96 as ::core::ffi::c_int {
            _emalloc_96()
        } else if 0 as ::core::ffi::c_int <= 112 as ::core::ffi::c_int {
            _emalloc_112()
        } else if 0 as ::core::ffi::c_int <= 128 as ::core::ffi::c_int {
            _emalloc_128()
        } else if 0 as ::core::ffi::c_int <= 160 as ::core::ffi::c_int {
            _emalloc_160()
        } else if 0 as ::core::ffi::c_int <= 192 as ::core::ffi::c_int {
            _emalloc_192()
        } else if 0 as ::core::ffi::c_int <= 224 as ::core::ffi::c_int {
            _emalloc_224()
        } else if 0 as ::core::ffi::c_int <= 256 as ::core::ffi::c_int {
            _emalloc_256()
        } else if 0 as ::core::ffi::c_int <= 320 as ::core::ffi::c_int {
            _emalloc_320()
        } else if 0 as ::core::ffi::c_int <= 384 as ::core::ffi::c_int {
            _emalloc_384()
        } else if 0 as ::core::ffi::c_int <= 448 as ::core::ffi::c_int {
            _emalloc_448()
        } else if 0 as ::core::ffi::c_int <= 512 as ::core::ffi::c_int {
            _emalloc_512()
        } else if 0 as ::core::ffi::c_int <= 640 as ::core::ffi::c_int {
            _emalloc_640()
        } else if 0 as ::core::ffi::c_int <= 768 as ::core::ffi::c_int {
            _emalloc_768()
        } else if 0 as ::core::ffi::c_int <= 896 as ::core::ffi::c_int {
            _emalloc_896()
        } else if 0 as ::core::ffi::c_int <= 1024 as ::core::ffi::c_int {
            _emalloc_1024()
        } else if 0 as ::core::ffi::c_int <= 1280 as ::core::ffi::c_int {
            _emalloc_1280()
        } else if 0 as ::core::ffi::c_int <= 1536 as ::core::ffi::c_int {
            _emalloc_1536()
        } else if 0 as ::core::ffi::c_int <= 1792 as ::core::ffi::c_int {
            _emalloc_1792()
        } else if 0 as ::core::ffi::c_int <= 2048 as ::core::ffi::c_int {
            _emalloc_2048()
        } else if 0 as ::core::ffi::c_int <= 2560 as ::core::ffi::c_int {
            _emalloc_2560()
        } else if 0 as ::core::ffi::c_int <= 3072 as ::core::ffi::c_int {
            _emalloc_3072()
        } else if 0 as size_t <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large(0 as size_t)
        } else {
            _emalloc_huge(0 as size_t)
        }
    } else {
        _emalloc(0 as size_t)
    }) as *mut *const zend_encoding;
    *return_size = 0 as size_t;
    return SUCCESS;
    }
}
fn dummy_internal_encoding_getter() -> *const zend_encoding {
    return ::core::ptr::null::<zend_encoding>();
}
fn dummy_internal_encoding_setter(
    mut encoding: *const zend_encoding,
) -> zend_result {
    return FAILURE;
}
static multibyte_functions_dummy: php_zend_helpers::SyncCell<zend_multibyte_functions> = php_zend_helpers::SyncCell::new(_zend_multibyte_functions {
    provider_name: ::core::ptr::null::<::core::ffi::c_char>(),
    encoding_fetcher: None,
    encoding_name_getter: None,
    lexer_compatibility_checker: None,
    encoding_detector: None,
    encoding_converter: None,
    encoding_list_parser: None,
    internal_encoding_getter: None,
    internal_encoding_setter: None,
});
static multibyte_functions: php_zend_helpers::SyncCell<zend_multibyte_functions> = php_zend_helpers::SyncCell::new({
    _zend_multibyte_functions {
        provider_name: ::core::ptr::null::<::core::ffi::c_char>(),
        encoding_fetcher: Some(
            dummy_encoding_fetcher
               ,
        ),
        encoding_name_getter: Some(
            dummy_encoding_name_getter
               ,
        ),
        lexer_compatibility_checker: Some(
            dummy_encoding_lexer_compatibility_checker
               ,
        ),
        encoding_detector: Some(
            dummy_encoding_detector
               ,
        ),
        encoding_converter: Some(
            dummy_encoding_converter
               ,
        ),
        encoding_list_parser: Some(
            dummy_encoding_list_parser
               ,
        ),
        internal_encoding_getter: Some(
            dummy_internal_encoding_getter,
        ),
        internal_encoding_setter: Some(
            dummy_internal_encoding_setter
               ,
        ),
    }
});
pub static zend_multibyte_encoding_utf32be: php_zend_helpers::SyncCell<*const zend_encoding> = php_zend_helpers::SyncCell::new(b"UTF-32BE\0" as *const u8 as *const ::core::ffi::c_char as *const zend_encoding);
pub static zend_multibyte_encoding_utf32le: php_zend_helpers::SyncCell<*const zend_encoding> = php_zend_helpers::SyncCell::new(b"UTF-32LE\0" as *const u8 as *const ::core::ffi::c_char as *const zend_encoding);
pub static zend_multibyte_encoding_utf16be: php_zend_helpers::SyncCell<*const zend_encoding> = php_zend_helpers::SyncCell::new(b"UTF-16BE\0" as *const u8 as *const ::core::ffi::c_char as *const zend_encoding);
pub static zend_multibyte_encoding_utf16le: php_zend_helpers::SyncCell<*const zend_encoding> = php_zend_helpers::SyncCell::new(b"UTF-32LE\0" as *const u8 as *const ::core::ffi::c_char as *const zend_encoding);
pub static zend_multibyte_encoding_utf8: php_zend_helpers::SyncCell<*const zend_encoding> = php_zend_helpers::SyncCell::new(b"UTF-8\0" as *const u8 as *const ::core::ffi::c_char as *const zend_encoding);
pub fn zend_multibyte_set_functions(
    mut functions: *const zend_multibyte_functions,
) -> zend_result {
    unsafe {
    zend_multibyte_encoding_utf32be.set((*functions)
        .encoding_fetcher
        .expect("non-null function pointer")(
        b"UTF-32BE\0" as *const u8 as *const ::core::ffi::c_char,
    ));
    if crate::zend_type_core::ptr_is_absent((*zend_multibyte_encoding_utf32be.as_ptr()).is_null()) {
        return FAILURE;
    }
    zend_multibyte_encoding_utf32le.set((*functions)
        .encoding_fetcher
        .expect("non-null function pointer")(
        b"UTF-32LE\0" as *const u8 as *const ::core::ffi::c_char,
    ));
    if crate::zend_type_core::ptr_is_absent((*zend_multibyte_encoding_utf32le.as_ptr()).is_null()) {
        return FAILURE;
    }
    zend_multibyte_encoding_utf16be.set((*functions)
        .encoding_fetcher
        .expect("non-null function pointer")(
        b"UTF-16BE\0" as *const u8 as *const ::core::ffi::c_char,
    ));
    if crate::zend_type_core::ptr_is_absent((*zend_multibyte_encoding_utf16be.as_ptr()).is_null()) {
        return FAILURE;
    }
    zend_multibyte_encoding_utf16le.set((*functions)
        .encoding_fetcher
        .expect("non-null function pointer")(
        b"UTF-16LE\0" as *const u8 as *const ::core::ffi::c_char,
    ));
    if crate::zend_type_core::ptr_is_absent((*zend_multibyte_encoding_utf16le.as_ptr()).is_null()) {
        return FAILURE;
    }
    zend_multibyte_encoding_utf8.set((*functions)
        .encoding_fetcher
        .expect("non-null function pointer")(
        b"UTF-8\0" as *const u8 as *const ::core::ffi::c_char
    ));
    if crate::zend_type_core::ptr_is_absent((*zend_multibyte_encoding_utf8.as_ptr()).is_null()) {
        return FAILURE;
    }
    multibyte_functions_dummy.set(multibyte_functions.get());
    multibyte_functions.set(*functions);
    let mut value: *const ::core::ffi::c_char = zend_ini_string(
        b"zend.script_encoding\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as size_t).wrapping_sub(1 as size_t),
        0 as ::core::ffi::c_int,
    );
    zend_multibyte_set_script_encoding_by_string(value, strlen(value));
    return SUCCESS;
    }
}
pub fn zend_multibyte_restore_functions() {
    unsafe {
    multibyte_functions.set(multibyte_functions_dummy.get());
    }
}
pub fn zend_multibyte_get_functions() -> *const zend_multibyte_functions {
    unsafe {
    return if crate::zend_type_core::ptr_is_present((*multibyte_functions.as_ptr()).provider_name.is_null()) {
        multibyte_functions.as_ptr()
    } else {
        ::core::ptr::null_mut::<zend_multibyte_functions>()
    };
    }
}
pub fn zend_multibyte_fetch_encoding(
    mut name: *const ::core::ffi::c_char,
) -> *const zend_encoding {
    unsafe {
    return multibyte_functions.get()
        .encoding_fetcher
        .expect("non-null function pointer")(name);
    }
}
pub fn zend_multibyte_get_encoding_name(
    mut encoding: *const zend_encoding,
) -> *const ::core::ffi::c_char {
    unsafe {
    return multibyte_functions.get()
        .encoding_name_getter
        .expect("non-null function pointer")(encoding);
    }
}
pub fn zend_multibyte_check_lexer_compatibility(
    mut encoding: *const zend_encoding,
) -> ::core::ffi::c_int {
    unsafe {
    return multibyte_functions.get()
        .lexer_compatibility_checker
        .expect("non-null function pointer")(encoding) as ::core::ffi::c_int;
    }
}
pub fn zend_multibyte_encoding_detector(
    mut string: *const ::core::ffi::c_uchar,
    mut length: size_t,
    mut list: *mut *const zend_encoding,
    mut list_size: size_t,
) -> *const zend_encoding {
    unsafe {
    return multibyte_functions.get()
        .encoding_detector
        .expect("non-null function pointer")(string, length, list, list_size);
    }
}
pub fn zend_multibyte_encoding_converter(
    mut to: *mut *mut ::core::ffi::c_uchar,
    mut to_length: *mut size_t,
    mut from: *const ::core::ffi::c_uchar,
    mut from_length: size_t,
    mut encoding_to: *const zend_encoding,
    mut encoding_from: *const zend_encoding,
) -> size_t {
    unsafe {
    return multibyte_functions.get()
        .encoding_converter
        .expect("non-null function pointer")(
        to,
        to_length,
        from,
        from_length,
        encoding_to,
        encoding_from,
    );
    }
}
pub fn zend_multibyte_parse_encoding_list(
    mut encoding_list: *const ::core::ffi::c_char,
    mut encoding_list_len: size_t,
    mut return_list: *mut *mut *const zend_encoding,
    mut return_size: *mut size_t,
    mut persistent: bool,
) -> zend_result {
    unsafe {
    return multibyte_functions.get()
        .encoding_list_parser
        .expect("non-null function pointer")(
        encoding_list,
        encoding_list_len,
        return_list,
        return_size,
        persistent,
    );
    }
}
pub fn zend_multibyte_get_internal_encoding() -> *const zend_encoding {
    unsafe {
    return multibyte_functions.get()
        .internal_encoding_getter
        .expect("non-null function pointer")();
    }
}

pub fn zend_multibyte_set_script_encoding(
    mut encoding_list: *mut *const zend_encoding,
    mut encoding_list_size: size_t,
) -> zend_result {
    unsafe {
    if crate::zend_type_core::ptr_is_present((*compiler_globals.as_ptr()).script_encoding_list.is_null()) {
        free(
            (*compiler_globals.as_ptr()).script_encoding_list as *mut ::core::ffi::c_char
                as *mut ::core::ffi::c_void,
        );
    }
    (*compiler_globals.as_ptr()).script_encoding_list = encoding_list;
    (*compiler_globals.as_ptr()).script_encoding_list_size = encoding_list_size;
    return SUCCESS;
    }
}
pub fn zend_multibyte_set_internal_encoding(
    mut encoding: *const zend_encoding,
) -> zend_result {
    unsafe {
    return multibyte_functions.get()
        .internal_encoding_setter
        .expect("non-null function pointer")(encoding);
    }
}
pub fn zend_multibyte_set_script_encoding_by_string(
    mut new_value: *const ::core::ffi::c_char,
    mut new_value_length: size_t,
) -> zend_result {
    unsafe {
    let mut list: *mut *const zend_encoding = ::core::ptr::null_mut::<*const zend_encoding>();
    let mut size: size_t = 0 as size_t;
    if crate::zend_type_core::ptr_is_absent(new_value.is_null()) {
        zend_multibyte_set_script_encoding(
            ::core::ptr::null_mut::<*const zend_encoding>(),
            0 as size_t,
        );
        return SUCCESS;
    }
    if FAILURE as ::core::ffi::c_int
        == zend_multibyte_parse_encoding_list(
            new_value,
            new_value_length,
            &raw mut list,
            &raw mut size,
            true,
        ) as ::core::ffi::c_int
    {
        return FAILURE;
    }
    if crate::zend_type_core::value_is_zero(size) {
        if true {
            free(list as *mut ::core::ffi::c_void);
        } else {
            _efree(list as *mut ::core::ffi::c_void);
        };
        return FAILURE;
    }
    if FAILURE as ::core::ffi::c_int
        == zend_multibyte_set_script_encoding(list, size) as ::core::ffi::c_int
    {
        return FAILURE;
    }
    return SUCCESS;
    }
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const ZEND_MM_CHUNK_SIZE: size_t =
    (2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int =
    4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t =
    ZEND_MM_CHUNK_SIZE.wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
