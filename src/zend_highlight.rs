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
pub type _zend_encoding = php_zend_layout::ZendEncoding;

extern "C" {
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    static mut zend_printf: Option<unsafe extern "C" fn(*const ::core::ffi::c_char, ...) -> size_t>;
    static mut zend_write: zend_write_func_t;
    fn lex_scan(zendlval: *mut zval, elem: *mut zend_parser_stack_elem) -> ::core::ffi::c_int;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    static mut language_scanner_globals: zend_php_scanner_globals;
    fn zend_clear_exception();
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
pub type _zend_module_dep = php_zend_layout::ZendModuleDep;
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
pub type _zend_ast = php_zend_layout::ZendAst;
pub type zend_ast = _zend_ast;
pub type zend_ast_attr = uint16_t;
pub type zend_ast_kind = uint16_t;
pub type zend_stream_fsizer_t = Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> size_t>;
pub type zend_stream_reader_t = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_char, size_t) -> ssize_t,
>;
pub type zend_stream_closer_t = Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>;
pub type _zend_stream = php_zend_layout::ZendStream;
pub type zend_stream = _zend_stream;
pub type _zend_file_handle = php_zend_layout::ZendFileHandle<C2RustUnnamed_15, zend_string>;
pub type C2RustUnnamed_15 = php_zend_layout::C2rustunnamed15<FILE, zend_stream>;
pub type zend_file_handle = _zend_file_handle;
pub type zend_write_func_t =
    Option<unsafe extern "C" fn(*const ::core::ffi::c_char, size_t) -> size_t>;
pub type _zend_parser_stack_elem = php_zend_layout::ZendParserStackElem<zend_string, zend_ast>;
pub type zend_parser_stack_elem = _zend_parser_stack_elem;
pub type zend_stack = _zend_stack;
pub type _zend_stack = php_zend_layout::ZendStack;
pub type zend_encoding = _zend_encoding;
pub type _zend_php_scanner_globals = php_zend_layout::ZendPhpScannerGlobals<zend_file_handle, zend_stack, zend_ptr_stack, zend_encoding_filter, zend_encoding, zend_php_scanner_event>;
pub type zend_php_scanner_event = ::core::ffi::c_uint;
pub const ON_STOP: zend_php_scanner_event = 2;
pub const ON_FEEDBACK: zend_php_scanner_event = 1;
pub const ON_TOKEN: zend_php_scanner_event = 0;
pub type zend_encoding_filter = Option<
    unsafe extern "C" fn(
        *mut *mut ::core::ffi::c_uchar,
        *mut size_t,
        *const ::core::ffi::c_uchar,
        size_t,
    ) -> size_t,
>;
pub type zend_ptr_stack = _zend_ptr_stack;
pub type _zend_ptr_stack = php_zend_layout::ZendPtrStack;
pub type zend_php_scanner_globals = _zend_php_scanner_globals;
pub type zendtokentype = ::core::ffi::c_int;
pub const T_ERROR: zendtokentype = 412;
pub const T_BAD_CHARACTER: zendtokentype = 411;
pub const T_AMPERSAND_NOT_FOLLOWED_BY_VAR_OR_VARARG: zendtokentype = 410;
pub const T_AMPERSAND_FOLLOWED_BY_VAR_OR_VARARG: zendtokentype = 409;
pub const T_PIPE: zendtokentype = 408;
pub const T_POW_EQUAL: zendtokentype = 407;
pub const T_POW: zendtokentype = 406;
pub const T_COALESCE: zendtokentype = 405;
pub const T_ELLIPSIS: zendtokentype = 404;
pub const T_NS_SEPARATOR: zendtokentype = 403;
pub const T_PAAMAYIM_NEKUDOTAYIM: zendtokentype = 402;
pub const T_CURLY_OPEN: zendtokentype = 401;
pub const T_DOLLAR_OPEN_CURLY_BRACES: zendtokentype = 400;
pub const T_END_HEREDOC: zendtokentype = 399;
pub const T_START_HEREDOC: zendtokentype = 398;
pub const T_WHITESPACE: zendtokentype = 397;
pub const T_CLOSE_TAG: zendtokentype = 396;
pub const T_OPEN_TAG_WITH_ECHO: zendtokentype = 395;
pub const T_OPEN_TAG: zendtokentype = 394;
pub const T_DOC_COMMENT: zendtokentype = 393;
pub const T_COMMENT: zendtokentype = 392;
pub const T_DOUBLE_ARROW: zendtokentype = 391;
pub const T_NULLSAFE_OBJECT_OPERATOR: zendtokentype = 390;
pub const T_OBJECT_OPERATOR: zendtokentype = 389;
pub const T_VOID_CAST: zendtokentype = 388;
pub const T_UNSET_CAST: zendtokentype = 387;
pub const T_BOOL_CAST: zendtokentype = 386;
pub const T_OBJECT_CAST: zendtokentype = 385;
pub const T_ARRAY_CAST: zendtokentype = 384;
pub const T_STRING_CAST: zendtokentype = 383;
pub const T_DOUBLE_CAST: zendtokentype = 382;
pub const T_INT_CAST: zendtokentype = 381;
pub const T_DEC: zendtokentype = 380;
pub const T_INC: zendtokentype = 379;
pub const T_SR: zendtokentype = 378;
pub const T_SL: zendtokentype = 377;
pub const T_SPACESHIP: zendtokentype = 376;
pub const T_IS_GREATER_OR_EQUAL: zendtokentype = 375;
pub const T_IS_SMALLER_OR_EQUAL: zendtokentype = 374;
pub const T_IS_NOT_IDENTICAL: zendtokentype = 373;
pub const T_IS_IDENTICAL: zendtokentype = 372;
pub const T_IS_NOT_EQUAL: zendtokentype = 371;
pub const T_IS_EQUAL: zendtokentype = 370;
pub const T_BOOLEAN_AND: zendtokentype = 369;
pub const T_BOOLEAN_OR: zendtokentype = 368;
pub const T_COALESCE_EQUAL: zendtokentype = 367;
pub const T_SR_EQUAL: zendtokentype = 366;
pub const T_SL_EQUAL: zendtokentype = 365;
pub const T_XOR_EQUAL: zendtokentype = 364;
pub const T_OR_EQUAL: zendtokentype = 363;
pub const T_AND_EQUAL: zendtokentype = 362;
pub const T_MOD_EQUAL: zendtokentype = 361;
pub const T_CONCAT_EQUAL: zendtokentype = 360;
pub const T_DIV_EQUAL: zendtokentype = 359;
pub const T_MUL_EQUAL: zendtokentype = 358;
pub const T_MINUS_EQUAL: zendtokentype = 357;
pub const T_PLUS_EQUAL: zendtokentype = 356;
pub const T_ATTRIBUTE: zendtokentype = 355;
pub const T_NS_C: zendtokentype = 354;
pub const T_PROPERTY_C: zendtokentype = 353;
pub const T_FUNC_C: zendtokentype = 352;
pub const T_METHOD_C: zendtokentype = 351;
pub const T_TRAIT_C: zendtokentype = 350;
pub const T_CLASS_C: zendtokentype = 349;
pub const T_DIR: zendtokentype = 348;
pub const T_FILE: zendtokentype = 347;
pub const T_LINE: zendtokentype = 346;
pub const T_CALLABLE: zendtokentype = 345;
pub const T_ARRAY: zendtokentype = 344;
pub const T_LIST: zendtokentype = 343;
pub const T_NAMESPACE: zendtokentype = 342;
pub const T_IMPLEMENTS: zendtokentype = 341;
pub const T_EXTENDS: zendtokentype = 340;
pub const T_ENUM: zendtokentype = 339;
pub const T_INTERFACE: zendtokentype = 338;
pub const T_TRAIT: zendtokentype = 337;
pub const T_CLASS: zendtokentype = 336;
pub const T_HALT_COMPILER: zendtokentype = 335;
pub const T_EMPTY: zendtokentype = 334;
pub const T_ISSET: zendtokentype = 333;
pub const T_UNSET: zendtokentype = 332;
pub const T_VAR: zendtokentype = 331;
pub const T_READONLY: zendtokentype = 330;
pub const T_PUBLIC_SET: zendtokentype = 329;
pub const T_PROTECTED_SET: zendtokentype = 328;
pub const T_PRIVATE_SET: zendtokentype = 327;
pub const T_PUBLIC: zendtokentype = 326;
pub const T_PROTECTED: zendtokentype = 325;
pub const T_PRIVATE: zendtokentype = 324;
pub const T_FINAL: zendtokentype = 323;
pub const T_ABSTRACT: zendtokentype = 322;
pub const T_STATIC: zendtokentype = 321;
pub const T_GLOBAL: zendtokentype = 320;
pub const T_INSTEADOF: zendtokentype = 319;
pub const T_USE: zendtokentype = 318;
pub const T_THROW: zendtokentype = 317;
pub const T_FINALLY: zendtokentype = 316;
pub const T_CATCH: zendtokentype = 315;
pub const T_TRY: zendtokentype = 314;
pub const T_RETURN: zendtokentype = 313;
pub const T_CONST: zendtokentype = 312;
pub const T_FN: zendtokentype = 311;
pub const T_FUNCTION: zendtokentype = 310;
pub const T_GOTO: zendtokentype = 309;
pub const T_CONTINUE: zendtokentype = 308;
pub const T_BREAK: zendtokentype = 307;
pub const T_MATCH: zendtokentype = 306;
pub const T_DEFAULT: zendtokentype = 305;
pub const T_CASE: zendtokentype = 304;
pub const T_ENDSWITCH: zendtokentype = 303;
pub const T_SWITCH: zendtokentype = 302;
pub const T_AS: zendtokentype = 301;
pub const T_ENDDECLARE: zendtokentype = 300;
pub const T_DECLARE: zendtokentype = 299;
pub const T_ENDFOREACH: zendtokentype = 298;
pub const T_FOREACH: zendtokentype = 297;
pub const T_ENDFOR: zendtokentype = 296;
pub const T_FOR: zendtokentype = 295;
pub const T_ENDWHILE: zendtokentype = 294;
pub const T_WHILE: zendtokentype = 293;
pub const T_DO: zendtokentype = 292;
pub const T_ECHO: zendtokentype = 291;
pub const T_ENDIF: zendtokentype = 290;
pub const T_ELSE: zendtokentype = 289;
pub const T_ELSEIF: zendtokentype = 288;
pub const T_IF: zendtokentype = 287;
pub const T_EXIT: zendtokentype = 286;
pub const T_CLONE: zendtokentype = 285;
pub const T_NEW: zendtokentype = 284;
pub const T_INSTANCEOF: zendtokentype = 283;
pub const T_YIELD_FROM: zendtokentype = 282;
pub const T_YIELD: zendtokentype = 281;
pub const T_PRINT: zendtokentype = 280;
pub const T_LOGICAL_AND: zendtokentype = 279;
pub const T_LOGICAL_XOR: zendtokentype = 278;
pub const T_LOGICAL_OR: zendtokentype = 277;
pub const T_REQUIRE_ONCE: zendtokentype = 276;
pub const T_REQUIRE: zendtokentype = 275;
pub const T_EVAL: zendtokentype = 274;
pub const T_INCLUDE_ONCE: zendtokentype = 273;
pub const T_INCLUDE: zendtokentype = 272;
pub const T_NUM_STRING: zendtokentype = 271;
pub const T_STRING_VARNAME: zendtokentype = 270;
pub const T_CONSTANT_ENCAPSED_STRING: zendtokentype = 269;
pub const T_ENCAPSED_AND_WHITESPACE: zendtokentype = 268;
pub const T_INLINE_HTML: zendtokentype = 267;
pub const T_VARIABLE: zendtokentype = 266;
pub const T_NAME_QUALIFIED: zendtokentype = 265;
pub const T_NAME_RELATIVE: zendtokentype = 264;
pub const T_NAME_FULLY_QUALIFIED: zendtokentype = 263;
pub const T_STRING: zendtokentype = 262;
pub const T_DNUMBER: zendtokentype = 261;
pub const T_LNUMBER: zendtokentype = 260;
pub const T_NOELSE: zendtokentype = 259;
pub const PREC_ARROW_FUNCTION: zendtokentype = 258;
pub const ZENDUNDEF: zendtokentype = 257;
pub const ZENDerror: zendtokentype = 256;
pub const END: zendtokentype = 0;
pub const ZENDEMPTY: zendtokentype = -2;
pub type _zend_syntax_highlighter_ini = php_zend_layout::ZendSyntaxHighlighterIni;
pub type zend_syntax_highlighter_ini = _zend_syntax_highlighter_ini;
pub const IS_UNDEF: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_get_type(mut pz: *const zval) -> uint8_t {
    return (*pz).u1.v.type_0;
}
#[inline(always)]
unsafe extern "C" fn zend_gc_delref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_sub(1);
    return (*p).refcount;
}
#[inline(always)]
unsafe extern "C" fn zval_delref_p(mut pz: *mut zval) -> uint32_t {
    return zend_gc_delref(&raw mut (*(*pz).value.counted).gc);
}
#[inline(always)]
unsafe extern "C" fn zval_ptr_dtor_str(mut zval_ptr: *mut zval) {
    if crate::zend_type_core::TypeFlags::new((*zval_ptr).u1.v.type_flags).is_nonzero()
        && zval_delref_p(zval_ptr) == 0
    {
        _efree((*zval_ptr).value.str_0 as *mut ::core::ffi::c_void);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_html_putc(mut c: ::core::ffi::c_char) {
    match crate::zend_highlight_core::html_escape(c as u8) {
        Some(rep) => {
            zend_write.expect("non-null function pointer")(
                rep.as_ptr() as *const ::core::ffi::c_char,
                rep.len(),
            );
        }
        None => {
            zend_write.expect("non-null function pointer")(&raw mut c, 1 as size_t);
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn zend_html_puts(mut s: *const ::core::ffi::c_char, mut len: size_t) {
    let mut ptr: *const ::core::ffi::c_uchar = s as *const ::core::ffi::c_uchar;
    let mut end: *const ::core::ffi::c_uchar = ptr.offset(len as isize);
    let mut filtered: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<::core::ffi::c_uchar>();
    let mut filtered_len: size_t = 0;
    if language_scanner_globals.output_filter.is_some() {
        language_scanner_globals
            .output_filter
            .expect("non-null function pointer")(
            &raw mut filtered,
            &raw mut filtered_len,
            ptr,
            len,
        );
        ptr = filtered;
        end = filtered.offset(filtered_len as isize);
    }
    while ptr < end {
        if *ptr as ::core::ffi::c_int == ' ' as i32 {
            loop {
                zend_html_putc(*ptr as ::core::ffi::c_char);
                ptr = ptr.offset(1);
                if !(ptr < end && *ptr as ::core::ffi::c_int == ' ' as i32) {
                    break;
                }
            }
        } else {
            let fresh0 = ptr;
            ptr = ptr.offset(1);
            zend_html_putc(*fresh0 as ::core::ffi::c_char);
        }
    }
    if language_scanner_globals.output_filter.is_some() {
        _efree(filtered as *mut ::core::ffi::c_void);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_highlight(
    mut syntax_highlighter_ini: *mut zend_syntax_highlighter_ini,
) {
    let mut token: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut token_type: ::core::ffi::c_int = 0;
    let mut last_color: *mut ::core::ffi::c_char = (*syntax_highlighter_ini).highlight_html;
    let mut next_color: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    zend_printf.expect("non-null function pointer")(
        b"<pre><code style=\"color: %s\">\0" as *const u8 as *const ::core::ffi::c_char,
        last_color,
    );
    loop {
        token_type = lex_scan(
            &raw mut token,
            ::core::ptr::null_mut::<zend_parser_stack_elem>(),
        );
        if !(crate::zend_type_core::value_is_nonzero(token_type)) {
            break;
        }
        match crate::zend_highlight_core::highlight_class(token_type) {
            crate::zend_highlight_core::HighlightClass::Html => {
                next_color = (*syntax_highlighter_ini).highlight_html;
            }
            crate::zend_highlight_core::HighlightClass::Comment => {
                next_color = (*syntax_highlighter_ini).highlight_comment;
            }
            crate::zend_highlight_core::HighlightClass::Default => {
                next_color = (*syntax_highlighter_ini).highlight_default;
            }
            crate::zend_highlight_core::HighlightClass::String => {
                next_color = (*syntax_highlighter_ini).highlight_string;
            }
            crate::zend_highlight_core::HighlightClass::Whitespace => {
                zend_html_puts(
                    language_scanner_globals.yy_text as *mut ::core::ffi::c_char,
                    language_scanner_globals.yy_leng as size_t,
                );
                token.u1.type_info = IS_UNDEF as uint32_t;
                continue;
            }
            crate::zend_highlight_core::HighlightClass::KeywordOrDefault => {
                if zval_get_type(&raw mut token) as ::core::ffi::c_int == IS_UNDEF {
                    next_color = (*syntax_highlighter_ini).highlight_keyword;
                } else {
                    next_color = (*syntax_highlighter_ini).highlight_default;
                }
            }
        }
        if last_color != next_color {
            if last_color != (*syntax_highlighter_ini).highlight_html {
                zend_printf.expect("non-null function pointer")(
                    b"</span>\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            last_color = next_color;
            if last_color != (*syntax_highlighter_ini).highlight_html {
                zend_printf.expect("non-null function pointer")(
                    b"<span style=\"color: %s\">\0" as *const u8 as *const ::core::ffi::c_char,
                    last_color,
                );
            }
        }
        zend_html_puts(
            language_scanner_globals.yy_text as *mut ::core::ffi::c_char,
            language_scanner_globals.yy_leng as size_t,
        );
        if zval_get_type(&raw mut token) as ::core::ffi::c_int == IS_STRING
            && !crate::zend_highlight_core::keep_token_string(token_type)
        {
            zval_ptr_dtor_str(&raw mut token);
        }
        token.u1.type_info = IS_UNDEF as uint32_t;
    }
    if last_color != (*syntax_highlighter_ini).highlight_html {
        zend_printf.expect("non-null function pointer")(
            b"</span>\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    zend_printf.expect("non-null function pointer")(
        b"</code></pre>\0" as *const u8 as *const ::core::ffi::c_char,
    );
    zend_clear_exception();
}
#[no_mangle]
pub unsafe extern "C" fn zend_strip() {
    let mut token: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut token_type: ::core::ffi::c_int = 0;
    let mut prev_space: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    loop {
        token_type = lex_scan(
            &raw mut token,
            ::core::ptr::null_mut::<zend_parser_stack_elem>(),
        );
        if !(crate::zend_type_core::value_is_nonzero(token_type)) {
            break;
        }
        match crate::zend_highlight_core::strip_action(token_type) {
            crate::zend_highlight_core::StripAction::Space => {
                if crate::zend_type_core::value_is_zero(prev_space) {
                    zend_write.expect("non-null function pointer")(
                        b" \0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    );
                    prev_space = 1 as ::core::ffi::c_int;
                }
            }
            crate::zend_highlight_core::StripAction::Drop => {}
            crate::zend_highlight_core::StripAction::OpenTagEcho => {
                zend_write.expect("non-null function pointer")(
                    language_scanner_globals.yy_text as *mut ::core::ffi::c_char,
                    language_scanner_globals.yy_leng as size_t,
                );
                if lex_scan(
                    &raw mut token,
                    ::core::ptr::null_mut::<zend_parser_stack_elem>(),
                ) != T_WHITESPACE as ::core::ffi::c_int
                {
                    zend_write.expect("non-null function pointer")(
                        language_scanner_globals.yy_text as *mut ::core::ffi::c_char,
                        language_scanner_globals.yy_leng as size_t,
                    );
                }
                zend_write.expect("non-null function pointer")(
                    b"\n\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as size_t)
                        .wrapping_sub(1 as size_t),
                );
                prev_space = 1 as ::core::ffi::c_int;
                token.u1.type_info = IS_UNDEF as uint32_t;
                continue;
            }
            crate::zend_highlight_core::StripAction::Print => {
                zend_write.expect("non-null function pointer")(
                    language_scanner_globals.yy_text as *mut ::core::ffi::c_char,
                    language_scanner_globals.yy_leng as size_t,
                );
                if zval_get_type(&raw mut token) as ::core::ffi::c_int == IS_STRING
                    && !crate::zend_highlight_core::keep_token_string(token_type)
                {
                    zval_ptr_dtor_str(&raw mut token);
                }
                prev_space = 0 as ::core::ffi::c_int;
                token.u1.type_info = IS_UNDEF as uint32_t;
                continue;
            }
        }
        token.u1.type_info = IS_UNDEF as uint32_t;
    }
    zend_clear_exception();
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
