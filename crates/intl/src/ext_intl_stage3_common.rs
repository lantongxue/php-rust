// Round 520 stage 3: shared object/class plumbing for the
// Transliterator + Collator hand translations (upstream
// transliterator/*.c and collator/*.c are C binding the ICU C
// API utrans_*/ucol_*; translated to Rust, ICU 74 C API bound,
// ext/intl C/C++ never compiled/linked as-is).
//
// Layouts measured against php-src headers:
// - intl_error { zend_string *custom_error_message; UErrorCode
//   code; } = 16 bytes, code at offset 8.
// - Transliterator_object / Collator_object { intl_error err;
//   void *handle; zend_object zo; } zo at offset 24,
//   sizeof = 24 + sizeof(zend_object)=56 -> 80.
// - zend_object: gc@0 handle@8 extra_flags@12 ce@16
//   handlers@24 properties@32 properties_table@40, size 56.
// - zend_class_entry 520 bytes: name@8, ce_flags@28,
//   default_properties_count@32, default_object_handlers@360,
//   create_object@384, info.internal.builtin_functions@504.
// - zend_object_handlers: offset(i32)@0 then 25 fn pointers.

pub use php_zend_core::zend_strtod::zend_strtod;
use crate::ext_intl_stage2_common::*;

pub const IS_DOUBLE: u32 = 5;
pub const IS_OBJECT_EX: u32 = IS_OBJECT | (1 << 8) | (2 << 8);
pub const U_STRING_NOT_TERMINATED_WARNING: UErrorCode = -124;

pub const MAY_BE_NULL: u32 = 1 << 1;
pub const MAY_BE_FALSE: u32 = 1 << 2;
pub const MAY_BE_TRUE: u32 = 1 << 3;
pub const MAY_BE_LONG: u32 = 1 << 4;
pub const MAY_BE_DOUBLE: u32 = 1 << 5;
pub const MAY_BE_STRING: u32 = 1 << 6;
pub const MAY_BE_ARRAY: u32 = 1 << 7;
pub const MAY_BE_OBJECT: u32 = 1 << 8;
pub const MAY_BE_BOOL: u32 = MAY_BE_FALSE | MAY_BE_TRUE;
pub const TENTATIVE: u32 = 1 << 29;
pub const PASS_BY_REF: u32 = 1 << 25;

pub const ZEND_ACC_PUBLIC: u32 = 1 << 0;
pub const ZEND_ACC_PRIVATE: u32 = 1 << 2;
pub const ZEND_ACC_STATIC: u32 = 1 << 4;
pub const ZEND_ACC_FINAL: u32 = 1 << 5;
pub const ZEND_ACC_READONLY: u32 = 1 << 7;
pub const ZEND_ACC_NOT_SERIALIZABLE: u32 = 1 << 29;
pub const ZEND_ACC_USE_GUARDS: u32 = 1 << 30;

pub type zend_type = php_zend_layout::ZendTypeV2;
pub type zend_internal_arg_info = php_zend_layout::ZendInternalArgInfoV2<zend_type>;
pub type zif_handler = php_zend_layout::ZifHandler<zend_execute_data, zval>;
pub type zend_function_entry = php_zend_layout::ZendFunctionEntryV2<zif_handler, zend_internal_arg_info>;
pub type zend_class_entry = php_zend_layout::ZendClassEntryV2<zend_string, zend_function_entry>;

pub const fn arg_info(
    name: *const ::core::ffi::c_char,
    type_mask: u32,
    default_value: *const ::core::ffi::c_char,
) -> zend_internal_arg_info {
    zend_internal_arg_info {
        name,
        type_0: zend_type {
            ptr: ::core::ptr::null_mut(),
            type_mask,
            _pad: 0,
        },
        default_value,
    }
}
/// Arg_info with a class name (ZEND_ARG_OBJ_INFO /
/// ZEND_ARG_OBJ_TYPE_MASK / return obj): type ptr is the
/// literal class name, type_mask carries
/// _ZEND_TYPE_LITERAL_NAME_BIT (1<<23) plus MAY_BE_NULL /
/// tentative / extra MAY_BE_* mask bits (no MAY_BE_OBJECT).
pub const fn arg_info_obj(
    name: *const ::core::ffi::c_char,
    class_name: *const ::core::ffi::c_char,
    type_mask: u32,
    default_value: *const ::core::ffi::c_char,
) -> zend_internal_arg_info {
    zend_internal_arg_info {
        name,
        type_0: zend_type {
            ptr: class_name as *mut ::core::ffi::c_void,
            type_mask: type_mask | (1 << 23),
            _pad: 0,
        },
        default_value,
    }
}
pub const fn method_entry(
    fname: &'static [u8],
    handler: zif_handler,
    arg_info: *const zend_internal_arg_info,
    num_args: u32,
    flags: u32,
) -> zend_function_entry {
    zend_function_entry {
        fname: fname.as_ptr() as *const ::core::ffi::c_char,
        handler,
        arg_info,
        num_args,
        flags,
        frameless_function_infos: ::core::ptr::null(),
        doc_comment: ::core::ptr::null(),
    }
}
pub const fn method_entry_end() -> zend_function_entry {
    zend_function_entry {
        fname: ::core::ptr::null(),
        handler: None,
        arg_info: ::core::ptr::null(),
        num_args: 0,
        flags: 0,
        frameless_function_infos: ::core::ptr::null(),
        doc_comment: ::core::ptr::null(),
    }
}

/// intl_error (ext/intl/intl_error.h), 16 bytes.
#[derive(Copy, Clone)]
#[repr(C)]
pub struct intl_error_layout {
    pub custom_error_message: *mut zend_string,
    pub code: UErrorCode,
    pub _pad: i32,
}

/// Transliterator_object / Collator_object, 80 bytes, zo@24.
#[repr(C)]
pub struct intl_object_layout {
    pub err: intl_error_layout,
    pub handle: *mut ::core::ffi::c_void,
    pub zo: [u8; 56],
}
pub const INTL_OBJECT_ZO_OFFSET: usize = 24;
pub const INTL_OBJECT_SIZE: usize = 80;

#[repr(C)]
pub struct zend_object_handlers {
    pub offset: i32,
    pub _pad: i32,
    pub free_obj: php_zend_layout::OptRustFn1<*mut ::core::ffi::c_void, ()>,
    pub dtor_obj: php_zend_layout::OptRustFn1<*mut ::core::ffi::c_void, ()>,
    pub clone_obj:
        php_zend_layout::OptRustFn1<*mut ::core::ffi::c_void, *mut ::core::ffi::c_void>,
    pub rest: [*mut ::core::ffi::c_void; 22],
}

#[derive(Copy, Clone)]
#[repr(C)]
pub struct smart_str {
    pub s: *mut zend_string,
    pub a: usize,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct UParseError {
    pub line: i32,
    pub offset: i32,
    pub pre_context: [u16; 16],
    pub post_context: [u16; 16],
}

unsafe extern "C" {
    pub safe fn intl_parse_error_to_string(pe: *mut UParseError) -> smart_str;
    // ext_intl_php_intl.rs globals (current_collator@0,
    // compare_func@16, error_level@48, use_exceptions@56)
    pub static mut intl_globals: [u8; 64];
    pub safe fn intl_errors_set_custom_msg(
        err: *mut intl_error_layout,
        msg: *const ::core::ffi::c_char,
    );
    pub safe fn intl_errors_set(
        err: *mut intl_error_layout,
        code: UErrorCode,
        msg: *const ::core::ffi::c_char,
    );

    // ext_intl_intl_error.rs / ext_intl_intl_convert.rs
    pub safe fn intl_error_init(err: *mut intl_error_layout);
    pub safe fn intl_error_get_message(err: *mut intl_error_layout) -> *mut zend_string;
    pub safe fn intl_convert_utf8_to_utf16_zstr(
        src: *const ::core::ffi::c_char,
        src_len: usize,
        status: *mut UErrorCode,
    ) -> *mut zend_string;
    pub static mut zend_string_init_interned: php_zend_layout::OptRustFn3<*const ::core::ffi::c_char, usize, bool, *mut zend_string>;
    pub safe fn zend_register_internal_class_with_flags(
        class_entry: *mut zend_class_entry,
        parent_ce: *mut zend_class_entry,
        ce_flags: u32,
    ) -> *mut zend_class_entry;
    pub safe fn zend_declare_typed_class_constant(
        ce: *mut zend_class_entry,
        name: *mut zend_string,
        value: *mut zval,
        flags: ::core::ffi::c_int,
        doc_comment: *mut zend_string,
        type_0: zend_type,
    );
    pub safe fn zend_declare_typed_property(
        ce: *mut zend_class_entry,
        name: *mut zend_string,
        default_value: *mut zval,
        flags: ::core::ffi::c_int,
        doc_comment: *mut zend_string,
        type_0: zend_type,
    ) -> *mut ::core::ffi::c_void;
    pub static std_object_handlers: zend_object_handlers;

    pub safe fn object_init_ex(zv: *mut zval, ce: *mut zend_class_entry);
    pub safe fn zend_object_std_init(zo: *mut ::core::ffi::c_void, ce: *mut zend_class_entry);
    pub safe fn object_properties_init(zo: *mut ::core::ffi::c_void, ce: *mut zend_class_entry);
    pub safe fn zend_object_std_dtor(zo: *mut ::core::ffi::c_void);
    pub safe fn zend_objects_clone_members(
        new_zo: *mut ::core::ffi::c_void,
        old_zo: *mut ::core::ffi::c_void,
    );
    pub safe fn zend_update_property(
        ce: *mut zend_class_entry,
        zo: *mut ::core::ffi::c_void,
        name: *const ::core::ffi::c_char,
        name_len: usize,
        value: *mut zval,
    );
    pub fn zend_throw_error(
        ce: *mut zend_class_entry,
        format: *const ::core::ffi::c_char,
        ...
    ) -> *mut ::core::ffi::c_void;
    pub safe fn zend_throw_exception(
        ce: *mut zend_class_entry,
        message: *const ::core::ffi::c_char,
        code: i64,
    ) -> *mut ::core::ffi::c_void;
    pub fn zend_spprintf(
        buf: *mut *mut ::core::ffi::c_char,
        max_len: usize,
        format: *const ::core::ffi::c_char,
        ...
    ) -> i32;
    pub fn php_error_docref(
        docref: *const ::core::ffi::c_char,
        error_type: i32,
        format: *const ::core::ffi::c_char,
        ...
    );
    pub fn zend_error(error_type: i32, format: *const ::core::ffi::c_char, ...);
    pub safe fn add_next_index_str(arg: *mut zval, value: *mut zend_string) -> i32;
    pub safe fn zend_hash_sort_ex(
        ht: *mut zend_array,
        sort_func: *mut ::core::ffi::c_void,
        compare_func: *mut ::core::ffi::c_void,
        renumber: bool,
    );
    pub safe fn zend_sort(
        base: *mut ::core::ffi::c_void,
        nmemb: usize,
        siz: usize,
        compare: *mut ::core::ffi::c_void,
        swap: *mut ::core::ffi::c_void,
    );
    pub safe fn zend_array_dup(source: *const zend_array) -> *mut zend_array;
    pub safe fn compare_function(result: *mut zval, op1: *mut zval, op2: *mut zval) -> i32;
    pub safe fn numeric_compare_function(op1: *mut zval, op2: *mut zval) -> i32;
    pub safe fn convert_to_long(zv: *mut zval);
    pub safe fn zval_get_string_func(op: *mut zval) -> *mut zend_string;
    pub safe fn zend_hash_update(
        ht: *mut zend_array,
        key: *mut zend_string,
        data: *mut zval,
    ) -> *mut zval;
    pub safe fn zend_hash_index_update(ht: *mut zend_array, h: u64, data: *mut zval) -> *mut zval;
    pub safe fn zend_hash_next_index_insert(ht: *mut zend_array, data: *mut zval) -> *mut zval;
    pub safe fn zend_hash_real_init_packed(ht: *mut zend_array);
    pub safe fn _safe_emalloc(
        nmemb: usize,
        size: usize,
        offset: usize,
    ) -> *mut ::core::ffi::c_void;
    pub safe fn _safe_erealloc(
        ptr: *mut ::core::ffi::c_void,
        nmemb: usize,
        size: usize,
        offset: usize,
    ) -> *mut ::core::ffi::c_void;
}

pub fn interned(name: &[u8]) -> *mut zend_string {
    unsafe {
    zend_string_init_interned.expect("non-null function pointer")(
        name.as_ptr() as *const ::core::ffi::c_char,
        name.len() - 1,
        true,
    )
    }
}

/// INIT_CLASS_ENTRY + zend_register_internal_class_with_flags
/// (register_class_* in the generated arginfo headers).
pub fn register_internal_class(
    name: &[u8],
    methods: *const zend_function_entry,
    ce_flags: u32,
) -> *mut zend_class_entry {
    unsafe {
    let mut ce: zend_class_entry = ::core::mem::zeroed();
    ce.name = interned(name);
    ce.default_object_handlers = &raw const std_object_handlers as *const ::core::ffi::c_void;
    ce.builtin_functions = methods;
    zend_register_internal_class_with_flags(&raw mut ce, ::core::ptr::null_mut(), ce_flags)
    }
}

pub fn declare_long_const(ce: *mut zend_class_entry, name: &[u8], value: i64) {
    {
    let mut const_value = zval {
        value: zend_value { lval: value },
        u1: IS_LONG,
        u2: 0,
    };
    zend_declare_typed_class_constant(
        ce,
        interned(name),
        &raw mut const_value,
        ZEND_ACC_PUBLIC as ::core::ffi::c_int,
        ::core::ptr::null_mut(),
        zend_type {
            ptr: ::core::ptr::null_mut(),
            type_mask: MAY_BE_LONG,
            _pad: 0,
        },
    );
    }
}

/// zend_object_alloc(obj_size, ce) inline equivalent.
pub fn zend_object_alloc(
    obj_size: usize,
    ce: *mut zend_class_entry,
) -> *mut intl_object_layout {
    unsafe {
    let ce_flags = *((ce as *const u8).add(28) as *const u32);
    let default_properties_count = *((ce as *const u8).add(32) as *const i32);
    let props = 16usize
        * (default_properties_count as usize
            - if php_zend_type_core::flags_any_set(ce_flags, ZEND_ACC_USE_GUARDS) { 0 } else { 1 });
    let obj = _emalloc(obj_size + props) as *mut u8;
    ::core::ptr::write_bytes(obj, 0, obj_size - 56);
    obj as *mut intl_object_layout
    }
}

/// Z_INTL_*_P(zv): fetch internals from an object zval.
pub fn fetch_intl_object(zv: *mut zval) -> *mut intl_object_layout {
    unsafe {
    ((*zv).value.ptr as *mut u8).sub(INTL_OBJECT_ZO_OFFSET) as *mut intl_object_layout
    }
}
pub fn zo_ptr(intern: *mut intl_object_layout) -> *mut ::core::ffi::c_void {
    (intern as *mut u8).wrapping_add(INTL_OBJECT_ZO_OFFSET) as *mut ::core::ffi::c_void
}
pub fn err_ptr(intern: &mut intl_object_layout) -> *mut intl_error_layout {
    &raw mut (*intern).err
}
pub fn err_code(intern: *mut intl_object_layout) -> UErrorCode {
    php_zend_helpers::ptr_ref(intern).err.code
    }
pub fn err_code_ptr(intern: &mut intl_object_layout) -> *mut UErrorCode {
    &raw mut (*intern).err.code
}

/// INTL_METHOD_FETCH_OBJECT: fetch + reset object error.
pub fn fetch_and_reset(zv: *mut zval) -> *mut intl_object_layout {
    unsafe {
    let intern = fetch_intl_object(zv);
    intl_error_reset(err_ptr(&mut *(intern)) as *mut intl_error);
    intern
    }
}

pub fn retval_double(rv: &mut zval, v: f64) {
    (*rv).value.lval = v.to_bits() as i64;
    (*rv).u1 = IS_DOUBLE;
}
pub fn zval_double(v: f64) -> zval {
    zval {
        value: zend_value {
            lval: v.to_bits() as i64,
        },
        u1: IS_DOUBLE,
        u2: 0,
    }
}
pub fn zval_long(v: i64) -> zval {
    zval {
        value: zend_value { lval: v },
        u1: IS_LONG,
        u2: 0,
    }
}
/// Z_TRY_ADDREF_P
pub fn z_try_addref(zv: *mut zval) {
    unsafe {
    let t = (*zv).u1;
    if t & (1 << 8) != 0 {
        // refcounted: GC_ADDREF unless immutable
        let gc = (*zv).value.ptr as *mut u32;
        let type_info = *gc.add(1);
        if type_info & (1 << 6) == 0 {
            *gc = (*gc).wrapping_add(1);
        }
    }
    }
}
/// ZVAL_OBJ_COPY(dst, obj)
pub fn zval_obj_copy(dst: *mut zval, obj: *mut ::core::ffi::c_void) {
    php_zend_helpers::ptr_mut(dst).value.ptr = obj;
    php_zend_helpers::ptr_mut(dst).u1 = IS_OBJECT_EX;
    php_zend_helpers::ptr_mut(dst).u2 = 0;
    let gc = obj as *mut u32;
    php_zend_helpers::ptr_write(gc, php_zend_helpers::ptr_mut(gc).wrapping_add(1));
    }
/// zend_string_copy (stage2_common exports it as a symbol;
/// declare locally to avoid name clash with the definition).
pub fn zstr_copy(mut s: *mut zend_string) -> *mut zend_string {
    unsafe {
    let type_info = *((s as *const u8).wrapping_add(4) as *const u32);
    if type_info & (1 << 6) == 0 {
        let rc = s as *mut u32;
        *rc = (*rc).wrapping_add(1);
    }
    s
    }
}
/// zval_get_string inline equivalent.
pub fn zval_get_string(op: *mut zval) -> *mut zend_string {
    unsafe {
    if (*op).u1 & 0xff == IS_STRING {
        zstr_copy((*op).value.str_0)
    } else {
        zval_get_string_func(op)
    }
    }
}
/// array_init_size(zv, size)
pub fn array_init_size(rv: *mut zval, size: u32) {
    {
    php_zend_helpers::ptr_write_c(&raw mut php_zend_helpers::ptr_mut_c(rv).value.arr, _zend_new_array(size));
    php_zend_helpers::ptr_write_c(&raw mut php_zend_helpers::ptr_mut_c(rv).u1, IS_ARRAY_EX);
    php_zend_helpers::ptr_write_c(&raw mut php_zend_helpers::ptr_mut_c(rv).u2, 0);
    }
}
/// Hash bucket iteration with key (ZEND_HASH_FOREACH_KEY_VAL):
/// f(hash_index, hash_key_or_null, value_zval). Stops early
/// when f returns false. Packed arrays: index keys only.
pub fn hash_foreach_key_val<F: FnMut(u64, *mut zend_string, *mut zval) -> bool>(
    ht: *const zend_array,
    mut f: F,
) {
    unsafe {
    let flags = *((ht as *const u8).add(8) as *const u32);
    let ar_data = *((ht as *const u8).add(16) as *const *mut u8);
    let n_used = *((ht as *const u8).add(24) as *const u32);
    if flags & (1 << 2) != 0 {
        // HASH_FLAG_PACKED
        for i in 0..n_used {
            let zv = ar_data.add(i as usize * 16) as *mut zval;
            if (*zv).u1 & 0xff != IS_UNDEF && !f(i as u64, ::core::ptr::null_mut(), zv) {
                return;
            }
        }
    } else {
        for i in 0..n_used {
            let bucket = ar_data.add(i as usize * 32);
            let zv = bucket as *mut zval;
            if (*zv).u1 & 0xff != IS_UNDEF {
                let h = *(bucket.add(16) as *const u64);
                let key = *(bucket.add(24) as *const *mut zend_string);
                if !f(h, key, zv) {
                    return;
                }
            }
        }
    }
    }
}

/// Anchor-type handler cast (round 152): V2-typed handler into nominal table.
pub const fn nominal_handler(
    f: unsafe fn(*mut zend_execute_data, *mut zval),
) -> php_zend_layout::NominalZifHandler {
    Some(unsafe { ::core::mem::transmute(f) })
}
/// Anchor-type handler cast (round 152): nominal handler into V2 table.
pub const fn v2_handler(
    f: unsafe fn(
        *mut php_zend_layout::NominalExecuteData,
        *mut php_zend_layout::NominalZval,
    ),
) -> zif_handler {
    Some(unsafe { ::core::mem::transmute(f) })
}
/// Generic anchor handler cast (round 152).
pub const fn nominal_handler_g<A, B>(
    f: unsafe fn(*mut A, *mut B),
) -> php_zend_layout::NominalZifHandler {
    Some(unsafe { ::core::mem::transmute(f) })
}
