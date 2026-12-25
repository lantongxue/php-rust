// Opaque forward declarations (c2rust emitted these as extern types,
// which are unstable on stable Rust; empty repr(C) structs are equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct _IO_wide_data {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _IO_codecvt {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _IO_marker {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _zend_unserialize_data {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _zend_serialize_data {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _MagickWand {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _PixelWand {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _DrawingWand {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _PixelIterator {
    _private: [u8; 0],
}
extern "C" {
    fn strtol(
        __nptr: *const ::core::ffi::c_char,
        __endptr: *mut *mut ::core::ffi::c_char,
        __base: ::core::ffi::c_int,
    ) -> ::core::ffi::c_long;
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn strncasecmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn fclose(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn fopen(
        __filename: *const ::core::ffi::c_char,
        __modes: *const ::core::ffi::c_char,
    ) -> *mut FILE;
    fn fprintf(
        __stream: *mut FILE,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn ceil(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn floor(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn zend_error(type_0: ::core::ffi::c_int, format: *const ::core::ffi::c_char, ...);
    fn zend_declare_class_constant_long(
        ce: *mut zend_class_entry,
        name: *const ::core::ffi::c_char,
        name_length: size_t,
        value: zend_long,
    );
    fn zend_declare_class_constant_string(
        ce: *mut zend_class_entry,
        name: *const ::core::ffi::c_char,
        name_length: size_t,
        value: *const ::core::ffi::c_char,
    );
    fn zend_call_function(
        fci: *mut zend_fcall_info,
        fci_cache: *mut zend_fcall_info_cache,
    ) -> zend_result;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _ecalloc(nmemb: size_t, size: size_t) -> *mut ::core::ffi::c_void;
    fn _estrdup(s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn access(
        __name: *const ::core::ffi::c_char,
        __type: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn zend_hash_str_find(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
    ) -> *mut zval;
    fn zend_array_dup(source: *const HashTable) -> *mut HashTable;
    fn zval_ptr_dtor(zval_ptr: *mut zval);
    fn instanceof_function_slow(
        instance_ce: *const zend_class_entry,
        ce: *const zend_class_entry,
    ) -> bool;
    fn _convert_to_string(op: *mut zval);
    fn convert_to_double(op: *mut zval);
    fn zval_get_long_func(op: *const zval, is_strict: bool) -> zend_long;
    fn zval_get_double_func(op: *const zval) -> ::core::ffi::c_double;
    fn php_error_docref(
        docref: *const ::core::ffi::c_char,
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn php_check_open_basedir_ex(
        path: *const ::core::ffi::c_char,
        warn: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn MagickGetException(
        _: *const MagickWand,
        _: *mut ExceptionType,
    ) -> *mut ::core::ffi::c_char;
    fn MagickClearException(_: *mut MagickWand) -> MagickBooleanType;
    fn DestroyMagickWand(_: *mut MagickWand) -> *mut MagickWand;
    fn MagickRelinquishMemory(_: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void;
    fn PixelGetException(
        _: *const PixelWand,
        _: *mut ExceptionType,
    ) -> *mut ::core::ffi::c_char;
    fn PixelClearException(_: *mut PixelWand) -> MagickBooleanType;
    fn PixelSetColor(
        _: *mut PixelWand,
        _: *const ::core::ffi::c_char,
    ) -> MagickBooleanType;
    fn ClonePixelWand(_: *const PixelWand) -> *mut PixelWand;
    fn DestroyPixelWand(_: *mut PixelWand) -> *mut PixelWand;
    fn NewPixelWand() -> *mut PixelWand;
    fn PixelSetOpacity(_: *mut PixelWand, _: ::core::ffi::c_double);
    fn DrawGetException(
        _: *const DrawingWand,
        _: *mut ExceptionType,
    ) -> *mut ::core::ffi::c_char;
    fn DestroyDrawingWand(_: *mut DrawingWand) -> *mut DrawingWand;
    fn DrawClearException(_: *mut DrawingWand) -> MagickBooleanType;
    fn PixelGetIteratorException(
        _: *const PixelIterator,
        _: *mut ExceptionType,
    ) -> *mut ::core::ffi::c_char;
    fn PixelClearIteratorException(_: *mut PixelIterator) -> MagickBooleanType;
    fn MagickQueryFonts(
        _: *const ::core::ffi::c_char,
        _: *mut size_t,
    ) -> *mut *mut ::core::ffi::c_char;
    fn MagickGetImageHeight(_: *mut MagickWand) -> size_t;
    fn MagickGetImageWidth(_: *mut MagickWand) -> size_t;
    fn MagickGetNumberImages(_: *mut MagickWand) -> size_t;
    fn zend_throw_exception(
        exception_ce: *mut zend_class_entry,
        message: *const ::core::ffi::c_char,
        code: zend_long,
    ) -> *mut zend_object;
    fn zend_throw_exception_ex(
        exception_ce: *mut zend_class_entry,
        code: zend_long,
        format: *const ::core::ffi::c_char,
        ...
    ) -> *mut zend_object;
    fn setlocale(
        __category: ::core::ffi::c_int,
        __locale: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    static mut imagick_globals: zend_imagick_globals;
    static mut php_imagick_sc_entry: *mut zend_class_entry;
    static mut php_imagick_exception_class_entry: *mut zend_class_entry;
    static mut php_imagickdraw_exception_class_entry: *mut zend_class_entry;
    static mut php_imagickpixel_sc_entry: *mut zend_class_entry;
    static mut php_imagickpixel_exception_class_entry: *mut zend_class_entry;
    static mut php_imagickpixeliterator_exception_class_entry: *mut zend_class_entry;
    static mut php_imagickkernel_exception_class_entry: *mut zend_class_entry;
}
pub type size_t = usize;
pub type __uint8_t = u8;
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __uint64_t = u64;
pub type __off_t = ::core::ffi::c_long;
pub type __off64_t = ::core::ffi::c_long;
pub type int64_t = __int64_t;
pub type uint8_t = __uint8_t;
pub type uint16_t = __uint16_t;
pub type uint32_t = __uint32_t;
pub type uint64_t = __uint64_t;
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
pub type zend_object_get_properties_for_t = Option<
    unsafe extern "C" fn(*mut zend_object, zend_prop_purpose) -> *mut zend_array,
>;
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
    pub module_startup_func: Option<
        unsafe extern "C" fn(::core::ffi::c_int, ::core::ffi::c_int) -> zend_result,
    >,
    pub module_shutdown_func: Option<
        unsafe extern "C" fn(::core::ffi::c_int, ::core::ffi::c_int) -> zend_result,
    >,
    pub request_startup_func: Option<
        unsafe extern "C" fn(::core::ffi::c_int, ::core::ffi::c_int) -> zend_result,
    >,
    pub request_shutdown_func: Option<
        unsafe extern "C" fn(::core::ffi::c_int, ::core::ffi::c_int) -> zend_result,
    >,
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
pub type zif_handler = Option<
    unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
>;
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
    pub displayer: Option<
        unsafe extern "C" fn(*mut zend_ini_entry, ::core::ffi::c_int) -> (),
    >,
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
    pub displayer: Option<
        unsafe extern "C" fn(*mut zend_ini_entry, ::core::ffi::c_int) -> (),
    >,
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
    pub get_static_method: Option<
        unsafe extern "C" fn(
            *mut zend_class_entry,
            *mut zend_string,
        ) -> *mut zend_function,
    >,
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
    pub get_current_data: Option<
        unsafe extern "C" fn(*mut zend_object_iterator) -> *mut zval,
    >,
    pub get_current_key: Option<
        unsafe extern "C" fn(*mut zend_object_iterator, *mut zval) -> (),
    >,
    pub move_forward: Option<unsafe extern "C" fn(*mut zend_object_iterator) -> ()>,
    pub rewind: Option<unsafe extern "C" fn(*mut zend_object_iterator) -> ()>,
    pub invalidate_current: Option<
        unsafe extern "C" fn(*mut zend_object_iterator) -> (),
    >,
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
    pub create_object: Option<
        unsafe extern "C" fn(*mut zend_class_entry) -> *mut zend_object,
    >,
    pub interface_gets_implemented: Option<
        unsafe extern "C" fn(
            *mut zend_class_entry,
            *mut zend_class_entry,
        ) -> ::core::ffi::c_int,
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
pub type zend_object_compare_t = Option<
    unsafe extern "C" fn(*mut zval, *mut zval) -> ::core::ffi::c_int,
>;
pub type zend_object_do_operation_t = Option<
    unsafe extern "C" fn(uint8_t, *mut zval, *mut zval, *mut zval) -> zend_result,
>;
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
pub type zend_object_get_debug_info_t = Option<
    unsafe extern "C" fn(*mut zend_object, *mut ::core::ffi::c_int) -> *mut HashTable,
>;
pub type zend_object_count_elements_t = Option<
    unsafe extern "C" fn(*mut zend_object, *mut zend_long) -> zend_result,
>;
pub type zend_object_cast_t = Option<
    unsafe extern "C" fn(*mut zend_object, *mut zval, ::core::ffi::c_int) -> zend_result,
>;
pub type zend_object_get_class_name_t = Option<
    unsafe extern "C" fn(*const zend_object) -> *mut zend_string,
>;
pub type zend_object_get_constructor_t = Option<
    unsafe extern "C" fn(*mut zend_object) -> *mut zend_function,
>;
pub type zend_object_get_method_t = Option<
    unsafe extern "C" fn(
        *mut *mut zend_object,
        *mut zend_string,
        *const zval,
    ) -> *mut zend_function,
>;
pub type zend_object_get_properties_t = Option<
    unsafe extern "C" fn(*mut zend_object) -> *mut HashTable,
>;
pub type zend_object_unset_dimension_t = Option<
    unsafe extern "C" fn(*mut zend_object, *mut zval) -> (),
>;
pub type zend_object_has_dimension_t = Option<
    unsafe extern "C" fn(
        *mut zend_object,
        *mut zval,
        ::core::ffi::c_int,
    ) -> ::core::ffi::c_int,
>;
pub type zend_object_unset_property_t = Option<
    unsafe extern "C" fn(
        *mut zend_object,
        *mut zend_string,
        *mut *mut ::core::ffi::c_void,
    ) -> (),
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
pub type zend_object_write_dimension_t = Option<
    unsafe extern "C" fn(*mut zend_object, *mut zval, *mut zval) -> (),
>;
pub type zend_object_read_dimension_t = Option<
    unsafe extern "C" fn(
        *mut zend_object,
        *mut zval,
        ::core::ffi::c_int,
        *mut zval,
    ) -> *mut zval,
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
pub type zend_object_clone_obj_t = Option<
    unsafe extern "C" fn(*mut zend_object) -> *mut zend_object,
>;
pub type zend_object_dtor_obj_t = Option<unsafe extern "C" fn(*mut zend_object) -> ()>;
pub type zend_object_free_obj_t = Option<unsafe extern "C" fn(*mut zend_object) -> ()>;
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
pub type zend_bool = bool;
pub type MagickWand = _MagickWand;
pub type MagickOffsetType = ::core::ffi::c_longlong;
pub type MagickSizeType = ::core::ffi::c_ulonglong;
pub type C2RustUnnamed_15 = ::core::ffi::c_uint;
pub const DefaultChannels: C2RustUnnamed_15 = 134217719;
pub const SyncChannels: C2RustUnnamed_15 = 256;
pub const GrayChannels: C2RustUnnamed_15 = 128;
pub const RGBChannels: C2RustUnnamed_15 = 128;
pub const TrueAlphaChannel: C2RustUnnamed_15 = 64;
pub const AllChannels: C2RustUnnamed_15 = 134217727;
pub const CompositeChannels: C2RustUnnamed_15 = 47;
pub const IndexChannel: C2RustUnnamed_15 = 32;
pub const BlackChannel: C2RustUnnamed_15 = 32;
pub const MatteChannel: C2RustUnnamed_15 = 8;
pub const OpacityChannel: C2RustUnnamed_15 = 8;
pub const AlphaChannel: C2RustUnnamed_15 = 8;
pub const YellowChannel: C2RustUnnamed_15 = 4;
pub const BlueChannel: C2RustUnnamed_15 = 4;
pub const MagentaChannel: C2RustUnnamed_15 = 2;
pub const GreenChannel: C2RustUnnamed_15 = 2;
pub const CyanChannel: C2RustUnnamed_15 = 1;
pub const GrayChannel: C2RustUnnamed_15 = 1;
pub const RedChannel: C2RustUnnamed_15 = 1;
pub const UndefinedChannel: C2RustUnnamed_15 = 0;
pub type MagickBooleanType = ::core::ffi::c_uint;
pub const MagickTrue: MagickBooleanType = 1;
pub const MagickFalse: MagickBooleanType = 0;
pub type ExceptionType = ::core::ffi::c_uint;
pub const PolicyFatalError: ExceptionType = 799;
pub const ConfigureFatalError: ExceptionType = 795;
pub const RegistryFatalError: ExceptionType = 790;
pub const MonitorFatalError: ExceptionType = 785;
pub const XServerFatalError: ExceptionType = 780;
pub const RandomFatalError: ExceptionType = 775;
pub const WandFatalError: ExceptionType = 770;
pub const ImageFatalError: ExceptionType = 765;
pub const DrawFatalError: ExceptionType = 760;
pub const ModuleFatalError: ExceptionType = 755;
pub const FilterFatalError: ExceptionType = 752;
pub const CoderFatalError: ExceptionType = 750;
pub const CacheFatalError: ExceptionType = 745;
pub const StreamFatalError: ExceptionType = 740;
pub const BlobFatalError: ExceptionType = 735;
pub const FileOpenFatalError: ExceptionType = 730;
pub const CorruptImageFatalError: ExceptionType = 725;
pub const MissingDelegateFatalError: ExceptionType = 720;
pub const DelegateFatalError: ExceptionType = 715;
pub const OptionFatalError: ExceptionType = 710;
pub const TypeFatalError: ExceptionType = 705;
pub const ResourceLimitFatalError: ExceptionType = 700;
pub const FatalErrorException: ExceptionType = 700;
pub const PolicyError: ExceptionType = 499;
pub const ConfigureError: ExceptionType = 495;
pub const RegistryError: ExceptionType = 490;
pub const MonitorError: ExceptionType = 485;
pub const XServerError: ExceptionType = 480;
pub const RandomError: ExceptionType = 475;
pub const WandError: ExceptionType = 470;
pub const ImageError: ExceptionType = 465;
pub const DrawError: ExceptionType = 460;
pub const ModuleError: ExceptionType = 455;
pub const FilterError: ExceptionType = 452;
pub const CoderError: ExceptionType = 450;
pub const CacheError: ExceptionType = 445;
pub const StreamError: ExceptionType = 440;
pub const BlobError: ExceptionType = 435;
pub const FileOpenError: ExceptionType = 430;
pub const CorruptImageError: ExceptionType = 425;
pub const MissingDelegateError: ExceptionType = 420;
pub const DelegateError: ExceptionType = 415;
pub const OptionError: ExceptionType = 410;
pub const TypeError: ExceptionType = 405;
pub const ResourceLimitError: ExceptionType = 400;
pub const ErrorException: ExceptionType = 400;
pub const PolicyWarning: ExceptionType = 399;
pub const ConfigureWarning: ExceptionType = 395;
pub const RegistryWarning: ExceptionType = 390;
pub const MonitorWarning: ExceptionType = 385;
pub const XServerWarning: ExceptionType = 380;
pub const RandomWarning: ExceptionType = 375;
pub const WandWarning: ExceptionType = 370;
pub const ImageWarning: ExceptionType = 365;
pub const DrawWarning: ExceptionType = 360;
pub const ModuleWarning: ExceptionType = 355;
pub const FilterWarning: ExceptionType = 352;
pub const CoderWarning: ExceptionType = 350;
pub const CacheWarning: ExceptionType = 345;
pub const StreamWarning: ExceptionType = 340;
pub const BlobWarning: ExceptionType = 335;
pub const FileOpenWarning: ExceptionType = 330;
pub const CorruptImageWarning: ExceptionType = 325;
pub const MissingDelegateWarning: ExceptionType = 320;
pub const DelegateWarning: ExceptionType = 315;
pub const OptionWarning: ExceptionType = 310;
pub const TypeWarning: ExceptionType = 305;
pub const ResourceLimitWarning: ExceptionType = 300;
pub const WarningException: ExceptionType = 300;
pub const UndefinedException: ExceptionType = 0;
pub type C2RustUnnamed_16 = ::core::ffi::c_uint;
pub const PaletteBilevelMatteType: C2RustUnnamed_16 = 11;
pub const OptimizeType: C2RustUnnamed_16 = 10;
pub const ColorSeparationMatteType: C2RustUnnamed_16 = 9;
pub const ColorSeparationType: C2RustUnnamed_16 = 8;
pub const TrueColorMatteType: C2RustUnnamed_16 = 7;
pub const TrueColorType: C2RustUnnamed_16 = 6;
pub const PaletteMatteType: C2RustUnnamed_16 = 5;
pub const PaletteType: C2RustUnnamed_16 = 4;
pub const GrayscaleMatteType: C2RustUnnamed_16 = 3;
pub const GrayscaleType: C2RustUnnamed_16 = 2;
pub const BilevelType: C2RustUnnamed_16 = 1;
pub const UndefinedType: C2RustUnnamed_16 = 0;
pub type C2RustUnnamed_17 = ::core::ffi::c_uint;
pub const CatromInterpolatePixel: C2RustUnnamed_17 = 13;
pub const BackgroundInterpolatePixel: C2RustUnnamed_17 = 12;
pub const BlendInterpolatePixel: C2RustUnnamed_17 = 11;
pub const Average16InterpolatePixel: C2RustUnnamed_17 = 10;
pub const Average9InterpolatePixel: C2RustUnnamed_17 = 9;
pub const SplineInterpolatePixel: C2RustUnnamed_17 = 8;
pub const NearestNeighborInterpolatePixel: C2RustUnnamed_17 = 7;
pub const MeshInterpolatePixel: C2RustUnnamed_17 = 6;
pub const IntegerInterpolatePixel: C2RustUnnamed_17 = 5;
pub const FilterInterpolatePixel: C2RustUnnamed_17 = 4;
pub const BilinearInterpolatePixel: C2RustUnnamed_17 = 3;
pub const BicubicInterpolatePixel: C2RustUnnamed_17 = 2;
pub const AverageInterpolatePixel: C2RustUnnamed_17 = 1;
pub const UndefinedInterpolatePixel: C2RustUnnamed_17 = 0;
pub type C2RustUnnamed_18 = ::core::ffi::c_uint;
pub const PreviousDispose: C2RustUnnamed_18 = 3;
pub const BackgroundDispose: C2RustUnnamed_18 = 2;
pub const NoneDispose: C2RustUnnamed_18 = 1;
pub const UndefinedDispose: C2RustUnnamed_18 = 0;
pub const UnrecognizedDispose: C2RustUnnamed_18 = 0;
pub type C2RustUnnamed_19 = ::core::ffi::c_uint;
pub const StereoCompositeOp: C2RustUnnamed_19 = 69;
pub const HardMixCompositeOp: C2RustUnnamed_19 = 68;
pub const LightenIntensityCompositeOp: C2RustUnnamed_19 = 67;
pub const DarkenIntensityCompositeOp: C2RustUnnamed_19 = 66;
pub const MinusSrcCompositeOp: C2RustUnnamed_19 = 65;
pub const DivideSrcCompositeOp: C2RustUnnamed_19 = 64;
pub const MathematicsCompositeOp: C2RustUnnamed_19 = 63;
pub const LinearBurnCompositeOp: C2RustUnnamed_19 = 62;
pub const LinearDodgeCompositeOp: C2RustUnnamed_19 = 61;
pub const PinLightCompositeOp: C2RustUnnamed_19 = 60;
pub const VividLightCompositeOp: C2RustUnnamed_19 = 59;
pub const PegtopLightCompositeOp: C2RustUnnamed_19 = 58;
pub const BlurCompositeOp: C2RustUnnamed_19 = 57;
pub const DistortCompositeOp: C2RustUnnamed_19 = 56;
pub const DivideDstCompositeOp: C2RustUnnamed_19 = 55;
pub const XorCompositeOp: C2RustUnnamed_19 = 54;
pub const ThresholdCompositeOp: C2RustUnnamed_19 = 53;
pub const ModulusSubtractCompositeOp: C2RustUnnamed_19 = 52;
pub const SrcOverCompositeOp: C2RustUnnamed_19 = 51;
pub const SrcOutCompositeOp: C2RustUnnamed_19 = 50;
pub const SrcInCompositeOp: C2RustUnnamed_19 = 49;
pub const SrcCompositeOp: C2RustUnnamed_19 = 48;
pub const SrcAtopCompositeOp: C2RustUnnamed_19 = 47;
pub const SoftLightCompositeOp: C2RustUnnamed_19 = 46;
pub const ScreenCompositeOp: C2RustUnnamed_19 = 45;
pub const SaturateCompositeOp: C2RustUnnamed_19 = 44;
pub const ReplaceCompositeOp: C2RustUnnamed_19 = 43;
pub const PlusCompositeOp: C2RustUnnamed_19 = 42;
pub const OverlayCompositeOp: C2RustUnnamed_19 = 41;
pub const OverCompositeOp: C2RustUnnamed_19 = 40;
pub const OutCompositeOp: C2RustUnnamed_19 = 39;
pub const MultiplyCompositeOp: C2RustUnnamed_19 = 38;
pub const ModulateCompositeOp: C2RustUnnamed_19 = 37;
pub const MinusDstCompositeOp: C2RustUnnamed_19 = 36;
pub const LuminizeCompositeOp: C2RustUnnamed_19 = 35;
pub const LinearLightCompositeOp: C2RustUnnamed_19 = 34;
pub const LightenCompositeOp: C2RustUnnamed_19 = 33;
pub const InCompositeOp: C2RustUnnamed_19 = 32;
pub const HueCompositeOp: C2RustUnnamed_19 = 31;
pub const HardLightCompositeOp: C2RustUnnamed_19 = 30;
pub const ExclusionCompositeOp: C2RustUnnamed_19 = 29;
pub const DissolveCompositeOp: C2RustUnnamed_19 = 28;
pub const DisplaceCompositeOp: C2RustUnnamed_19 = 27;
pub const DifferenceCompositeOp: C2RustUnnamed_19 = 26;
pub const DstOverCompositeOp: C2RustUnnamed_19 = 25;
pub const DstOutCompositeOp: C2RustUnnamed_19 = 24;
pub const DstInCompositeOp: C2RustUnnamed_19 = 23;
pub const DstCompositeOp: C2RustUnnamed_19 = 22;
pub const DstAtopCompositeOp: C2RustUnnamed_19 = 21;
pub const DarkenCompositeOp: C2RustUnnamed_19 = 20;
pub const CopyYellowCompositeOp: C2RustUnnamed_19 = 19;
pub const CopyRedCompositeOp: C2RustUnnamed_19 = 18;
pub const CopyOpacityCompositeOp: C2RustUnnamed_19 = 17;
pub const CopyMagentaCompositeOp: C2RustUnnamed_19 = 16;
pub const CopyGreenCompositeOp: C2RustUnnamed_19 = 15;
pub const CopyCyanCompositeOp: C2RustUnnamed_19 = 14;
pub const CopyCompositeOp: C2RustUnnamed_19 = 13;
pub const CopyBlueCompositeOp: C2RustUnnamed_19 = 12;
pub const CopyBlackCompositeOp: C2RustUnnamed_19 = 11;
pub const ColorizeCompositeOp: C2RustUnnamed_19 = 10;
pub const ColorDodgeCompositeOp: C2RustUnnamed_19 = 9;
pub const ColorBurnCompositeOp: C2RustUnnamed_19 = 8;
pub const ClearCompositeOp: C2RustUnnamed_19 = 7;
pub const ChangeMaskCompositeOp: C2RustUnnamed_19 = 6;
pub const BumpmapCompositeOp: C2RustUnnamed_19 = 5;
pub const BlendCompositeOp: C2RustUnnamed_19 = 4;
pub const AtopCompositeOp: C2RustUnnamed_19 = 3;
pub const ModulusAddCompositeOp: C2RustUnnamed_19 = 2;
pub const NoCompositeOp: C2RustUnnamed_19 = 1;
pub const UndefinedCompositeOp: C2RustUnnamed_19 = 0;
pub type C2RustUnnamed_20 = ::core::ffi::c_uint;
pub const StaticGravity: C2RustUnnamed_20 = 10;
pub const SouthEastGravity: C2RustUnnamed_20 = 9;
pub const SouthGravity: C2RustUnnamed_20 = 8;
pub const SouthWestGravity: C2RustUnnamed_20 = 7;
pub const EastGravity: C2RustUnnamed_20 = 6;
pub const CenterGravity: C2RustUnnamed_20 = 5;
pub const WestGravity: C2RustUnnamed_20 = 4;
pub const NorthEastGravity: C2RustUnnamed_20 = 3;
pub const NorthGravity: C2RustUnnamed_20 = 2;
pub const NorthWestGravity: C2RustUnnamed_20 = 1;
pub const ForgetGravity: C2RustUnnamed_20 = 0;
pub const UndefinedGravity: C2RustUnnamed_20 = 0;
pub type C2RustUnnamed_21 = ::core::ffi::c_uint;
pub const PNGInterlace: C2RustUnnamed_21 = 7;
pub const JPEGInterlace: C2RustUnnamed_21 = 6;
pub const GIFInterlace: C2RustUnnamed_21 = 5;
pub const PartitionInterlace: C2RustUnnamed_21 = 4;
pub const PlaneInterlace: C2RustUnnamed_21 = 3;
pub const LineInterlace: C2RustUnnamed_21 = 2;
pub const NoInterlace: C2RustUnnamed_21 = 1;
pub const UndefinedInterlace: C2RustUnnamed_21 = 0;
pub type C2RustUnnamed_22 = ::core::ffi::c_uint;
pub const SentinelFilter: C2RustUnnamed_22 = 31;
pub const LanczosRadiusFilter: C2RustUnnamed_22 = 30;
pub const SplineFilter: C2RustUnnamed_22 = 29;
pub const CosineFilter: C2RustUnnamed_22 = 28;
pub const RobidouxSharpFilter: C2RustUnnamed_22 = 27;
pub const RobidouxFilter: C2RustUnnamed_22 = 26;
pub const Lanczos2SharpFilter: C2RustUnnamed_22 = 25;
pub const Lanczos2Filter: C2RustUnnamed_22 = 24;
pub const LanczosSharpFilter: C2RustUnnamed_22 = 23;
pub const LanczosFilter: C2RustUnnamed_22 = 22;
pub const LagrangeFilter: C2RustUnnamed_22 = 21;
pub const BartlettFilter: C2RustUnnamed_22 = 20;
pub const BohmanFilter: C2RustUnnamed_22 = 19;
pub const ParzenFilter: C2RustUnnamed_22 = 18;
pub const WelshFilter: C2RustUnnamed_22 = 17;
pub const KaiserFilter: C2RustUnnamed_22 = 16;
pub const SincFastFilter: C2RustUnnamed_22 = 15;
pub const SincFilter: C2RustUnnamed_22 = 14;
pub const JincFilter: C2RustUnnamed_22 = 13;
pub const MitchellFilter: C2RustUnnamed_22 = 12;
pub const CatromFilter: C2RustUnnamed_22 = 11;
pub const CubicFilter: C2RustUnnamed_22 = 10;
pub const QuadraticFilter: C2RustUnnamed_22 = 9;
pub const GaussianFilter: C2RustUnnamed_22 = 8;
pub const BlackmanFilter: C2RustUnnamed_22 = 7;
pub const HammingFilter: C2RustUnnamed_22 = 6;
pub const HanningFilter: C2RustUnnamed_22 = 5;
pub const HermiteFilter: C2RustUnnamed_22 = 4;
pub const TriangleFilter: C2RustUnnamed_22 = 3;
pub const BoxFilter: C2RustUnnamed_22 = 2;
pub const PointFilter: C2RustUnnamed_22 = 1;
pub const UndefinedFilter: C2RustUnnamed_22 = 0;
pub type C2RustUnnamed_23 = ::core::ffi::c_uint;
pub const PixelsPerCentimeterResolution: C2RustUnnamed_23 = 2;
pub const PixelsPerInchResolution: C2RustUnnamed_23 = 1;
pub const UndefinedResolution: C2RustUnnamed_23 = 0;
pub type C2RustUnnamed_24 = ::core::ffi::c_uint;
pub const RelativeIntent: C2RustUnnamed_24 = 4;
pub const AbsoluteIntent: C2RustUnnamed_24 = 3;
pub const PerceptualIntent: C2RustUnnamed_24 = 2;
pub const SaturationIntent: C2RustUnnamed_24 = 1;
pub const UndefinedIntent: C2RustUnnamed_24 = 0;
pub type C2RustUnnamed_25 = ::core::ffi::c_uint;
pub const LeftBottomOrientation: C2RustUnnamed_25 = 8;
pub const RightBottomOrientation: C2RustUnnamed_25 = 7;
pub const RightTopOrientation: C2RustUnnamed_25 = 6;
pub const LeftTopOrientation: C2RustUnnamed_25 = 5;
pub const BottomLeftOrientation: C2RustUnnamed_25 = 4;
pub const BottomRightOrientation: C2RustUnnamed_25 = 3;
pub const TopRightOrientation: C2RustUnnamed_25 = 2;
pub const TopLeftOrientation: C2RustUnnamed_25 = 1;
pub const UndefinedOrientation: C2RustUnnamed_25 = 0;
pub type C2RustUnnamed_26 = ::core::ffi::c_uint;
pub const WebPCompression: C2RustUnnamed_26 = 23;
pub const ZstdCompression: C2RustUnnamed_26 = 22;
pub const JBIG2Compression: C2RustUnnamed_26 = 21;
pub const JBIG1Compression: C2RustUnnamed_26 = 20;
pub const LZMACompression: C2RustUnnamed_26 = 19;
pub const B44ACompression: C2RustUnnamed_26 = 18;
pub const B44Compression: C2RustUnnamed_26 = 17;
pub const Pxr24Compression: C2RustUnnamed_26 = 16;
pub const PizCompression: C2RustUnnamed_26 = 15;
pub const ZipSCompression: C2RustUnnamed_26 = 14;
pub const ZipCompression: C2RustUnnamed_26 = 13;
pub const RLECompression: C2RustUnnamed_26 = 12;
pub const LZWCompression: C2RustUnnamed_26 = 11;
pub const LosslessJPEGCompression: C2RustUnnamed_26 = 10;
pub const JPEG2000Compression: C2RustUnnamed_26 = 9;
pub const JPEGCompression: C2RustUnnamed_26 = 8;
pub const Group4Compression: C2RustUnnamed_26 = 7;
pub const FaxCompression: C2RustUnnamed_26 = 6;
pub const DXT5Compression: C2RustUnnamed_26 = 5;
pub const DXT3Compression: C2RustUnnamed_26 = 4;
pub const DXT1Compression: C2RustUnnamed_26 = 3;
pub const BZipCompression: C2RustUnnamed_26 = 2;
pub const NoCompression: C2RustUnnamed_26 = 1;
pub const UndefinedCompression: C2RustUnnamed_26 = 0;
pub type C2RustUnnamed_27 = ::core::ffi::c_uint;
pub const LinearGRAYColorspace: C2RustUnnamed_27 = 35;
pub const xyYColorspace: C2RustUnnamed_27 = 34;
pub const YDbDrColorspace: C2RustUnnamed_27 = 33;
pub const HCLpColorspace: C2RustUnnamed_27 = 32;
pub const HSVColorspace: C2RustUnnamed_27 = 31;
pub const HSIColorspace: C2RustUnnamed_27 = 30;
pub const scRGBColorspace: C2RustUnnamed_27 = 29;
pub const LCHuvColorspace: C2RustUnnamed_27 = 28;
pub const LCHabColorspace: C2RustUnnamed_27 = 27;
pub const LMSColorspace: C2RustUnnamed_27 = 26;
pub const LCHColorspace: C2RustUnnamed_27 = 25;
pub const HCLColorspace: C2RustUnnamed_27 = 24;
pub const LuvColorspace: C2RustUnnamed_27 = 23;
pub const CMYColorspace: C2RustUnnamed_27 = 22;
pub const LogColorspace: C2RustUnnamed_27 = 21;
pub const Rec709YCbCrColorspace: C2RustUnnamed_27 = 20;
pub const Rec709LumaColorspace: C2RustUnnamed_27 = 19;
pub const Rec601YCbCrColorspace: C2RustUnnamed_27 = 18;
pub const Rec601LumaColorspace: C2RustUnnamed_27 = 17;
pub const HWBColorspace: C2RustUnnamed_27 = 16;
pub const HSLColorspace: C2RustUnnamed_27 = 15;
pub const HSBColorspace: C2RustUnnamed_27 = 14;
pub const sRGBColorspace: C2RustUnnamed_27 = 13;
pub const CMYKColorspace: C2RustUnnamed_27 = 12;
pub const YUVColorspace: C2RustUnnamed_27 = 11;
pub const YPbPrColorspace: C2RustUnnamed_27 = 10;
pub const YIQColorspace: C2RustUnnamed_27 = 9;
pub const YCCColorspace: C2RustUnnamed_27 = 8;
pub const YCbCrColorspace: C2RustUnnamed_27 = 7;
pub const XYZColorspace: C2RustUnnamed_27 = 6;
pub const LabColorspace: C2RustUnnamed_27 = 5;
pub const OHTAColorspace: C2RustUnnamed_27 = 4;
pub const TransparentColorspace: C2RustUnnamed_27 = 3;
pub const GRAYColorspace: C2RustUnnamed_27 = 2;
pub const RGBColorspace: C2RustUnnamed_27 = 1;
pub const UndefinedColorspace: C2RustUnnamed_27 = 0;
pub type C2RustUnnamed_28 = ::core::ffi::c_uint;
pub const CheckerTileVirtualPixelMethod: C2RustUnnamed_28 = 17;
pub const VerticalTileEdgeVirtualPixelMethod: C2RustUnnamed_28 = 16;
pub const HorizontalTileEdgeVirtualPixelMethod: C2RustUnnamed_28 = 15;
pub const VerticalTileVirtualPixelMethod: C2RustUnnamed_28 = 14;
pub const HorizontalTileVirtualPixelMethod: C2RustUnnamed_28 = 13;
pub const WhiteVirtualPixelMethod: C2RustUnnamed_28 = 12;
pub const GrayVirtualPixelMethod: C2RustUnnamed_28 = 11;
pub const BlackVirtualPixelMethod: C2RustUnnamed_28 = 10;
pub const MaskVirtualPixelMethod: C2RustUnnamed_28 = 9;
pub const TransparentVirtualPixelMethod: C2RustUnnamed_28 = 8;
pub const TileVirtualPixelMethod: C2RustUnnamed_28 = 7;
pub const RandomVirtualPixelMethod: C2RustUnnamed_28 = 6;
pub const MirrorVirtualPixelMethod: C2RustUnnamed_28 = 5;
pub const EdgeVirtualPixelMethod: C2RustUnnamed_28 = 4;
pub const DitherVirtualPixelMethod: C2RustUnnamed_28 = 3;
pub const ConstantVirtualPixelMethod: C2RustUnnamed_28 = 2;
pub const BackgroundVirtualPixelMethod: C2RustUnnamed_28 = 1;
pub const UndefinedVirtualPixelMethod: C2RustUnnamed_28 = 0;
pub type C2RustUnnamed_29 = ::core::ffi::c_uint;
pub const JPEGPreview: C2RustUnnamed_29 = 29;
pub const CharcoalDrawingPreview: C2RustUnnamed_29 = 28;
pub const OilPaintPreview: C2RustUnnamed_29 = 27;
pub const WavePreview: C2RustUnnamed_29 = 26;
pub const ImplodePreview: C2RustUnnamed_29 = 25;
pub const SwirlPreview: C2RustUnnamed_29 = 24;
pub const SegmentPreview: C2RustUnnamed_29 = 23;
pub const RaisePreview: C2RustUnnamed_29 = 22;
pub const ShadePreview: C2RustUnnamed_29 = 21;
pub const SolarizePreview: C2RustUnnamed_29 = 20;
pub const SpreadPreview: C2RustUnnamed_29 = 19;
pub const EdgeDetectPreview: C2RustUnnamed_29 = 18;
pub const ThresholdPreview: C2RustUnnamed_29 = 17;
pub const BlurPreview: C2RustUnnamed_29 = 16;
pub const SharpenPreview: C2RustUnnamed_29 = 15;
pub const AddNoisePreview: C2RustUnnamed_29 = 14;
pub const ReduceNoisePreview: C2RustUnnamed_29 = 13;
pub const DespecklePreview: C2RustUnnamed_29 = 12;
pub const QuantizePreview: C2RustUnnamed_29 = 11;
pub const GrayscalePreview: C2RustUnnamed_29 = 10;
pub const DullPreview: C2RustUnnamed_29 = 9;
pub const SpiffPreview: C2RustUnnamed_29 = 8;
pub const GammaPreview: C2RustUnnamed_29 = 7;
pub const BrightnessPreview: C2RustUnnamed_29 = 6;
pub const SaturationPreview: C2RustUnnamed_29 = 5;
pub const HuePreview: C2RustUnnamed_29 = 4;
pub const RollPreview: C2RustUnnamed_29 = 3;
pub const ShearPreview: C2RustUnnamed_29 = 2;
pub const RotatePreview: C2RustUnnamed_29 = 1;
pub const UndefinedPreview: C2RustUnnamed_29 = 0;
pub type C2RustUnnamed_30 = ::core::ffi::c_uint;
pub const AllValues: C2RustUnnamed_30 = 2147483647;
pub const AlphaValue: C2RustUnnamed_30 = 2097152;
pub const AspectRatioValue: C2RustUnnamed_30 = 1048576;
pub const SeparatorValue: C2RustUnnamed_30 = 524288;
pub const DecimalValue: C2RustUnnamed_30 = 262144;
pub const AreaValue: C2RustUnnamed_30 = 131072;
pub const CorrelateNormalizeValue: C2RustUnnamed_30 = 65536;
pub const MinimumValue: C2RustUnnamed_30 = 65536;
pub const GreaterValue: C2RustUnnamed_30 = 32768;
pub const LessValue: C2RustUnnamed_30 = 16384;
pub const NormalizeValue: C2RustUnnamed_30 = 8192;
pub const AspectValue: C2RustUnnamed_30 = 8192;
pub const PercentValue: C2RustUnnamed_30 = 4096;
pub const ChiNegative: C2RustUnnamed_30 = 128;
pub const YNegative: C2RustUnnamed_30 = 64;
pub const PsiNegative: C2RustUnnamed_30 = 64;
pub const XNegative: C2RustUnnamed_30 = 32;
pub const XiNegative: C2RustUnnamed_30 = 32;
pub const ChiValue: C2RustUnnamed_30 = 16;
pub const SigmaValue: C2RustUnnamed_30 = 8;
pub const HeightValue: C2RustUnnamed_30 = 8;
pub const RhoValue: C2RustUnnamed_30 = 4;
pub const WidthValue: C2RustUnnamed_30 = 4;
pub const PsiValue: C2RustUnnamed_30 = 2;
pub const YValue: C2RustUnnamed_30 = 2;
pub const XiValue: C2RustUnnamed_30 = 1;
pub const XValue: C2RustUnnamed_30 = 1;
pub const NoValue: C2RustUnnamed_30 = 0;
pub type C2RustUnnamed_31 = ::core::ffi::c_uint;
pub const ShortPixel: C2RustUnnamed_31 = 7;
pub const QuantumPixel: C2RustUnnamed_31 = 6;
pub const LongPixel: C2RustUnnamed_31 = 5;
pub const IntegerPixel: C2RustUnnamed_31 = 4;
pub const FloatPixel: C2RustUnnamed_31 = 3;
pub const DoublePixel: C2RustUnnamed_31 = 2;
pub const CharPixel: C2RustUnnamed_31 = 1;
pub const UndefinedPixel: C2RustUnnamed_31 = 0;
pub type C2RustUnnamed_32 = ::core::ffi::c_uint;
pub const DisassociateAlphaChannel: C2RustUnnamed_32 = 14;
pub const AssociateAlphaChannel: C2RustUnnamed_32 = 13;
pub const RemoveAlphaChannel: C2RustUnnamed_32 = 12;
pub const FlattenAlphaChannel: C2RustUnnamed_32 = 11;
pub const TransparentAlphaChannel: C2RustUnnamed_32 = 10;
pub const ShapeAlphaChannel: C2RustUnnamed_32 = 9;
pub const SetAlphaChannel: C2RustUnnamed_32 = 8;
pub const ResetAlphaChannel: C2RustUnnamed_32 = 7;
pub const OpaqueAlphaChannel: C2RustUnnamed_32 = 6;
pub const ExtractAlphaChannel: C2RustUnnamed_32 = 5;
pub const DeactivateAlphaChannel: C2RustUnnamed_32 = 4;
pub const CopyAlphaChannel: C2RustUnnamed_32 = 3;
pub const BackgroundAlphaChannel: C2RustUnnamed_32 = 2;
pub const ActivateAlphaChannel: C2RustUnnamed_32 = 1;
pub const UndefinedAlphaChannel: C2RustUnnamed_32 = 0;
pub type C2RustUnnamed_33 = ::core::ffi::c_uint;
pub const BinomialKernel: C2RustUnnamed_33 = 37;
pub const UserDefinedKernel: C2RustUnnamed_33 = 36;
pub const EuclideanKernel: C2RustUnnamed_33 = 35;
pub const OctagonalKernel: C2RustUnnamed_33 = 34;
pub const ManhattanKernel: C2RustUnnamed_33 = 33;
pub const ChebyshevKernel: C2RustUnnamed_33 = 32;
pub const SkeletonKernel: C2RustUnnamed_33 = 31;
pub const ThinSEKernel: C2RustUnnamed_33 = 30;
pub const ConvexHullKernel: C2RustUnnamed_33 = 29;
pub const RidgesKernel: C2RustUnnamed_33 = 28;
pub const LineJunctionsKernel: C2RustUnnamed_33 = 27;
pub const LineEndsKernel: C2RustUnnamed_33 = 26;
pub const DiagonalsKernel: C2RustUnnamed_33 = 25;
pub const CornersKernel: C2RustUnnamed_33 = 24;
pub const EdgesKernel: C2RustUnnamed_33 = 23;
pub const PeaksKernel: C2RustUnnamed_33 = 22;
pub const RingKernel: C2RustUnnamed_33 = 21;
pub const CrossKernel: C2RustUnnamed_33 = 20;
pub const PlusKernel: C2RustUnnamed_33 = 19;
pub const DiskKernel: C2RustUnnamed_33 = 18;
pub const OctagonKernel: C2RustUnnamed_33 = 17;
pub const RectangleKernel: C2RustUnnamed_33 = 16;
pub const SquareKernel: C2RustUnnamed_33 = 15;
pub const DiamondKernel: C2RustUnnamed_33 = 14;
pub const KirschKernel: C2RustUnnamed_33 = 13;
pub const CompassKernel: C2RustUnnamed_33 = 12;
pub const PrewittKernel: C2RustUnnamed_33 = 11;
pub const RobertsKernel: C2RustUnnamed_33 = 10;
pub const FreiChenKernel: C2RustUnnamed_33 = 9;
pub const SobelKernel: C2RustUnnamed_33 = 8;
pub const LaplacianKernel: C2RustUnnamed_33 = 7;
pub const CometKernel: C2RustUnnamed_33 = 6;
pub const BlurKernel: C2RustUnnamed_33 = 5;
pub const LoGKernel: C2RustUnnamed_33 = 4;
pub const DoGKernel: C2RustUnnamed_33 = 3;
pub const GaussianKernel: C2RustUnnamed_33 = 2;
pub const UnityKernel: C2RustUnnamed_33 = 1;
pub const UndefinedKernel: C2RustUnnamed_33 = 0;
pub type C2RustUnnamed_34 = ::core::ffi::c_uint;
pub const IterativeDistanceMorphology: C2RustUnnamed_34 = 22;
pub const VoronoiMorphology: C2RustUnnamed_34 = 21;
pub const ThickenMorphology: C2RustUnnamed_34 = 20;
pub const ThinningMorphology: C2RustUnnamed_34 = 19;
pub const HitAndMissMorphology: C2RustUnnamed_34 = 18;
pub const BottomHatMorphology: C2RustUnnamed_34 = 17;
pub const TopHatMorphology: C2RustUnnamed_34 = 16;
pub const EdgeMorphology: C2RustUnnamed_34 = 15;
pub const EdgeOutMorphology: C2RustUnnamed_34 = 14;
pub const EdgeInMorphology: C2RustUnnamed_34 = 13;
pub const SmoothMorphology: C2RustUnnamed_34 = 12;
pub const CloseIntensityMorphology: C2RustUnnamed_34 = 11;
pub const OpenIntensityMorphology: C2RustUnnamed_34 = 10;
pub const CloseMorphology: C2RustUnnamed_34 = 9;
pub const OpenMorphology: C2RustUnnamed_34 = 8;
pub const DistanceMorphology: C2RustUnnamed_34 = 7;
pub const DilateIntensityMorphology: C2RustUnnamed_34 = 6;
pub const ErodeIntensityMorphology: C2RustUnnamed_34 = 5;
pub const DilateMorphology: C2RustUnnamed_34 = 4;
pub const ErodeMorphology: C2RustUnnamed_34 = 3;
pub const CorrelateMorphology: C2RustUnnamed_34 = 2;
pub const ConvolveMorphology: C2RustUnnamed_34 = 1;
pub const UndefinedMorphology: C2RustUnnamed_34 = 0;
pub type C2RustUnnamed_35 = ::core::ffi::c_uint;
pub const TrimBoundsLayer: C2RustUnnamed_35 = 16;
pub const MosaicLayer: C2RustUnnamed_35 = 15;
pub const FlattenLayer: C2RustUnnamed_35 = 14;
pub const MergeLayer: C2RustUnnamed_35 = 13;
pub const CompositeLayer: C2RustUnnamed_35 = 12;
pub const RemoveZeroLayer: C2RustUnnamed_35 = 11;
pub const RemoveDupsLayer: C2RustUnnamed_35 = 10;
pub const OptimizeTransLayer: C2RustUnnamed_35 = 9;
pub const OptimizePlusLayer: C2RustUnnamed_35 = 8;
pub const OptimizeImageLayer: C2RustUnnamed_35 = 7;
pub const OptimizeLayer: C2RustUnnamed_35 = 6;
pub const DisposeLayer: C2RustUnnamed_35 = 5;
pub const CompareOverlayLayer: C2RustUnnamed_35 = 4;
pub const CompareClearLayer: C2RustUnnamed_35 = 3;
pub const CompareAnyLayer: C2RustUnnamed_35 = 2;
pub const CoalesceLayer: C2RustUnnamed_35 = 1;
pub const UndefinedLayer: C2RustUnnamed_35 = 0;
pub type C2RustUnnamed_36 = ::core::ffi::c_uint;
pub const AnyStretch: C2RustUnnamed_36 = 10;
pub const UltraExpandedStretch: C2RustUnnamed_36 = 9;
pub const ExtraExpandedStretch: C2RustUnnamed_36 = 8;
pub const ExpandedStretch: C2RustUnnamed_36 = 7;
pub const SemiExpandedStretch: C2RustUnnamed_36 = 6;
pub const SemiCondensedStretch: C2RustUnnamed_36 = 5;
pub const CondensedStretch: C2RustUnnamed_36 = 4;
pub const ExtraCondensedStretch: C2RustUnnamed_36 = 3;
pub const UltraCondensedStretch: C2RustUnnamed_36 = 2;
pub const NormalStretch: C2RustUnnamed_36 = 1;
pub const UndefinedStretch: C2RustUnnamed_36 = 0;
pub type C2RustUnnamed_37 = ::core::ffi::c_uint;
pub const BoldStyle: C2RustUnnamed_37 = 5;
pub const AnyStyle: C2RustUnnamed_37 = 4;
pub const ObliqueStyle: C2RustUnnamed_37 = 3;
pub const ItalicStyle: C2RustUnnamed_37 = 2;
pub const NormalStyle: C2RustUnnamed_37 = 1;
pub const UndefinedStyle: C2RustUnnamed_37 = 0;
pub type C2RustUnnamed_38 = ::core::ffi::c_uint;
pub const RightAlign: C2RustUnnamed_38 = 3;
pub const CenterAlign: C2RustUnnamed_38 = 2;
pub const LeftAlign: C2RustUnnamed_38 = 1;
pub const UndefinedAlign: C2RustUnnamed_38 = 0;
pub type C2RustUnnamed_39 = ::core::ffi::c_uint;
pub const ObjectBoundingBox: C2RustUnnamed_39 = 3;
pub const UserSpaceOnUse: C2RustUnnamed_39 = 2;
pub const UserSpace: C2RustUnnamed_39 = 1;
pub const UndefinedPathUnits: C2RustUnnamed_39 = 0;
pub type C2RustUnnamed_40 = ::core::ffi::c_uint;
pub const LineThroughDecoration: C2RustUnnamed_40 = 4;
pub const OverlineDecoration: C2RustUnnamed_40 = 3;
pub const UnderlineDecoration: C2RustUnnamed_40 = 2;
pub const NoDecoration: C2RustUnnamed_40 = 1;
pub const UndefinedDecoration: C2RustUnnamed_40 = 0;
pub type C2RustUnnamed_41 = ::core::ffi::c_uint;
pub const TopToBottomDirection: C2RustUnnamed_41 = 3;
pub const LeftToRightDirection: C2RustUnnamed_41 = 2;
pub const RightToLeftDirection: C2RustUnnamed_41 = 1;
pub const UndefinedDirection: C2RustUnnamed_41 = 0;
pub type C2RustUnnamed_42 = ::core::ffi::c_uint;
pub const NonZeroRule: C2RustUnnamed_42 = 2;
pub const EvenOddRule: C2RustUnnamed_42 = 1;
pub const UndefinedRule: C2RustUnnamed_42 = 0;
pub type C2RustUnnamed_43 = ::core::ffi::c_uint;
pub const SquareCap: C2RustUnnamed_43 = 3;
pub const RoundCap: C2RustUnnamed_43 = 2;
pub const ButtCap: C2RustUnnamed_43 = 1;
pub const UndefinedCap: C2RustUnnamed_43 = 0;
pub type C2RustUnnamed_44 = ::core::ffi::c_uint;
pub const BevelJoin: C2RustUnnamed_44 = 3;
pub const RoundJoin: C2RustUnnamed_44 = 2;
pub const MiterJoin: C2RustUnnamed_44 = 1;
pub const UndefinedJoin: C2RustUnnamed_44 = 0;
pub type C2RustUnnamed_45 = ::core::ffi::c_uint;
pub const ResetMethod: C2RustUnnamed_45 = 5;
pub const FillToBorderMethod: C2RustUnnamed_45 = 4;
pub const FloodfillMethod: C2RustUnnamed_45 = 3;
pub const ReplaceMethod: C2RustUnnamed_45 = 2;
pub const PointMethod: C2RustUnnamed_45 = 1;
pub const UndefinedMethod: C2RustUnnamed_45 = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _PointInfo {
    pub x: ::core::ffi::c_double,
    pub y: ::core::ffi::c_double,
}
pub type PointInfo = _PointInfo;
pub type C2RustUnnamed_46 = ::core::ffi::c_uint;
pub const PerceptualHashErrorMetric: C2RustUnnamed_46 = 255;
pub const UndefinedErrorMetric: C2RustUnnamed_46 = 0;
pub const FuzzErrorMetric: C2RustUnnamed_46 = 9;
pub const NormalizedCrossCorrelationErrorMetric: C2RustUnnamed_46 = 8;
pub const RootMeanSquaredErrorMetric: C2RustUnnamed_46 = 7;
pub const PeakSignalToNoiseRatioMetric: C2RustUnnamed_46 = 6;
pub const PeakAbsoluteErrorMetric: C2RustUnnamed_46 = 5;
pub const MeanSquaredErrorMetric: C2RustUnnamed_46 = 4;
pub const MeanErrorPerPixelMetric: C2RustUnnamed_46 = 3;
pub const MeanAbsoluteErrorMetric: C2RustUnnamed_46 = 2;
pub const AbsoluteErrorMetric: C2RustUnnamed_46 = 1;
pub const UndefinedMetric: C2RustUnnamed_46 = 0;
pub type C2RustUnnamed_47 = ::core::ffi::c_uint;
pub const FloydSteinbergDitherMethod: C2RustUnnamed_47 = 3;
pub const RiemersmaDitherMethod: C2RustUnnamed_47 = 2;
pub const NoDitherMethod: C2RustUnnamed_47 = 1;
pub const UndefinedDitherMethod: C2RustUnnamed_47 = 0;
pub type C2RustUnnamed_48 = ::core::ffi::c_uint;
pub const SentinelDistortion: C2RustUnnamed_48 = 18;
pub const ResizeDistortion: C2RustUnnamed_48 = 17;
pub const ShepardsDistortion: C2RustUnnamed_48 = 16;
pub const BarrelInverseDistortion: C2RustUnnamed_48 = 15;
pub const BarrelDistortion: C2RustUnnamed_48 = 14;
pub const Plane2CylinderDistortion: C2RustUnnamed_48 = 13;
pub const Cylinder2PlaneDistortion: C2RustUnnamed_48 = 12;
pub const DePolarDistortion: C2RustUnnamed_48 = 11;
pub const PolarDistortion: C2RustUnnamed_48 = 10;
pub const ArcDistortion: C2RustUnnamed_48 = 9;
pub const PolynomialDistortion: C2RustUnnamed_48 = 8;
pub const BilinearReverseDistortion: C2RustUnnamed_48 = 7;
pub const BilinearDistortion: C2RustUnnamed_48 = 6;
pub const BilinearForwardDistortion: C2RustUnnamed_48 = 6;
pub const PerspectiveProjectionDistortion: C2RustUnnamed_48 = 5;
pub const PerspectiveDistortion: C2RustUnnamed_48 = 4;
pub const ScaleRotateTranslateDistortion: C2RustUnnamed_48 = 3;
pub const AffineProjectionDistortion: C2RustUnnamed_48 = 2;
pub const AffineDistortion: C2RustUnnamed_48 = 1;
pub const UndefinedDistortion: C2RustUnnamed_48 = 0;
pub type C2RustUnnamed_49 = ::core::ffi::c_uint;
pub const ManhattanColorInterpolate: C2RustUnnamed_49 = 20;
pub const InverseColorInterpolate: C2RustUnnamed_49 = 19;
pub const VoronoiColorInterpolate: C2RustUnnamed_49 = 18;
pub const ShepardsColorInterpolate: C2RustUnnamed_49 = 16;
pub const PolynomialColorInterpolate: C2RustUnnamed_49 = 8;
pub const BilinearColorInterpolate: C2RustUnnamed_49 = 7;
pub const BarycentricColorInterpolate: C2RustUnnamed_49 = 1;
pub const UndefinedColorInterpolate: C2RustUnnamed_49 = 0;
pub type C2RustUnnamed_50 = ::core::ffi::c_uint;
pub const RandomNoise: C2RustUnnamed_50 = 7;
pub const PoissonNoise: C2RustUnnamed_50 = 6;
pub const LaplacianNoise: C2RustUnnamed_50 = 5;
pub const ImpulseNoise: C2RustUnnamed_50 = 4;
pub const MultiplicativeGaussianNoise: C2RustUnnamed_50 = 3;
pub const GaussianNoise: C2RustUnnamed_50 = 2;
pub const UniformNoise: C2RustUnnamed_50 = 1;
pub const UndefinedNoise: C2RustUnnamed_50 = 0;
pub type C2RustUnnamed_51 = ::core::ffi::c_uint;
pub const ConcatenateMode: C2RustUnnamed_51 = 3;
pub const UnframeMode: C2RustUnnamed_51 = 2;
pub const FrameMode: C2RustUnnamed_51 = 1;
pub const UndefinedMode: C2RustUnnamed_51 = 0;
pub type C2RustUnnamed_52 = ::core::ffi::c_uint;
pub const ListLengthResource: C2RustUnnamed_52 = 11;
pub const HeightResource: C2RustUnnamed_52 = 10;
pub const WidthResource: C2RustUnnamed_52 = 9;
pub const ThrottleResource: C2RustUnnamed_52 = 8;
pub const TimeResource: C2RustUnnamed_52 = 7;
pub const ThreadResource: C2RustUnnamed_52 = 6;
pub const MemoryResource: C2RustUnnamed_52 = 5;
pub const MapResource: C2RustUnnamed_52 = 4;
pub const FileResource: C2RustUnnamed_52 = 3;
pub const DiskResource: C2RustUnnamed_52 = 2;
pub const AreaResource: C2RustUnnamed_52 = 1;
pub const UndefinedResource: C2RustUnnamed_52 = 0;
pub type C2RustUnnamed_53 = ::core::ffi::c_uint;
pub const InverseLogEvaluateOperator: C2RustUnnamed_53 = 33;
pub const RootMeanSquareEvaluateOperator: C2RustUnnamed_53 = 32;
pub const SumEvaluateOperator: C2RustUnnamed_53 = 31;
pub const MedianEvaluateOperator: C2RustUnnamed_53 = 30;
pub const ExponentialEvaluateOperator: C2RustUnnamed_53 = 29;
pub const AbsEvaluateOperator: C2RustUnnamed_53 = 28;
pub const MeanEvaluateOperator: C2RustUnnamed_53 = 27;
pub const AddModulusEvaluateOperator: C2RustUnnamed_53 = 26;
pub const SineEvaluateOperator: C2RustUnnamed_53 = 25;
pub const CosineEvaluateOperator: C2RustUnnamed_53 = 24;
pub const UniformNoiseEvaluateOperator: C2RustUnnamed_53 = 23;
pub const PoissonNoiseEvaluateOperator: C2RustUnnamed_53 = 22;
pub const MultiplicativeNoiseEvaluateOperator: C2RustUnnamed_53 = 21;
pub const LaplacianNoiseEvaluateOperator: C2RustUnnamed_53 = 20;
pub const ImpulseNoiseEvaluateOperator: C2RustUnnamed_53 = 19;
pub const GaussianNoiseEvaluateOperator: C2RustUnnamed_53 = 18;
pub const ThresholdWhiteEvaluateOperator: C2RustUnnamed_53 = 17;
pub const ThresholdBlackEvaluateOperator: C2RustUnnamed_53 = 16;
pub const ThresholdEvaluateOperator: C2RustUnnamed_53 = 15;
pub const LogEvaluateOperator: C2RustUnnamed_53 = 14;
pub const PowEvaluateOperator: C2RustUnnamed_53 = 13;
pub const XorEvaluateOperator: C2RustUnnamed_53 = 12;
pub const SubtractEvaluateOperator: C2RustUnnamed_53 = 11;
pub const SetEvaluateOperator: C2RustUnnamed_53 = 10;
pub const RightShiftEvaluateOperator: C2RustUnnamed_53 = 9;
pub const OrEvaluateOperator: C2RustUnnamed_53 = 8;
pub const MultiplyEvaluateOperator: C2RustUnnamed_53 = 7;
pub const MinEvaluateOperator: C2RustUnnamed_53 = 6;
pub const MaxEvaluateOperator: C2RustUnnamed_53 = 5;
pub const LeftShiftEvaluateOperator: C2RustUnnamed_53 = 4;
pub const DivideEvaluateOperator: C2RustUnnamed_53 = 3;
pub const AndEvaluateOperator: C2RustUnnamed_53 = 2;
pub const AddEvaluateOperator: C2RustUnnamed_53 = 1;
pub const UndefinedEvaluateOperator: C2RustUnnamed_53 = 0;
pub type C2RustUnnamed_54 = ::core::ffi::c_uint;
pub const ArctanFunction: C2RustUnnamed_54 = 4;
pub const ArcsinFunction: C2RustUnnamed_54 = 3;
pub const SinusoidFunction: C2RustUnnamed_54 = 2;
pub const PolynomialFunction: C2RustUnnamed_54 = 1;
pub const UndefinedFunction: C2RustUnnamed_54 = 0;
pub type C2RustUnnamed_55 = ::core::ffi::c_uint;
pub const RootMeanSquareStatistic: C2RustUnnamed_55 = 9;
pub const StandardDeviationStatistic: C2RustUnnamed_55 = 8;
pub const NonpeakStatistic: C2RustUnnamed_55 = 7;
pub const ModeStatistic: C2RustUnnamed_55 = 6;
pub const MinimumStatistic: C2RustUnnamed_55 = 5;
pub const MedianStatistic: C2RustUnnamed_55 = 4;
pub const MeanStatistic: C2RustUnnamed_55 = 3;
pub const MaximumStatistic: C2RustUnnamed_55 = 2;
pub const GradientStatistic: C2RustUnnamed_55 = 1;
pub const UndefinedStatistic: C2RustUnnamed_55 = 0;
pub type PixelWand = _PixelWand;
pub type DrawingWand = _DrawingWand;
pub type PixelIterator = _PixelIterator;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_imagick_callback {
    pub thread_ctx: *mut *mut *mut ::core::ffi::c_void,
    pub user_callback: zval,
    pub previous_callback: *mut _php_imagick_callback,
}
pub type php_imagick_callback = _php_imagick_callback;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_imagick_globals {
    pub locale_fix: zend_bool,
    pub progress_monitor: zend_bool,
    pub skip_version_check: zend_bool,
    pub set_single_thread: zend_bool,
    pub allow_zero_dimension_images: zend_bool,
    pub shutdown_sleep_count: zend_long,
    pub progress_callback: *mut php_imagick_callback,
}
pub type zend_imagick_globals = _zend_imagick_globals;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_imagick_object {
    pub magick_wand: *mut MagickWand,
    pub progress_monitor_name: *mut ::core::ffi::c_char,
    pub next_out_of_bound: zend_bool,
    pub zo: zend_object,
}
pub type php_imagick_object = _php_imagick_object;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_imagickdraw_object {
    pub drawing_wand: *mut DrawingWand,
    pub zo: zend_object,
}
pub type php_imagickdraw_object = _php_imagickdraw_object;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_imagickpixel_object {
    pub pixel_wand: *mut PixelWand,
    pub initialized_via_iterator: zend_bool,
    pub zo: zend_object,
}
pub type php_imagickpixel_object = _php_imagickpixel_object;
pub type _php_imagick_color_t = ::core::ffi::c_uint;
pub const PHP_IMAGICK_COLOR_MAX: _php_imagick_color_t = 21;
pub const PHP_IMAGICK_COLOR_FUZZ: _php_imagick_color_t = 20;
pub const PHP_IMAGICK_COLOR_ALPHA: _php_imagick_color_t = 19;
pub const PHP_IMAGICK_COLOR_OPACITY: _php_imagick_color_t = 18;
pub const PHP_IMAGICK_COLOR_MAGENTA: _php_imagick_color_t = 17;
pub const PHP_IMAGICK_COLOR_YELLOW: _php_imagick_color_t = 16;
pub const PHP_IMAGICK_COLOR_RED: _php_imagick_color_t = 15;
pub const PHP_IMAGICK_COLOR_GREEN: _php_imagick_color_t = 14;
pub const PHP_IMAGICK_COLOR_CYAN: _php_imagick_color_t = 13;
pub const PHP_IMAGICK_COLOR_BLUE: _php_imagick_color_t = 12;
pub const PHP_IMAGICK_COLOR_BLACK: _php_imagick_color_t = 11;
pub const PHP_IMAGICK_COLOR_MIN: _php_imagick_color_t = 10;
pub type _php_imagick_class_type_t = ::core::ffi::c_uint;
pub const IMAGICKKERNEL_CLASS: _php_imagick_class_type_t = 4;
pub const IMAGICKPIXEL_CLASS: _php_imagick_class_type_t = 3;
pub const IMAGICKPIXELITERATOR_CLASS: _php_imagick_class_type_t = 2;
pub const IMAGICKDRAW_CLASS: _php_imagick_class_type_t = 1;
pub const IMAGICK_CLASS: _php_imagick_class_type_t = 0;
pub type php_imagick_class_type_t = _php_imagick_class_type_t;
pub type _php_imagick_rw_result_t = ::core::ffi::c_uint;
pub const IMAGICK_RW_PATH_IS_DIR: _php_imagick_rw_result_t = 7;
pub const IMAGICK_RW_PATH_DOES_NOT_EXIST: _php_imagick_rw_result_t = 6;
pub const IMAGICK_RW_FILENAME_TOO_LONG: _php_imagick_rw_result_t = 5;
pub const IMAGICK_RW_PERMISSION_DENIED: _php_imagick_rw_result_t = 4;
pub const IMAGICK_RW_UNDERLYING_LIBRARY: _php_imagick_rw_result_t = 3;
pub const IMAGICK_RW_OPEN_BASEDIR_ERROR: _php_imagick_rw_result_t = 2;
pub const IMAGICK_RW_SAFE_MODE_ERROR: _php_imagick_rw_result_t = 1;
pub const IMAGICK_RW_OK: _php_imagick_rw_result_t = 0;
pub type php_imagick_rw_result_t = _php_imagick_rw_result_t;
#[inline]
unsafe extern "C" fn atoi(mut __nptr: *const ::core::ffi::c_char) -> ::core::ffi::c_int {
    return strtol(
        __nptr,
        NULL as *mut *mut ::core::ffi::c_char,
        10 as ::core::ffi::c_int,
    ) as ::core::ffi::c_int;
}
pub const IS_FALSE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const IS_LONG: ::core::ffi::c_int = 4;
pub const IS_DOUBLE: ::core::ffi::c_int = 5;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const IS_OBJECT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_get_type(mut pz: *const zval) -> uint8_t {
    return (*pz).u1.v.type_0;
}
pub const Z_TYPE_FLAGS_SHIFT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const IS_TYPE_REFCOUNTED: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_int;
pub const IS_TYPE_COLLECTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_int;
pub const IS_ARRAY_EX: ::core::ffi::c_int = IS_ARRAY
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT
    | IS_TYPE_COLLECTABLE << Z_TYPE_FLAGS_SHIFT;
#[inline(always)]
unsafe extern "C" fn zend_gc_addref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_add(1);
    return (*p).refcount;
}
#[inline(always)]
unsafe extern "C" fn zval_addref_p(mut pz: *mut zval) -> uint32_t {
    return zend_gc_addref(&raw mut (*(*pz).value.counted).gc);
}
pub const empty_fcall_info: zend_fcall_info = _zend_fcall_info {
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
pub const empty_fcall_info_cache: zend_fcall_info_cache = _zend_fcall_info_cache {
    function_handler: ::core::ptr::null_mut::<zend_function>(),
    calling_scope: ::core::ptr::null_mut::<zend_class_entry>(),
    called_scope: ::core::ptr::null_mut::<zend_class_entry>(),
    object: ::core::ptr::null_mut::<zend_object>(),
    closure: ::core::ptr::null_mut::<zend_object>(),
};
pub const HASH_FLAG_PACKED: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 2 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_hash_num_elements(mut ht: *const HashTable) -> uint32_t {
    return (*ht).nNumOfElements;
}
#[inline(always)]
unsafe extern "C" fn zval_copy_ctor(mut zvalue: *mut zval) {
    if zval_get_type(zvalue) as ::core::ffi::c_int == IS_ARRAY {
        let mut __arr: *mut zend_array = zend_array_dup((*zvalue).value.arr)
            as *mut zend_array;
        let mut __z: *mut zval = zvalue;
        (*__z).value.arr = __arr;
        (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    } else if php_zend_type_core::value_is_nonzero((*zvalue).u1.v.type_flags as ::core::ffi::c_int)
    {
        zval_addref_p(zvalue);
    }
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
unsafe extern "C" fn zval_get_long(mut op: *const zval) -> zend_long {
    return if (zval_get_type(op) as ::core::ffi::c_int == 4 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        (*op).value.lval
    } else {
        zval_get_long_func(op, false_0 != 0)
    };
}
#[inline(always)]
unsafe extern "C" fn zval_get_double(mut op: *const zval) -> ::core::ffi::c_double {
    return if (zval_get_type(op) as ::core::ffi::c_int == 5 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        (*op).value.dval
    } else {
        zval_get_double_func(op)
    };
}
pub const LC_NUMERIC: ::core::ffi::c_int = __LC_NUMERIC;
pub const IMAGICK_LC_NUMERIC_LOCALE: [::core::ffi::c_char; 2] = unsafe {
    ::core::mem::transmute::<[u8; 2], [::core::ffi::c_char; 2]>(*b"C\0")
};
#[inline]
unsafe extern "C" fn php_imagickpixel_fetch_object(
    mut obj: *mut zend_object,
) -> *mut php_imagickpixel_object {
    return (obj as *mut ::core::ffi::c_char)
        .offset(-(16 as ::core::ffi::c_ulong as isize)) as *mut php_imagickpixel_object;
}
#[no_mangle]
pub unsafe extern "C" fn php_imagick_progress_monitor(
    mut text: *const ::core::ffi::c_char,
    offset: MagickOffsetType,
    span: MagickSizeType,
    mut client_data: *mut ::core::ffi::c_void,
) -> MagickBooleanType {
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut intern: *mut php_imagick_object = client_data as *mut php_imagick_object;
    if php_zend_type_core::ptr_is_absent(intern.is_null()) {
        return MagickFalse;
    }
    if php_zend_type_core::ptr_is_absent((*intern).progress_monitor_name.is_null()) {
        return MagickFalse;
    }
    fp = fopen(
        (*intern).progress_monitor_name,
        b"a+\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut FILE;
    if php_zend_type_core::ptr_is_absent(fp.is_null()) {
        return MagickFalse;
    }
    fprintf(
        fp,
        b"text: %s, offset: %lld, span: %llu\n\0" as *const u8
            as *const ::core::ffi::c_char,
        text,
        offset,
        span,
    );
    fclose(fp);
    return MagickTrue;
}
#[no_mangle]
pub unsafe extern "C" fn php_imagick_cleanup_progress_callback(
    mut progress_callback: *mut php_imagick_callback,
) {
    if php_zend_type_core::ptr_is_present(progress_callback.is_null()) {
        if php_zend_type_core::ptr_is_present((*progress_callback).previous_callback.is_null()) {
            php_imagick_cleanup_progress_callback(
                (*progress_callback).previous_callback as *mut php_imagick_callback,
            );
            _efree((*progress_callback).previous_callback as *mut ::core::ffi::c_void);
        }
        zval_ptr_dtor(&raw mut (*progress_callback).user_callback);
    }
}
#[no_mangle]
pub unsafe extern "C" fn php_imagick_progress_monitor_callable(
    mut text: *const ::core::ffi::c_char,
    offset: MagickOffsetType,
    span: MagickSizeType,
    mut userData: *mut ::core::ffi::c_void,
) -> MagickBooleanType {
    let mut error: ::core::ffi::c_int = 0;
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
    let mut fci_cache: zend_fcall_info_cache = _zend_fcall_info_cache {
        function_handler: ::core::ptr::null_mut::<zend_function>(),
        calling_scope: ::core::ptr::null_mut::<zend_class_entry>(),
        called_scope: ::core::ptr::null_mut::<zend_class_entry>(),
        object: ::core::ptr::null_mut::<zend_object>(),
        closure: ::core::ptr::null_mut::<zend_object>(),
    };
    let mut zargs: [zval; 2] = [_zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    }; 2];
    let mut retval: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut callback: *mut php_imagick_callback = userData as *mut php_imagick_callback;
    fci_cache = empty_fcall_info_cache;
    fci = empty_fcall_info;
    fci.size = ::core::mem::size_of::<zend_fcall_info>() as usize as size_t;
    let mut _z1: *mut zval = &raw mut fci.function_name;
    let mut _z2: *const zval = &raw mut (*callback).user_callback;
    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
    let mut _t: uint32_t = (*_z2).u1.type_info;
    (*_z1).value.counted = _gc;
    (*_z1).u1.type_info = _t;
    fci.retval = &raw mut retval;
    fci.param_count = 2 as uint32_t;
    fci.params = &raw mut zargs as *mut zval;
    let mut __z: *mut zval = (&raw mut zargs as *mut zval)
        .offset(0 as ::core::ffi::c_int as isize) as *mut zval;
    (*__z).value.lval = offset as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
    let mut __z_0: *mut zval = (&raw mut zargs as *mut zval)
        .offset(1 as ::core::ffi::c_int as isize) as *mut zval;
    (*__z_0).value.lval = span as zend_long;
    (*__z_0).u1.type_info = IS_LONG as uint32_t;
    error = zend_call_function(&raw mut fci, &raw mut fci_cache) as ::core::ffi::c_int;
    if error == FAILURE as ::core::ffi::c_int {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"An error occurred while invoking the callback\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return MagickFalse;
    }
    if zval_get_type(&raw mut retval) as ::core::ffi::c_int == IS_FALSE {
        return MagickFalse;
    }
    return MagickTrue;
}
#[inline]
unsafe extern "C" fn im_round_helper(
    mut value: ::core::ffi::c_double,
) -> ::core::ffi::c_double {
    if value >= 0.0f64 {
        if value < 1 as ::core::ffi::c_int as ::core::ffi::c_double {
            return 1 as ::core::ffi::c_int as ::core::ffi::c_double;
        }
        return floor(value + 0.5f64);
    } else {
        return ceil(value - 0.5f64)
    };
}
#[no_mangle]
pub unsafe extern "C" fn php_imagick_thumbnail_dimensions(
    mut magick_wand: *mut MagickWand,
    mut bestfit: zend_bool,
    mut desired_width: zend_long,
    mut desired_height: zend_long,
    mut new_width: *mut zend_long,
    mut new_height: *mut zend_long,
    mut legacy: zend_bool,
) -> zend_bool {
    let mut orig_width: zend_long = 0;
    let mut orig_height: zend_long = 0;
    orig_width = MagickGetImageWidth(magick_wand) as zend_long;
    orig_height = MagickGetImageHeight(magick_wand) as zend_long;
    if orig_width == desired_width && orig_height == desired_height {
        *new_width = desired_width;
        *new_height = desired_height;
        return 1 as ::core::ffi::c_int != 0;
    }
    if bestfit {
        let mut ratio_x: ::core::ffi::c_double = 0.;
        let mut ratio_y: ::core::ffi::c_double = 0.;
        if php_zend_type_core::value_is_nonpositive(desired_width) || php_zend_type_core::value_is_nonpositive(desired_height) {
            return 0 as ::core::ffi::c_int != 0;
        }
        ratio_x = desired_width as ::core::ffi::c_double
            / orig_width as ::core::ffi::c_double;
        ratio_y = desired_height as ::core::ffi::c_double
            / orig_height as ::core::ffi::c_double;
        if ratio_x == ratio_y {
            *new_width = desired_width;
            *new_height = desired_height;
        } else if ratio_x < ratio_y {
            *new_width = desired_width;
            if legacy {
                *new_height = (ratio_x * orig_height as ::core::ffi::c_double)
                    as zend_long;
            } else {
                *new_height = im_round_helper(
                    ratio_x * orig_height as ::core::ffi::c_double,
                ) as zend_long;
            }
        } else {
            *new_height = desired_height;
            if legacy {
                *new_width = (ratio_y * orig_width as ::core::ffi::c_double)
                    as zend_long;
            } else {
                *new_width = im_round_helper(
                    ratio_y * orig_width as ::core::ffi::c_double,
                ) as zend_long;
            }
        }
        *new_width = if *new_width < 1 as zend_long {
            1 as zend_long
        } else {
            *new_width
        };
        *new_height = if *new_height < 1 as zend_long {
            1 as zend_long
        } else {
            *new_height
        };
    } else {
        let mut ratio: ::core::ffi::c_double = 0.;
        if php_zend_type_core::value_is_nonpositive(desired_width) && php_zend_type_core::value_is_nonpositive(desired_height) {
            return 0 as ::core::ffi::c_int != 0;
        }
        if php_zend_type_core::value_is_nonpositive(desired_width) || php_zend_type_core::value_is_nonpositive(desired_height) {
            if php_zend_type_core::value_is_nonpositive(desired_width) {
                ratio = orig_height as ::core::ffi::c_double
                    / desired_height as ::core::ffi::c_double;
                if legacy {
                    *new_width = (orig_width as ::core::ffi::c_double / ratio)
                        as zend_long;
                } else {
                    *new_width = im_round_helper(
                        orig_width as ::core::ffi::c_double / ratio,
                    ) as zend_long;
                }
                *new_height = desired_height;
            } else {
                ratio = orig_width as ::core::ffi::c_double
                    / desired_width as ::core::ffi::c_double;
                if legacy {
                    *new_height = (orig_height as ::core::ffi::c_double / ratio)
                        as zend_long;
                } else {
                    *new_height = im_round_helper(
                        orig_height as ::core::ffi::c_double / ratio,
                    ) as zend_long;
                }
                *new_width = desired_width;
            }
        } else {
            *new_width = desired_width;
            *new_height = desired_height;
        }
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[no_mangle]
pub unsafe extern "C" fn php_imagick_validate_map(
    mut map: *const ::core::ffi::c_char,
) -> zend_bool {
    let mut match_0: zend_bool = false;
    let mut p: *const ::core::ffi::c_char = map;
    let mut allow_map: [::core::ffi::c_char; 11] = [
        'R' as i32 as ::core::ffi::c_char,
        'G' as i32 as ::core::ffi::c_char,
        'B' as i32 as ::core::ffi::c_char,
        'A' as i32 as ::core::ffi::c_char,
        'O' as i32 as ::core::ffi::c_char,
        'C' as i32 as ::core::ffi::c_char,
        'Y' as i32 as ::core::ffi::c_char,
        'M' as i32 as ::core::ffi::c_char,
        'K' as i32 as ::core::ffi::c_char,
        'I' as i32 as ::core::ffi::c_char,
        'P' as i32 as ::core::ffi::c_char,
    ];
    while *p as ::core::ffi::c_int != '\0' as i32 {
        let mut it: *mut ::core::ffi::c_char = &raw mut allow_map
            as *mut ::core::ffi::c_char;
        match_0 = 0 as ::core::ffi::c_int != 0;
        while *it as ::core::ffi::c_int != '\0' as i32 {
            let fresh0 = it;
            it = it.offset(1);
            if !(*fresh0 as ::core::ffi::c_int == *p as ::core::ffi::c_int) {
                continue;
            }
            match_0 = 1 as ::core::ffi::c_int != 0;
            break;
        }
        if !match_0 {
            return 0 as ::core::ffi::c_int != 0;
        }
        p = p.offset(1);
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[no_mangle]
pub unsafe extern "C" fn php_imagick_zval_to_double_array(
    mut param_array: *mut zval,
    mut num_elements: *mut zend_long,
) -> *mut ::core::ffi::c_double {
    let mut double_array: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<
        ::core::ffi::c_double,
    >();
    let mut i: ::core::ffi::c_long = 0 as ::core::ffi::c_long;
    let mut pzvalue: *mut zval = ::core::ptr::null_mut::<zval>();
    *num_elements = zend_hash_num_elements((*param_array).value.arr) as zend_long;
    if *num_elements == 0 as zend_long {
        return ::core::ptr::null_mut::<::core::ffi::c_double>();
    }
    double_array = _ecalloc(
        *num_elements as size_t,
        ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
    ) as *mut ::core::ffi::c_double;
    let mut __ht: *const HashTable = (*param_array).value.arr;
    let mut _count: uint32_t = (*__ht).nNumUsed;
    let mut _size: size_t = (::core::mem::size_of::<zval>() as size_t)
        .wrapping_add(
            ((!(*__ht).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t)
                .wrapping_mul(
                    (::core::mem::size_of::<Bucket>() as size_t)
                        .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                        .wrapping_div(HASH_FLAG_PACKED as size_t),
                ),
        );
    let mut _z: *mut zval = (*__ht).c2rust_unnamed.arPacked as *mut zval;
    while php_zend_type_core::value_is_positive(_count) {
        if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long != 0)
        {
            pzvalue = _z;
            if (zval_get_type(pzvalue) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
                as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                pzvalue = &raw mut (*(*pzvalue).value.ref_0).val as *mut zval;
            }
            *double_array.offset(i as isize) = zval_get_double(pzvalue);
            i += 1;
        }
        _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize) as *mut zval;
        _count = _count.wrapping_sub(1);
    }
    return double_array;
}
#[no_mangle]
pub unsafe extern "C" fn php_imagick_zval_to_long_array(
    mut param_array: *mut zval,
    mut num_elements: *mut zend_long,
) -> *mut zend_long {
    let mut long_array: *mut zend_long = ::core::ptr::null_mut::<zend_long>();
    let mut i: zend_long = 0 as zend_long;
    let mut pzvalue: *mut zval = ::core::ptr::null_mut::<zval>();
    *num_elements = zend_hash_num_elements((*param_array).value.arr) as zend_long;
    if *num_elements == 0 as zend_long {
        return ::core::ptr::null_mut::<zend_long>();
    }
    long_array = _ecalloc(
        *num_elements as size_t,
        ::core::mem::size_of::<zend_long>() as size_t,
    ) as *mut zend_long;
    let mut __ht: *const HashTable = (*param_array).value.arr;
    let mut _count: uint32_t = (*__ht).nNumUsed;
    let mut _size: size_t = (::core::mem::size_of::<zval>() as size_t)
        .wrapping_add(
            ((!(*__ht).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t)
                .wrapping_mul(
                    (::core::mem::size_of::<Bucket>() as size_t)
                        .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                        .wrapping_div(HASH_FLAG_PACKED as size_t),
                ),
        );
    let mut _z: *mut zval = (*__ht).c2rust_unnamed.arPacked as *mut zval;
    while php_zend_type_core::value_is_positive(_count) {
        if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long != 0)
        {
            pzvalue = _z;
            if (zval_get_type(pzvalue) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
                as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                pzvalue = &raw mut (*(*pzvalue).value.ref_0).val as *mut zval;
            }
            *long_array.offset(i as isize) = zval_get_long(pzvalue);
            i += 1;
        }
        _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize) as *mut zval;
        _count = _count.wrapping_sub(1);
    }
    return long_array;
}
#[no_mangle]
pub unsafe extern "C" fn php_imagick_zval_to_char_array(
    mut param_array: *mut zval,
    mut num_elements: *mut zend_long,
) -> *mut ::core::ffi::c_uchar {
    let mut char_array: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<
        ::core::ffi::c_uchar,
    >();
    let mut i: zend_long = 0 as zend_long;
    let mut pzvalue: *mut zval = ::core::ptr::null_mut::<zval>();
    *num_elements = zend_hash_num_elements((*param_array).value.arr) as zend_long;
    if *num_elements == 0 as zend_long {
        return ::core::ptr::null_mut::<::core::ffi::c_uchar>();
    }
    char_array = _ecalloc(
        *num_elements as size_t,
        ::core::mem::size_of::<::core::ffi::c_uchar>() as size_t,
    ) as *mut ::core::ffi::c_uchar;
    let mut __ht: *const HashTable = (*param_array).value.arr;
    let mut _count: uint32_t = (*__ht).nNumUsed;
    let mut _size: size_t = (::core::mem::size_of::<zval>() as size_t)
        .wrapping_add(
            ((!(*__ht).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t)
                .wrapping_mul(
                    (::core::mem::size_of::<Bucket>() as size_t)
                        .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                        .wrapping_div(HASH_FLAG_PACKED as size_t),
                ),
        );
    let mut _z: *mut zval = (*__ht).c2rust_unnamed.arPacked as *mut zval;
    while php_zend_type_core::value_is_positive(_count) {
        if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long != 0)
        {
            pzvalue = _z;
            if (zval_get_type(pzvalue) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
                as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                pzvalue = &raw mut (*(*pzvalue).value.ref_0).val as *mut zval;
            }
            *char_array.offset(i as isize) = zval_get_long(pzvalue)
                as ::core::ffi::c_uchar;
            i += 1;
        }
        _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize) as *mut zval;
        _count = _count.wrapping_sub(1);
    }
    return char_array;
}
#[no_mangle]
pub unsafe extern "C" fn php_imagick_check_font(
    mut font: *mut ::core::ffi::c_char,
    mut font_len: ::core::ffi::c_int,
) -> zend_bool {
    let mut retval: zend_bool = 0 as ::core::ffi::c_int != 0;
    let mut fonts: *mut *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        *mut ::core::ffi::c_char,
    >();
    let mut i: ::core::ffi::c_ulong = 0 as ::core::ffi::c_ulong;
    let mut num_fonts: size_t = 0 as size_t;
    fonts = MagickQueryFonts(
        b"*\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut num_fonts,
    );
    i = 0 as ::core::ffi::c_ulong;
    while (i as size_t) < num_fonts {
        if strncasecmp(*fonts.offset(i as isize), font, font_len as size_t)
            == 0 as ::core::ffi::c_int
        {
            retval = 1 as ::core::ffi::c_int != 0;
            break;
        } else {
            i = i.wrapping_add(1);
        }
    }
    if php_zend_type_core::ptr_is_present(fonts.is_null()) {
        MagickRelinquishMemory(fonts as *mut ::core::ffi::c_void);
        fonts = ::core::ptr::null_mut::<*mut ::core::ffi::c_char>();
    }
    return retval;
}
#[no_mangle]
pub unsafe extern "C" fn php_imagick_file_access_check(
    mut filename: *const ::core::ffi::c_char,
) -> php_imagick_rw_result_t {
    if strlen(filename) >= MAXPATHLEN as size_t {
        return IMAGICK_RW_FILENAME_TOO_LONG;
    }
    if php_check_open_basedir_ex(filename, 0 as ::core::ffi::c_int) != 0 {
        return IMAGICK_RW_OPEN_BASEDIR_ERROR;
    }
    if access(filename, 0 as ::core::ffi::c_int) != 0 as ::core::ffi::c_int {
        return IMAGICK_RW_PATH_DOES_NOT_EXIST;
    }
    if access(filename, 4 as ::core::ffi::c_int) != 0 as ::core::ffi::c_int {
        return IMAGICK_RW_PERMISSION_DENIED;
    }
    return IMAGICK_RW_OK;
}
unsafe extern "C" fn s_rw_fail_to_exception(
    mut rc: php_imagick_rw_result_t,
    mut filename: *const ::core::ffi::c_char,
) {
    match rc as ::core::ffi::c_uint {
        1 => {
            zend_throw_exception_ex(
                php_imagick_exception_class_entry,
                1 as zend_long,
                b"Safe mode restricts user to read the file: %s\0" as *const u8
                    as *const ::core::ffi::c_char,
                filename,
            );
        }
        2 => {
            zend_throw_exception_ex(
                php_imagick_exception_class_entry,
                1 as zend_long,
                b"open_basedir restriction in effect. File(%s) is not within the allowed path(s)\0"
                    as *const u8 as *const ::core::ffi::c_char,
                filename,
            );
        }
        4 => {
            zend_throw_exception_ex(
                php_imagick_exception_class_entry,
                1 as zend_long,
                b"Permission denied to: %s\0" as *const u8 as *const ::core::ffi::c_char,
                filename,
            );
        }
        5 => {
            zend_throw_exception_ex(
                php_imagick_exception_class_entry,
                1 as zend_long,
                b"Filename too long: %s\0" as *const u8 as *const ::core::ffi::c_char,
                filename,
            );
        }
        6 => {
            zend_throw_exception_ex(
                php_imagick_exception_class_entry,
                1 as zend_long,
                b"The path does not exist: %s\0" as *const u8
                    as *const ::core::ffi::c_char,
                filename,
            );
        }
        7 => {
            zend_throw_exception_ex(
                php_imagick_exception_class_entry,
                1 as zend_long,
                b"The path is a directory: %s\0" as *const u8
                    as *const ::core::ffi::c_char,
                filename,
            );
        }
        _ => {
            zend_throw_exception_ex(
                php_imagick_exception_class_entry,
                1 as zend_long,
                b"Unknown error\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn php_imagick_rw_fail_to_exception(
    mut magick_wand: *mut MagickWand,
    mut rc: php_imagick_rw_result_t,
    mut filename: *const ::core::ffi::c_char,
) {
    if rc as ::core::ffi::c_uint
        == IMAGICK_RW_UNDERLYING_LIBRARY as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagick_exception(
            magick_wand,
            b"Failed to read the file\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    s_rw_fail_to_exception(rc, filename);
}
#[no_mangle]
pub unsafe extern "C" fn php_imagick_imagickdraw_rw_fail_to_exception(
    mut drawing_wand: *mut DrawingWand,
    mut rc: php_imagick_rw_result_t,
    mut filename: *const ::core::ffi::c_char,
) {
    if rc as ::core::ffi::c_uint
        == IMAGICK_RW_UNDERLYING_LIBRARY as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        php_imagick_convert_imagickdraw_exception(
            drawing_wand,
            b"Failed to read the file\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    s_rw_fail_to_exception(rc, filename);
}
#[no_mangle]
pub unsafe extern "C" fn php_imagick_zval_to_pointinfo_array(
    mut coordinate_array: *mut zval,
    mut num_elements: *mut ::core::ffi::c_int,
) -> *mut PointInfo {
    let mut coordinates: *mut PointInfo = ::core::ptr::null_mut::<PointInfo>();
    let mut elements: ::core::ffi::c_long = 0;
    let mut sub_elements: ::core::ffi::c_long = 0;
    let mut i: ::core::ffi::c_long = 0;
    let mut sub_array: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut pzvalue: *mut zval = ::core::ptr::null_mut::<zval>();
    i = 0 as ::core::ffi::c_long;
    elements = zend_hash_num_elements((*coordinate_array).value.arr)
        as ::core::ffi::c_long;
    if elements < 1 as ::core::ffi::c_long {
        coordinates = NULL_0 as *mut PointInfo;
        *num_elements = 0 as ::core::ffi::c_int;
        return coordinates;
    }
    *num_elements = elements as ::core::ffi::c_int;
    coordinates = (if 0 != 0 {
        if (::core::mem::size_of::<PointInfo>() as usize).wrapping_mul(elements as usize)
            <= 8 as usize
        {
            _emalloc_8()
        } else if (::core::mem::size_of::<PointInfo>() as usize)
            .wrapping_mul(elements as usize) <= 16 as usize
        {
            _emalloc_16()
        } else if (::core::mem::size_of::<PointInfo>() as usize)
            .wrapping_mul(elements as usize) <= 24 as usize
        {
            _emalloc_24()
        } else if (::core::mem::size_of::<PointInfo>() as usize)
            .wrapping_mul(elements as usize) <= 32 as usize
        {
            _emalloc_32()
        } else if (::core::mem::size_of::<PointInfo>() as usize)
            .wrapping_mul(elements as usize) <= 40 as usize
        {
            _emalloc_40()
        } else if (::core::mem::size_of::<PointInfo>() as usize)
            .wrapping_mul(elements as usize) <= 48 as usize
        {
            _emalloc_48()
        } else if (::core::mem::size_of::<PointInfo>() as usize)
            .wrapping_mul(elements as usize) <= 56 as usize
        {
            _emalloc_56()
        } else if (::core::mem::size_of::<PointInfo>() as usize)
            .wrapping_mul(elements as usize) <= 64 as usize
        {
            _emalloc_64()
        } else if (::core::mem::size_of::<PointInfo>() as usize)
            .wrapping_mul(elements as usize) <= 80 as usize
        {
            _emalloc_80()
        } else if (::core::mem::size_of::<PointInfo>() as usize)
            .wrapping_mul(elements as usize) <= 96 as usize
        {
            _emalloc_96()
        } else if (::core::mem::size_of::<PointInfo>() as usize)
            .wrapping_mul(elements as usize) <= 112 as usize
        {
            _emalloc_112()
        } else if (::core::mem::size_of::<PointInfo>() as usize)
            .wrapping_mul(elements as usize) <= 128 as usize
        {
            _emalloc_128()
        } else if (::core::mem::size_of::<PointInfo>() as usize)
            .wrapping_mul(elements as usize) <= 160 as usize
        {
            _emalloc_160()
        } else if (::core::mem::size_of::<PointInfo>() as usize)
            .wrapping_mul(elements as usize) <= 192 as usize
        {
            _emalloc_192()
        } else if (::core::mem::size_of::<PointInfo>() as usize)
            .wrapping_mul(elements as usize) <= 224 as usize
        {
            _emalloc_224()
        } else if (::core::mem::size_of::<PointInfo>() as usize)
            .wrapping_mul(elements as usize) <= 256 as usize
        {
            _emalloc_256()
        } else if (::core::mem::size_of::<PointInfo>() as usize)
            .wrapping_mul(elements as usize) <= 320 as usize
        {
            _emalloc_320()
        } else if (::core::mem::size_of::<PointInfo>() as usize)
            .wrapping_mul(elements as usize) <= 384 as usize
        {
            _emalloc_384()
        } else if (::core::mem::size_of::<PointInfo>() as usize)
            .wrapping_mul(elements as usize) <= 448 as usize
        {
            _emalloc_448()
        } else if (::core::mem::size_of::<PointInfo>() as usize)
            .wrapping_mul(elements as usize) <= 512 as usize
        {
            _emalloc_512()
        } else if (::core::mem::size_of::<PointInfo>() as usize)
            .wrapping_mul(elements as usize) <= 640 as usize
        {
            _emalloc_640()
        } else if (::core::mem::size_of::<PointInfo>() as usize)
            .wrapping_mul(elements as usize) <= 768 as usize
        {
            _emalloc_768()
        } else if (::core::mem::size_of::<PointInfo>() as usize)
            .wrapping_mul(elements as usize) <= 896 as usize
        {
            _emalloc_896()
        } else if (::core::mem::size_of::<PointInfo>() as usize)
            .wrapping_mul(elements as usize) <= 1024 as usize
        {
            _emalloc_1024()
        } else if (::core::mem::size_of::<PointInfo>() as usize)
            .wrapping_mul(elements as usize) <= 1280 as usize
        {
            _emalloc_1280()
        } else if (::core::mem::size_of::<PointInfo>() as usize)
            .wrapping_mul(elements as usize) <= 1536 as usize
        {
            _emalloc_1536()
        } else if (::core::mem::size_of::<PointInfo>() as usize)
            .wrapping_mul(elements as usize) <= 1792 as usize
        {
            _emalloc_1792()
        } else if (::core::mem::size_of::<PointInfo>() as usize)
            .wrapping_mul(elements as usize) <= 2048 as usize
        {
            _emalloc_2048()
        } else if (::core::mem::size_of::<PointInfo>() as usize)
            .wrapping_mul(elements as usize) <= 2560 as usize
        {
            _emalloc_2560()
        } else if (::core::mem::size_of::<PointInfo>() as usize)
            .wrapping_mul(elements as usize) <= 3072 as usize
        {
            _emalloc_3072()
        } else if (::core::mem::size_of::<PointInfo>() as usize)
            .wrapping_mul(elements as usize) <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(
                (::core::mem::size_of::<PointInfo>() as size_t)
                    .wrapping_mul(elements as size_t),
            )
        } else {
            _emalloc_huge(
                (::core::mem::size_of::<PointInfo>() as size_t)
                    .wrapping_mul(elements as size_t),
            )
        }
    } else {
        _emalloc(
            (::core::mem::size_of::<PointInfo>() as size_t)
                .wrapping_mul(elements as size_t),
        )
    }) as *mut PointInfo;
    let mut __ht: *const HashTable = (*coordinate_array).value.arr;
    let mut _count: uint32_t = (*__ht).nNumUsed;
    let mut _size: size_t = (::core::mem::size_of::<zval>() as size_t)
        .wrapping_add(
            ((!(*__ht).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t)
                .wrapping_mul(
                    (::core::mem::size_of::<Bucket>() as size_t)
                        .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                        .wrapping_div(HASH_FLAG_PACKED as size_t),
                ),
        );
    let mut _z: *mut zval = (*__ht).c2rust_unnamed.arPacked as *mut zval;
    while php_zend_type_core::value_is_positive(_count) {
        if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long != 0)
        {
            pzvalue = _z;
            let mut pz_x: *mut zval = ::core::ptr::null_mut::<zval>();
            let mut pz_y: *mut zval = ::core::ptr::null_mut::<zval>();
            if (zval_get_type(pzvalue) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
                as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                pzvalue = &raw mut (*(*pzvalue).value.ref_0).val as *mut zval;
            }
            if zval_get_type(pzvalue) as ::core::ffi::c_int != IS_ARRAY {
                _efree(coordinates as *mut ::core::ffi::c_void);
                *num_elements = 0 as ::core::ffi::c_int;
                return ::core::ptr::null_mut::<PointInfo>();
            }
            sub_elements = zend_hash_num_elements((*pzvalue).value.arr)
                as ::core::ffi::c_long;
            if sub_elements != 2 as ::core::ffi::c_long {
                _efree(coordinates as *mut ::core::ffi::c_void);
                *num_elements = 0 as ::core::ffi::c_int;
                return ::core::ptr::null_mut::<PointInfo>();
            }
            sub_array = (*pzvalue).value.arr as *mut HashTable;
            pz_x = zend_hash_str_find(
                sub_array,
                b"x\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) as *mut zval;
            if php_zend_type_core::ptr_is_absent(pz_x.is_null()) {
                _efree(coordinates as *mut ::core::ffi::c_void);
                *num_elements = 0 as ::core::ffi::c_int;
                return ::core::ptr::null_mut::<PointInfo>();
            }
            pz_y = zend_hash_str_find(
                sub_array,
                b"y\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) as *mut zval;
            if php_zend_type_core::ptr_is_absent(pz_y.is_null()) {
                _efree(coordinates as *mut ::core::ffi::c_void);
                *num_elements = 0 as ::core::ffi::c_int;
                return ::core::ptr::null_mut::<PointInfo>();
            }
            (*coordinates.offset(i as isize)).x = zval_get_double(pz_x);
            (*coordinates.offset(i as isize)).y = zval_get_double(pz_y);
            i += 1;
        }
        _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize) as *mut zval;
        _count = _count.wrapping_sub(1);
    }
    return coordinates;
}
#[no_mangle]
pub unsafe extern "C" fn php_imagick_throw_exception(
    mut type_0: php_imagick_class_type_t,
    mut description: *const ::core::ffi::c_char,
) {
    let mut code: ::core::ffi::c_int = 0;
    let mut ce: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
    match type_0 as ::core::ffi::c_uint {
        1 => {
            ce = php_imagickdraw_exception_class_entry;
            code = 2 as ::core::ffi::c_int;
        }
        2 => {
            ce = php_imagickpixeliterator_exception_class_entry;
            code = 3 as ::core::ffi::c_int;
        }
        3 => {
            ce = php_imagickpixel_exception_class_entry;
            code = 4 as ::core::ffi::c_int;
        }
        4 => {
            ce = php_imagickkernel_exception_class_entry;
            code = 5 as ::core::ffi::c_int;
        }
        0 | _ => {
            ce = php_imagick_exception_class_entry;
            code = 1 as ::core::ffi::c_int;
        }
    }
    zend_throw_exception(ce, description, code as zend_long);
}
unsafe extern "C" fn s_convert_exception(
    mut description: *mut ::core::ffi::c_char,
    mut default_message: *const ::core::ffi::c_char,
    mut severity: ::core::ffi::c_long,
    mut code: ::core::ffi::c_int,
) {
    if php_zend_type_core::ptr_is_absent(description.is_null()) || strlen(description) == 0 as size_t {
        if php_zend_type_core::ptr_is_present(description.is_null()) {
            description = MagickRelinquishMemory(description as *mut ::core::ffi::c_void)
                as *mut ::core::ffi::c_char;
        }
        zend_throw_exception(
            php_imagick_exception_class_entry,
            default_message,
            code as zend_long,
        );
        return;
    }
    zend_throw_exception(
        php_imagick_exception_class_entry,
        description,
        severity as zend_long,
    );
    MagickRelinquishMemory(description as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn php_imagick_convert_imagick_exception(
    mut magick_wand: *mut MagickWand,
    mut default_message: *const ::core::ffi::c_char,
) {
    let mut severity: ExceptionType = UndefinedException;
    let mut description: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    description = MagickGetException(magick_wand, &raw mut severity);
    MagickClearException(magick_wand);
    s_convert_exception(
        description,
        default_message,
        severity as ::core::ffi::c_long,
        1 as ::core::ffi::c_int,
    );
}
#[no_mangle]
pub unsafe extern "C" fn php_imagick_convert_imagickdraw_exception(
    mut drawing_wand: *mut DrawingWand,
    mut default_message: *const ::core::ffi::c_char,
) {
    let mut severity: ExceptionType = UndefinedException;
    let mut description: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    description = DrawGetException(drawing_wand, &raw mut severity);
    DrawClearException(drawing_wand);
    s_convert_exception(
        description,
        default_message,
        severity as ::core::ffi::c_long,
        2 as ::core::ffi::c_int,
    );
}
#[no_mangle]
pub unsafe extern "C" fn php_imagick_convert_imagickpixeliterator_exception(
    mut pixel_iterator: *mut PixelIterator,
    mut default_message: *const ::core::ffi::c_char,
) {
    let mut severity: ExceptionType = UndefinedException;
    let mut description: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    description = PixelGetIteratorException(pixel_iterator, &raw mut severity);
    PixelClearIteratorException(pixel_iterator);
    s_convert_exception(
        description,
        default_message,
        severity as ::core::ffi::c_long,
        3 as ::core::ffi::c_int,
    );
}
#[no_mangle]
pub unsafe extern "C" fn php_imagick_convert_imagickpixel_exception(
    mut pixel_wand: *mut PixelWand,
    mut default_message: *const ::core::ffi::c_char,
) {
    let mut severity: ExceptionType = UndefinedException;
    let mut description: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    description = PixelGetException(pixel_wand, &raw mut severity);
    PixelClearException(pixel_wand);
    s_convert_exception(
        description,
        default_message,
        severity as ::core::ffi::c_long,
        4 as ::core::ffi::c_int,
    );
}
#[no_mangle]
pub unsafe extern "C" fn php_imagick_zval_to_pixelwand(
    mut param: *mut zval,
    mut caller: php_imagick_class_type_t,
    mut allocated: *mut zend_bool,
) -> *mut PixelWand {
    let mut pixel_wand: *mut PixelWand = ::core::ptr::null_mut::<PixelWand>();
    *allocated = 0 as ::core::ffi::c_int != 0;
    if (zval_get_type(param) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        param = &raw mut (*(*param).value.ref_0).val as *mut zval;
    }
    if zval_get_type(param) as ::core::ffi::c_int == IS_STRING
        || zval_get_type(param) as ::core::ffi::c_int == IS_LONG
        || zval_get_type(param) as ::core::ffi::c_int == IS_DOUBLE
    {
        let mut var: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        if zval_get_type(param) as ::core::ffi::c_int != IS_STRING {
            var = *param;
            zval_copy_ctor(&raw mut var);
            if zval_get_type(&raw mut var) as ::core::ffi::c_int != IS_STRING {
                _convert_to_string(&raw mut var);
            }
            param = &raw mut var;
        }
        pixel_wand = NewPixelWand();
        if php_zend_type_core::ptr_is_absent(pixel_wand.is_null()) {
            zend_error(
                E_ERROR,
                b"Failed to allocate PixelWand structure\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
        *allocated = 1 as ::core::ffi::c_int != 0;
        if PixelSetColor(
            pixel_wand,
            &raw mut (*(*param).value.str_0).val as *mut ::core::ffi::c_char,
        ) as ::core::ffi::c_uint
            == MagickFalse as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            pixel_wand = DestroyPixelWand(pixel_wand);
            php_imagick_throw_exception(
                caller,
                b"Unrecognized color string\0" as *const u8 as *const ::core::ffi::c_char,
            );
            return ::core::ptr::null_mut::<PixelWand>();
        }
    } else if zval_get_type(param) as ::core::ffi::c_int == IS_OBJECT {
        if instanceof_function((*(*param).value.obj).ce, php_imagickpixel_sc_entry) {
            let mut intern: *mut php_imagickpixel_object = php_imagickpixel_fetch_object(
                (*param).value.obj as *mut zend_object,
            );
            pixel_wand = (*intern).pixel_wand;
        } else {
            php_imagick_throw_exception(
                caller,
                b"The parameter must be an instance of ImagickPixel or a string\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    } else {
        php_imagick_throw_exception(
            caller,
            b"Invalid color parameter provided\0" as *const u8
                as *const ::core::ffi::c_char,
        );
    }
    return pixel_wand;
}
#[no_mangle]
pub unsafe extern "C" fn php_imagick_zval_to_opacity(
    mut param: *mut zval,
    mut caller: php_imagick_class_type_t,
    mut allocated: *mut zend_bool,
) -> *mut PixelWand {
    let mut pixel_wand: *mut PixelWand = ::core::ptr::null_mut::<PixelWand>();
    *allocated = 0 as ::core::ffi::c_int != 0;
    if (zval_get_type(param) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        param = &raw mut (*(*param).value.ref_0).val as *mut zval;
    }
    if zval_get_type(param) as ::core::ffi::c_int == IS_STRING
        || zval_get_type(param) as ::core::ffi::c_int == IS_LONG
        || zval_get_type(param) as ::core::ffi::c_int == IS_DOUBLE
    {
        let mut var: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        if zval_get_type(param) as ::core::ffi::c_int == IS_STRING {
            var = *param;
            zval_copy_ctor(&raw mut var);
            convert_to_double(&raw mut var);
            param = &raw mut var;
        }
        pixel_wand = NewPixelWand();
        if php_zend_type_core::ptr_is_absent(pixel_wand.is_null()) {
            zend_error(
                E_ERROR,
                b"Failed to allocate PixelWand structure\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
        PixelSetOpacity(pixel_wand, (*param).value.dval);
        *allocated = 1 as ::core::ffi::c_int != 0;
    } else if zval_get_type(param) as ::core::ffi::c_int == IS_OBJECT {
        if instanceof_function((*(*param).value.obj).ce, php_imagickpixel_sc_entry) {
            let mut intern: *mut php_imagickpixel_object = php_imagickpixel_fetch_object(
                (*param).value.obj as *mut zend_object,
            );
            pixel_wand = (*intern).pixel_wand;
        } else {
            php_imagick_throw_exception(
                caller,
                b"The parameter must be an instance of ImagickPixel or a string\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    } else {
        php_imagick_throw_exception(
            caller,
            b"Invalid color parameter provided\0" as *const u8
                as *const ::core::ffi::c_char,
        );
    }
    return pixel_wand;
}
#[no_mangle]
pub unsafe extern "C" fn php_imagick_set_locale() -> *mut ::core::ffi::c_char {
    let mut current_locale: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if !imagick_globals.locale_fix {
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    current_locale = setlocale(LC_NUMERIC, ::core::ptr::null::<::core::ffi::c_char>());
    if php_zend_type_core::ptr_is_present(current_locale.is_null()) {
        if strcmp(current_locale, IMAGICK_LC_NUMERIC_LOCALE.as_ptr())
            != 0 as ::core::ffi::c_int
        {
            setlocale(LC_NUMERIC, IMAGICK_LC_NUMERIC_LOCALE.as_ptr());
            return _estrdup(current_locale);
        }
    }
    return ::core::ptr::null_mut::<::core::ffi::c_char>();
}
#[no_mangle]
pub unsafe extern "C" fn php_imagick_restore_locale(
    mut old_locale: *const ::core::ffi::c_char,
) {
    if php_zend_type_core::ptr_is_absent(old_locale.is_null()) {
        return;
    }
    if strcmp(old_locale, IMAGICK_LC_NUMERIC_LOCALE.as_ptr()) != 0 as ::core::ffi::c_int
    {
        setlocale(LC_NUMERIC, old_locale);
    }
}
#[no_mangle]
pub unsafe extern "C" fn php_imagick_clone_pixelwand(
    mut source: *mut PixelWand,
) -> *mut PixelWand {
    return ClonePixelWand(source);
}
#[no_mangle]
pub unsafe extern "C" fn php_imagick_replace_magickwand(
    mut obj: *mut php_imagick_object,
    mut new_wand: *mut MagickWand,
) {
    if php_zend_type_core::ptr_is_absent((*obj).magick_wand.is_null()) {
        (*obj).magick_wand = new_wand;
    } else {
        (*obj).magick_wand = DestroyMagickWand((*obj).magick_wand);
        (*obj).magick_wand = new_wand;
    };
}
#[no_mangle]
pub unsafe extern "C" fn php_imagick_replace_drawingwand(
    mut obj: *mut php_imagickdraw_object,
    mut new_wand: *mut DrawingWand,
) {
    if php_zend_type_core::ptr_is_absent((*obj).drawing_wand.is_null()) {
        (*obj).drawing_wand = new_wand;
    } else {
        (*obj).drawing_wand = DestroyDrawingWand((*obj).drawing_wand);
        (*obj).drawing_wand = new_wand;
    };
}
#[no_mangle]
pub unsafe extern "C" fn php_imagick_replace_pixelwand(
    mut obj: *mut php_imagickpixel_object,
    mut new_wand: *mut PixelWand,
) {
    if php_zend_type_core::ptr_is_present((*obj).pixel_wand.is_null())
        && (*obj).initialized_via_iterator as ::core::ffi::c_int
            != 1 as ::core::ffi::c_int
    {
        (*obj).pixel_wand = DestroyPixelWand((*obj).pixel_wand);
        (*obj).pixel_wand = new_wand;
    } else {
        (*obj).pixel_wand = new_wand;
    };
}
#[no_mangle]
pub unsafe extern "C" fn php_imagick_ensure_not_empty(
    mut magick_wand: *mut MagickWand,
) -> zend_bool {
    if MagickGetNumberImages(magick_wand) == 0 as size_t {
        php_imagick_throw_exception(
            IMAGICK_CLASS,
            b"Can not process empty Imagick object\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return 0 as ::core::ffi::c_int != 0;
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[no_mangle]
pub unsafe extern "C" fn php_imagickpixel_ensure_not_null(
    mut pixel_wand: *mut PixelWand,
) -> zend_bool {
    if php_zend_type_core::ptr_is_absent(pixel_wand.is_null()) {
        php_imagick_throw_exception(
            IMAGICKPIXEL_CLASS,
            b"Can not process empty ImagickPixel object\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return 0 as ::core::ffi::c_int != 0;
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[no_mangle]
pub unsafe extern "C" fn php_imagick_initialize_constants() {
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COLOR_BLACK\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
            .wrapping_sub(1 as size_t),
        PHP_IMAGICK_COLOR_BLACK as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COLOR_BLUE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
            .wrapping_sub(1 as size_t),
        PHP_IMAGICK_COLOR_BLUE as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COLOR_CYAN\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
            .wrapping_sub(1 as size_t),
        PHP_IMAGICK_COLOR_CYAN as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COLOR_GREEN\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
            .wrapping_sub(1 as size_t),
        PHP_IMAGICK_COLOR_GREEN as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COLOR_RED\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
            .wrapping_sub(1 as size_t),
        PHP_IMAGICK_COLOR_RED as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COLOR_YELLOW\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
            .wrapping_sub(1 as size_t),
        PHP_IMAGICK_COLOR_YELLOW as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COLOR_MAGENTA\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        PHP_IMAGICK_COLOR_MAGENTA as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COLOR_OPACITY\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        PHP_IMAGICK_COLOR_OPACITY as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COLOR_ALPHA\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
            .wrapping_sub(1 as size_t),
        PHP_IMAGICK_COLOR_ALPHA as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COLOR_FUZZ\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
            .wrapping_sub(1 as size_t),
        PHP_IMAGICK_COLOR_FUZZ as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"IMAGICK_EXTNUM\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        30801 as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_string(
        php_imagick_sc_entry,
        b"IMAGICK_EXTVER\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        b"3.8.1\0" as *const u8 as *const ::core::ffi::c_char,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"QUANTUM_RANGE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        atoi(b"65535\0" as *const u8 as *const ::core::ffi::c_char) as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"USE_ZEND_MM\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
            .wrapping_sub(1 as size_t),
        0 as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COMPOSITE_DEFAULT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
            .wrapping_sub(1 as size_t),
        OverCompositeOp as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COMPOSITE_UNDEFINED\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t)
            .wrapping_sub(1 as size_t),
        UndefinedCompositeOp as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COMPOSITE_NO\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
            .wrapping_sub(1 as size_t),
        NoCompositeOp as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COMPOSITE_ADD\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        ModulusAddCompositeOp as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COMPOSITE_ATOP\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        AtopCompositeOp as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COMPOSITE_BLEND\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
            .wrapping_sub(1 as size_t),
        BlendCompositeOp as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COMPOSITE_BUMPMAP\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
            .wrapping_sub(1 as size_t),
        BumpmapCompositeOp as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COMPOSITE_CLEAR\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
            .wrapping_sub(1 as size_t),
        ClearCompositeOp as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COMPOSITE_COLORBURN\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t)
            .wrapping_sub(1 as size_t),
        ColorBurnCompositeOp as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COMPOSITE_COLORDODGE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as size_t)
            .wrapping_sub(1 as size_t),
        ColorDodgeCompositeOp as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COMPOSITE_COLORIZE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
            .wrapping_sub(1 as size_t),
        ColorizeCompositeOp as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COMPOSITE_COPYBLACK\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t)
            .wrapping_sub(1 as size_t),
        CopyBlackCompositeOp as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COMPOSITE_COPYBLUE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
            .wrapping_sub(1 as size_t),
        CopyBlueCompositeOp as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COMPOSITE_COPY\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        CopyCompositeOp as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COMPOSITE_COPYCYAN\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
            .wrapping_sub(1 as size_t),
        CopyCyanCompositeOp as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COMPOSITE_COPYGREEN\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t)
            .wrapping_sub(1 as size_t),
        CopyGreenCompositeOp as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COMPOSITE_COPYMAGENTA\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as size_t)
            .wrapping_sub(1 as size_t),
        CopyMagentaCompositeOp as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COMPOSITE_COPYOPACITY\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as size_t)
            .wrapping_sub(1 as size_t),
        CopyOpacityCompositeOp as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COMPOSITE_COPYRED\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
            .wrapping_sub(1 as size_t),
        CopyRedCompositeOp as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COMPOSITE_COPYYELLOW\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as size_t)
            .wrapping_sub(1 as size_t),
        CopyYellowCompositeOp as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COMPOSITE_DARKEN\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
            .wrapping_sub(1 as size_t),
        DarkenCompositeOp as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COMPOSITE_DSTATOP\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
            .wrapping_sub(1 as size_t),
        DstAtopCompositeOp as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COMPOSITE_DST\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        DstCompositeOp as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COMPOSITE_DSTIN\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
            .wrapping_sub(1 as size_t),
        DstInCompositeOp as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COMPOSITE_DSTOUT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
            .wrapping_sub(1 as size_t),
        DstOutCompositeOp as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COMPOSITE_DSTOVER\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
            .wrapping_sub(1 as size_t),
        DstOverCompositeOp as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COMPOSITE_DIFFERENCE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as size_t)
            .wrapping_sub(1 as size_t),
        DifferenceCompositeOp as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COMPOSITE_DISPLACE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
            .wrapping_sub(1 as size_t),
        DisplaceCompositeOp as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COMPOSITE_DISSOLVE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
            .wrapping_sub(1 as size_t),
        DissolveCompositeOp as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COMPOSITE_EXCLUSION\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t)
            .wrapping_sub(1 as size_t),
        ExclusionCompositeOp as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COMPOSITE_HARDLIGHT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t)
            .wrapping_sub(1 as size_t),
        HardLightCompositeOp as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COMPOSITE_HUE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        HueCompositeOp as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COMPOSITE_IN\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
            .wrapping_sub(1 as size_t),
        InCompositeOp as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COMPOSITE_LIGHTEN\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
            .wrapping_sub(1 as size_t),
        LightenCompositeOp as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COMPOSITE_LUMINIZE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
            .wrapping_sub(1 as size_t),
        LuminizeCompositeOp as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COMPOSITE_MINUS\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
            .wrapping_sub(1 as size_t),
        MinusDstCompositeOp as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COMPOSITE_MODULATE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
            .wrapping_sub(1 as size_t),
        ModulateCompositeOp as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COMPOSITE_MULTIPLY\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
            .wrapping_sub(1 as size_t),
        MultiplyCompositeOp as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COMPOSITE_OUT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        OutCompositeOp as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COMPOSITE_OVER\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        OverCompositeOp as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COMPOSITE_OVERLAY\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
            .wrapping_sub(1 as size_t),
        OverlayCompositeOp as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COMPOSITE_PLUS\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        PlusCompositeOp as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COMPOSITE_REPLACE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
            .wrapping_sub(1 as size_t),
        ReplaceCompositeOp as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COMPOSITE_SATURATE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
            .wrapping_sub(1 as size_t),
        SaturateCompositeOp as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COMPOSITE_SCREEN\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
            .wrapping_sub(1 as size_t),
        ScreenCompositeOp as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COMPOSITE_SOFTLIGHT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t)
            .wrapping_sub(1 as size_t),
        SoftLightCompositeOp as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COMPOSITE_SRCATOP\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
            .wrapping_sub(1 as size_t),
        SrcAtopCompositeOp as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COMPOSITE_SRC\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        SrcCompositeOp as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COMPOSITE_SRCIN\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
            .wrapping_sub(1 as size_t),
        SrcInCompositeOp as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COMPOSITE_SRCOUT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
            .wrapping_sub(1 as size_t),
        SrcOutCompositeOp as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COMPOSITE_SRCOVER\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
            .wrapping_sub(1 as size_t),
        SrcOverCompositeOp as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COMPOSITE_SUBTRACT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
            .wrapping_sub(1 as size_t),
        ModulusSubtractCompositeOp as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COMPOSITE_THRESHOLD\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t)
            .wrapping_sub(1 as size_t),
        ThresholdCompositeOp as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COMPOSITE_XOR\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        XorCompositeOp as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COMPOSITE_CHANGEMASK\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as size_t)
            .wrapping_sub(1 as size_t),
        ChangeMaskCompositeOp as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COMPOSITE_LINEARLIGHT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as size_t)
            .wrapping_sub(1 as size_t),
        LinearLightCompositeOp as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COMPOSITE_DIVIDE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
            .wrapping_sub(1 as size_t),
        DivideDstCompositeOp as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COMPOSITE_DISTORT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
            .wrapping_sub(1 as size_t),
        DistortCompositeOp as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COMPOSITE_BLUR\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        BlurCompositeOp as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COMPOSITE_PEGTOPLIGHT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as size_t)
            .wrapping_sub(1 as size_t),
        PegtopLightCompositeOp as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COMPOSITE_VIVIDLIGHT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as size_t)
            .wrapping_sub(1 as size_t),
        VividLightCompositeOp as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COMPOSITE_PINLIGHT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
            .wrapping_sub(1 as size_t),
        PinLightCompositeOp as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COMPOSITE_LINEARDODGE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as size_t)
            .wrapping_sub(1 as size_t),
        LinearDodgeCompositeOp as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COMPOSITE_LINEARBURN\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as size_t)
            .wrapping_sub(1 as size_t),
        LinearBurnCompositeOp as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COMPOSITE_MATHEMATICS\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as size_t)
            .wrapping_sub(1 as size_t),
        MathematicsCompositeOp as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COMPOSITE_MODULUSADD\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as size_t)
            .wrapping_sub(1 as size_t),
        ModulusAddCompositeOp as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COMPOSITE_MODULUSSUBTRACT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 26]>() as size_t)
            .wrapping_sub(1 as size_t),
        ModulusSubtractCompositeOp as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COMPOSITE_MINUSDST\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
            .wrapping_sub(1 as size_t),
        MinusDstCompositeOp as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COMPOSITE_DIVIDEDST\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t)
            .wrapping_sub(1 as size_t),
        DivideDstCompositeOp as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COMPOSITE_DIVIDESRC\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t)
            .wrapping_sub(1 as size_t),
        DivideSrcCompositeOp as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COMPOSITE_MINUSSRC\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
            .wrapping_sub(1 as size_t),
        MinusSrcCompositeOp as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COMPOSITE_DARKENINTENSITY\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 26]>() as size_t)
            .wrapping_sub(1 as size_t),
        DarkenIntensityCompositeOp as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COMPOSITE_LIGHTENINTENSITY\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 27]>() as size_t)
            .wrapping_sub(1 as size_t),
        LightenIntensityCompositeOp as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COMPOSITE_HARDMIX\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
            .wrapping_sub(1 as size_t),
        HardMixCompositeOp as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COMPOSITE_STEREO\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
            .wrapping_sub(1 as size_t),
        StereoCompositeOp as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"MONTAGEMODE_FRAME\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
            .wrapping_sub(1 as size_t),
        FrameMode as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"MONTAGEMODE_UNFRAME\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t)
            .wrapping_sub(1 as size_t),
        UnframeMode as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"MONTAGEMODE_CONCATENATE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as size_t)
            .wrapping_sub(1 as size_t),
        ConcatenateMode as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"STYLE_NORMAL\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
            .wrapping_sub(1 as size_t),
        NormalStyle as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"STYLE_ITALIC\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
            .wrapping_sub(1 as size_t),
        ItalicStyle as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"STYLE_OBLIQUE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        ObliqueStyle as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"STYLE_ANY\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
            .wrapping_sub(1 as size_t),
        AnyStyle as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"STYLE_BOLD\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
            .wrapping_sub(1 as size_t),
        BoldStyle as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"FILTER_UNDEFINED\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
            .wrapping_sub(1 as size_t),
        UndefinedFilter as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"FILTER_POINT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
            .wrapping_sub(1 as size_t),
        PointFilter as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"FILTER_BOX\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
            .wrapping_sub(1 as size_t),
        BoxFilter as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"FILTER_TRIANGLE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
            .wrapping_sub(1 as size_t),
        TriangleFilter as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"FILTER_HERMITE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        HermiteFilter as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"FILTER_HANNING\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        HanningFilter as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"FILTER_HAMMING\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        HammingFilter as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"FILTER_BLACKMAN\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
            .wrapping_sub(1 as size_t),
        BlackmanFilter as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"FILTER_GAUSSIAN\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
            .wrapping_sub(1 as size_t),
        GaussianFilter as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"FILTER_QUADRATIC\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
            .wrapping_sub(1 as size_t),
        QuadraticFilter as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"FILTER_CUBIC\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
            .wrapping_sub(1 as size_t),
        CubicFilter as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"FILTER_CATROM\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        CatromFilter as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"FILTER_MITCHELL\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
            .wrapping_sub(1 as size_t),
        MitchellFilter as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"FILTER_LANCZOS\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        LanczosFilter as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"FILTER_BESSEL\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        JincFilter as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"FILTER_SINC\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
            .wrapping_sub(1 as size_t),
        SincFilter as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"FILTER_KAISER\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        KaiserFilter as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"FILTER_WELSH\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
            .wrapping_sub(1 as size_t),
        WelshFilter as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"FILTER_PARZEN\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        ParzenFilter as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"FILTER_LAGRANGE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
            .wrapping_sub(1 as size_t),
        LagrangeFilter as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"FILTER_SENTINEL\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
            .wrapping_sub(1 as size_t),
        SentinelFilter as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"FILTER_BOHMAN\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        BohmanFilter as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"FILTER_BARTLETT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
            .wrapping_sub(1 as size_t),
        BartlettFilter as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"FILTER_JINC\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
            .wrapping_sub(1 as size_t),
        JincFilter as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"FILTER_SINCFAST\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
            .wrapping_sub(1 as size_t),
        SincFastFilter as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"FILTER_ROBIDOUX\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
            .wrapping_sub(1 as size_t),
        RobidouxFilter as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"FILTER_LANCZOSSHARP\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t)
            .wrapping_sub(1 as size_t),
        LanczosSharpFilter as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"FILTER_LANCZOS2\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
            .wrapping_sub(1 as size_t),
        Lanczos2Filter as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"FILTER_LANCZOS2SHARP\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as size_t)
            .wrapping_sub(1 as size_t),
        Lanczos2SharpFilter as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"FILTER_ROBIDOUXSHARP\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as size_t)
            .wrapping_sub(1 as size_t),
        RobidouxSharpFilter as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"FILTER_COSINE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        CosineFilter as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"FILTER_SPLINE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        SplineFilter as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"FILTER_LANCZOSRADIUS\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as size_t)
            .wrapping_sub(1 as size_t),
        LanczosRadiusFilter as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"IMGTYPE_UNDEFINED\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
            .wrapping_sub(1 as size_t),
        UndefinedType as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"IMGTYPE_BILEVEL\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
            .wrapping_sub(1 as size_t),
        BilevelType as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"IMGTYPE_GRAYSCALE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
            .wrapping_sub(1 as size_t),
        GrayscaleType as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"IMGTYPE_GRAYSCALEMATTE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as size_t)
            .wrapping_sub(1 as size_t),
        GrayscaleMatteType as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"IMGTYPE_PALETTE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
            .wrapping_sub(1 as size_t),
        PaletteType as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"IMGTYPE_PALETTEMATTE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as size_t)
            .wrapping_sub(1 as size_t),
        PaletteMatteType as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"IMGTYPE_TRUECOLOR\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
            .wrapping_sub(1 as size_t),
        TrueColorType as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"IMGTYPE_TRUECOLORMATTE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as size_t)
            .wrapping_sub(1 as size_t),
        TrueColorMatteType as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"IMGTYPE_COLORSEPARATION\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as size_t)
            .wrapping_sub(1 as size_t),
        ColorSeparationType as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"IMGTYPE_COLORSEPARATIONMATTE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 29]>() as size_t)
            .wrapping_sub(1 as size_t),
        ColorSeparationMatteType as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"IMGTYPE_OPTIMIZE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
            .wrapping_sub(1 as size_t),
        OptimizeType as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"IMGTYPE_PALETTEBILEVELMATTE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 28]>() as size_t)
            .wrapping_sub(1 as size_t),
        PaletteBilevelMatteType as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"RESOLUTION_UNDEFINED\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as size_t)
            .wrapping_sub(1 as size_t),
        UndefinedResolution as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"RESOLUTION_PIXELSPERINCH\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as size_t)
            .wrapping_sub(1 as size_t),
        PixelsPerInchResolution as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"RESOLUTION_PIXELSPERCENTIMETER\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 31]>() as size_t)
            .wrapping_sub(1 as size_t),
        PixelsPerCentimeterResolution as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COMPRESSION_UNDEFINED\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as size_t)
            .wrapping_sub(1 as size_t),
        UndefinedCompression as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COMPRESSION_NO\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        NoCompression as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COMPRESSION_BZIP\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
            .wrapping_sub(1 as size_t),
        BZipCompression as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COMPRESSION_FAX\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
            .wrapping_sub(1 as size_t),
        FaxCompression as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COMPRESSION_GROUP4\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
            .wrapping_sub(1 as size_t),
        Group4Compression as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COMPRESSION_JPEG\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
            .wrapping_sub(1 as size_t),
        JPEGCompression as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COMPRESSION_JPEG2000\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as size_t)
            .wrapping_sub(1 as size_t),
        JPEG2000Compression as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COMPRESSION_LOSSLESSJPEG\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as size_t)
            .wrapping_sub(1 as size_t),
        LosslessJPEGCompression as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COMPRESSION_LZW\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
            .wrapping_sub(1 as size_t),
        LZWCompression as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COMPRESSION_RLE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
            .wrapping_sub(1 as size_t),
        RLECompression as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COMPRESSION_ZIP\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
            .wrapping_sub(1 as size_t),
        ZipCompression as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COMPRESSION_DXT1\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
            .wrapping_sub(1 as size_t),
        DXT1Compression as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COMPRESSION_DXT3\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
            .wrapping_sub(1 as size_t),
        DXT3Compression as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COMPRESSION_DXT5\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
            .wrapping_sub(1 as size_t),
        DXT5Compression as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COMPRESSION_ZIPS\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
            .wrapping_sub(1 as size_t),
        ZipSCompression as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COMPRESSION_PIZ\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
            .wrapping_sub(1 as size_t),
        PizCompression as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COMPRESSION_PXR24\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
            .wrapping_sub(1 as size_t),
        Pxr24Compression as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COMPRESSION_B44\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
            .wrapping_sub(1 as size_t),
        B44Compression as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COMPRESSION_B44A\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
            .wrapping_sub(1 as size_t),
        B44ACompression as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COMPRESSION_LZMA\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
            .wrapping_sub(1 as size_t),
        LZMACompression as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COMPRESSION_JBIG1\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
            .wrapping_sub(1 as size_t),
        JBIG1Compression as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COMPRESSION_JBIG2\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
            .wrapping_sub(1 as size_t),
        JBIG2Compression as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"PAINT_POINT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
            .wrapping_sub(1 as size_t),
        PointMethod as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"PAINT_REPLACE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        ReplaceMethod as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"PAINT_FLOODFILL\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
            .wrapping_sub(1 as size_t),
        FloodfillMethod as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"PAINT_FILLTOBORDER\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
            .wrapping_sub(1 as size_t),
        FillToBorderMethod as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"PAINT_RESET\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
            .wrapping_sub(1 as size_t),
        ResetMethod as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"GRAVITY_NORTHWEST\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
            .wrapping_sub(1 as size_t),
        NorthWestGravity as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"GRAVITY_NORTH\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        NorthGravity as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"GRAVITY_NORTHEAST\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
            .wrapping_sub(1 as size_t),
        NorthEastGravity as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"GRAVITY_WEST\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
            .wrapping_sub(1 as size_t),
        WestGravity as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"GRAVITY_CENTER\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        CenterGravity as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"GRAVITY_EAST\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
            .wrapping_sub(1 as size_t),
        EastGravity as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"GRAVITY_SOUTHWEST\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
            .wrapping_sub(1 as size_t),
        SouthWestGravity as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"GRAVITY_SOUTH\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        SouthGravity as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"GRAVITY_SOUTHEAST\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
            .wrapping_sub(1 as size_t),
        SouthEastGravity as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"GRAVITY_FORGET\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        ForgetGravity as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"GRAVITY_STATIC\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        StaticGravity as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"STRETCH_NORMAL\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        NormalStretch as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"STRETCH_ULTRACONDENSED\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as size_t)
            .wrapping_sub(1 as size_t),
        UltraCondensedStretch as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"STRETCH_EXTRACONDENSED\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as size_t)
            .wrapping_sub(1 as size_t),
        ExtraCondensedStretch as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"STRETCH_CONDENSED\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
            .wrapping_sub(1 as size_t),
        CondensedStretch as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"STRETCH_SEMICONDENSED\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as size_t)
            .wrapping_sub(1 as size_t),
        SemiCondensedStretch as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"STRETCH_SEMIEXPANDED\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as size_t)
            .wrapping_sub(1 as size_t),
        SemiExpandedStretch as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"STRETCH_EXPANDED\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
            .wrapping_sub(1 as size_t),
        ExpandedStretch as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"STRETCH_EXTRAEXPANDED\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as size_t)
            .wrapping_sub(1 as size_t),
        ExtraExpandedStretch as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"STRETCH_ULTRAEXPANDED\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as size_t)
            .wrapping_sub(1 as size_t),
        UltraExpandedStretch as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"STRETCH_ANY\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
            .wrapping_sub(1 as size_t),
        AnyStretch as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"ALIGN_UNDEFINED\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
            .wrapping_sub(1 as size_t),
        UndefinedAlign as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"ALIGN_LEFT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
            .wrapping_sub(1 as size_t),
        LeftAlign as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"ALIGN_CENTER\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
            .wrapping_sub(1 as size_t),
        CenterAlign as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"ALIGN_RIGHT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
            .wrapping_sub(1 as size_t),
        RightAlign as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"DECORATION_NO\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        NoDecoration as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"DECORATION_UNDERLINE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as size_t)
            .wrapping_sub(1 as size_t),
        UnderlineDecoration as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"DECORATION_OVERLINE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t)
            .wrapping_sub(1 as size_t),
        OverlineDecoration as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"DECORATION_LINETROUGH\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as size_t)
            .wrapping_sub(1 as size_t),
        LineThroughDecoration as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"DECORATION_LINETHROUGH\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as size_t)
            .wrapping_sub(1 as size_t),
        LineThroughDecoration as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"NOISE_UNIFORM\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        UniformNoise as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"NOISE_GAUSSIAN\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        GaussianNoise as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"NOISE_MULTIPLICATIVEGAUSSIAN\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 29]>() as size_t)
            .wrapping_sub(1 as size_t),
        MultiplicativeGaussianNoise as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"NOISE_IMPULSE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        ImpulseNoise as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"NOISE_LAPLACIAN\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
            .wrapping_sub(1 as size_t),
        LaplacianNoise as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"NOISE_POISSON\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        PoissonNoise as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"NOISE_RANDOM\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
            .wrapping_sub(1 as size_t),
        RandomNoise as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"CHANNEL_UNDEFINED\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
            .wrapping_sub(1 as size_t),
        UndefinedChannel as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"CHANNEL_RED\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
            .wrapping_sub(1 as size_t),
        RedChannel as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"CHANNEL_GRAY\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
            .wrapping_sub(1 as size_t),
        GrayChannel as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"CHANNEL_CYAN\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
            .wrapping_sub(1 as size_t),
        CyanChannel as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"CHANNEL_GREEN\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        GreenChannel as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"CHANNEL_MAGENTA\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
            .wrapping_sub(1 as size_t),
        MagentaChannel as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"CHANNEL_BLUE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
            .wrapping_sub(1 as size_t),
        BlueChannel as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"CHANNEL_YELLOW\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        YellowChannel as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"CHANNEL_ALPHA\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        AlphaChannel as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"CHANNEL_OPACITY\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
            .wrapping_sub(1 as size_t),
        OpacityChannel as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"CHANNEL_MATTE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        MatteChannel as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"CHANNEL_BLACK\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        BlackChannel as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"CHANNEL_INDEX\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        IndexChannel as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"CHANNEL_ALL\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
            .wrapping_sub(1 as size_t),
        AllChannels as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"CHANNEL_DEFAULT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
            .wrapping_sub(1 as size_t),
        DefaultChannels as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"CHANNEL_RGBA\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
            .wrapping_sub(1 as size_t),
        RedChannel as ::core::ffi::c_int as zend_long
            | GreenChannel as ::core::ffi::c_int as zend_long
            | BlueChannel as ::core::ffi::c_int as zend_long
            | AlphaChannel as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"CHANNEL_TRUEALPHA\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
            .wrapping_sub(1 as size_t),
        TrueAlphaChannel as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"CHANNEL_RGBS\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
            .wrapping_sub(1 as size_t),
        RGBChannels as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"CHANNEL_GRAY_CHANNELS\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as size_t)
            .wrapping_sub(1 as size_t),
        GrayChannels as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"CHANNEL_SYNC\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
            .wrapping_sub(1 as size_t),
        SyncChannels as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"CHANNEL_COMPOSITES\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
            .wrapping_sub(1 as size_t),
        CompositeChannels as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"METRIC_UNDEFINED\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
            .wrapping_sub(1 as size_t),
        UndefinedMetric as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"METRIC_ABSOLUTEERRORMETRIC\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 27]>() as size_t)
            .wrapping_sub(1 as size_t),
        AbsoluteErrorMetric as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"METRIC_MEANABSOLUTEERROR\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as size_t)
            .wrapping_sub(1 as size_t),
        MeanAbsoluteErrorMetric as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"METRIC_MEANERRORPERPIXELMETRIC\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 31]>() as size_t)
            .wrapping_sub(1 as size_t),
        MeanErrorPerPixelMetric as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"METRIC_MEANSQUAREERROR\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as size_t)
            .wrapping_sub(1 as size_t),
        MeanSquaredErrorMetric as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"METRIC_PEAKABSOLUTEERROR\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as size_t)
            .wrapping_sub(1 as size_t),
        PeakAbsoluteErrorMetric as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"METRIC_PEAKSIGNALTONOISERATIO\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 30]>() as size_t)
            .wrapping_sub(1 as size_t),
        PeakSignalToNoiseRatioMetric as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"METRIC_ROOTMEANSQUAREDERROR\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 28]>() as size_t)
            .wrapping_sub(1 as size_t),
        RootMeanSquaredErrorMetric as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"METRIC_NORMALIZEDCROSSCORRELATIONERRORMETRIC\0" as *const u8
            as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 45]>() as size_t)
            .wrapping_sub(1 as size_t),
        NormalizedCrossCorrelationErrorMetric as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"METRIC_FUZZERROR\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
            .wrapping_sub(1 as size_t),
        FuzzErrorMetric as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"METRIC_PERCEPTUALHASH_ERROR\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 28]>() as size_t)
            .wrapping_sub(1 as size_t),
        PerceptualHashErrorMetric as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"PIXEL_CHAR\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
            .wrapping_sub(1 as size_t),
        CharPixel as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"PIXELSTORAGE_CHAR\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
            .wrapping_sub(1 as size_t),
        CharPixel as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"PIXEL_DOUBLE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
            .wrapping_sub(1 as size_t),
        DoublePixel as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"PIXELSTORAGE_DOUBLE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t)
            .wrapping_sub(1 as size_t),
        DoublePixel as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"PIXEL_FLOAT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
            .wrapping_sub(1 as size_t),
        FloatPixel as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"PIXELSTORAGE_FLOAT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
            .wrapping_sub(1 as size_t),
        FloatPixel as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"PIXEL_INTEGER\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        IntegerPixel as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"PIXELSTORAGE_INTEGER\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as size_t)
            .wrapping_sub(1 as size_t),
        IntegerPixel as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"PIXEL_LONG\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
            .wrapping_sub(1 as size_t),
        LongPixel as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"PIXELSTORAGE_LONG\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
            .wrapping_sub(1 as size_t),
        LongPixel as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"PIXEL_QUANTUM\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        QuantumPixel as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"PIXELSTORAGE_QUANTUM\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as size_t)
            .wrapping_sub(1 as size_t),
        QuantumPixel as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"PIXEL_SHORT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
            .wrapping_sub(1 as size_t),
        ShortPixel as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"PIXELSTORAGE_SHORT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
            .wrapping_sub(1 as size_t),
        ShortPixel as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"EVALUATE_UNDEFINED\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
            .wrapping_sub(1 as size_t),
        UndefinedEvaluateOperator as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"EVALUATE_ADD\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
            .wrapping_sub(1 as size_t),
        AddEvaluateOperator as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"EVALUATE_AND\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
            .wrapping_sub(1 as size_t),
        AndEvaluateOperator as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"EVALUATE_DIVIDE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
            .wrapping_sub(1 as size_t),
        DivideEvaluateOperator as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"EVALUATE_LEFTSHIFT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
            .wrapping_sub(1 as size_t),
        LeftShiftEvaluateOperator as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"EVALUATE_MAX\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
            .wrapping_sub(1 as size_t),
        MaxEvaluateOperator as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"EVALUATE_MIN\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
            .wrapping_sub(1 as size_t),
        MinEvaluateOperator as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"EVALUATE_MULTIPLY\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
            .wrapping_sub(1 as size_t),
        MultiplyEvaluateOperator as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"EVALUATE_OR\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
            .wrapping_sub(1 as size_t),
        OrEvaluateOperator as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"EVALUATE_RIGHTSHIFT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t)
            .wrapping_sub(1 as size_t),
        RightShiftEvaluateOperator as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"EVALUATE_SET\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
            .wrapping_sub(1 as size_t),
        SetEvaluateOperator as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"EVALUATE_SUBTRACT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
            .wrapping_sub(1 as size_t),
        SubtractEvaluateOperator as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"EVALUATE_XOR\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
            .wrapping_sub(1 as size_t),
        XorEvaluateOperator as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"EVALUATE_POW\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
            .wrapping_sub(1 as size_t),
        PowEvaluateOperator as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"EVALUATE_LOG\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
            .wrapping_sub(1 as size_t),
        LogEvaluateOperator as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"EVALUATE_THRESHOLD\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
            .wrapping_sub(1 as size_t),
        ThresholdEvaluateOperator as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"EVALUATE_THRESHOLDBLACK\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as size_t)
            .wrapping_sub(1 as size_t),
        ThresholdBlackEvaluateOperator as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"EVALUATE_THRESHOLDWHITE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as size_t)
            .wrapping_sub(1 as size_t),
        ThresholdWhiteEvaluateOperator as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"EVALUATE_GAUSSIANNOISE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as size_t)
            .wrapping_sub(1 as size_t),
        GaussianNoiseEvaluateOperator as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"EVALUATE_IMPULSENOISE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as size_t)
            .wrapping_sub(1 as size_t),
        ImpulseNoiseEvaluateOperator as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"EVALUATE_LAPLACIANNOISE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as size_t)
            .wrapping_sub(1 as size_t),
        LaplacianNoiseEvaluateOperator as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"EVALUATE_MULTIPLICATIVENOISE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 29]>() as size_t)
            .wrapping_sub(1 as size_t),
        MultiplicativeNoiseEvaluateOperator as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"EVALUATE_POISSONNOISE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as size_t)
            .wrapping_sub(1 as size_t),
        PoissonNoiseEvaluateOperator as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"EVALUATE_UNIFORMNOISE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as size_t)
            .wrapping_sub(1 as size_t),
        UniformNoiseEvaluateOperator as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"EVALUATE_COSINE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
            .wrapping_sub(1 as size_t),
        CosineEvaluateOperator as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"EVALUATE_SINE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        SineEvaluateOperator as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"EVALUATE_ADDMODULUS\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t)
            .wrapping_sub(1 as size_t),
        AddModulusEvaluateOperator as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"EVALUATE_MEAN\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        MeanEvaluateOperator as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"EVALUATE_ABS\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
            .wrapping_sub(1 as size_t),
        AbsEvaluateOperator as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"EVALUATE_EXPONENTIAL\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as size_t)
            .wrapping_sub(1 as size_t),
        ExponentialEvaluateOperator as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"EVALUATE_MEDIAN\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
            .wrapping_sub(1 as size_t),
        MedianEvaluateOperator as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"EVALUATE_SUM\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
            .wrapping_sub(1 as size_t),
        SumEvaluateOperator as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"EVALUATE_ROOT_MEAN_SQUARE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 26]>() as size_t)
            .wrapping_sub(1 as size_t),
        RootMeanSquareEvaluateOperator as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COLORSPACE_UNDEFINED\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as size_t)
            .wrapping_sub(1 as size_t),
        UndefinedColorspace as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COLORSPACE_RGB\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        RGBColorspace as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COLORSPACE_GRAY\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
            .wrapping_sub(1 as size_t),
        GRAYColorspace as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COLORSPACE_TRANSPARENT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as size_t)
            .wrapping_sub(1 as size_t),
        TransparentColorspace as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COLORSPACE_OHTA\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
            .wrapping_sub(1 as size_t),
        OHTAColorspace as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COLORSPACE_LAB\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        LabColorspace as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COLORSPACE_XYZ\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        XYZColorspace as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COLORSPACE_YCBCR\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
            .wrapping_sub(1 as size_t),
        YCbCrColorspace as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COLORSPACE_YCC\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        YCCColorspace as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COLORSPACE_YIQ\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        YIQColorspace as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COLORSPACE_YPBPR\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
            .wrapping_sub(1 as size_t),
        YPbPrColorspace as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COLORSPACE_YUV\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        YUVColorspace as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COLORSPACE_CMYK\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
            .wrapping_sub(1 as size_t),
        CMYKColorspace as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COLORSPACE_SRGB\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
            .wrapping_sub(1 as size_t),
        sRGBColorspace as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COLORSPACE_HSB\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        HSBColorspace as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COLORSPACE_HSL\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        HSLColorspace as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COLORSPACE_HWB\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        HWBColorspace as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COLORSPACE_REC601LUMA\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as size_t)
            .wrapping_sub(1 as size_t),
        Rec601LumaColorspace as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COLORSPACE_REC709LUMA\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as size_t)
            .wrapping_sub(1 as size_t),
        Rec709LumaColorspace as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COLORSPACE_LOG\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        LogColorspace as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COLORSPACE_CMY\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        CMYColorspace as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COLORSPACE_LUV\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        LuvColorspace as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COLORSPACE_HCL\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        HCLColorspace as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COLORSPACE_LCH\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        LCHColorspace as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COLORSPACE_LMS\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        LMSColorspace as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COLORSPACE_LCHAB\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
            .wrapping_sub(1 as size_t),
        LCHabColorspace as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COLORSPACE_LCHUV\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
            .wrapping_sub(1 as size_t),
        LCHuvColorspace as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COLORSPACE_SCRGB\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
            .wrapping_sub(1 as size_t),
        scRGBColorspace as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COLORSPACE_HSI\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        HSIColorspace as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COLORSPACE_HSV\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        HSVColorspace as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COLORSPACE_HCLP\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
            .wrapping_sub(1 as size_t),
        HCLpColorspace as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COLORSPACE_YDBDR\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
            .wrapping_sub(1 as size_t),
        YDbDrColorspace as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COLORSPACE_REC601YCBCR\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as size_t)
            .wrapping_sub(1 as size_t),
        Rec601YCbCrColorspace as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COLORSPACE_REC709YCBCR\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as size_t)
            .wrapping_sub(1 as size_t),
        Rec709YCbCrColorspace as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COLORSPACE_XYY\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        xyYColorspace as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"COLORSPACE_LINEARGRAY\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as size_t)
            .wrapping_sub(1 as size_t),
        LinearGRAYColorspace as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"VIRTUALPIXELMETHOD_UNDEFINED\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 29]>() as size_t)
            .wrapping_sub(1 as size_t),
        UndefinedVirtualPixelMethod as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"VIRTUALPIXELMETHOD_BACKGROUND\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 30]>() as size_t)
            .wrapping_sub(1 as size_t),
        BackgroundVirtualPixelMethod as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"VIRTUALPIXELMETHOD_CONSTANT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 28]>() as size_t)
            .wrapping_sub(1 as size_t),
        ConstantVirtualPixelMethod as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"VIRTUALPIXELMETHOD_EDGE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as size_t)
            .wrapping_sub(1 as size_t),
        EdgeVirtualPixelMethod as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"VIRTUALPIXELMETHOD_MIRROR\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 26]>() as size_t)
            .wrapping_sub(1 as size_t),
        MirrorVirtualPixelMethod as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"VIRTUALPIXELMETHOD_TILE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as size_t)
            .wrapping_sub(1 as size_t),
        TileVirtualPixelMethod as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"VIRTUALPIXELMETHOD_TRANSPARENT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 31]>() as size_t)
            .wrapping_sub(1 as size_t),
        TransparentVirtualPixelMethod as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"VIRTUALPIXELMETHOD_MASK\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as size_t)
            .wrapping_sub(1 as size_t),
        MaskVirtualPixelMethod as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"VIRTUALPIXELMETHOD_BLACK\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as size_t)
            .wrapping_sub(1 as size_t),
        BlackVirtualPixelMethod as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"VIRTUALPIXELMETHOD_GRAY\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as size_t)
            .wrapping_sub(1 as size_t),
        GrayVirtualPixelMethod as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"VIRTUALPIXELMETHOD_WHITE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as size_t)
            .wrapping_sub(1 as size_t),
        WhiteVirtualPixelMethod as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"VIRTUALPIXELMETHOD_HORIZONTALTILE\0" as *const u8
            as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 34]>() as size_t)
            .wrapping_sub(1 as size_t),
        HorizontalTileVirtualPixelMethod as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"VIRTUALPIXELMETHOD_VERTICALTILE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 32]>() as size_t)
            .wrapping_sub(1 as size_t),
        VerticalTileVirtualPixelMethod as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"VIRTUALPIXELMETHOD_HORIZONTALTILEEDGE\0" as *const u8
            as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 38]>() as size_t)
            .wrapping_sub(1 as size_t),
        HorizontalTileEdgeVirtualPixelMethod as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"VIRTUALPIXELMETHOD_VERTICALTILEEDGE\0" as *const u8
            as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 36]>() as size_t)
            .wrapping_sub(1 as size_t),
        VerticalTileEdgeVirtualPixelMethod as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"VIRTUALPIXELMETHOD_CHECKERTILE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 31]>() as size_t)
            .wrapping_sub(1 as size_t),
        CheckerTileVirtualPixelMethod as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"VIRTUALPIXELMETHOD_DITHER\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 26]>() as size_t)
            .wrapping_sub(1 as size_t),
        DitherVirtualPixelMethod as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"VIRTUALPIXELMETHOD_RANDOM\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 26]>() as size_t)
            .wrapping_sub(1 as size_t),
        RandomVirtualPixelMethod as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"PREVIEW_UNDEFINED\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
            .wrapping_sub(1 as size_t),
        UndefinedPreview as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"PREVIEW_ROTATE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        RotatePreview as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"PREVIEW_SHEAR\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        ShearPreview as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"PREVIEW_ROLL\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
            .wrapping_sub(1 as size_t),
        RollPreview as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"PREVIEW_HUE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
            .wrapping_sub(1 as size_t),
        HuePreview as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"PREVIEW_SATURATION\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
            .wrapping_sub(1 as size_t),
        SaturationPreview as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"PREVIEW_BRIGHTNESS\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
            .wrapping_sub(1 as size_t),
        BrightnessPreview as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"PREVIEW_GAMMA\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        GammaPreview as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"PREVIEW_SPIFF\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        SpiffPreview as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"PREVIEW_DULL\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
            .wrapping_sub(1 as size_t),
        DullPreview as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"PREVIEW_GRAYSCALE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
            .wrapping_sub(1 as size_t),
        GrayscalePreview as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"PREVIEW_QUANTIZE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
            .wrapping_sub(1 as size_t),
        QuantizePreview as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"PREVIEW_DESPECKLE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
            .wrapping_sub(1 as size_t),
        DespecklePreview as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"PREVIEW_REDUCENOISE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t)
            .wrapping_sub(1 as size_t),
        ReduceNoisePreview as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"PREVIEW_ADDNOISE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
            .wrapping_sub(1 as size_t),
        AddNoisePreview as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"PREVIEW_SHARPEN\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
            .wrapping_sub(1 as size_t),
        SharpenPreview as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"PREVIEW_BLUR\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
            .wrapping_sub(1 as size_t),
        BlurPreview as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"PREVIEW_THRESHOLD\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
            .wrapping_sub(1 as size_t),
        ThresholdPreview as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"PREVIEW_EDGEDETECT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
            .wrapping_sub(1 as size_t),
        EdgeDetectPreview as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"PREVIEW_SPREAD\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        SpreadPreview as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"PREVIEW_SOLARIZE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
            .wrapping_sub(1 as size_t),
        SolarizePreview as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"PREVIEW_SHADE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        ShadePreview as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"PREVIEW_RAISE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        RaisePreview as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"PREVIEW_SEGMENT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
            .wrapping_sub(1 as size_t),
        SegmentPreview as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"PREVIEW_SWIRL\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        SwirlPreview as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"PREVIEW_IMPLODE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
            .wrapping_sub(1 as size_t),
        ImplodePreview as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"PREVIEW_WAVE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
            .wrapping_sub(1 as size_t),
        WavePreview as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"PREVIEW_OILPAINT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
            .wrapping_sub(1 as size_t),
        OilPaintPreview as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"PREVIEW_CHARCOALDRAWING\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as size_t)
            .wrapping_sub(1 as size_t),
        CharcoalDrawingPreview as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"PREVIEW_JPEG\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
            .wrapping_sub(1 as size_t),
        JPEGPreview as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"RENDERINGINTENT_UNDEFINED\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 26]>() as size_t)
            .wrapping_sub(1 as size_t),
        UndefinedIntent as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"RENDERINGINTENT_SATURATION\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 27]>() as size_t)
            .wrapping_sub(1 as size_t),
        SaturationIntent as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"RENDERINGINTENT_PERCEPTUAL\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 27]>() as size_t)
            .wrapping_sub(1 as size_t),
        PerceptualIntent as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"RENDERINGINTENT_ABSOLUTE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as size_t)
            .wrapping_sub(1 as size_t),
        AbsoluteIntent as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"RENDERINGINTENT_RELATIVE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as size_t)
            .wrapping_sub(1 as size_t),
        RelativeIntent as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"INTERLACE_UNDEFINED\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t)
            .wrapping_sub(1 as size_t),
        UndefinedInterlace as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"INTERLACE_NO\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
            .wrapping_sub(1 as size_t),
        NoInterlace as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"INTERLACE_LINE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        LineInterlace as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"INTERLACE_PLANE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
            .wrapping_sub(1 as size_t),
        PlaneInterlace as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"INTERLACE_PARTITION\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t)
            .wrapping_sub(1 as size_t),
        PartitionInterlace as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"INTERLACE_GIF\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        GIFInterlace as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"INTERLACE_JPEG\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        JPEGInterlace as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"INTERLACE_PNG\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        PNGInterlace as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"FILLRULE_UNDEFINED\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
            .wrapping_sub(1 as size_t),
        UndefinedRule as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"FILLRULE_EVENODD\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
            .wrapping_sub(1 as size_t),
        EvenOddRule as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"FILLRULE_NONZERO\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
            .wrapping_sub(1 as size_t),
        NonZeroRule as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"PATHUNITS_UNDEFINED\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t)
            .wrapping_sub(1 as size_t),
        UndefinedPathUnits as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"PATHUNITS_USERSPACE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t)
            .wrapping_sub(1 as size_t),
        UserSpace as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"PATHUNITS_USERSPACEONUSE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as size_t)
            .wrapping_sub(1 as size_t),
        UserSpaceOnUse as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"PATHUNITS_OBJECTBOUNDINGBOX\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 28]>() as size_t)
            .wrapping_sub(1 as size_t),
        ObjectBoundingBox as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"LINECAP_UNDEFINED\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
            .wrapping_sub(1 as size_t),
        UndefinedCap as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"LINECAP_BUTT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
            .wrapping_sub(1 as size_t),
        ButtCap as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"LINECAP_ROUND\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        RoundCap as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"LINECAP_SQUARE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        SquareCap as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"LINEJOIN_UNDEFINED\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
            .wrapping_sub(1 as size_t),
        UndefinedJoin as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"LINEJOIN_MITER\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        MiterJoin as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"LINEJOIN_ROUND\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        RoundJoin as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"LINEJOIN_BEVEL\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        BevelJoin as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"RESOURCETYPE_UNDEFINED\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as size_t)
            .wrapping_sub(1 as size_t),
        UndefinedResource as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"RESOURCETYPE_AREA\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
            .wrapping_sub(1 as size_t),
        AreaResource as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"RESOURCETYPE_DISK\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
            .wrapping_sub(1 as size_t),
        DiskResource as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"RESOURCETYPE_FILE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
            .wrapping_sub(1 as size_t),
        FileResource as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"RESOURCETYPE_MAP\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
            .wrapping_sub(1 as size_t),
        MapResource as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"RESOURCETYPE_MEMORY\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t)
            .wrapping_sub(1 as size_t),
        MemoryResource as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"RESOURCETYPE_TIME\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
            .wrapping_sub(1 as size_t),
        TimeResource as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"RESOURCETYPE_THROTTLE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as size_t)
            .wrapping_sub(1 as size_t),
        ThrottleResource as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"RESOURCETYPE_THREAD\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t)
            .wrapping_sub(1 as size_t),
        ThreadResource as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"RESOURCETYPE_WIDTH\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
            .wrapping_sub(1 as size_t),
        WidthResource as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"RESOURCETYPE_HEIGHT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t)
            .wrapping_sub(1 as size_t),
        HeightResource as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"RESOURCETYPE_LISTLENGTH\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as size_t)
            .wrapping_sub(1 as size_t),
        ListLengthResource as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"DISPOSE_UNRECOGNIZED\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as size_t)
            .wrapping_sub(1 as size_t),
        UnrecognizedDispose as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"DISPOSE_UNDEFINED\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
            .wrapping_sub(1 as size_t),
        UndefinedDispose as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"DISPOSE_NONE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
            .wrapping_sub(1 as size_t),
        NoneDispose as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"DISPOSE_BACKGROUND\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
            .wrapping_sub(1 as size_t),
        BackgroundDispose as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"DISPOSE_PREVIOUS\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
            .wrapping_sub(1 as size_t),
        PreviousDispose as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"INTERPOLATE_UNDEFINED\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as size_t)
            .wrapping_sub(1 as size_t),
        UndefinedInterpolatePixel as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"INTERPOLATE_AVERAGE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t)
            .wrapping_sub(1 as size_t),
        AverageInterpolatePixel as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"INTERPOLATE_BICUBIC\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t)
            .wrapping_sub(1 as size_t),
        BicubicInterpolatePixel as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"INTERPOLATE_BILINEAR\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as size_t)
            .wrapping_sub(1 as size_t),
        BilinearInterpolatePixel as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"INTERPOLATE_FILTER\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
            .wrapping_sub(1 as size_t),
        FilterInterpolatePixel as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"INTERPOLATE_INTEGER\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t)
            .wrapping_sub(1 as size_t),
        IntegerInterpolatePixel as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"INTERPOLATE_MESH\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
            .wrapping_sub(1 as size_t),
        MeshInterpolatePixel as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"INTERPOLATE_NEARESTNEIGHBOR\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 28]>() as size_t)
            .wrapping_sub(1 as size_t),
        NearestNeighborInterpolatePixel as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"INTERPOLATE_SPLINE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
            .wrapping_sub(1 as size_t),
        SplineInterpolatePixel as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"INTERPOLATE_AVERAGE_9\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as size_t)
            .wrapping_sub(1 as size_t),
        Average9InterpolatePixel as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"INTERPOLATE_AVERAGE_16\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as size_t)
            .wrapping_sub(1 as size_t),
        Average16InterpolatePixel as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"INTERPOLATE_BLEND\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
            .wrapping_sub(1 as size_t),
        BlendInterpolatePixel as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"INTERPOLATE_BACKGROUND_COLOR\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 29]>() as size_t)
            .wrapping_sub(1 as size_t),
        BackgroundInterpolatePixel as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"INTERPOLATE_CATROM\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
            .wrapping_sub(1 as size_t),
        CatromInterpolatePixel as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"LAYERMETHOD_UNDEFINED\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as size_t)
            .wrapping_sub(1 as size_t),
        UndefinedLayer as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"LAYERMETHOD_COALESCE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as size_t)
            .wrapping_sub(1 as size_t),
        CoalesceLayer as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"LAYERMETHOD_COMPAREANY\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as size_t)
            .wrapping_sub(1 as size_t),
        CompareAnyLayer as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"LAYERMETHOD_COMPARECLEAR\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as size_t)
            .wrapping_sub(1 as size_t),
        CompareClearLayer as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"LAYERMETHOD_COMPAREOVERLAY\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 27]>() as size_t)
            .wrapping_sub(1 as size_t),
        CompareOverlayLayer as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"LAYERMETHOD_DISPOSE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t)
            .wrapping_sub(1 as size_t),
        DisposeLayer as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"LAYERMETHOD_OPTIMIZE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as size_t)
            .wrapping_sub(1 as size_t),
        OptimizeLayer as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"LAYERMETHOD_OPTIMIZEPLUS\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as size_t)
            .wrapping_sub(1 as size_t),
        OptimizePlusLayer as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"LAYERMETHOD_OPTIMIZETRANS\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 26]>() as size_t)
            .wrapping_sub(1 as size_t),
        OptimizeTransLayer as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"LAYERMETHOD_COMPOSITE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as size_t)
            .wrapping_sub(1 as size_t),
        CompositeLayer as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"LAYERMETHOD_OPTIMIZEIMAGE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 26]>() as size_t)
            .wrapping_sub(1 as size_t),
        OptimizeImageLayer as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"LAYERMETHOD_REMOVEDUPS\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as size_t)
            .wrapping_sub(1 as size_t),
        RemoveDupsLayer as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"LAYERMETHOD_REMOVEZERO\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as size_t)
            .wrapping_sub(1 as size_t),
        RemoveZeroLayer as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"LAYERMETHOD_TRIMBOUNDS\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as size_t)
            .wrapping_sub(1 as size_t),
        TrimBoundsLayer as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"ORIENTATION_UNDEFINED\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as size_t)
            .wrapping_sub(1 as size_t),
        UndefinedOrientation as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"ORIENTATION_TOPLEFT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t)
            .wrapping_sub(1 as size_t),
        TopLeftOrientation as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"ORIENTATION_TOPRIGHT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as size_t)
            .wrapping_sub(1 as size_t),
        TopRightOrientation as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"ORIENTATION_BOTTOMRIGHT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as size_t)
            .wrapping_sub(1 as size_t),
        BottomRightOrientation as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"ORIENTATION_BOTTOMLEFT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as size_t)
            .wrapping_sub(1 as size_t),
        BottomLeftOrientation as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"ORIENTATION_LEFTTOP\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t)
            .wrapping_sub(1 as size_t),
        LeftTopOrientation as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"ORIENTATION_RIGHTTOP\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as size_t)
            .wrapping_sub(1 as size_t),
        RightTopOrientation as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"ORIENTATION_RIGHTBOTTOM\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as size_t)
            .wrapping_sub(1 as size_t),
        RightBottomOrientation as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"ORIENTATION_LEFTBOTTOM\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as size_t)
            .wrapping_sub(1 as size_t),
        LeftBottomOrientation as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"DISTORTION_UNDEFINED\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as size_t)
            .wrapping_sub(1 as size_t),
        UndefinedDistortion as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"DISTORTION_AFFINE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
            .wrapping_sub(1 as size_t),
        AffineDistortion as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"DISTORTION_AFFINEPROJECTION\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 28]>() as size_t)
            .wrapping_sub(1 as size_t),
        AffineProjectionDistortion as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"DISTORTION_ARC\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        ArcDistortion as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"DISTORTION_BILINEAR\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t)
            .wrapping_sub(1 as size_t),
        BilinearDistortion as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"DISTORTION_PERSPECTIVE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as size_t)
            .wrapping_sub(1 as size_t),
        PerspectiveDistortion as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"DISTORTION_PERSPECTIVEPROJECTION\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 33]>() as size_t)
            .wrapping_sub(1 as size_t),
        PerspectiveProjectionDistortion as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"DISTORTION_SCALEROTATETRANSLATE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 32]>() as size_t)
            .wrapping_sub(1 as size_t),
        ScaleRotateTranslateDistortion as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"DISTORTION_POLYNOMIAL\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as size_t)
            .wrapping_sub(1 as size_t),
        PolynomialDistortion as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"DISTORTION_POLAR\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
            .wrapping_sub(1 as size_t),
        PolarDistortion as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"DISTORTION_DEPOLAR\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
            .wrapping_sub(1 as size_t),
        DePolarDistortion as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"DISTORTION_BARREL\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
            .wrapping_sub(1 as size_t),
        BarrelDistortion as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"DISTORTION_SHEPARDS\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t)
            .wrapping_sub(1 as size_t),
        ShepardsDistortion as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"DISTORTION_SENTINEL\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t)
            .wrapping_sub(1 as size_t),
        SentinelDistortion as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"DISTORTION_BARRELINVERSE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as size_t)
            .wrapping_sub(1 as size_t),
        BarrelInverseDistortion as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"DISTORTION_BILINEARFORWARD\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 27]>() as size_t)
            .wrapping_sub(1 as size_t),
        BilinearForwardDistortion as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"DISTORTION_BILINEARREVERSE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 27]>() as size_t)
            .wrapping_sub(1 as size_t),
        BilinearReverseDistortion as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"DISTORTION_RESIZE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
            .wrapping_sub(1 as size_t),
        ResizeDistortion as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"DISTORTION_CYLINDER2PLANE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 26]>() as size_t)
            .wrapping_sub(1 as size_t),
        Cylinder2PlaneDistortion as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"DISTORTION_PLANE2CYLINDER\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 26]>() as size_t)
            .wrapping_sub(1 as size_t),
        Plane2CylinderDistortion as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"LAYERMETHOD_MERGE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
            .wrapping_sub(1 as size_t),
        MergeLayer as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"LAYERMETHOD_FLATTEN\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t)
            .wrapping_sub(1 as size_t),
        FlattenLayer as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"LAYERMETHOD_MOSAIC\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
            .wrapping_sub(1 as size_t),
        MosaicLayer as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"ALPHACHANNEL_ACTIVATE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as size_t)
            .wrapping_sub(1 as size_t),
        ActivateAlphaChannel as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"ALPHACHANNEL_RESET\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
            .wrapping_sub(1 as size_t),
        ResetAlphaChannel as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"ALPHACHANNEL_SET\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
            .wrapping_sub(1 as size_t),
        SetAlphaChannel as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"ALPHACHANNEL_UNDEFINED\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as size_t)
            .wrapping_sub(1 as size_t),
        UndefinedAlphaChannel as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"ALPHACHANNEL_COPY\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
            .wrapping_sub(1 as size_t),
        CopyAlphaChannel as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"ALPHACHANNEL_DEACTIVATE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as size_t)
            .wrapping_sub(1 as size_t),
        DeactivateAlphaChannel as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"ALPHACHANNEL_EXTRACT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as size_t)
            .wrapping_sub(1 as size_t),
        ExtractAlphaChannel as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"ALPHACHANNEL_OPAQUE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t)
            .wrapping_sub(1 as size_t),
        OpaqueAlphaChannel as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"ALPHACHANNEL_SHAPE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
            .wrapping_sub(1 as size_t),
        ShapeAlphaChannel as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"ALPHACHANNEL_TRANSPARENT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as size_t)
            .wrapping_sub(1 as size_t),
        TransparentAlphaChannel as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"ALPHACHANNEL_ASSOCIATE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as size_t)
            .wrapping_sub(1 as size_t),
        AssociateAlphaChannel as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"ALPHACHANNEL_DISSOCIATE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as size_t)
            .wrapping_sub(1 as size_t),
        DisassociateAlphaChannel as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"SPARSECOLORMETHOD_UNDEFINED\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 28]>() as size_t)
            .wrapping_sub(1 as size_t),
        UndefinedColorInterpolate as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"SPARSECOLORMETHOD_BARYCENTRIC\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 30]>() as size_t)
            .wrapping_sub(1 as size_t),
        BarycentricColorInterpolate as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"SPARSECOLORMETHOD_BILINEAR\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 27]>() as size_t)
            .wrapping_sub(1 as size_t),
        BilinearColorInterpolate as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"SPARSECOLORMETHOD_POLYNOMIAL\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 29]>() as size_t)
            .wrapping_sub(1 as size_t),
        PolynomialColorInterpolate as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"SPARSECOLORMETHOD_SPEPARDS\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 27]>() as size_t)
            .wrapping_sub(1 as size_t),
        ShepardsColorInterpolate as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"SPARSECOLORMETHOD_VORONOI\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 26]>() as size_t)
            .wrapping_sub(1 as size_t),
        VoronoiColorInterpolate as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"SPARSECOLORMETHOD_INVERSE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 26]>() as size_t)
            .wrapping_sub(1 as size_t),
        InverseColorInterpolate as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"SPARSECOLORMETHOD_MANHATTAN\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 28]>() as size_t)
            .wrapping_sub(1 as size_t),
        ManhattanColorInterpolate as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"DITHERMETHOD_UNDEFINED\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as size_t)
            .wrapping_sub(1 as size_t),
        UndefinedDitherMethod as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"DITHERMETHOD_NO\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
            .wrapping_sub(1 as size_t),
        NoDitherMethod as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"DITHERMETHOD_RIEMERSMA\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as size_t)
            .wrapping_sub(1 as size_t),
        RiemersmaDitherMethod as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"DITHERMETHOD_FLOYDSTEINBERG\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 28]>() as size_t)
            .wrapping_sub(1 as size_t),
        FloydSteinbergDitherMethod as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"FUNCTION_UNDEFINED\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
            .wrapping_sub(1 as size_t),
        UndefinedFunction as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"FUNCTION_POLYNOMIAL\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t)
            .wrapping_sub(1 as size_t),
        PolynomialFunction as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"FUNCTION_SINUSOID\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
            .wrapping_sub(1 as size_t),
        SinusoidFunction as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"ALPHACHANNEL_BACKGROUND\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as size_t)
            .wrapping_sub(1 as size_t),
        BackgroundAlphaChannel as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"FUNCTION_ARCSIN\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
            .wrapping_sub(1 as size_t),
        ArcsinFunction as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"FUNCTION_ARCTAN\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
            .wrapping_sub(1 as size_t),
        ArctanFunction as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"ALPHACHANNEL_FLATTEN\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as size_t)
            .wrapping_sub(1 as size_t),
        FlattenAlphaChannel as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"ALPHACHANNEL_REMOVE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t)
            .wrapping_sub(1 as size_t),
        RemoveAlphaChannel as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"STATISTIC_GRADIENT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
            .wrapping_sub(1 as size_t),
        GradientStatistic as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"STATISTIC_MAXIMUM\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
            .wrapping_sub(1 as size_t),
        MaximumStatistic as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"STATISTIC_MEAN\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        MeanStatistic as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"STATISTIC_MEDIAN\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
            .wrapping_sub(1 as size_t),
        MedianStatistic as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"STATISTIC_MINIMUM\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
            .wrapping_sub(1 as size_t),
        MinimumStatistic as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"STATISTIC_MODE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        ModeStatistic as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"STATISTIC_NONPEAK\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
            .wrapping_sub(1 as size_t),
        NonpeakStatistic as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"STATISTIC_STANDARD_DEVIATION\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 29]>() as size_t)
            .wrapping_sub(1 as size_t),
        StandardDeviationStatistic as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"STATISTIC_ROOT_MEAN_SQUARE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 27]>() as size_t)
            .wrapping_sub(1 as size_t),
        RootMeanSquareStatistic as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"MORPHOLOGY_CONVOLVE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t)
            .wrapping_sub(1 as size_t),
        ConvolveMorphology as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"MORPHOLOGY_CORRELATE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as size_t)
            .wrapping_sub(1 as size_t),
        CorrelateMorphology as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"MORPHOLOGY_ERODE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
            .wrapping_sub(1 as size_t),
        ErodeMorphology as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"MORPHOLOGY_DILATE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
            .wrapping_sub(1 as size_t),
        DilateMorphology as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"MORPHOLOGY_ERODE_INTENSITY\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 27]>() as size_t)
            .wrapping_sub(1 as size_t),
        ErodeIntensityMorphology as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"MORPHOLOGY_DILATE_INTENSITY\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 28]>() as size_t)
            .wrapping_sub(1 as size_t),
        DilateIntensityMorphology as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"MORPHOLOGY_DISTANCE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t)
            .wrapping_sub(1 as size_t),
        DistanceMorphology as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"MORPHOLOGY_OPEN\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
            .wrapping_sub(1 as size_t),
        OpenMorphology as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"MORPHOLOGY_CLOSE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
            .wrapping_sub(1 as size_t),
        CloseMorphology as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"MORPHOLOGY_OPEN_INTENSITY\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 26]>() as size_t)
            .wrapping_sub(1 as size_t),
        OpenIntensityMorphology as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"MORPHOLOGY_CLOSE_INTENSITY\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 27]>() as size_t)
            .wrapping_sub(1 as size_t),
        CloseIntensityMorphology as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"MORPHOLOGY_SMOOTH\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
            .wrapping_sub(1 as size_t),
        SmoothMorphology as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"MORPHOLOGY_EDGE_IN\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
            .wrapping_sub(1 as size_t),
        EdgeInMorphology as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"MORPHOLOGY_EDGE_OUT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t)
            .wrapping_sub(1 as size_t),
        EdgeOutMorphology as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"MORPHOLOGY_EDGE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
            .wrapping_sub(1 as size_t),
        EdgeMorphology as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"MORPHOLOGY_TOP_HAT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
            .wrapping_sub(1 as size_t),
        TopHatMorphology as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"MORPHOLOGY_BOTTOM_HAT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as size_t)
            .wrapping_sub(1 as size_t),
        BottomHatMorphology as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"MORPHOLOGY_HIT_AND_MISS\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as size_t)
            .wrapping_sub(1 as size_t),
        HitAndMissMorphology as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"MORPHOLOGY_THINNING\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t)
            .wrapping_sub(1 as size_t),
        ThinningMorphology as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"MORPHOLOGY_THICKEN\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
            .wrapping_sub(1 as size_t),
        ThickenMorphology as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"MORPHOLOGY_VORONOI\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
            .wrapping_sub(1 as size_t),
        VoronoiMorphology as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"MORPHOLOGY_ITERATIVE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as size_t)
            .wrapping_sub(1 as size_t),
        IterativeDistanceMorphology as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"KERNEL_UNITY\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
            .wrapping_sub(1 as size_t),
        UnityKernel as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"KERNEL_GAUSSIAN\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
            .wrapping_sub(1 as size_t),
        GaussianKernel as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"KERNEL_DIFFERENCE_OF_GAUSSIANS\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 31]>() as size_t)
            .wrapping_sub(1 as size_t),
        DoGKernel as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"KERNEL_LAPLACIAN_OF_GAUSSIANS\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 30]>() as size_t)
            .wrapping_sub(1 as size_t),
        LoGKernel as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"KERNEL_BLUR\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
            .wrapping_sub(1 as size_t),
        BlurKernel as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"KERNEL_COMET\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
            .wrapping_sub(1 as size_t),
        CometKernel as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"KERNEL_LAPLACIAN\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
            .wrapping_sub(1 as size_t),
        LaplacianKernel as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"KERNEL_SOBEL\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
            .wrapping_sub(1 as size_t),
        SobelKernel as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"KERNEL_FREI_CHEN\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
            .wrapping_sub(1 as size_t),
        FreiChenKernel as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"KERNEL_ROBERTS\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        RobertsKernel as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"KERNEL_PREWITT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        PrewittKernel as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"KERNEL_COMPASS\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        CompassKernel as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"KERNEL_KIRSCH\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        KirschKernel as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"KERNEL_DIAMOND\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        DiamondKernel as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"KERNEL_SQUARE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        SquareKernel as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"KERNEL_RECTANGLE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
            .wrapping_sub(1 as size_t),
        RectangleKernel as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"KERNEL_OCTAGON\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        OctagonKernel as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"KERNEL_DISK\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
            .wrapping_sub(1 as size_t),
        DiskKernel as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"KERNEL_PLUS\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
            .wrapping_sub(1 as size_t),
        PlusKernel as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"KERNEL_CROSS\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
            .wrapping_sub(1 as size_t),
        CrossKernel as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"KERNEL_RING\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
            .wrapping_sub(1 as size_t),
        RingKernel as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"KERNEL_PEAKS\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
            .wrapping_sub(1 as size_t),
        PeaksKernel as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"KERNEL_EDGES\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
            .wrapping_sub(1 as size_t),
        EdgesKernel as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"KERNEL_CORNERS\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        CornersKernel as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"KERNEL_DIAGONALS\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
            .wrapping_sub(1 as size_t),
        DiagonalsKernel as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"KERNEL_LINE_ENDS\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
            .wrapping_sub(1 as size_t),
        LineEndsKernel as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"KERNEL_LINE_JUNCTIONS\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as size_t)
            .wrapping_sub(1 as size_t),
        LineJunctionsKernel as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"KERNEL_RIDGES\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
            .wrapping_sub(1 as size_t),
        RidgesKernel as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"KERNEL_CONVEX_HULL\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
            .wrapping_sub(1 as size_t),
        ConvexHullKernel as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"KERNEL_THIN_SE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        ThinSEKernel as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"KERNEL_SKELETON\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
            .wrapping_sub(1 as size_t),
        SkeletonKernel as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"KERNEL_CHEBYSHEV\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
            .wrapping_sub(1 as size_t),
        ChebyshevKernel as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"KERNEL_MANHATTAN\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
            .wrapping_sub(1 as size_t),
        ManhattanKernel as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"KERNEL_OCTAGONAL\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
            .wrapping_sub(1 as size_t),
        OctagonalKernel as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"KERNEL_EUCLIDEAN\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
            .wrapping_sub(1 as size_t),
        EuclideanKernel as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"KERNEL_USER_DEFINED\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t)
            .wrapping_sub(1 as size_t),
        UserDefinedKernel as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"KERNEL_BINOMIAL\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
            .wrapping_sub(1 as size_t),
        BinomialKernel as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"DIRECTION_LEFT_TO_RIGHT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as size_t)
            .wrapping_sub(1 as size_t),
        LeftToRightDirection as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"DIRECTION_RIGHT_TO_LEFT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as size_t)
            .wrapping_sub(1 as size_t),
        RightToLeftDirection as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"NORMALIZE_KERNEL_NONE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as size_t)
            .wrapping_sub(1 as size_t),
        0 as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"NORMALIZE_KERNEL_VALUE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as size_t)
            .wrapping_sub(1 as size_t),
        NormalizeValue as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"NORMALIZE_KERNEL_CORRELATE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 27]>() as size_t)
            .wrapping_sub(1 as size_t),
        CorrelateNormalizeValue as ::core::ffi::c_int as zend_long,
    );
    zend_declare_class_constant_long(
        php_imagick_sc_entry,
        b"NORMALIZE_KERNEL_PERCENT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as size_t)
            .wrapping_sub(1 as size_t),
        PercentValue as ::core::ffi::c_int as zend_long,
    );
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const PATH_MAX: ::core::ffi::c_int = 4096 as ::core::ffi::c_int;
pub const E_ERROR: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_long;
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_long;
pub const ZEND_MM_CHUNK_SIZE: size_t = (2 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int = 4 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t = ZEND_MM_CHUNK_SIZE
    .wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
pub const MAXPATHLEN: ::core::ffi::c_int = PATH_MAX;
pub const __LC_NUMERIC: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
